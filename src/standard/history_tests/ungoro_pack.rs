use super::*;

#[test]
fn pack_elise_draws_only_the_inserted_pack_when_unique() {
    for other in [None, Some("UNG_019"), Some("UNG_851t1")] {
        let mut g = fixture(&["UNG_851"]);
        let x = g.alloc("UNG_019").unwrap();
        g.p[0].deck = vec![x];
        if let Some(c) = other {
            let y = g.alloc(c).unwrap();
            g.p[0].deck.push(y);
        }
        let original = g.p[0].deck.clone();
        let draws = g.p[0].successful_draws;
        play(&mut g, 1, 0);
        if other.is_none() {
            assert_eq!(g.p[0].deck, original);
            assert_eq!(g.p[0].successful_draws, draws + 1);
            assert_eq!(g.e[g.p[0].hand[0]].name(), "UNG_851t1");
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 5);
        } else {
            assert!(g.p[0].hand.is_empty());
            assert_eq!(g.p[0].successful_draws, draws);
            assert_eq!(g.p[0].deck.len(), 3);
            let new: Vec<_> = g.p[0]
                .deck
                .iter()
                .filter(|x| !original.contains(x))
                .collect();
            assert_eq!(new.len(), 1);
            assert_eq!(g.e[*new[0]].name(), "UNG_851t1");
        }
    }
    let mut g = fixture(&["UNG_851"]);
    g.p[0].deck.clear();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    assert!(g.p[0].deck.is_empty());
    let mut g = fixture(&[]);
    let before = g.p[0].deck.clone();
    g.spawn(0, "UNG_851", 0).unwrap();
    assert_eq!(before, g.p[0].deck);
    assert!(g.p[0].hand.is_empty());
}
#[test]
fn pack_tickets_rarity_capacity_and_rollback() {
    let base = fixture(&["UNG_851t1"]);
    let b = book();
    let roster = &b.pools["ungoro_pack"];
    assert_eq!(roster.len(), 126);
    assert!(roster
        .iter()
        .all(|&c| b.faces[c].card.playable() && !b.faces[c].quest));
    assert_eq!(
        roster
            .iter()
            .filter(|&&c| matches!(b.rarities[c], "epic" | "legendary"))
            .count(),
        41
    );
    let mut seen = std::collections::BTreeSet::new();
    let mut checked = false;
    for seed in 1..=1024 {
        let mut g = base.clone();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        let draws = g.p[0]
            .hand
            .iter()
            .map(|&x| g.e[x].name())
            .collect::<Vec<_>>();
        assert_eq!(draws.len(), 5);
        assert!(draws.iter().all(|c| roster.contains(c)));
        assert!(draws
            .iter()
            .any(|c| matches!(b.rarities[c], "epic" | "legendary")));
        seen.extend(draws.iter().copied());
        if !checked && !draws[..4].contains(&draws[4]) {
            let mut branch = base.clone();
            branch.rng = Random::new(seed);
            branch.reject_gain = Some(draws[4]);
            let before = (
                branch.audit(),
                branch.view(0),
                branch.view(1),
                branch.rng.clone(),
                branch.events.clone(),
            );
            assert_eq!(branch.apply([2, 1, 0, -1]), Err(5));
            assert_eq!(
                before,
                (
                    branch.audit(),
                    branch.view(0),
                    branch.view(1),
                    branch.rng.clone(),
                    branch.events.clone()
                )
            );
            branch.reject_gain = None;
            play(&mut branch, 1, 0);
            assert_eq!(branch.audit(), g.audit());
            let mut full = base.clone();
            for _ in 0..9 {
                full.gain(0, "AT_101").unwrap();
            }
            full.rng = Random::new(seed);
            play(&mut full, 1, 0);
            assert_eq!(full.p[0].hand.len(), 10);
            assert_eq!(full.e[full.p[0].hand[9]].name(), draws[0]);
            assert_eq!(full.rng, g.rng);
            checked = true;
        }
        if seen.len() == 126 && checked {
            break;
        }
    }
    assert!(checked);
    assert_eq!(seen.len(), 126);
}

fn verify_plays(cards: impl Iterator<Item = Name>, count: usize) {
    let base = fixture(&[]);
    let mut failures = Vec::new();
    let mut done = 0;
    for c in cards {
        let mut g = base.clone();
        g.p[0].mana = 20;
        // Same successful two-target draw as the pinned wave_pair scenario.
        // A separate test rolls a missing historical face and checks rollback.
        if c == "MIS_701" {
            g.rng = Random::new(25);
        }
        g.spawn(0, "UNG_071", 0).unwrap();
        g.spawn(1, "UNG_071", 0).unwrap();
        if matches!(
            c,
            "BAR_318" | "BAR_321" | "CS2_074" | "ICC_221" | "UNG_823" | "YOP_015"
        ) {
            let w = g.alloc("UNG_061").unwrap();
            g.install_weapon(0, w);
        }
        let x = g.gain(0, c).unwrap();
        g.p[0].mana = g.p[0].mana.max(g.cost(0, x));
        let Some(a) = g.legal(0).into_iter().find(|a| a[0] == 2 && a[1] == 1) else {
            failures.push((c, "no action", g.e[x].name(), 0));
            continue;
        };
        if let Err(e) = g.apply(a) {
            failures.push((c, "play", g.e[x].name(), e));
            continue;
        }
        let mut status = 0;
        for _ in 0..20 {
            if g.wait.is_none() {
                break;
            }
            let Some(a) = g.legal(g.actor()).into_iter().find(|a| a[0] == 5) else {
                status = 3;
                break;
            };
            if let Err(e) = g.apply(a) {
                status = e;
                break;
            }
        }
        if g.wait.is_some() || status != 0 {
            failures.push((c, "choice", g.e[x].name(), status));
            continue;
        }
        done += 1;
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(done, count);
}

#[test]
fn historical_pool_all_hand_plays_and_choice_chains() {
    verify_plays(book().pools["past_minion"].iter().copied(), 3315);
}
#[test]
fn pack_each_member_has_a_real_play_and_can_finish_its_choices() {
    let _ = fixture(&[]);
    verify_plays(book().pools["ungoro_pack"].iter().copied(), 126);
}

#[test]
fn pack_glyph_uses_the_current_class_and_discounts_the_actual_copy() {
    for role in 0..11 {
        let mut g = fixture(&["UNG_941"]);
        g.p[0].role = role;
        play(&mut g, 1, 0);
        let opts = &g.wait.as_ref().unwrap().options;
        let candidates = &book().pools[g.class_pool(0, "elise").unwrap()];
        let all = &book().pools[g.class_pool(0, "ungoro_path").unwrap()];
        assert_eq!(
            candidates,
            &all.iter()
                .copied()
                .filter(|c| book().faces[c].kind == "spell")
                .collect::<Vec<_>>()
        );
        assert!(opts.iter().all(|(c, _)| candidates.contains(c)));
        let picked = opts[0].0;
        g.apply([5, 0, 0, 1]).unwrap();
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].name(), picked);
        assert_eq!(g.e[x].discount, 2);
    }
}
#[test]
fn history_frozen_cohort_completes_hand_play_and_choice_chain() {
    verify_plays(
        include_str!("../../../fixtures/history_396.txt").lines(),
        855,
    );
}
