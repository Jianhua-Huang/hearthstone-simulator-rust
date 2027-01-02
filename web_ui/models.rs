//! Trusted local registry and one persistent JSON-lines policy process.
//! No paths, weights or policy inputs are served by the HTTP endpoints.
use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

type Reply = Result<Value, &'static str>;
fn root() -> PathBuf {
    env::var_os("HS_POLICY_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"D:\ChatGPT\skydive"))
}
fn python() -> PathBuf {
    env::var_os("HS_POLICY_PYTHON")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("USERPROFILE").unwrap_or_default())
                .join(r"Documents\ChatGPT\茶杯头\.venv-train-dml\Scripts\python.exe")
        })
}
fn read(path: &str) -> Reply {
    fs::read_to_string(root().join(path))
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .ok_or("registry_unavailable")
}
pub struct Registry {
    decks: Value,
    pub listing: Value,
}
fn deck_row(deck: &Value) -> Option<String> {
    fn strings(v: &Value) -> Option<Vec<&str>> {
        v.as_array()?.iter().map(Value::as_str).collect()
    }
    let cards = strings(&deck["cards"])?;
    let beasts = strings(&deck["beasts"])?;
    let mut fields = vec![
        deck["hero"].as_str()?.to_string(),
        deck["beatrix"].as_str()?.to_string(),
        beasts.join(","),
    ];
    if let Some(runes) = deck["runes"].as_array() {
        fields.push(format!(
            "runes={}",
            runes
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    fields.extend(cards.into_iter().map(str::to_string));
    Some(fields.join("\t"))
}
impl Registry {
    pub fn load() -> Result<Self, &'static str> {
        let decks = read("hs_train/decks/vs365.json")?["experts"].take();
        let manifest = read("output/hs-web-models/manifest.json")?;
        if manifest["schema"] != 1 {
            return Err("registry_unavailable");
        }
        Self::build(decks, &manifest["models"])
    }
    fn build(decks: Value, models: &Value) -> Result<Self, &'static str> {
        let options: Vec<_> = decks
            .as_object()
            .ok_or("invalid_deck")?
            .iter()
            .map(|(id, d)| json!({"id":id,"name":d["name"],"hero":d["deck"]["hero"]}))
            .collect();
        let mut safe = vec![];
        let mut ids = std::collections::HashSet::new();
        for m in models.as_array().ok_or("registry_unavailable")? {
            let Some(key) = m["deck"].as_str().filter(|&d| decks.get(d).is_some()) else {
                continue;
            };
            let id = m["id"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("invalid_model")?;
            if !ids.insert(id) {
                return Err("invalid_model");
            }
            safe.push(json!({"id":id,"deck":key,"name":m["name"].as_str(),"version":m["version"].as_u64(),
                "games":m["games"].as_u64(),"group":m["group"].as_str(),"recommended":m["recommended"]==true}));
        }
        Ok(Self {
            decks,
            listing: json!({"decks":options,"models":safe}),
        })
    }
    pub fn create(&self, body: &Value) -> Result<(Table, Value), &'static str> {
        let watch = match body["mode"].as_str() {
            Some("watch") => true,
            Some("play") => false,
            _ => return Err("invalid_request"),
        };
        let mut rows = vec![];
        let mut ids = [None, None];
        let mut sides = vec![];
        for (i, slot) in ids.iter_mut().enumerate() {
            let side = &body["sides"][i];
            let key = side["deck"].as_str().ok_or("invalid_deck")?;
            let d = &self.decks[key];
            rows.push(deck_row(&d["deck"]).ok_or("invalid_deck")?);
            let mut shown = json!({"deck":key,"name":d["name"]});
            if watch || i == 1 {
                let model = self.listing["models"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|m| m["deck"] == key && m["id"] == side["model"])
                    .ok_or("invalid_model")?;
                *slot = Some(model["id"].as_str().unwrap().to_string());
                shown["model"] = model.clone();
            } else if !side["model"].is_null() {
                return Err("invalid_model");
            }
            sides.push(shown);
        }
        let mut bytes = [0; 5];
        getrandom::getrandom(&mut bytes).map_err(|_| "invalid_request")?;
        let table = Table::matchup(
            &rows.join("\n"),
            ids,
            u32::from_le_bytes(bytes[..4].try_into().unwrap()),
            1 + u32::from(bytes[4] & 1),
        )?;
        Ok((table, json!({"mode":body["mode"],"sides":sides})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_listing_and_mirror_match() {
        let decks: Value =
            serde_json::from_str(include_str!("../fixtures/training_decks.json")).unwrap();
        let mut deck = decks["burn_mage"].clone();
        deck["beatrix"] = json!("");
        deck["beasts"] = json!([]);
        let reg = Registry::build(
            json!({"mage":{"name":"法师","deck":deck}}),
            &json!([
                {"id":"old","deck":"mage","path":"private","sha256":"private"},
                {"id":"new","deck":"mage","name":"新版"}
            ]),
        )
        .unwrap();
        assert!(!reg.listing.to_string().contains("private"));
        let mut body = json!({"mode":"watch","sides":[{"deck":"mage","model":"old"},{"deck":"mage","model":"new"}]});
        let (mut t, details) = reg.create(&body).unwrap();
        assert_eq!(details["sides"][0]["model"]["id"], "old");
        assert_eq!(details["sides"][1]["model"]["id"], "new");
        assert_eq!(
            t.request("view", &Value::Null).unwrap()["opponent"]["can_step"],
            true
        );
        body["sides"][1]["model"] = json!("missing");
        assert!(matches!(reg.create(&body), Err("invalid_model")));
    }
}
struct Worker {
    child: Child,
    send: Sender<Value>,
    receive: Receiver<Value>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    fn start() -> std::io::Result<Self> {
        let script = root().join("hs_train/web_policy.py");
        if !script.is_file() {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        let index = duel_probe::web::policy_index().map_err(|_| std::io::ErrorKind::InvalidData)?;
        let mut cmd = Command::new(python());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .current_dir(root())
            .args(["-B", "-X", "utf8"])
            .args(["-c", include_str!("policy_adapter.py")])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (send, rx) = mpsc::channel::<Value>();
        let (tx, receive) = mpsc::channel();
        std::thread::spawn(move || {
            if writeln!(input, "{}", index.len())
                .and_then(|_| input.write_all(index.as_bytes()))
                .is_err()
            {
                return;
            }
            drop(index);
            let mut lines = output.lines();
            for data in rx {
                if writeln!(input, "{data}")
                    .and_then(|_| input.flush())
                    .is_err()
                {
                    break;
                }
                let Some(Ok(line)) = lines.next() else { break };
                let Ok(reply) = serde_json::from_str(&line) else {
                    break;
                };
                if tx.send(reply).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            send,
            receive,
        })
    }
}
#[derive(Default)]
pub struct Policy(Option<Worker>);
impl Policy {
    pub fn infer(&mut self, data: Value) -> Reply {
        if self.0.is_none() {
            self.0 = Some(Worker::start().map_err(|_| "policy_unavailable")?)
        }
        let w = self.0.as_ref().unwrap();
        if w.send.send(data).is_ok() {
            if let Ok(reply) = w.receive.recv_timeout(Duration::from_secs(35)) {
                if reply.get("error").is_none() {
                    return Ok(reply);
                }
                eprintln!("policy: {}", reply["error"]);
                self.0 = None;
                return Err("policy_failed");
            }
        }
        self.0 = None;
        Err("policy_unavailable")
    }
}
