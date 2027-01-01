//! Single-user local HTTP host. Browser credentials bind to a seat on the server.
use duel_probe::web::Table;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    env, fs,
    io::Read,
    path::PathBuf,
};
use tiny_http::{Header, Method, Request, Response, Server};

const LIMIT: usize = 64 * 1024;
fn token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("system random");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

struct Session {
    key: String,
    preset: String,
    table: Table,
}
struct Host {
    authority: String,
    assets: PathBuf,
    art: HashMap<String, String>,
    sessions: VecDeque<Session>,
}

fn header<'a>(r: &'a Request, name: &'static str) -> Option<&'a str> {
    r.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}

fn send(r: Request, status: u16, mime: &str, body: impl Into<Vec<u8>>) {
    let mut response = Response::from_data(body).with_status_code(status);
    for (k, v) in [
        ("Content-Type", mime),
        ("X-Content-Type-Options", "nosniff"),
        (
            "Cache-Control",
            if mime == "image/webp" {
                "private, max-age=86400"
            } else {
                "no-store"
            },
        ),
        ("X-Frame-Options", "SAMEORIGIN"),
    ] {
        response.add_header(Header::from_bytes(k, v).unwrap());
    }
    let _ = r.respond(response);
}

impl Host {
    fn new(port: u16) -> Self {
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("web_ui/static/assets");
        let art = fs::read_dir(&assets)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let file = entry.file_name().into_string().ok()?;
                Some((file.strip_suffix(".webp")?.to_owned(), file))
            })
            .collect();
        Self {
            authority: format!("127.0.0.1:{port}"),
            assets,
            art,
            sessions: VecDeque::new(),
        }
    }
    fn api(&mut self, path: &str, key: &str, body: Value) -> Result<Value, &'static str> {
        let current = self.sessions.iter().position(|s| s.key == key);
        if path == "create" {
            let table = Table::create(&body)?;
            let id = token();
            if let Some(k) = current {
                self.sessions.remove(k);
            }
            if self.sessions.len() >= 32 {
                self.sessions.pop_front();
            }
            self.sessions.push_back(Session {
                key: id.clone(),
                preset: body["preset"].as_str().unwrap().into(),
                table,
            });
            return Ok(json!({"token":id,"seat":1}));
        }
        let session = &mut self.sessions[current.ok_or("seat_session_required")?];
        if path == "diagnostics/client" {
            return Ok(json!({"recorded":false}));
        }
        let mut data = session.table.request(path, &body)?;
        if path == "handoff" {
            session.key = token();
            data["token"] = json!(session.key);
        }
        if path == "catalog" {
            data["card_art"] = json!(self.art);
        }
        if let Some(names) = data["names"].as_object() {
            let files: HashMap<_, _> = names
                .keys()
                .filter_map(|id| self.art.get(id).map(|file| (id, file)))
                .collect();
            data["card_art"] = json!(files);
            data["preset"] = json!(session.preset);
        }
        Ok(data)
    }

    fn respond(&mut self, mut r: Request) {
        let url = r.url().split('?').next().unwrap().to_owned();
        if header(&r, "Host") != Some(&self.authority)
            || header(&r, "Origin").is_some_and(|s| s != format!("http://{}", self.authority))
        {
            return send(r, 403, "application/json", br#"{"error":"forbidden"}"#);
        }
        if r.method() == &Method::Get {
            let (kind, bytes) = match url.as_str() {
                "/" => (
                    "text/html; charset=utf-8",
                    include_bytes!("static/index.html").to_vec(),
                ),
                "/app.js" => (
                    "text/javascript; charset=utf-8",
                    include_bytes!("static/app.js").to_vec(),
                ),
                "/style.css" => (
                    "text/css; charset=utf-8",
                    include_bytes!("static/style.css").to_vec(),
                ),
                "/favicon.ico" => return send(r, 204, "image/x-icon", vec![]),
                _ => {
                    let data = url
                        .strip_prefix("/assets/")
                        .and_then(|x| x.strip_suffix(".webp"))
                        .and_then(|id| self.art.get(id))
                        .and_then(|name| fs::read(self.assets.join(name)).ok());
                    if let Some(bytes) = data {
                        ("image/webp", bytes)
                    } else {
                        return send(r, 404, "text/plain", "not found");
                    }
                }
            };
            return send(r, 200, kind, bytes);
        }
        let key = header(&r, "Authorization")
            .and_then(|s| s.strip_prefix("Bearer "))
            .unwrap_or("")
            .to_owned();
        let reply = (|| {
            if r.method() != &Method::Post
                || !header(&r, "Content-Type")
                    .is_some_and(|s| s.split(';').next() == Some("application/json"))
            {
                return Err("invalid_request");
            }
            let path = url.strip_prefix("/api/").ok_or("invalid_request")?;
            let mut bytes = Vec::new();
            r.as_reader()
                .take(LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "invalid_request")?;
            if bytes.len() > LIMIT {
                return Err("invalid_request");
            }
            let body = serde_json::from_slice(&bytes).map_err(|_| "invalid_request")?;
            self.api(path, &key, body)
        })();
        let (status, data) = match reply {
            Ok(data) => (200, data),
            Err(reason) => (
                if reason == "seat_session_required" {
                    401
                } else {
                    409
                },
                json!({"error":reason}),
            ),
        };
        send(
            r,
            status,
            "application/json; charset=utf-8",
            data.to_string(),
        )
    }
}

fn main() {
    let port = env::args()
        .nth(1)
        .map_or(8765, |s| s.parse::<u16>().expect("port"));
    let server = Server::http(("127.0.0.1", port)).expect("local HTTP listener");
    let mut host = Host::new(server.server_addr().to_ip().unwrap().port());
    println!("http://{}/", host.authority);
    for r in server.incoming_requests() {
        host.respond(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotate_token_and_isolate_sessions() {
        let mut host = Host::new(8765);
        let create = json!({"preset":"practice","opponent":"human"});
        let first = host.api("create", "", create.clone()).unwrap();
        let other = host.api("create", "", create).unwrap();
        let key = first["token"].as_str().unwrap();
        let curtain = host.api("handoff", key, json!({})).unwrap();
        assert_eq!(
            host.api("view", key, json!({})),
            Err("seat_session_required")
        );
        let key = curtain["token"].as_str().unwrap();
        assert_eq!(
            host.api("view", key, json!({})).unwrap(),
            json!({"seat":2,"handoff":true})
        );
        assert_eq!(host.api("ready", key, json!({})).unwrap()["seat"], 2);
        assert_eq!(
            host.api("view", other["token"].as_str().unwrap(), json!({}))
                .unwrap()["seat"],
            1
        );
    }
}
