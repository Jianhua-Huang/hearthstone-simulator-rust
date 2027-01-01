//! Browser DTOs use the same public handles as the per-seat event stream.
//! Raw instance ids, library order and unselected private offers stay server-side.
use super::*;

type Labels = BTreeMap<String, [String; 2]>;
fn labels() -> &'static Labels {
    static DATA: OnceLock<Labels> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../../web_ui/zh.json")).unwrap())
}
fn label(id: &str) -> &str {
    labels().get(id).map_or(id, |s| s[0].as_str())
}
fn text(id: &str) -> &str {
    labels().get(id).map_or("", |s| s[1].as_str())
}
fn index() -> &'static HashMap<i64, Name> {
    static MAP: OnceLock<HashMap<i64, Name>> = OnceLock::new();
    MAP.get_or_init(|| {
        let b = book();
        b.faces
            .keys()
            .chain(b.assembled.keys())
            .chain(b.crafted.keys())
            .chain(b.passive_powers.keys())
            .chain(b.elise.faces.keys())
            .chain(b.trials.faces.keys())
            .chain(b.potion_faces.keys())
            .map(|&n| (i64::from(code(n)), n))
            .collect()
    })
}
pub(super) fn addable(f: &Face) -> bool {
    f.card.playable()
        && matches!(f.kind, "minion" | "location" | "spell" | "weapon" | "hero")
        && !f.card.manual_locked
        && !f.casts_when_drawn
        && !book().classes.iter().any(|c| c.hero == f.name)
}
pub(super) fn catalog() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut faces: Vec<_> = book()
            .faces
            .values()
            .filter(|f| labels().contains_key(f.name))
            .collect();
        faces.sort_by_key(|f| (book().roots.binary_search(&f.name).is_err(), f.cost, f.name));
        let mut count = 0;
        let cards:Vec<_>=faces.into_iter().map(|f|{
            let ok=addable(f);count+=usize::from(ok);
            json!({"id":f.name,"name":label(f.name),"type":f.kind,"cost":f.cost,"text":text(f.name),
                 "can_add":ok,"disabled_reason":if ok{""}else{"card_not_hand_playable"},
                 "note":if book().roots.binary_search(&f.name).is_ok(){"标准构筑"}else{"衍生或历史卡牌"}})
        }).collect();
        json!({"total":cards.len(),"addable_count":count,"cards":cards,
            "scope_note":"标准构筑优先，含可生成的衍生牌与历史牌。"})
    })
}

fn public_ref(g: &Duel, log: &training::History, i: Seat, x: Id) -> String {
    let p = &g.p[i];
    if x == p.hero {
        return format!("e{}", i + 1);
    }
    if x == p.power {
        return format!("p{}", i + 1);
    }
    if Some(x) == p.extra_power {
        return format!("p{}b", i + 1);
    }
    if x == p.weapon {
        return format!("w{}", i + 1);
    }
    if let Some(id) = log.known.get(&x) {
        return format!("e{id}");
    }
    if let Some(k) = p.board.iter().position(|&id| id == x) {
        return format!("b{i}-{k}");
    }
    if let Some(k) = p.quests.iter().position(|&id| id == x) {
        return format!("q{i}-{k}");
    }
    if let Some(k) = p.secrets.iter().position(|&(id, _)| id == x) {
        return format!("s{i}-{k}");
    }
    let k = p.hand.iter().position(|&id| id == x).expect("public area");
    format!("h{i}-{k}")
}
fn target(g: &Duel, log: &training::History, slot: i32) -> String {
    let x = g.at(slot);
    let i = match slot {
        30..=49 => (slot / 10 - 3) as usize,
        50..=53 => ((slot - 50) / 2) as usize,
        _ => g.side(x),
    };
    public_ref(g, log, i, x)
}
fn option_refs(mask: i32) -> Vec<String> {
    (0..31)
        .filter(|k| mask & (1 << k) != 0)
        .map(|k| k.to_string())
        .collect()
}

fn branch_label(id: Name, key: i32) -> String {
    for suffix in ["a", "b", "c", "d", "A", "B", "t", "t1", "t2"] {
        let name = format!("{id}{suffix}");
        if (branch(&name, 0) == key || code(&name) == key) && labels().contains_key(&name) {
            return format!("{} {}", label(&name), text(&name));
        }
    }
    let f = book().face(id).ok();
    let k = f.and_then(|f| (0..2).find(|&n| f.card.target.option(id, n, 0) == key));
    k.and_then(|n| text(id).trim_start_matches("抉择：").split("；或者").nth(n))
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| format!("效果 {key}"))
}

pub(super) fn describe(
    g: &Duel,
    log: &training::History,
    i: Seat,
    [op, s, t, arg]: Action,
) -> Value {
    let p = &g.p[i];
    let reference = |id| public_ref(g, log, i, id);
    let mut a = match op {
        0 => json!({"type":"concede"}),
        1 => json!({"type":"end_turn"}),
        2 => {
            let x = p.hand[s as usize - 1];
            let f = g.e[x].f;
            let mut v = json!({"type":"play_card","card":reference(x)});
            let mut pos = arg;
            if arg < -1 {
                pos = (-arg - 10) % 8;
                let key = arg + pos;
                v["branch"] = json!(key.to_string());
                v["branch_label"] = json!(branch_label(f.name, key));
            } else if f.card.target.two_targets() {
                let targets: Vec<_> = [t, arg]
                    .into_iter()
                    .filter(|&k| k > 0)
                    .map(|k| target(g, log, k))
                    .collect();
                v["targets"] = json!(targets);
                return v;
            }
            if matches!(f.kind, "minion" | "location") && pos >= 0 {
                if f.card.disguised && pos >= 8 {
                    v["side"] = json!("enemy");
                    pos -= 8;
                }
                v["position"] = json!(pos);
                if let Some(host) = g.magnetic_host(i, x, pos as usize) {
                    v["magnetic_target"] = json!(reference(host));
                }
            }
            v
        }
        3 => {
            let x = if s == 0 {
                p.power
            } else {
                p.extra_power.unwrap()
            };
            let mut v = json!({"type":"use_hero_power","power":reference(x)});
            if arg != 0 {
                v["branch"] = json!(arg.to_string());
                v["branch_label"] = json!(branch_label(g.e[x].name(), arg));
            }
            v
        }
        4 => return json!({"type":"attack","attacker":target(g,log,s),"defender":target(g,log,t)}),
        5 => json!({"type":"select_choice","choice":"choice","options":option_refs(arg)}),
        6 => {
            json!({"type":"use_hand_action","card":reference(p.hand[s as usize-1]),"action_id":(["prepare","trade","forge"][arg as usize])})
        }
        7 => json!({"type":"use_location","location":target(g,log,s)}),
        8 => {
            let skill = g.e[g.at(s)]
                .skills()
                .ok()
                .and_then(|options| options.iter().find(|&&n| code(n) == arg))
                .copied();
            json!({"type":"use_minion_ability","minion":target(g,log,s),"ability_id":skill.map(label).map(str::to_owned).unwrap_or_else(||arg.to_string()),"skill":arg})
        }
        9 => json!({"type":"use_interactable","object":target(g,log,s)}),
        10 => json!({"type":"launch_starship","starship":target(g,log,s)}),
        _ => unreachable!(),
    };
    if t != 0 {
        a["target"] = json!(target(g, log, t));
    }
    a
}

fn player(g: &Duel, log: &training::History, i: Seat, viewer: Seat) -> Value {
    let p = &g.p[i];
    let card = |x: Id, zone: &str| {
        let e = &g.e[x];
        let on_board = zone == "board" || zone == "hero";
        let flags = if on_board {
            g.board_flags(i, x)
        } else {
            e.flags
        };
        let mut words: Vec<_> = FLAGS
            .iter()
            .enumerate()
            .filter_map(|(k, &word)| (flags & (1 << k) != 0).then_some(word))
            .collect();
        if !e.silent && e.f.printed_death {
            words.push("deathrattle");
        }
        let (atk, hp) = if zone == "hand" {
            e.persistent_bonus(p)
        } else {
            (0, 0)
        };
        let mut c = json!({"ref":public_ref(g,log,i,x),"zone":zone,"controller":i+1,"card_id":e.name(),
            "kind":e.f.kind,"attack":if on_board{g.attack(i,x)}else{e.atk+atk},
            "health":e.hp+hp,"max_health":e.max+hp,"durability":e.dur,"keywords":words,
            "divine_shield":flags&SHIELD!=0,"frozen":e.freeze,"silenced":e.silent,
            "summoned_this_turn":e.entered==g.turn,"attacks_this_turn":e.attacks,"cooldown":e.cooldown});
        if e.building() {
            c["starship"] = json!({"building":true});
        }
        if e.dormant != 0 {
            c["dormancy"] = json!({"remaining_turns":(e.dormant>0).then_some(e.dormant)});
        }
        if e.f.kind == "location" && zone == "board" {
            c["location"] = json!({"cooldown_remaining":e.cooldown,"open":e.cooldown==0});
        }
        if zone == "hero" {
            c["armor"] = json!(p.armor);
        }
        if zone == "hero_power" || zone == "hand" {
            let cost = g.cost(i, x);
            let resource = match g.resource(i, x, cost) {
                rules::Resource::Mana => "mana",
                rules::Resource::Health => "health",
                rules::Resource::Armor => "armor",
                rules::Resource::Corpses => "corpses",
                rules::Resource::EnemyHealth => "enemy_health",
            };
            c["cost"] = json!({"amount":cost,"payment":resource});
            if zone == "hero_power" {
                c["uses_this_turn"] = json!(e.used);
                c["use_limit"] = json!(1 + i32::from(g.aura_active(i, Aura::PowerTwice)));
            }
            if e.prepared > 0 {
                c["preparation"] = json!({"playable":e.prepared!=g.turn});
            }
            if zone == "hand" {
                let spec = match e.f.card.hand {
                    HandAction::Prepare => Some(("prepare", g.prep(i, x))),
                    HandAction::Trade => Some(("trade", 1)),
                    HandAction::Forge(_) => Some(("forge", 2)),
                    _ => None,
                };
                if let Some((id, n)) = spec {
                    c["hand_actions"] =
                        json!([{"id":id,"kind":id,"cost":{"amount":n,"payment":"mana"}}]);
                }
            }
        }
        c
    };
    let hand: Vec<_> = p
        .hand
        .iter()
        .enumerate()
        .map(|(k, &id)| {
            if i == viewer {
                card(id, "hand")
            } else {
                let mut v = json!({"ref":format!("h{i}-{k}"),"zone":"hand"});
                if g.e[id].known {
                    v["card_id"] = json!(g.e[id].name());
                }
                v
            }
        })
        .collect();
    let secrets: Vec<_> = p
        .secrets
        .iter()
        .enumerate()
        .map(|(k, &(x, _))| {
            if i == viewer {
                card(x, "secret")
            } else {
                json!({"kind":"secret","ref":format!("secret{i}-{k}")})
            }
        })
        .collect();
    json!({"id":i+1,"hero":card(p.hero,"hero"),"hero_power":card(p.power,"hero_power"),
        "additional_hero_powers":p.extra_power.map(|x|card(x,"hero_power")).into_iter().collect::<Vec<_>>(),
        "board":p.board.iter().map(|&x|card(x,"board")).collect::<Vec<_>>(),"hand":hand,
        "weapon":(p.weapon!=0).then(||card(p.weapon,"weapon")),"secrets":secrets,
        "quests":p.quests.iter().map(|&x|card(x,"quest")).collect::<Vec<_>>(),"pending_plays":[],
        "mana":p.mana,"max_mana":p.max,"overload_locked":p.locked,"overload_owed":p.owed,"deck_count":p.deck.len(),
        "resources":{"corpses":p.corpses},"imbue":{"level":p.imbue_applied,"count":p.imbue}})
}

fn choice(g: &Duel, log: &training::History, viewer: Seat, moves: &[Action]) -> Value {
    let Some(w) = &g.wait else {
        return Value::Null;
    };
    if w.player != viewer {
        return json!({"player_id":w.player+1});
    }
    let purpose = match w.kind {
        Choice::Opening(_) => "mulligan",
        Choice::Assemble => "assemble",
        _ => "choice",
    };
    let counts = moves
        .iter()
        .filter(|a| a[0] == 5)
        .map(|a| a[3].count_ones());
    let options: Vec<_> = w
        .options
        .iter()
        .enumerate()
        .map(|(k, &(id, x))| {
            let mut item = json!({"ref":k.to_string(),"label":label(id),"card_id":id});
            if let Ok(f) = book().face(id) {
                item["preview"] =
                    json!({"cost":f.cost,"attack":f.atk,"health":f.hp,"display_name":label(id)});
            }
            if x != 0
                && (g.p[viewer].hand.contains(&x)
                    || g.p.iter().any(|p| p.board.contains(&x) || p.hero == x))
            {
                let side = if g.p[viewer].hand.contains(&x) {
                    viewer
                } else {
                    g.side(x)
                };
                item["entity"] = json!({"ref":public_ref(g,log,side,x)});
            }
            item
        })
        .collect();
    json!({"ref":"choice","purpose":purpose,"prompt":"选择一项效果","player_id":viewer+1,
        "min_count":counts.clone().min().unwrap_or(1),"max_count":counts.max().unwrap_or(1),"options":options})
}

fn events(g: &Duel, log: &training::History, viewer: Seat) -> Vec<Value> {
    let mut names = HashMap::from([(1, g.e[g.p[0].hero].name()), (2, g.e[g.p[1].hero].name())]);
    let mut rows = vec![];
    for &[seq, _, seat, op, src, dst, key, n] in &log.streams[viewer] {
        let kind = match op {
            1 => "turn_started",
            2 => "turn_ended",
            3 => "card_committed",
            4 => "attack_finished",
            5 => "card_drawn",
            6 => "card_added_to_hand",
            7 => "card_returned",
            8 => "minion_summoned",
            9 => "minion_died",
            10 => "damage_dealt",
            11 => "healed",
            12 => "secret_set",
            14 => "secret_revealed",
            15 => "location_destroyed",
            17 => "choice_made",
            18 => "hero_power_started",
            19 => "location_used",
            20 => "minion_ability_started",
            _ => continue,
        };
        let id = index().get(&key).copied();
        let subject = if matches!(op, 3 | 4 | 18 | 19) {
            src
        } else if matches!(op, 7..=9 | 12 | 14) {
            dst
        } else {
            0
        };
        if let Some(c) = id.filter(|_| subject != 0) {
            names.insert(subject, c);
        }
        let mut e = json!({"sequence":seq+1,"kind":kind,"player_id":seat});
        for (dir, k) in [("source", src), ("target", dst)] {
            if k != 0 {
                e[dir] = json!({"ref":format!("e{k}"),"card_id":names.get(&k)});
            }
        }
        if matches!(op, 10 | 11) {
            e["amount"] = json!(n);
        }
        if let Some(c) = id {
            e["card_id"] = json!(c);
        }
        rows.push(e);
    }
    rows
}

pub(super) fn visible(g: &Duel, log: &training::History, i: Seat) -> Value {
    let moves = if g.actor() == i { g.legal(i) } else { vec![] };
    let actions: Vec<_> = moves
        .iter()
        .filter(|a| a[0] != 5)
        .map(|&a| describe(g, log, i, a))
        .collect();
    let mut data = json!({"seat":i+1,"error":null,"actions":actions,"events":events(g,log,i),
        "observation":{"turn":g.turn,"viewer":i+1,"active_player":g.active+1,"pending_choice":choice(g,log,i,&moves),
            "status":if g.winner==0{"playing"}else{"finished"},"winner":(g.winner==1||g.winner==2).then_some(g.winner),
            "event_cursor":log.streams[i].len(),"opening_stage":if g.wait.as_ref().is_some_and(|w|matches!(w.kind,Choice::Opening(_))){"mulligan"}else{"complete"},
            "players":[player(g,log,0,i),player(g,log,1,i)]}});
    let mut names = json!({});
    let mut texts = json!({});
    fn visit(v: &Value, names: &mut Value, texts: &mut Value) {
        match v {
            Value::Array(items) => {
                for x in items {
                    visit(x, names, texts)
                }
            }
            Value::Object(item) => {
                if let Some(c) = v["card_id"].as_str() {
                    names[c] = json!(label(c));
                    texts[c] = json!(text(c));
                }
                for child in item.values() {
                    visit(child, names, texts);
                }
            }
            _ => {}
        }
    }
    visit(&data, &mut names, &mut texts);
    data["names"] = names;
    data["card_texts"] = texts;
    data
}
