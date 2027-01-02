//! The 37.2.2 frozen games are Rust regressions. Optional upstream Python
//! comparisons use its existing CLI, without copying its sources into this repo.
use super::*;
use serde_json::{json, Value};

fn records() -> impl Iterator<Item = (u32, Value)> {
    tests::inflate(include_bytes!("../../fixtures/37.2.2/presets.jsonl.gz"))
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect::<Vec<_>>()
        .into_iter()
}

#[test]
fn catalog_preserves_pool_order_and_recipe_ids() {
    // FNV-1a of the 37.2.2 menus, sorted by row (never by candidate).
    fn stamp(keys: &[&str]) -> u64 {
        let mut rows: Vec<_> = CATALOG
            .lines()
            .filter(|s| keys.iter().any(|k| s.starts_with(k)))
            // New historical menus are checked separately. Keep the original
            // candidate order and membership fingerprint unchanged.
            .filter(|s| {
                !s.starts_with("pool\tmagnetic_mechs\t") && !s.starts_with("pool\tinstruments\t")
            })
            .collect();
        rows.sort_unstable();
        rows.into_iter()
            .flat_map(|s| s.bytes().chain([b'\n']))
            .fold(14695981039346656037u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(1099511628211)
            })
    }
    assert_eq!(stamp(&["pool\t"]), 0x84fbabd736bdb2fc);
    assert_eq!(
        book().pools["instruments"],
        [
            "BE_771",
            "CORE_BT_921",
            "EDR_842",
            "JAIL_730",
            "TIME_444",
            "TLC_833"
        ]
    );
    assert_eq!(stamp(&["recipe\t", "power_recipe\t"]), 0x4659681b01e73a18);
    assert_eq!(book().passive_powers.len(), 144);
}

#[test]
fn preset_reference_matches_views_moves_and_results() {
    let mut current = None;
    let mut seed = 0;
    let mut games = 0;
    let mut steps = 0;
    for (key, r) in records() {
        if key != seed {
            assert!(current.is_none());
            seed = key;
            current =
                Some(Duel::new(if matches!(seed, 1010 | 1049) { 4 } else { 5 }, seed, 1).unwrap());
        }
        let g = current.as_mut().unwrap();
        for i in 0..2 {
            assert_eq!(json!(g.view(i)), r["views"][i][0], "view {key} {steps} {i}");
            assert_eq!(
                json!(g.legal(i)),
                r["views"][i][1],
                "actions {key} {steps} {i}"
            );
            assert_eq!(
                json!(g.visible_events(i).collect::<Vec<_>>()),
                r["events"][i],
                "events {key} {steps} {i}"
            );
        }
        let n = r["private"].as_array().unwrap().len();
        assert_eq!(json!(&g.audit()[..n]), r["private"], "audit {key} {steps}");
        if let Some(a) = r.get("move") {
            g.apply(serde_json::from_value(a.clone()).unwrap()).unwrap();
            steps += 1;
        } else {
            assert_ne!(g.winner, 0);
            current = None;
            games += 1;
        }
    }
    assert!(current.is_none());
    assert_eq!((games, steps), (4, 521));
}

// The original CLI records public actions but not Rust's numeric action IDs.
// Link the two by comparing every submitted DTO to the captured decision,
// then replaying its exact numeric counterpart. Never skip a rejected action.
#[test]
#[ignore = "optional report from the upstream rl_throughput_bench.py"]
fn upstream_action_trace() {
    let file = std::env::var("HS_REFERENCE_REPORT").expect("set HS_REFERENCE_REPORT");
    let report: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(report["strict"], true);
    assert_eq!(report["host"], "match");
    assert_eq!(report["mode"], "release");
    let row = report["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["seed"] == 1010)
        .expect("requires seed 1010");
    assert_eq!(row["status"], "finished");
    assert_eq!(row["rejected_submissions"], 0);
    let mut game = Duel::new(4, 1010, 1).unwrap();
    let old = tests::inflate(include_bytes!("../../fixtures/presets.jsonl.gz"));
    let mut reference = old
        .lines()
        .map(|l| serde_json::from_str::<(u32, Value)>(l).unwrap())
        .filter(|(s, _)| *s == 1010);
    for (i, item) in row["trace"].as_array().unwrap().iter().enumerate() {
        let (_, record) = reference.next().unwrap();
        assert_eq!(item["actor"], game.actor() + 1, "actor {i}");
        assert_eq!(item["accepted"], true, "step {i}");
        assert_eq!(item["action"], record["detail"], "step {i}");
        game.apply(serde_json::from_value(record["move"].clone()).unwrap())
            .unwrap();
    }
    let (_, last) = reference.next().unwrap();
    assert!(reference.next().is_none());
    assert_eq!(last["views"][0][0][4], game.winner);
    assert_eq!(row["steps"], 198);
    assert_eq!(
        row["final_state_hash"],
        "ec164f7c38e9b226da1ccb37cf53a45498be99f187330d81a43467154603f57e"
    );
    assert_eq!(
        row["trace_digest"],
        "b77bff6fa8af9fd4ec2a69581c8cb518dd0daaa510e87e2263e95e4f5e822ea9"
    );
}

#[test]
fn native_lineup_checks_classes_copies_runes_and_sideboards() {
    let b = book();
    let sets: Vec<_> = include_str!("../../fixtures/lineups.tsv").lines().collect();
    for row in &sets {
        let pair =
            Lineup::parse(&format!("{row}\n{row}")).unwrap_or_else(|e| panic!("lineup {row}: {e}"));
        assert_eq!(pair.start(123, 1).unwrap().winner, 0);
    }
    let valid = |row: &str| Lineup::parse(&format!("{}\n{}", row, sets[0])).is_ok();
    let priest = format!("HERO_09\t\t\t{}", b.decks[0].join("\t"));
    assert!(valid(&priest));
    assert!(!valid(&priest.replace("TIME_890t2", "BE_008")));
    assert!(!valid(&priest.replacen("CORE_EX1_197", "CORE_EX1_012", 1)));
    assert!(!valid(&priest.replacen("CORE_EX1_197", "UNG_851", 1)));
    assert!(!valid(&priest.replacen("CORE_EX1_197", "JAIL_450", 1)));
    let mut dk = vec!["JAIL_450"];
    dk.extend(
        b.roots
            .iter()
            .copied()
            .filter(|&c| {
                let f = &b.faces[c];
                f.neutral && f.kind == "minion" && f.flags & GOD == 0
            })
            .take(29),
    );
    let dk = format!("HERO_11\t\t\trunes=1,0,2\t{}", dk.join("\t"));
    assert!(valid(&dk));
    let knight = dk.replace("JAIL_450", "BE_285");
    assert!(!valid(&knight.replace("1,0,2", "2,1,0")));
    assert!(valid(&knight.replace("1,0,2", "3,0,0")));
    assert!(!valid(&dk.replace("1,0,2", "2,1,0")));
    assert!(!valid(&dk.replace("runes=1,0,2\t", "")));
    let make = |hero: &str, band: &str, source: &str| {
        let row = sets.iter().find(|s| s.starts_with(hero)).unwrap();
        format!(
            "{hero}\t{band}\t{source}\t{}",
            row.split('\t').skip(4).collect::<Vec<_>>().join("\t")
        )
    };
    let pala = make("HERO_04", "CORE_EX1_012\t", "JAIL_397");
    assert!(valid(&pala));
    assert!(!valid(&pala.replace("CORE_EX1_012", "BE_230")));
    let hunter = make("HERO_05", "\tBE_230,BE_721,CORE_TRL_345", "JAIL_831");
    assert!(valid(&hunter));
    assert!(!valid(&hunter.replace("BE_721", "BE_230")));
    assert!(!valid(&hunter.replace("BE_721", "CORE_EX1_012")));
    let lock = sets.iter().find(|s| s.starts_with("HERO_07")).unwrap();
    let forty = lock.replace(
        "HERO_07\t\t\t",
        &format!(
            "HERO_07\t\t\t{}\t",
            fabled::expand(&["TIME_005"]).unwrap().join("\t")
        ),
    );
    assert!(valid(&forty));
    assert!(!valid(&forty.replace("TIME_005t9", "BE_008")));
}

// The handoff stopped at each failure. Keep the original actions separate
// from the policy used to continue those games after fixing the failures.
#[test]
fn handoff_445_replays() {
    assert_eq!(
        replay_handoff(include_str!("../../fixtures/handoff_445.tsv")),
        (34, 3553)
    );
}

#[test]
fn handoff_round3_replays() {
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round3.tsv.gz"));
    // Both stale Reload offers are rejected at the first obsolete action.
    // The rest of those two old loops are not executable moves.
    assert_eq!(replay_handoff(&rows), (423, 45777));
}

#[test]
fn handoff_round4_replays() {
    // 37 Round 4 cases plus the Round 2 trigger with the same recipe.
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round4.tsv.gz"));
    assert_eq!(replay_handoff(&rows), (38, 4560));
}

#[test]
fn handoff_round5_replays() {
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round5.tsv.gz"));
    assert_eq!(replay_handoff(&rows), (42, 6164));
}

#[test]
fn handoff_round6_replays() {
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round6.tsv.gz"));
    assert_eq!(replay_handoff(&rows), (34, 5276));
}

#[test]
fn handoff_round7_logic_replays() {
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round7_logic.tsv.gz"));
    assert_eq!(replay_handoff(&rows), (3, 301));
}

#[test]
fn handoff_round7_flashback_replays() {
    let rows = tests::inflate(include_bytes!(
        "../../fixtures/handoff_round7_flashback.tsv.gz"
    ));
    assert_eq!(replay_handoff(&rows), (4, 517));
}

#[test]
fn handoff_round7_slow_replays() {
    let rows = tests::inflate(include_bytes!("../../fixtures/handoff_round7_slow.tsv.gz"));
    assert_eq!(replay_handoff(&rows), (2, 422));
}

// Frozen before changing target counting. Guard allocation across the whole
// board as well as the next two random draws, not just the total work.
fn assert_pass_grants(seed: u32, game: &Duel) {
    let (grants, counts, next) = if seed == 21555377 {
        (
            128257617,
            [
                30171724, 30175102, 30183306, 30149831, 30183197, 30179077, 30133229,
            ],
            [3148825, 13149759],
        )
    } else {
        (
            120708896,
            [
                28401568, 28390275, 28394009, 28392093, 28385845, 28399037, 28394125,
            ],
            [8766221, 16439576],
        )
    };
    assert_eq!(game.pass_grants_used, grants);
    let received = game
        .p
        .iter()
        .flat_map(|p| &p.board)
        .map(|&x| {
            game.e[x]
                .extra()
                .granted_rattles
                .iter()
                .map(|a| if let Effect::Pass(_, n) = a { *n } else { 0 })
                .sum::<usize>()
        })
        .collect::<Vec<_>>();
    assert_eq!(received, counts);
    let mut r = game.rng.clone();
    assert_eq!([r.below(1 << 24), r.below(1 << 24)], next);
}

fn replay_handoff(rows: &str) -> (usize, usize) {
    let mut decks = HashMap::new();
    let mut seeds = std::collections::HashSet::new();
    let mut steps = 0;
    for row in rows.lines() {
        if let Some(deck) = row.strip_prefix("deck\t") {
            let (name, data) = deck.split_once('\t').unwrap();
            assert!(decks.insert(name, data).is_none());
            continue;
        }
        let fields: Vec<_> = row.split('\t').collect();
        let ["game", left, right, seed, first, count, turn, seat, moves] = fields.as_slice() else {
            panic!("invalid game")
        };
        let lineup = Lineup::parse(&format!("{}\n{}", decks[*left], decks[*right])).unwrap();
        let seed = seed.parse().unwrap();
        assert!(seeds.insert(seed));
        let mut game = lineup.start(seed, first.parse().unwrap()).unwrap();
        let count = count.parse::<usize>().unwrap();
        // Old watchdog traces continued beyond turn 89. Check the exact
        // terminal step and leave the original input unmodified.
        let draw_at = match seed {
            20290302 => Some(547),
            21277127 => Some(356),
            24376631 => Some(373),
            _ => None,
        };
        let mut trace = moves.split_whitespace().map(|v| v.parse::<i32>().unwrap());
        for k in 1..=count {
            let action = std::array::from_fn(|_| trace.next().unwrap());
            if matches!((seed, k), (20466099, 192) | (20474820, 86)) {
                assert_eq!(action[0], 5);
                assert!(game.wait.is_none() && game.reactions.is_empty());
                assert_eq!(game.p[game.actor()].hand.len(), 10);
                assert!(!game.legal(game.actor()).contains(&action));
                assert_eq!(game.apply(action), Err(3));
                assert_eq!(trace.by_ref().count(), 4 * (count - k));
                break;
            }
            if k == count && *turn != "0" {
                assert_eq!(game.turn, turn.parse::<i32>().unwrap(), "{seed}");
                assert_eq!(game.actor() + 1, seat.parse::<Seat>().unwrap(), "{seed}");
            }
            game.apply(action)
                .unwrap_or_else(|e| panic!("{seed} step {k}/{count} {action:?}: Err({e})"));
            steps += 1;
            if draw_at == Some(k) {
                assert_eq!((game.winner, game.turn, action[0]), (3, 89, 1), "{seed}");
                assert!(game.legal(game.actor()).is_empty());
                assert_eq!(trace.by_ref().count(), 4 * (count - k));
                break;
            }
        }
        assert_eq!(trace.next(), None);
        if draw_at.is_some() {
            continue;
        }
        if matches!(seed, 21555377 | 26846673) {
            assert_pass_grants(seed, &game);
        }
        let terminal = matches!(seed, 20371460 | 20378022 | 20454913 | 23145773);
        assert_eq!(
            game.winner,
            if terminal { 2 } else { 0 },
            "unexpected result at {seed}"
        );
        if terminal {
            continue;
        }
        assert!(game.legal(game.actor()).iter().any(|m| m[0] != 0), "{seed}");
        assert_eq!(game.training_view(game.actor())[3], game.actor() as i64 + 1);
    }
    (seeds.len(), steps)
}

// Same four games as the parity test. Keep parsing, setup and warmup outside timing.
#[test]
#[ignore = "local performance diagnostic, no timing thresholds"]
fn standard_step_profile() {
    use std::{hint::black_box, time::Instant};
    let mut cases = Vec::new();
    let mut game = None;
    for (seed, r) in records() {
        if let Some(a) = r.get("move") {
            let g = game.get_or_insert_with(|| {
                Duel::new(if matches!(seed, 1010 | 1049) { 4 } else { 5 }, seed, 1).unwrap()
            });
            let action = serde_json::from_value(a.clone()).unwrap();
            cases.push((g.clone(), action));
            g.apply(action).unwrap();
        } else {
            game = None;
        }
    }
    assert_eq!(cases.len(), 521);
    let mut samples = Vec::new();
    for run in 0..10 {
        let mut ns = [0u128; 4];
        for _ in 0..5 {
            for (g, a) in &cases {
                let t = Instant::now();
                let copy = black_box(g.clone());
                let u = Instant::now();
                drop(copy);
                let v = Instant::now();
                let next = g.successor(black_box(*a)).unwrap();
                let w = Instant::now();
                let actions = next.legal(next.actor());
                black_box(next.policy_v6(next.actor(), &actions));
                let z = Instant::now();
                for (n, d) in ns.iter_mut().zip([u - t, v - u, w - v, z - w]) {
                    *n += d.as_nanos();
                }
            }
        }
        if run > 0 {
            samples.push(ns.map(|n| n / (cases.len() * 5) as u128));
        }
    }
    let median: [u128; 4] = std::array::from_fn(|i| {
        samples.sort_unstable_by_key(|s| s[i]);
        samples[4][i]
    });
    println!("ns/step clone, drop, successor (includes clone), legal + v6: {median:?}");
}
