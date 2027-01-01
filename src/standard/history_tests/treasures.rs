use super::*;
#[test]
fn treasures_preserve_both_halves_and_all_candidates() {
    let mut g = fixture(&[]);
    assert_eq!(book().pools["treasures"].len(), 28);
    for &c in &book().pools["treasures"] {
        assert!(book().faces[c].card.playable(), "{c}");
    }
    let id = g.spawn(0, "ONY_005", 0).unwrap();
    g.p[0].deck.clear();
    g.choose_treasure(
        0,
        id,
        vec![
            "ONY_005ta1",
            "ONY_005tc5",
            "ONY_005tc6",
            "ONY_005ta2",
            "ONY_005ta12",
        ],
    )
    .unwrap();
    assert_eq!(g.p[0].deck.len(), 8);
    assert_eq!(
        g.p[0]
            .deck
            .iter()
            .filter(|&&x| g.e[x].name() == "ONY_005tc7")
            .count(),
        2
    );
}

#[test]
fn treasure_wave_never_replaces_failed_selection() {
    let mut g = fixture(&["MIS_701"]);
    g.spawn(0, "AT_101", 0).unwrap();
    g.spawn(1, "CS2_065", 0).unwrap();
    let q = &book().pools["wave"];
    assert_eq!(q.len(), 696);
    let seed = (0..30000)
        .find(|&seed| {
            let mut rng = Random::new(seed);
            q[rng.below(q.len())] == "AT_127" && q[rng.below(q.len())] != "AT_127"
        })
        .unwrap();
    g.rng = Random::new(seed);
    let mut rng = g.rng.clone();
    rng.below(q.len());
    g.reject_transform = Some(q[rng.below(q.len())]);
    let before = (g.audit(), g.view(0), g.view(1), g.rng.clone(), g.legal(0));
    assert_eq!(g.apply([2, 1, 0, -1]), Err(5));
    assert_eq!(
        before,
        (g.audit(), g.view(0), g.view(1), g.rng.clone(), g.legal(0))
    );
}

#[test]
fn historical_pool_preserves_order_and_only_filters_two_menus() {
    let b = book();
    let mut full = Duel::new(4, 1010, 1).unwrap();
    let mut limited = Duel::new_with_pool(4, 1010, 1, HistoricalPool::Playable).unwrap();
    assert_eq!(full.rng, limited.rng);
    assert_eq!(
        full.pick("cycle5", 8, true),
        limited.pick("cycle5", 8, true)
    );
    for (key, count) in [("past_minion", 3315), ("wave", 696)] {
        let all = &b.pools[key];
        assert_eq!(all.len(), count);
        let eligible: Vec<_> = all
            .iter()
            .copied()
            .filter(|c| {
                b.faces.get(c).is_some_and(|face| {
                    face.kind == "minion"
                        && !matches!(face.card.play, Effect::Missing | Effect::BoardOnly)
                })
            })
            .collect();
        assert_eq!(b.playable_history[key], eligible);
        for (g, pool) in [(&mut full, all), (&mut limited, &eligible)] {
            let mut rng = g.rng.clone();
            let expected: Vec<_> = (0..100).map(|_| pool[rng.below(pool.len())]).collect();
            assert_eq!(g.pick(key, 100, true).unwrap(), expected);
            assert_eq!(g.rng, rng);
        }
    }
}

#[test]
fn historical_pool_summon_and_wave_skip_unsupported_candidates_before_sampling() {
    let b = book();
    for key in ["past_minion", "wave"] {
        let all = &b.pools[key];
        let pool = &b.playable_history[key];
        // Only incomplete pools have a missing full-pool entry.
        let seed = (0..10000)
            .find(|&seed| {
                let mut rng = Random::new(seed);
                (all == pool
                    || b.faces
                        .get(all[rng.below(all.len())])
                        .is_none_or(|f| f.card.play == Effect::Missing))
                    && b.faces[pool[Random::new(seed).below(pool.len())]]
                        .card
                        .limbs
                        .is_empty()
            })
            .unwrap();
        let mut full = fixture(&["MIS_701"]);
        let source = full.spawn(0, "TIME_052", 0).unwrap();
        full.rng = Random::new(seed);
        let mut limited = full.clone();
        limited.historical_pool = HistoricalPool::Playable;
        let mut expected = limited.rng.clone();
        let roll = pool[expected.below(pool.len())];
        if key == "wave" {
            assert_eq!(pool, all);
            full.apply([2, 1, 0, -1]).unwrap();
            // Isolate the transform roll from any spell-finish listeners on
            // the result. Exercise the whole paid play on the original state.
            let mut body = limited.clone();
            body.transform_from(source, "wave").unwrap();
            assert_eq!(body.e[source].name(), roll);
            assert_eq!(body.rng, expected);
            limited.apply([2, 1, 0, -1]).unwrap();
            assert_eq!(limited.e[source].name(), roll);
            assert_eq!(
                (full.audit(), full.rng),
                (limited.audit(), limited.rng.clone())
            );
        } else {
            let effect = Effect::FromPool("past_minion");
            let mut rejected = limited.clone();
            rejected.reject_summon = Some(roll);
            assert_eq!(rejected.perform(0, source, effect, 1), Err(5));
            if all == pool {
                full.perform(0, source, effect, 1).unwrap();
                assert_eq!(full.e[full.p[0].board[1]].name(), roll);
            } else {
                assert_eq!(full.perform(0, source, effect, 1), Err(5));
            }
            limited.perform(0, source, effect, 1).unwrap();
            assert_eq!(limited.e[limited.p[0].board[1]].name(), roll);
            assert_eq!(limited.rng, expected);
        }
        assert!(limited.e[*limited.p[0].board.last().unwrap()]
            .f
            .card
            .playable());
    }
}

#[test]
fn historical_pool_wave_haleh_consumes_four_additional_rolls_after_transform() {
    let mut g = fixture(&["MIS_701"]);
    let x = g.spawn(0, "TIME_052", 0).unwrap();
    g.historical_pool = HistoricalPool::Playable;
    let pool = &book().playable_history["wave"];
    let seed = (0..30000)
        .find(|&seed| pool[Random::new(seed).below(pool.len())] == "ONY_007")
        .unwrap();
    g.rng = Random::new(seed);
    let mut expected = g.rng.clone();
    expected.below(pool.len());
    for _ in 0..4 {
        expected.below(1);
    }
    let hero = g.p[1].hero;
    let hp = g.e[hero].hp;
    play(&mut g, 1, 0);
    assert_eq!(g.e[x].name(), "ONY_007");
    assert_eq!(hp - g.e[hero].hp, 4);
    assert_eq!(g.rng, expected);
}
