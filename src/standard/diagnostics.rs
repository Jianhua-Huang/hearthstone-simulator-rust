//! Private diagnostics for a rejected candidate. Never compiled into the training library.
use super::*;

#[derive(Clone, Default)]
pub(super) struct Failure {
    pub(super) site: Option<(Name, Name)>,
    source: Id,
    pub(super) effect: Option<Box<(Id, Effect)>>,
}

impl Failure {
    pub(super) fn at(&mut self, stage: Name, card: Name, source: Id) {
        if self.site.is_none() {
            self.site = Some((stage, card));
            self.source = source;
        }
    }

    pub(super) fn describe(&self, game: &Duel) -> String {
        let (stage, card) = self.site.unwrap_or(("resolution", "-"));
        let effect = self.effect.as_deref();
        let id = if self.source != 0 {
            self.source
        } else {
            effect.map_or(game.effect_source, |x| x.0)
        };
        let name = if id == 0 { "-" } else { game.e[id].name() };
        let source = if let Some(r) = book().assembled.get(name) {
            let (a, b) = r.fragment_ids();
            format!("{a}+{b}")
        } else {
            name.to_owned()
        };
        let body = effect.map_or_else(|| "-".to_string(), |(_, body)| format!("{body:?}"));
        format!("stage={stage} card={card} source={source} effect={body}")
    }
}

#[test]
fn rejected_candidate_identifies_missing_summon_without_changing_parent() {
    let g = tests::game();
    let mut probe = g.clone();
    let src = probe.alloc("TIME_052").unwrap();
    let c = tests::unsupported_minion();
    assert_eq!(probe.perform(0, src, Effect::Summon(c), 0), Err(5));
    assert_eq!(probe.failure.site, Some(("summon", c)));
    assert!(probe
        .failure
        .describe(&probe)
        .contains("source=TIME_052 effect=Summon"));
    assert!(g.failure.site.is_none());
    assert!(g.failure.effect.is_none());
    let mut hand = reaction_tests::fixture(&["GAME_005"]);
    hand.gain(0, c).unwrap();
    assert_eq!(hand.advance([2, 1, 0, -1]), Err(5));
    assert_eq!(hand.failure.site, Some(("hand", c)));
}

// One frozen two-deck lineup. Only completed JSONL records are replayed.
#[test]
#[ignore = "set HS_HANDOFF to the directory containing lineup.tsv and failures.jsonl"]
fn replay_training_failures() {
    use std::{fs, path::PathBuf};
    let dir = PathBuf::from(std::env::var_os("HS_HANDOFF").expect("HS_HANDOFF"));
    let pool = match std::env::var("HS_HISTORICAL_POOL").as_deref() {
        Ok("playable") => HistoricalPool::Playable,
        Ok("full") | Err(std::env::VarError::NotPresent) => HistoricalPool::Full,
        _ => panic!("expected HS_HISTORICAL_POOL=full or playable"),
    };
    println!("historical_pool={pool:?}");
    let decks = fs::read_to_string(dir.join("lineup.tsv")).unwrap();
    let rows: Vec<_> = decks.lines().collect();
    let lineups = [(0, 1), (1, 0), (0, 0), (1, 1)]
        .map(|(a, b)| Lineup::parse(&format!("{}\n{}", rows[a], rows[b])).unwrap());
    let mut seen = std::collections::HashSet::new();
    let data = fs::read(dir.join("failures.jsonl")).unwrap();
    let mut counts = std::collections::BTreeMap::new();
    for line in data
        .split_inclusive(|&b| b == b'\n')
        .filter(|x| x.ends_with(b"\n") && !x.iter().all(u8::is_ascii_whitespace))
    {
        let mut r: serde_json::Value = serde_json::from_slice(line).unwrap();
        let seed: u32 = serde_json::from_value(r["seed"].take()).unwrap();
        let first: u32 = serde_json::from_value(r["first"].take()).unwrap();
        let scene: usize = serde_json::from_value(r["scene"].take()).unwrap();
        let actions: Vec<Action> = serde_json::from_value(r["moves"].take()).unwrap();
        if !seen.insert((r["simulator"].take(), scene, first, seed, actions.clone())) {
            continue;
        }
        let mut g = lineups[scene.checked_sub(6).unwrap()]
            .start_with_pool(seed, first, pool)
            .unwrap();
        let mut result = "accepted";
        for (n, a) in actions.iter().copied().enumerate() {
            if !g.legal(g.actor()).contains(&a) {
                println!("{seed} prefix changed at step {} {a:?}", n + 1);
                result = "diverged";
                break;
            }
            if let Err(code) = g.apply(a) {
                let mut probe = g.clone();
                assert_eq!(probe.advance(a), Err(code));
                result = if n + 1 == actions.len() {
                    "rejected"
                } else {
                    "earlier failure"
                };
                println!(
                    "{seed} step {}/{} {a:?} code={code} {}",
                    n + 1,
                    actions.len(),
                    probe.failure.describe(&probe)
                );
                break;
            }
        }
        if result == "accepted" {
            println!(
                "{seed} accepted {} recorded actions, winner={}",
                actions.len(),
                g.winner
            );
        }
        *counts.entry(result).or_insert(0usize) += 1;
    }
    println!("{} distinct records: {counts:?}", seen.len());
}
