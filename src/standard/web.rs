//! Local table host. Only built with the web feature. The browser submits
//! the public description of a move, never entity ids or a raw engine action.
use super::*;
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::OnceLock};
mod display;
use display::{catalog, describe, visible};

type ResultWeb<T> = Result<T, &'static str>;
/// Public training metadata for the local inference process only.
pub fn policy_index() -> Result<String, i32> {
    training::index()
}

fn engine(code: i32) -> &'static str {
    match code {
        1 => "invalid_preset",
        3 => "invalid_action",
        4 => "action_budget_exhausted",
        _ => "unsupported_rule",
    }
}

fn setup(preset: &str) -> Checked<Duel> {
    match preset {
        "standard" => Duel::new(5, 1101, 1),
        "priest" => Duel::new(4, 1010, 1),
        "constructed" | "warrior" => {
            let decks: Value =
                serde_json::from_str(include_str!("../../fixtures/training_decks.json"))
                    .map_err(|_| 1)?;
            let mut order = ["burn_mage", "hybrid_warrior"];
            if preset == "warrior" {
                order.reverse();
            }
            let rows = order.map(|key| {
                let deck = &decks[key];
                let cards = deck["cards"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect::<Vec<_>>();
                format!(
                    "{}\t\t\t{}",
                    deck["hero"].as_str().unwrap(),
                    cards.join("\t")
                )
            });
            Lineup::parse(&rows.join("\n"))?.start(29, 1)
        }
        "practice" => {
            let mut g = Duel::empty(4, 29, 1)?;
            g.starting_hero(
                0,
                book()
                    .classes
                    .iter()
                    .position(|c| c.name == "mage")
                    .ok_or(1)?,
            )?;
            g.starting_hero(
                1,
                book()
                    .classes
                    .iter()
                    .position(|c| c.name == "warrior")
                    .ok_or(1)?,
            )?;
            for (i, hand, deck, body) in [
                (
                    0,
                    &["UNG_029", "CS2_182", "CS2_029", "CS2_024"][..],
                    ["CS2_179", "CS2_182", "EX1_019", "CS2_029"],
                    "CS2_179",
                ),
                (
                    1,
                    &["CS2_182", "CS2_106", "FP1_007"][..],
                    ["CS2_179", "CS2_182", "FP1_007", "CS2_106"],
                    "CS2_182",
                ),
            ] {
                let cards = deck.repeat(3);
                g.p[i].original_deck = cards.clone().into();
                g.p[i].starting_hand = Some(hand.into());
                g.p[i].max = 10;
                g.p[i].mana = 10;
                g.p[i].turns_started = 1;
                for c in cards {
                    let id = g.alloc(c)?;
                    g.e[id].starting_owner = Some(i);
                    g.p[i].deck.push(id);
                }
                for &c in hand {
                    let id = g.gain(i, c)?;
                    g.e[id].starting_owner = Some(i);
                }
                let id = g.spawn(i, body, 0)?;
                g.e[id].entered = 0;
            }
            g.flush()?;
            Ok(g)
        }
        _ => Err(1),
    }
}

pub struct Table {
    game: Duel,
    log: training::History,
    viewer: Seat,
    curtain: bool,
    ai: bool,
    models: Option<[Option<String>; 2]>,
    bot: Random,
    bot_window: (i32, u16),
    bot_error: Option<&'static str>,
    revision: u64,
    steps: u64,
}

fn computer(mode: &Value) -> ResultWeb<bool> {
    match mode.as_str() {
        Some("ai") => Ok(true),
        Some("human") => Ok(false),
        _ => Err("invalid_opponent"),
    }
}

impl Table {
    pub fn create(body: &Value) -> ResultWeb<Self> {
        let game = setup(body["preset"].as_str().ok_or("invalid_preset")?).map_err(engine)?;
        Self::open(game, computer(&body["opponent"])?, None)
    }
    // Only the host resolves model IDs and deck rows. Browser input is never a lineup.
    pub fn matchup(
        rows: &str,
        models: [Option<String>; 2],
        seed: u32,
        first: u32,
    ) -> ResultWeb<Self> {
        if models[1].is_none() {
            return Err("invalid_model");
        }
        let game = Lineup::parse(rows)
            .and_then(|l| l.start_with_pool(seed, first, HistoricalPool::Playable))
            .map_err(|_| "invalid_deck")?;
        Self::open(game, true, Some(models))
    }
    fn open(mut game: Duel, ai: bool, models: Option<[Option<String>; 2]>) -> ResultWeb<Self> {
        let mut log = training::History::default();
        // A practice board was set up without opening hooks or event replay.
        for p in &game.p {
            for &x in &p.board {
                log.serial += 1;
                log.known.insert(x, 2 + log.serial);
            }
        }
        log.publish(&mut game);
        Ok(Self {
            game,
            log,
            viewer: 0,
            curtain: false,
            ai,
            models,
            bot: Random::new(73),
            bot_window: (0, 0),
            bot_error: None,
            revision: 1,
            steps: 0,
        })
    }
    fn controls(&self) -> (Option<&'static str>, Option<&'static str>) {
        let g = &self.game;
        let p = &g.p[self.viewer];
        let unavailable = if self.models.is_some() {
            Some("match_locked")
        } else if g.winner != 0 {
            Some("game_not_playing")
        } else if g.wait.is_some() {
            Some("choice_pending")
        } else if g.active != self.viewer {
            Some("not_your_turn")
        } else {
            None
        };
        (
            unavailable
                .or((p.temp != 0 || p.locked != 0 || p.owed != 0).then_some("special_mana_active")),
            unavailable.or((p.hand_space() == 0).then_some("hand_full")),
        )
    }
    fn can_step(&self) -> bool {
        self.ai
            && !self.curtain
            && self.game.winner == 0
            && self
                .models
                .as_ref()
                .map_or(self.game.actor() != self.viewer, |m| {
                    m[self.game.actor()].is_some()
                })
            && self.bot_error.is_none()
    }
    fn view(&self) -> Value {
        if self.curtain {
            return json!({"handoff":true,"seat":self.viewer+1});
        }
        let mut result = visible(&self.game, &self.log, self.viewer);
        if let Some(m) = &self.models {
            result["steps"] = json!(self.steps);
            result["actor"] = json!(self.game.actor() + 1);
            if m[0].is_some() {
                result["actions"] = json!([]);
            }
        }
        let (mana, hand) = self.controls();
        result["test_controls"] = json!({"mana_enabled":mana.is_none(),"mana_reason":mana,
            "hand_enabled":hand.is_none(),"hand_reason":hand});
        result["opponent"] = json!({"mode":if self.ai{"ai"}else{"human"},"seat":2-self.viewer,
            "error":self.bot_error,"ticket":self.revision.to_string(),"can_step":self.can_step()});
        result["revision"] = json!(self.revision.to_string());
        result
    }
    fn commit(&mut self, mut game: Duel) {
        self.log.publish(&mut game);
        self.game = game;
        self.steps += 1;
        self.revision += 1;
        self.bot_error = None;
    }
    fn play(&mut self, submitted: &Value) -> ResultWeb<()> {
        let g = &self.game;
        if self
            .models
            .as_ref()
            .is_some_and(|m| m[self.viewer].is_some())
            || self.viewer != g.actor()
            || g.winner != 0
        {
            return Err("invalid_action");
        }
        let mut action = submitted.clone();
        if action["type"] == "select_choice" {
            if let Some(opts) = action["options"].as_array_mut() {
                opts.sort_by_key(|x| {
                    x.as_str()
                        .unwrap_or("")
                        .parse::<usize>()
                        .unwrap_or(usize::MAX)
                });
            }
        }
        let chosen = g
            .legal(self.viewer)
            .into_iter()
            .find(|&a| describe(g, &self.log, self.viewer, a) == action)
            .ok_or("invalid_action")?;
        self.commit(self.game.successor(chosen).map_err(engine)?);
        Ok(())
    }
    // One request advances at most one decision. The bot never inspects either
    // library or the opponent's hand, and never advances the game's RNG to decide.
    fn step(&mut self) -> ResultWeb<()> {
        if !self.can_step() {
            return Err("opponent_not_acting");
        }
        let g = &self.game;
        if self.bot_window.0 != g.turn {
            self.bot_window = (g.turn, 0);
        }
        let mut choices = g.legal(g.actor());
        choices.retain(|a| a[0] > 1);
        let action = if choices.is_empty() || self.bot_window.1 >= 96 {
            if g.wait.is_some() {
                return Err("action_budget_exhausted");
            }
            [1, 0, 0, 0]
        } else {
            choices[self.bot.below(choices.len())]
        };
        let candidate = g.successor(action).map_err(engine)?;
        self.bot_window.1 += 1;
        self.commit(candidate);
        Ok(())
    }

    fn model_step(&mut self, infer: impl FnOnce(Value) -> ResultWeb<Value>) -> ResultWeb<()> {
        if !self.can_step() {
            return Err("opponent_not_acting");
        }
        let g = &self.game;
        let i = g.actor();
        let model = self
            .models
            .as_ref()
            .and_then(|m| m[i].as_deref())
            .ok_or("invalid_model")?;
        let actions = g.legal(i);
        if actions.is_empty() {
            return Err("no_legal_actions");
        }
        let reply = infer(
            json!({"model":model,"obs":g.policy_v6(i,&actions),"actions":actions,"events":self.log.streams[i]}),
        )?;
        let index = reply["index"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("bad_policy_reply")?;
        let action = *actions.get(index).ok_or("bad_policy_reply")?;
        if reply["model"] != model || reply["action"] != json!(action) {
            return Err("bad_policy_reply");
        }
        self.commit(g.successor(action).map_err(engine)?);
        Ok(())
    }
    pub fn request(&mut self, path: &str, body: &Value) -> ResultWeb<Value> {
        self.request_with_policy(path, body, |_| Err("policy_unavailable"))
    }
    pub fn request_with_policy(
        &mut self,
        path: &str,
        body: &Value,
        infer: impl FnOnce(Value) -> ResultWeb<Value>,
    ) -> ResultWeb<Value> {
        match path {
            "view" => return Ok(self.view()),
            "ready" if self.curtain => {
                self.curtain = false;
                return Ok(self.view());
            }
            _ if self.curtain => return Err("handoff_pending"),
            "catalog" => return Ok(catalog().clone()),
            "handoff" if !self.ai && self.models.is_none() => {
                self.viewer = 1 - self.viewer;
                self.curtain = true;
                self.revision += 1;
                return Ok(self.view());
            }
            "handoff" | "ready" => return Err("invalid_action"),
            _ => {}
        }
        if body["revision"] != self.revision.to_string() {
            return Err("stale_observation");
        }
        match path {
            "action" => {
                let result = self.play(&body["action"]);
                let mut view = self.view();
                view["accepted"] = json!(result.is_ok());
                view["command_error"] = json!(result.err());
                return Ok(view);
            }
            "opponent" | "opponent/step" => {
                if body["ticket"] != self.revision.to_string() {
                    return Err("stale_opponent_step");
                }
                if path == "opponent" {
                    self.ai = computer(&body["mode"])?;
                    self.bot_error = None;
                    self.bot_window = (0, 0);
                    self.revision += 1;
                } else {
                    let result = if self.models.is_some() {
                        self.model_step(infer)
                    } else {
                        self.step()
                    };
                    if let Err(reason) = result {
                        self.bot_error = Some(reason);
                        self.revision += 1;
                    }
                    let mut view = self.view();
                    view["opponent_acted"] = json!(result.is_ok());
                    return Ok(view);
                }
            }
            "test/mana" | "test/hand" => {
                let (mana, hand) = self.controls();
                let mut g = self.game.clone();
                let i = self.viewer;
                if path == "test/mana" {
                    if let Some(reason) = mana {
                        return Err(reason);
                    }
                    let n = body["mana"]
                        .as_u64()
                        .filter(|&n| n <= 10)
                        .ok_or("invalid_mana")? as i32;
                    if n > g.p[i].mana_cap {
                        return Err("mana_above_cap");
                    }
                    g.p[i].mana = n;
                    g.p[i].max = n;
                } else {
                    if let Some(reason) = hand {
                        return Err(reason);
                    }
                    let c = body["card_id"].as_str().ok_or("unknown_card")?;
                    let f = book()
                        .faces
                        .get(c)
                        .filter(|f| display::addable(f))
                        .ok_or("unknown_card")?;
                    g.gain(i, f.name).map_err(engine)?;
                    g.flush().map_err(engine)?;
                    g.check_end();
                }
                self.commit(g);
            }
            _ => return Err("invalid_request"),
        }
        Ok(self.view())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(preset: &str) -> Table {
        Table::create(&json!({"preset":preset,"opponent":"ai"})).unwrap()
    }

    #[test]
    fn browser_models_use_actor_history_and_reject_wrong_reply() {
        let mut t = table("standard");
        t.models = Some([Some("a".into()), Some("b".into())]);
        let root = t.view();
        assert_eq!(root["actions"], json!([]));
        assert_eq!(
            t.request("test/mana", &json!({"revision":"1","mana":5})),
            Err("match_locked")
        );
        assert_eq!(t.request("handoff", &Value::Null), Err("invalid_action"));
        assert_eq!(
            t.model_step(|_| Err("policy_unavailable")),
            Err("policy_unavailable")
        );
        for bad in ["index", "model", "action"] {
            let result = t.model_step(|p| {
                let mut reply = json!({"index":0,"action":p["actions"][0],"model":p["model"]});
                reply[bad] = json!(-1);
                Ok(reply)
            });
            assert_eq!(result, Err("bad_policy_reply"));
            assert_eq!(root, t.view());
        }
        let mut seen = [false; 2];
        for _ in 0..5 {
            let i = t.game.actor();
            seen[i] = true;
            let actions = t.game.legal(i);
            let expected = json!({"obs":t.game.policy_v6(i,&actions),"actions":actions,"events":t.log.streams[i],"model":(["a","b"][i])});
            t.model_step(|p| {
                assert_eq!(p, expected);
                let index = actions.iter().position(|a| a[0] != 0).unwrap();
                Ok(json!({"model":p["model"],"index":index,"action":actions[index]}))
            })
            .unwrap();
        }
        assert_eq!(seen, [true, true]);
    }
    #[test]
    fn browser_commands_preserve_stale_state_and_turn_rights() {
        let mut t = table("practice");
        let root = t.view();
        let hand = &root["observation"]["players"][1]["hand"];
        assert!(hand
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["card_id"].is_null()));
        assert!(root["names"]["CS2_106"].is_null());
        let mut body =
            json!({"revision":"1","action":{"type":"attack","attacker":"e4","defender":"e1"}});
        assert_eq!(t.request("action", &body).unwrap()["accepted"], false);
        assert_eq!(root, t.view());
        body["action"] = json!({"type":"end_turn"});
        let next = t.request("action", &body).unwrap();
        assert_eq!(next["opponent"]["can_step"], true);
        assert_eq!(t.request("action", &body), Err("stale_observation"));
        assert_eq!(
            t.request("test/mana", &json!({"revision":"2","mana":10})),
            Err("not_your_turn")
        );
        assert_eq!(
            t.request("opponent/step", &json!({"revision":"2","ticket":"1"})),
            Err("stale_opponent_step")
        );
        assert_eq!(next["observation"], t.view()["observation"]);
        assert_eq!(next["revision"], t.view()["revision"]);
    }

    #[test]
    fn browser_mulligan_is_private_and_order_independent() {
        let mut t = table("standard");
        let mask = |options: Vec<&str>| json!({"type":"select_choice","choice":"choice","options":options});
        assert_eq!(t.play(&mask(vec!["1", "1"])), Err("invalid_action"));
        t.play(&mask(vec!["2", "0"])).unwrap();
        let v = t.view();
        assert_eq!(v["observation"]["pending_choice"], json!({"player_id":2}));
        assert!(v["actions"].as_array().unwrap().is_empty());
        t.step().unwrap();
        assert!(t.view()["observation"]["pending_choice"].is_null());
    }

    #[test]
    fn browser_practice_actions_use_native_costs_and_choices() {
        let mut t = table("practice");
        let add = |t: &mut Table, id: &str| {
            t.request(
                "test/hand",
                &json!({"card_id":id,"revision":t.revision.to_string()}),
            )
            .unwrap()
        };
        let v = add(&mut t, "CORE_EX1_160");
        let branches: Vec<_> = v["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["branch"].is_string())
            .collect();
        assert_eq!(branches.len(), 2);
        assert_ne!(branches[0]["branch"], branches[1]["branch"]);
        t.play(branches[0]).unwrap();
        let v = add(&mut t, "CATA_EVENT_401");
        let prep = v["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["action_id"] == "prepare")
            .unwrap();
        t.play(prep).unwrap();
        assert_eq!(
            t.view()["observation"]["players"][0]["hand"][4]["preparation"]["playable"],
            false
        );
        let v = add(&mut t, "BE_251");
        let play = v["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["card"] == "h0-5" && a["position"] == 0)
            .unwrap();
        t.play(play).unwrap();
        let v = t.view();
        t.play(
            v["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["type"] == "use_location")
                .unwrap(),
        )
        .unwrap();
        assert!(
            t.view()["observation"]["players"][0]["board"][0]["location"]["cooldown_remaining"]
                .as_i64()
                .unwrap()
                > 0
        );
    }

    #[test]
    fn browser_presets_finish_with_public_commands_and_bot() {
        for preset in ["practice", "standard", "priest", "constructed", "warrior"] {
            let mut t = table(preset);
            let mut rng = Random::new(43);
            let mut steps = 0;
            while t.game.winner == 0 && steps < 1500 {
                if t.can_step() {
                    t.step().unwrap();
                } else {
                    let actions = t.game.legal(0);
                    let moves: Vec<_> = actions.iter().filter(|a| a[0] > 1).collect();
                    let a = if moves.is_empty() {
                        [1, 0, 0, 0]
                    } else {
                        *moves[rng.below(moves.len())]
                    };
                    let cmd = describe(&t.game, &t.log, 0, a);
                    assert_eq!(
                        actions
                            .iter()
                            .filter(|&&m| describe(&t.game, &t.log, 0, m) == cmd)
                            .count(),
                        1,
                        "{preset} {a:?}"
                    );
                    t.play(&cmd).unwrap();
                }
                if steps % 13 == 0 {
                    let _ = t.view();
                }
                steps += 1;
            }
            assert_ne!(t.game.winner, 0, "{preset}");
            assert_eq!(t.view()["observation"]["status"], "finished");
            println!("{preset} {steps} steps, result {}", t.game.winner);
        }
    }
}
