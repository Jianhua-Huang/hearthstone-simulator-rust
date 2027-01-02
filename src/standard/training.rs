//! Read-only training projection. Keep the v5 byte layout frozen.
use super::*;
use std::{collections::BTreeSet, fmt::Write};

impl Duel {
    pub(crate) fn policy_v6(&self, seat: Seat, actions: &[Action]) -> Vec<i64> {
        let mut v = self.training_view(seat);
        v[0] = 6;
        let start = v.len();
        let side = &self.p[seat];
        // Damage is recorded only for the active player's own turn.
        let hit = if self.active == seat {
            side.damaged_this_turn.as_slice()
        } else {
            &[]
        };
        let mut mask = 0i64;
        for (n, id) in std::iter::once(side.hero)
            .chain(side.board.iter().copied())
            .enumerate()
        {
            if hit.contains(&(id, self.e[id].order)) {
                mask |= 1 << n;
            }
        }
        let mut attack = 0i64;
        let mut location = 0i64;
        for &[op, s, _, _] in actions {
            if matches!(op, 4 | 7) {
                let bit = if s <= 2 { 0 } else { 1 + s % 10 };
                if op == 4 {
                    attack |= 1 << bit;
                } else {
                    location |= 1 << bit;
                }
            }
        }
        let (choice, required) = match self.wait.as_ref().filter(|w| w.player == seat) {
            None => (0, 0),
            Some(w) => match w.kind {
                Choice::Opening(_) => (1, -1),
                Choice::ChooseTwoKeywords => (3, 2),
                Choice::Hunter(n) | Choice::Exile(n) | Choice::DestroyMinions(n) => {
                    (3, i64::from(n))
                }
                _ => (2, 1),
            },
        };
        v.extend([
            seat as i64 + 1,
            side.mana.into(),
            if seat == self.active {
                side.played_schools.into()
            } else {
                0
            },
            hit.len() as i64,
            mask,
            attack,
            location,
            choice,
            required,
        ]);
        v.push((v.len() - start) as i64);
        v
    }
}

fn slug(s: &str) -> &str {
    s.split(['(', ' ', '{']).next().unwrap_or("-")
}

// The trainer hashes these labels. Preserve the exported vocabulary when a
// formerly inline listener becomes a typed card rule.
fn trigger_labels(trigger: Option<(Window, Effect)>) -> (String, String) {
    use history::wave::Ability::*;
    match trigger {
        None | Some((Window::OpponentSpellStart, _)) | Some((_, Effect::ArmorFromSpellCost)) => {
            ("-".into(), "-".into())
        }
        Some((Window::EitherStartAndEnd, body)) => ("EitherEnd".into(), format!("{body:?}")),
        Some((w, Effect::FillSpellTier)) => (format!("{w:?}"), "StoneSummon".into()),
        Some((
            w,
            Effect::Historical(
                a @ (Goreblade | ArmorTier | WarRiders | RiderCheck | ResummonIfTargeted
                | ShadowPriestReward | RushTutor | SwapDeckMinion),
            ),
        )) => (format!("{w:?}"), format!("{a:?}")),
        Some((w, e)) => (format!("{w:?}"), format!("{e:?}")),
    }
}

/// Host-only, deterministic index. No entity IDs, deck ordering or RNG.
pub(crate) fn index() -> Result<String, i32> {
    let b = book();
    let names: BTreeSet<_> = b
        .faces
        .keys()
        .chain(b.assembled.keys())
        .chain(b.passive_powers.keys())
        .chain(b.crafted.keys())
        .chain(b.elise.faces.keys())
        .chain(b.trials.faces.keys())
        .chain(b.potion_faces.keys())
        .copied()
        .collect();
    let mut seen = HashMap::new();
    let printed: HashMap<_, _> = include_str!("../../catalog/cards.tsv")
        .lines()
        .skip(1)
        .map(|line| {
            let r: Vec<_> = line.split('\t').collect();
            (r[0], (r[1], r[2], r[8]))
        })
        .collect();
    let tokens: BTreeSet<_> = include_str!("../../catalog/training_tokens.txt")
        .lines()
        .collect();
    let effects: HashMap<_, _> = include_str!("../../catalog/training_effects.tsv")
        .lines()
        .skip(1)
        .filter_map(|s| s.split_once('\t'))
        .collect();
    let mut out = String::from("code\tid\tgroup\tclass\tkind\tcost\tattack\thealth\tdurability\ttribes\tschool\tflags\tkeywords\tspell_damage\tbattlecry\tdeathrattle\tlegendary\ttarget\tplay\tcondition\ttrigger\teffect\tplacement\tbranches\tstatus\torigin\tfeatures\n");
    for c in names {
        let id = code(c);
        if id == 0 || seen.insert(id, c).is_some() {
            return Err(1);
        }
        let f = b.face(c)?;
        let rule = f.card;
        let (group, classes, keywords) = printed.get(c).copied().unwrap_or(("dynamic", "-", "-"));
        let mut options = Vec::new();
        let t = rule.target;
        if matches!(
            t,
            Target::Choose
                | Target::ChooseUpper
                | Target::FourForms
                | Target::ChooseSummon
                | Target::ChooseBeast
                | Target::ChooseMinion
                | Target::ChooseFriendly
                | Target::HitOrSilence
                | Target::ChooseSpellMinion
                | Target::BuffOrSummon
                | Target::HitOrWave
                | Target::WaveOrSleep
                | Target::SummonOrHeal
                | Target::SummonOrDestroy
                | Target::SummonOrBuff
                | Target::DamageOrBuff
                | Target::HealOrCharacter
                | Target::SmallOrSummon
                | Target::CharacterOrSummon
                | Target::HitOrHeal
        ) {
            for j in 0..if t == Target::FourForms { 4 } else { 2 } {
                options.push(t.option(c, j, 0));
            }
        } else if t == Target::Swarm {
            options.extend([branch("ants", 0), branch("bites", 0)]);
        }
        if let Some(both) = Piece::new(f).combined_branch() {
            if t == Target::PowerChoice {
                options.extend([code(&format!("{c}a")), code(&format!("{c}b")), code(both)]);
            } else {
                options.push(branch(both, 0));
            }
        }
        if c == "GDB_854" {
            options.extend(
                uluu::OPTIONS
                    .iter()
                    .flat_map(|(_, ab)| ab.iter().map(|c| branch(c, 0))),
            );
            options.push(branch("GDB_854:combined", 0));
        }
        let opts = options
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let (window, trigger) = trigger_labels(rule.trigger);
        let placement = if rule.disguised {
            "either"
        } else if t.two_targets() {
            "two_targets"
        } else if matches!(f.kind, "minion" | "location") {
            "board"
        } else {
            "none"
        };
        let play = if rule.script.is_some() {
            "unknown".to_string()
        } else {
            format!("{:?}", rule.play)
        };
        let status = match rule.play {
            Effect::Missing => "missing",
            Effect::BoardOnly => "board_only",
            _ => "registered",
        };
        let origin = if group == "dynamic" {
            "dynamic"
        } else if tokens.contains(c) {
            "token"
        } else {
            "collectible"
        };
        let features = effects.get(c).copied().unwrap_or("unknown");
        writeln!(out,"{id}\t{c}\t{group}\t{classes}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{keywords}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{:?}\t{window}\t{}\t{placement}\t{opts}\t{status}\t{origin}\t{features}",
            f.kind,f.cost,f.atk,f.hp,f.dur,f.tribes,f.school,f.flags,f.spell,f.cry as u8,f.printed_death as u8,f.legend as u8,t,slug(&play),rule.condition,slug(&trigger)).unwrap();
    }
    // Pool-only IDs are not selectable labels. In particular an unsupported
    // historical minion can hash to the same value as an assembled face.
    let labels: BTreeSet<_> = [
        "ICC_832pa",
        "ICC_832pb",
        "ICC_832p:combined",
        "AV_205pa",
        "AV_205pb",
        "AV_205p:combined",
    ]
    .into_iter()
    .chain(["hunter", "mage", "paladin", "rogue"])
    .chain(uluu::OPTIONS.iter().flat_map(|(_, ab)| *ab))
    .chain(FLAGS)
    .chain([
        "attack", "health", "mana", "draw", "damage", "first", "second", "ants", "bites",
    ])
    .collect();
    for c in labels {
        if c.is_empty() {
            continue;
        }
        let id = code(c);
        if let Some(old) = seen.insert(id, c) {
            if old != c {
                return Err(1);
            }
            continue;
        }
        if id == 0 {
            return Err(1);
        }
        writeln!(out,"{id}\t{c}\toption\t-\toption\t-1\t0\t0\t0\t-\t-\t0\t-\t0\t0\t0\t0\t-\tunknown\t-\t-\t-\tnone\t\tunresolved\tlabel\tunknown").unwrap();
    }
    Ok(out)
}

pub(super) const BEGIN: i64 = 1;
pub(super) const END: i64 = 2;
pub(super) const PLAY: i64 = 3;
pub(super) const ATTACK: i64 = 4;
pub(super) const DRAW: i64 = 5;
pub(super) const GAIN: i64 = 6;
pub(super) const RETURN: i64 = 7;
pub(super) const SUMMON: i64 = 8;
pub(super) const DEATH: i64 = 9;
pub(super) const DAMAGE: i64 = 10;
pub(super) const HEAL: i64 = 11;
pub(super) const SET: i64 = 12;
pub(super) const WINDOW: i64 = 13;
pub(super) const REVEAL: i64 = 14;
pub(super) const REMOVE: i64 = 15;
const OFFER: i64 = 16;
pub(super) const CHOOSE: i64 = 17;
pub(super) const POWER: i64 = 18;
pub(super) const LOCATION: i64 = 19;
pub(super) const SKILL: i64 = 20;
const BOUNDARY: i64 = 21;
pub(super) const FORGET: i64 = 22;

#[derive(Clone)]
pub(super) struct Event {
    turn: i64,
    seat: Seat,
    kind: i64,
    source: Id,
    target: Id,
    card: Name,
    value: i64,
    private: bool,
}

impl Duel {
    pub(super) fn note(
        &mut self,
        seat: Seat,
        kind: i64,
        source: Id,
        target: Id,
        card: Name,
        value: i64,
        private: bool,
    ) {
        if let Some(log) = &mut self.step_log {
            log.push(Event {
                turn: self.turn.into(),
                seat,
                kind,
                source,
                target,
                card,
                value,
                private,
            });
        }
    }
}

pub(crate) const WIDTH: usize = 8;
#[derive(Clone, Default)]
pub(crate) struct History {
    epoch: i64,
    pub(super) streams: [Vec<[i64; WIDTH]>; 2],
    // Internal arena IDs never cross the ABI. Heroes are 1 and 2.
    pub(super) known: HashMap<Id, i64>,
    pub(super) serial: i64,
}
impl History {
    pub(crate) fn renew(&mut self) {
        use std::sync::atomic::{AtomicI64, Ordering};
        static NEXT: AtomicI64 = AtomicI64::new(1);
        self.epoch = NEXT.fetch_add(2, Ordering::Relaxed);
    }
    fn enter(&mut self, id: Id) {
        self.serial += 1;
        self.known.insert(id, 2 + self.serial);
    }
    pub(crate) fn publish(&mut self, g: &mut Duel) {
        for (i, p) in g.p.iter().enumerate() {
            self.known.insert(p.hero, i as i64 + 1);
        }
        let log = g.step_log.get_or_insert_with(Vec::new);
        for e in log.drain(..) {
            let Event {
                seat,
                kind,
                source,
                target,
                card,
                value,
                private,
                turn,
            } = e;
            if kind == FORGET {
                self.known.remove(&target);
                continue;
            }
            if matches!(kind, PLAY | POWER) {
                self.enter(source);
            }
            let src = self.known.get(&source).copied().unwrap_or(0);
            if matches!(kind, SUMMON | SET) {
                self.enter(target);
            }
            let dst = if kind == GAIN {
                0
            } else {
                self.known.get(&target).copied().unwrap_or(0)
            };
            for (viewer, stream) in self.streams.iter_mut().enumerate() {
                let masked = private && viewer != seat;
                if masked && kind == CHOOSE {
                    continue;
                }
                let name = if masked { 0 } else { code(card) };
                stream.push([
                    stream.len() as i64,
                    turn,
                    seat as i64 + 1,
                    kind,
                    src,
                    dst,
                    name.into(),
                    value,
                ]);
            }
            match kind {
                DEATH | RETURN | GAIN => {
                    self.known.remove(&target);
                }
                REMOVE => {
                    self.known.remove(&source);
                }
                _ => {}
            }
        }
        // Only persistent, publicly trackable zones survive a decision.
        self.known.retain(|&id, _| {
            g.wait.as_ref().is_some_and(|w| w.source == id)
                || g.p.iter().any(|p| {
                    p.hero == id || p.board.contains(&id) || p.secrets.iter().any(|&(x, _)| x == id)
                })
        });
        if let Some(w) = &g.wait {
            let stream = &mut self.streams[w.player];
            for (k, &(name, _)) in w.options.iter().enumerate() {
                stream.push([
                    stream.len() as i64,
                    g.turn.into(),
                    w.player as i64 + 1,
                    OFFER,
                    self.known.get(&w.source).copied().unwrap_or(0),
                    0,
                    code(name).into(),
                    k as i64,
                ]);
            }
        }
        for stream in &mut self.streams {
            stream.push([
                stream.len() as i64,
                g.turn.into(),
                g.active as i64 + 1,
                BOUNDARY,
                0,
                0,
                0,
                g.winner.into(),
            ]);
        }
    }
    pub(crate) fn page(&self, [seat, epoch, start]: [i64; 3], out: &mut [i64]) {
        if !(1..=2).contains(&seat) || self.epoch == 0 {
            out[0] = -1;
            return;
        }
        let stream = &self.streams[seat as usize - 1];
        let key = self.epoch + seat - 1;
        if (epoch != key && (epoch != 0 || start != 0))
            || start < 0
            || start as usize > stream.len()
        {
            out[0] = -2;
            return;
        }
        let rows = &stream[start as usize..];
        let n = rows.len().min((out.len() - 5) / WIDTH);
        out[..5].copy_from_slice(&[1, key, start + n as i64, n as i64, (n < rows.len()) as i64]);
        for (dst, src) in out[5..].chunks_exact_mut(WIDTH).zip(rows) {
            dst.copy_from_slice(src);
        }
    }
}

#[cfg(test)]
mod checks {
    use super::super::reaction_tests::{fixture, play};
    use super::*;
    use serde_json::Value;
    #[test]
    fn battlecry_targets_and_positions_are_independent() {
        let mut g = fixture(&["CORE_CS2_188"]);
        g.spawn(0, "CS2_182", 0).unwrap();
        g.spawn(0, "CS2_182", 1).unwrap();
        let moves: Vec<_> = g.legal(0).into_iter().filter(|a| a[0] == 2).collect();
        assert_eq!(moves.len(), 6);
        for target in [10, 11] {
            for pos in 0..3 {
                let a = [2, 1, target, pos];
                assert!(moves.contains(&a));
                let next = g.successor(a).unwrap();
                assert_eq!(next.e[g.at(target)].turn_bonus, 2);
                assert_eq!(next.e[next.p[0].board[pos as usize]].name(), "CORE_CS2_188");
            }
        }
    }
    #[test]
    fn projection_counts_and_fire_location() {
        let mut g = fixture(&[]);
        for k in 0..4 {
            g.spawn(0, "CS2_182", k).unwrap();
        }
        let hit = |g: &Duel| {
            let v = g.policy_v6(0, &g.legal(0));
            (v[v.len() - 7], v[v.len() - 6])
        };
        let x = g.p[0].board[0];
        g.deal(x, 1);
        g.deal(x, 1);
        assert_eq!(hit(&g), (1, 2));
        g.deal(x, 4);
        g.deaths().unwrap();
        assert_eq!(hit(&g), (1, 0));
        g.deal(g.p[0].hero, 1);
        for id in g.p[0].board.clone() {
            g.deal(id, 1);
        }
        assert_eq!(hit(&g), (4, 7));
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(hit(&g), (0, 0));
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(hit(&g), (0, 0));
        for fire in [false, true] {
            let mut g = fixture(&["CATA_584", "CORE_SW_108"]);
            g.apply([2, 1, 0, 0]).unwrap();
            if fire {
                g.spawn(0, "CS2_182", 1).unwrap();
                play(&mut g, 1, 11);
            }
            let v = g.policy_v6(0, &g.legal(0));
            assert_eq!(v[v.len() - 8], if fire { 4 } else { 0 });
            assert_eq!(v[v.len() - 4], 2);
            let hero = g.p[1].hero;
            let before = g.e[hero].hp;
            g.apply([7, 10, 0, 0]).unwrap();
            assert_eq!(before - g.e[hero].hp, if fire { 6 } else { 3 });
        }
    }
    #[test]
    fn observer_does_not_see_private_variants() {
        let run = |variant: usize, offer: bool| {
            let mut g = fixture(&[]);
            let mut h = History::default();
            h.publish(&mut g);
            if variant == 1 {
                g.p[1].deck.reverse();
            }
            let c = if variant == 2 {
                "CORE_EX1_289"
            } else {
                "CORE_EX1_287"
            };
            let id = g.alloc(c).unwrap();
            g.set_secret(
                1,
                id,
                if variant == 2 {
                    secrets::Secret::Barrier
                } else {
                    secrets::Secret::Counter
                },
            );
            g.gain(1, if variant == 3 { "CS2_182" } else { "AT_101" })
                .unwrap();
            g.check_secrets(1, secrets::SecretEvent::CastStart);
            h.publish(&mut g);
            if offer {
                g.offer_for(
                    1,
                    Choice::DiscoverCast,
                    0,
                    vec![(
                        if variant == 4 {
                            "FIR_910"
                        } else {
                            "CORE_SW_108"
                        },
                        0,
                    )],
                );
                h.publish(&mut g);
            }
            let a = g.legal(0);
            let visible = (g.policy_v6(0, &a), a, h.streams[0].clone());
            let private = (g.training_view(1), h.streams[1].clone());
            g.reveal(1, id);
            h.publish(&mut g);
            assert!(h.streams[0]
                .iter()
                .any(|e| e[3] == REVEAL && e[6] == i64::from(code(c))));
            (visible, private)
        };
        for offer in [false, true] {
            let (a, x) = run(0, offer);
            for variant in 1..=if offer { 4 } else { 3 } {
                let (b, y) = run(variant, offer);
                assert_eq!(a, b);
                if variant != 1 {
                    assert_ne!(x, y);
                }
            }
        }
    }
    #[test]
    fn spell_return_is_public_and_retains_source() {
        let mut g = fixture(&["CATA_585"]);
        let mut h = History::default();
        h.publish(&mut g);
        let target = g.spawn(1, "CS2_182", 0).unwrap();
        g.deal(target, 1);
        h.publish(&mut g);
        play(&mut g, 1, 20);
        h.publish(&mut g);
        for stream in &h.streams {
            let played = stream.iter().find(|e| e[3] == PLAY).unwrap();
            let returned = stream.iter().find(|e| e[3] == RETURN).unwrap();
            assert_eq!(returned[6], code("CATA_585") as i64);
            assert_eq!(played[4], returned[4]);
            assert_eq!(played[4], returned[5]);
        }
    }
    #[test]
    fn history_does_not_follow_shuffled_cards() {
        let mut g = fixture(&[]);
        let mut h = History::default();
        h.publish(&mut g);
        let id = g.spawn(0, "CS2_182", 0).unwrap();
        h.publish(&mut g);
        let old = h.known[&id];
        g.shuffle_board_minion(0, id);
        g.p[0].deck.retain(|&x| x != id);
        g.draw_id(0, id);
        h.publish(&mut g);
        assert!(!h.known.contains_key(&id));
        for (i, stream) in h.streams.iter().enumerate() {
            let event = stream.iter().find(|e| e[3] == DRAW).unwrap();
            assert_eq!(&event[4..6], &[0, 0]);
            assert_eq!(event[6] != 0, i == 0);
        }
        play(&mut g, 1, 0);
        h.publish(&mut g);
        assert_ne!(h.known[&id], old);
    }
    #[test]
    fn catalog_codes_and_training_features() {
        let s = index().unwrap();
        assert_eq!(index().unwrap(), s);
        assert_eq!(code("YOP_030"), 2078569447);
        assert!(book().recipes[&("TIME_059", "TLC_479")]
            .iter()
            .any(|c| code(c) == 445028039));
        let mut unique = BTreeSet::new();
        for row in s.lines().skip(1) {
            let f: Vec<_> = row.split('\t').collect();
            assert_eq!(f.len(), 27, "{}", f[1]);
            assert!(unique.insert(f[0]));
            assert_eq!(code(f[1]).to_string(), f[0]);
        }
        let decks: Value =
            serde_json::from_str(include_str!("../../fixtures/training_decks.json")).unwrap();
        for deck in ["burn_mage", "hybrid_warrior"] {
            for id in decks[deck]["cards"].as_array().unwrap() {
                let c = id.as_str().unwrap();
                assert!(book().faces.contains_key(c));
                assert!(include_str!("../../catalog/training_effects.tsv")
                    .lines()
                    .any(|l| l.split('\t').next() == Some(c)));
            }
        }
    }
    #[test]
    fn training_preset_fingerprints() {
        let mut current = None;
        let mut digest = 0u64;
        for l in tests::inflate(include_bytes!("../../fixtures/37.2.2/presets.jsonl.gz")).lines() {
            let (seed, r): (u32, Value) = serde_json::from_str(l).unwrap();
            let (g, h) = current.get_or_insert_with(|| {
                digest = 14695981039346656037;
                (
                    Duel::new(if matches!(seed, 1010 | 1049) { 4 } else { 5 }, seed, 1).unwrap(),
                    History::default(),
                )
            });
            h.publish(g);
            let viewer = if g.winner == 0 { g.actor() } else { 0 };
            let a = g.legal(viewer);
            let obs = g.policy_v6(viewer, &a);
            for n in [obs.len() as i64, a.len() as i64]
                .into_iter()
                .chain(obs)
                .chain(a.iter().flatten().map(|&x| i64::from(x)))
            {
                for b in n.to_le_bytes() {
                    digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
                }
            }
            if let Some(m) = r.get("move") {
                g.apply(serde_json::from_value(m.clone()).unwrap()).unwrap();
            } else {
                assert_ne!(g.winner, 0);
                for stream in &h.streams {
                    for n in
                        std::iter::once(stream.len() as i64).chain(stream.iter().flatten().copied())
                    {
                        for b in n.to_le_bytes() {
                            digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
                        }
                    }
                }
                let expected: Value = serde_json::from_str(include_str!(
                    "../../fixtures/37.2.2/training_digests.json"
                ))
                .unwrap();
                assert_eq!(format!("{digest:016x}"), expected[seed.to_string()]);
                current = None;
            }
        }
        assert!(current.is_none());
    }
}
