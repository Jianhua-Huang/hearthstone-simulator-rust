//! Import an already resolved decision. No play, turn-start or draw hooks run here.
use super::*;
use serde_json::Value as V;
use training::History;

#[derive(Clone)]
pub(super) struct Boundary {
    owner: Seat,
    pub(super) ended: bool,
    pub(super) blocked: i32,
    pub(super) uncertain_tusk: bool,
    pub(super) joined: Option<([Id; 2], Id)>,
}

impl Duel {
    pub(crate) fn turn_owner(&self) -> Option<Seat> {
        self.single_turn.as_ref().map(|b| b.owner)
    }
    pub(crate) fn turn_stopped(&self) -> bool {
        self.single_turn.as_ref().is_some_and(|b| b.ended)
    }
    pub(super) fn check_turn_step(&self, prev: &Self) -> Checked {
        let b = self.single_turn.as_ref().ok_or(11)?;
        if b.blocked != 0 {
            return Err(b.blocked);
        }
        if self.actor() != b.owner && self.winner == 0 {
            return Err(9);
        }
        let enemy = 1 - b.owner;
        // Movement of opaque cards (burn, steal, discard, trade, etc.) cannot
        // silently turn a missing definition into a blank card.
        for (i, p) in prev.p.iter().enumerate() {
            if p.deck.iter().any(|&x| prev.e[x].f.kind == "hidden")
                && p.deck
                    .iter()
                    .any(|&x| !self.p[i].deck.contains(&x) && prev.e[x].name() != "JAIL_421")
            {
                return Err(7);
            }
        }
        if prev.p[enemy].hand.iter().any(|&x| {
            let e = &prev.e[x];
            if e.f.kind != "hidden" {
                return false;
            }
            let next = &self.e[x];
            !self.p[enemy].hand.contains(&x)
                || next.f.kind != "hidden"
                || e.atk != next.atk
                || e.hp != next.hp
                || e.discount != next.discount
                || e.flags != next.flags
                || next.known
        }) {
            return Err(8);
        }
        Ok(())
    }
    fn opaque(&mut self) -> Id {
        static HIDDEN: std::sync::OnceLock<Face> = std::sync::OnceLock::new();
        let f = HIDDEN.get_or_init(|| Face {
            name: "",
            kind: "hidden",
            card: Card::play(Effect::Missing),
            cost: 0,
            atk: 0,
            hp: 0,
            dur: 0,
            flags: 0,
            school: "",
            tribes: "",
            parts: None,
            legend: false,
            spell: 0,
            cry: false,
            cleave: false,
            neutral: false,
            grants_corpse: false,
            echo: false,
            combo: false,
            outcast: false,
            magnetic: false,
            casts_when_drawn: false,
            printed_death: false,
            quest: false,
        });
        let id = self.e.len();
        self.e.push(Piece::new(f));
        id
    }
}

fn list(v: &V) -> Checked<&[V]> {
    v.as_array().map(Vec::as_slice).ok_or(11)
}
fn num(v: &V) -> Checked<i32> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .filter(|x| x.abs_diff(0) <= 1_000_000)
        .ok_or(11)
}
fn opt(v: &V) -> i32 {
    num(v).unwrap_or(0)
}
fn text(v: &V) -> Checked<&str> {
    v.as_str().ok_or(11)
}
fn name(v: &V) -> Checked<Name> {
    let c = text(v)?;
    let b = book();
    b.faces
        .get_key_value(c)
        .map(|(&n, _)| n)
        .or_else(|| b.assembled.get_key_value(c).map(|(&n, _)| n))
        .ok_or(5)
}
fn seat(v: &V) -> Checked<Seat> {
    match num(v)? {
        1 => Ok(0),
        2 => Ok(1),
        _ => Err(11),
    }
}

fn restore_piece(g: &mut Duel, i: Seat, x: Id, r: &V, board: bool) -> Checked {
    let t = &r["tags"];
    g.order += 1;
    let e = &mut g.e[x];
    e.order = g.order;
    e.residence = g.order;
    e.entered = opt(&r["entered"]);
    e.attacks = opt(&r["attacks"]);
    e.silent = opt(&t["SILENCED"]) > 0;
    e.freeze = opt(&t["FROZEN"]) > 0;
    e.dormant = opt(&t["DORMANT"]);
    e.hand_entry_turn = opt(&r["held_since"]);
    e.starting_owner = (r["origin"] == "original").then_some(i);
    e.copied = r["origin"] == "copy";
    e.temporary = opt(&t["TEMPORARY"]) > 0;
    e.spell_bonus = opt(&r["spell_bonus"]);
    if e.name() == "BE_055t" {
        let c = name(&r["carved"])?;
        if book().faces.get(c).is_none_or(|f| f.kind != "spell") {
            return Err(11);
        }
        e.extra_mut().carved = Some(c);
    }
    if e.name() == "CATA_210" {
        e.progress =
            (opt(&t["TAG_SCRIPT_DATA_NUM_1"]) - book().faces["CATA_210t"].atk as i32).max(0);
    }
    if e.name() == "CATA_585" {
        e.spell_base_value = Some(num(&t["TAG_SCRIPT_DATA_NUM_1"])?);
    }
    if board {
        if e.f.kind == "location" {
            e.dur = num(&r["hp"])?;
            e.cooldown = opt(&t["EXHAUSTED"]);
        } else {
            e.flags = opt(&r["flags"]) | (e.f.flags & GOD);
            if opt(&t["CANT_ATTACK"]) > 0
                || (opt(&t["EXHAUSTED"]) > 0 && e.attacks == 0 && e.entered != g.turn)
            {
                e.attack_lock[i] = 1;
            }
        }
    } else {
        if let Some(a) = r["atk"].as_i64() {
            e.atk = a;
        }
        if let Some(h) = r["hp"].as_i64().filter(|_| e.f.kind == "minion") {
            e.hp = h;
            e.max = h;
        }
        if let Some(d) = r["durability"].as_i64() {
            e.dur = d as i32;
        }
        e.prep_discount = opt(&t["PREPARED"]);
        e.discount = e.prep_discount + opt(&r["discount"]) + opt(&r["patch_discount"]);
        e.combined =
            e.f.card
                .family
                .is_some_and(|family| family.whole == e.name());
        if e.prep_discount > 0 {
            e.prepared = if opt(&t["LITERALLY_UNPLAYABLE"]) != 0 {
                g.turn
            } else {
                (g.turn - 1).max(1)
            };
        }
        if matches!(e.name(), "FIR_911" | "FIR_914" | "FIR_916") {
            e.completions = opt(&r["age"]).clamp(0, 2) as u8;
        }
    }
    Ok(())
}

// Reconstruct only events witnessed at the time. A departed target still
// has a public handle even when no engine object remains on the board.
fn prefix(g: &mut Duel, log: &mut History, rows: &V, ids: &HashMap<i32, Id>) -> Checked {
    let stream = &mut log.streams[g.active];
    let mut last = 0;
    for r in list(rows)? {
        let turn = num(&r[0])?;
        if turn < last || turn > g.turn {
            return Err(11);
        }
        last = turn;
        let i = seat(&r[1])?;
        let kind = i64::from(num(&r[2])?);
        let private = i != g.active
            && matches!(
                kind,
                training::DRAW | training::GAIN | training::SET | training::CHOOSE
            );
        let face = if private {
            None
        } else {
            name(&r[4]).ok().and_then(|c| book().face(c).ok())
        };
        let (src, dst) = if private {
            (0, 0)
        } else {
            (num(&r[3])?, num(&r[5])?)
        };
        log.serial = log.serial.max(i64::from(src.max(dst)));
        stream.push([
            stream.len() as i64,
            turn.into(),
            i as i64 + 1,
            kind,
            src.into(),
            dst.into(),
            face.map_or(0, |f| code(f.name).into()),
            opt(&r[6]).into(),
        ]);
        let current = turn == g.turn;
        let p = &mut g.p[i];
        match kind {
            training::DRAW => {
                p.total_draws += 1;
                p.successful_draws += 1;
            }
            training::LOCATION => p.location_uses += 1,
            training::ATTACK if current => {
                if src == i as i32 + 1 {
                    p.hero_attack_turn = turn;
                }
                p.attacks += 1;
            }
            training::DEATH => {
                if let Some(f) = face.filter(|f| f.kind == "minion") {
                    p.deaths.push(f);
                    if current {
                        g.turn_deaths += 1;
                    } else {
                        p.deaths_at_start += 1;
                    }
                }
            }
            training::PLAY => {
                p.total_plays += 1;
                if current {
                    p.played += 1;
                }
                if let Some(f) = face {
                    let record = replay::Record::printed(f);
                    std::sync::Arc::make_mut(&mut p.extra_mut().plays).push(record.clone());
                    if current {
                        p.turn_cards.push(record.clone());
                        if let Some(&id) = ids.get(&src) {
                            p.played_entries.push((id, g.e[id].order));
                        }
                        match f.name {
                            "BE_EVENT_101" => p.allowed_kind = Some("spell"),
                            "BE_EVENT_100" => p.allowed_kind = Some("minion"),
                            _ => {}
                        }
                    }
                    if f.kind == "spell" {
                        let school = casting::school_bit(f.school);
                        p.cast_schools |= school;
                        if current {
                            p.played_schools |= school;
                            p.spells_finished += 1;
                            p.spells_from_hand.push(record);
                        } else if turn == g.turn - 2 {
                            p.previous_spells.push(record);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn load(data: &[u8], seed: u32, pool: HistoricalPool) -> Checked<(Duel, History)> {
    let v: V = serde_json::from_slice(data).map_err(|_| 11)?;
    if v["version"] != 1
        || v["phase"] != "options"
        || v["step"] != "MAIN_ACTION"
        || v["active"] != "me"
        || v["choice"] == true
    {
        return Err(11);
    }
    let owner = seat(&v["me"]["player_id"])?;
    let mut g = Duel::empty(4, seed, owner as u32 + 1)?;
    g.historical_pool = pool;
    g.turn = num(&v["turn"])?;
    if !(1..=89).contains(&g.turn) {
        return Err(11);
    }
    g.single_turn = Some(Box::new(Boundary {
        owner,
        ended: false,
        blocked: 0,
        uncertain_tusk: v["me"]["deck"]["uncertain_tusk"] == true,
        joined: None,
    }));
    let mut log = History::default();
    let mut ids = HashMap::new();
    let mut board = vec![];
    let mut costs = vec![];
    for (i, s) in [(owner, &v["me"]), (1 - owner, &v["enemy"])] {
        let h = &s["hero"];
        let power = &s["hero_power"];
        let class = text(&h["class"])?.to_ascii_lowercase();
        let role = book()
            .classes
            .iter()
            .position(|c| c.name == class)
            .ok_or(11)?;
        if seat(&s["player_id"])? != i
            || list(&s["board"])?.len() > 7
            || list(&s["hand"])?.len() > 10
        {
            return Err(11);
        }
        g.starting_hero(i, role)?;
        if power["custom"] == true {
            g.p[i].power = g.alloc(name(&power["card_id"])?)?;
        }
        let p = &mut g.p[i];
        let m = &s["mana"];
        p.mana = num(&m["available"])?;
        p.max = num(&m["max"])?;
        p.temp = num(&m["temporary"])?;
        p.owed = num(&m["owed"])?;
        p.locked = num(&m["locked"])?;
        let used = num(&m["used"])?;
        if p.mana < 0
            || p.temp < 0
            || p.locked < 0
            || p.owed < 0
            || p.max < 0
            || used < 0
            || (i == owner && p.mana != p.max + p.temp - p.locked - used)
        {
            return Err(11);
        }
        p.turns_started = num(&s["turn"])?;
        p.armor = num(&h["armor"])?;
        p.fatigue = opt(&s["fatigue"]);
        if s["hero_hit"] == true {
            p.hero_hit_turn = g.turn;
        }
        if s["armor_gained"] == true {
            p.armor_gain_turn = g.turn;
        }
        if s["armor_lost"] == true {
            p.armor_loss_turn = g.turn;
        }
        p.used = opt(&power["used"]);
        g.e[p.power].used = p.used;
        p.corpses = opt(&s["corpses"]);
        p.imbue = opt(&s["imbue"]);
        p.imbue_applied = p.imbue;
        p.herald = opt(&s["herald"]);
        p.spell_damage_this_turn = opt(&s["spell_damage"]).into();
        let hero = p.hero;
        let skill = p.power;
        ids.insert(i as i32 + 1, hero);
        restore_piece(&mut g, i, hero, h, true)?;
        board.push((i, hero, h));
        if i == owner {
            costs.push((i, skill, num(&power["cost"])?));
        }
        let w = &s["weapon"];
        if !w.is_null() {
            let x = g.alloc(name(&w["card_id"])?)?;
            if g.e[x].f.kind != "weapon" {
                return Err(11);
            }
            restore_piece(&mut g, i, x, w, false)?;
            g.e[x].dur = num(&w["durability"])?;
            g.p[i].weapon = x;
        }
        for (pos, r) in list(&s["board"])?.iter().enumerate() {
            let x = g.alloc(name(&r["card_id"])?)?;
            if !g.e[x].f.card.playable() {
                return Err(5);
            }
            let handle = num(&r["handle"])?;
            if handle <= 2
                || ids.insert(handle, x).is_some()
                || num(&r["pos"])? != pos as i32 + 1
                || !matches!(g.e[x].f.kind, "minion" | "location")
            {
                return Err(11);
            }
            log.known.insert(x, handle.into());
            log.serial = log.serial.max(handle.into());
            restore_piece(&mut g, i, x, r, true)?;
            g.p[i].board.push(x);
            if g.e[x].f.kind == "minion" {
                board.push((i, x, r));
            }
        }
        for (pos, r) in list(&s["hand"])?.iter().enumerate() {
            if num(&r["pos"])? != pos as i32 + 1 {
                return Err(11);
            }
            let x = if i != owner && r["card_id"].is_null() {
                g.opaque()
            } else {
                let id = g.alloc(name(&r["card_id"])?)?;
                restore_piece(&mut g, i, id, r, false)?;
                if i == owner {
                    if !g.e[id].f.card.playable() {
                        return Err(5);
                    }
                    costs.push((i, id, num(&r["cost"])?));
                } else {
                    g.e[id].known = true;
                }
                id
            };
            g.p[i].has_fragments |= g.e[x].f.card.family.is_some();
            g.p[i].hand.push(x);
        }
        if !s["armor_due"].is_null() {
            let n = num(&s["armor_due"])?;
            let id = g.alloc("BE_557")?;
            let due = g.p[i].turns_started + n;
            g.order += 1;
            g.p[i].extra_mut().armor_deadlines.push((due, g.order, id));
        }
        for r in list(&s["secrets"])? {
            if i != owner {
                return Err(8);
            }
            let x = g.alloc(name(&r["card_id"])?)?;
            let Effect::Secret(key) = g.e[x].f.card.play else {
                return Err(5);
            };
            g.p[i].secrets.push((x, key));
        }
        let count = num(&s["deck"]["count"])?;
        if !(0..=120).contains(&count) {
            return Err(11);
        }
        let deck = s["deck"]["sample"].as_array();
        let tusks = opt(&s["deck"]["tusks"]);
        if tusks < 0 || tusks > count || (i != owner && tusks != 0) {
            return Err(11);
        }
        if deck.is_some_and(|d| i != owner || d.len() != count as usize) {
            return Err(11);
        }
        for k in 0..count as usize {
            let x = if let Some(d) = deck {
                let x = g.alloc(name(&d[k][0])?)?;
                g.e[x].starting_owner = (d[k][1] == true).then_some(i);
                g.e[x].copied = d[k][1] != true;
                if let Some(stats) = s["deck"]["patch"].get(g.e[x].name()) {
                    g.e[x].discount = num(&stats[0])?;
                    g.e[x].atk = num(&stats[1])?.into();
                    g.e[x].hp = num(&stats[2])?.into();
                    g.e[x].max = g.e[x].hp;
                }
                if g.e[x].f.kind == "spell" {
                    g.e[x].spell_bonus = opt(&s["deck"]["spell_bonus"]);
                }
                x
            } else if k < tusks as usize {
                let x = g.alloc("JAIL_421")?;
                g.e[x].copied = k >= opt(&s["deck"]["original_tusks"]) as usize;
                g.e[x].starting_owner = (!g.e[x].copied).then_some(i);
                x
            } else {
                g.opaque()
            };
            g.p[i].deck.push(x);
        }
        if i == owner {
            if let Some(opening) = s["opening"].as_array() {
                g.p[i].starting_hand = Some(
                    opening
                        .iter()
                        .map(name)
                        .collect::<Checked<Vec<_>>>()?
                        .into(),
                );
            }
            g.p[i].original_deck = list(&s["deck"]["initial"])?
                .iter()
                .map(name)
                .collect::<Checked<Vec<_>>>()?
                .into();
        }
    }
    prefix(&mut g, &mut log, &v["events"], &ids)?;
    if v["me"]["spells_only"] == true {
        g.p[owner].allowed_kind = Some("spell");
    }
    if g.p[owner].played != num(&v["me"]["played"])? && v["approximate"] != true {
        return Err(11);
    }
    for i in 0..2 {
        g.refresh_team(i);
    }
    for (i, x, r) in board {
        let hp = i64::from(num(&r["hp"])?);
        let max = i64::from(num(&r["max_hp"])?);
        if hp <= 0 || hp > max {
            return Err(11);
        }
        g.e[x].hp = hp;
        g.e[x].max = max;
        let delta = i64::from(num(&r["atk"])?) - g.attack(i, x);
        g.e[x].atk += delta;
    }
    for handle in list(&v["hits"])?.iter().take(4) {
        let key = num(handle)?;
        let entry = ids.get(&key).map_or((0, -key), |&x| (x, g.e[x].order));
        if !g.p[owner].damaged_this_turn.contains(&entry) {
            g.p[owner].damaged_this_turn.push(entry);
        }
    }
    for (i, x, c) in costs {
        let delta = g.cost(i, x) - c;
        if delta != 0 {
            if v["approximate"] != true {
                return Err(10);
            }
            g.e[x].discount += delta;
            if g.cost(i, x) != c {
                return Err(10);
            }
        }
    }
    log.renew();
    Ok((g, log))
}
