use super::*;

#[test]
fn custody_repeated_hand_transforms_keep_own_origin() {
    for (cid, key) in [
        ("UNG_929", "announcer"),
        ("OG_123", "toki_minions"),
        ("DRG_096", "legend"),
    ] {
        let mut g = fixture(&[cid]);
        let x = g.p[0].hand[0];
        for seed in 2..6 {
            let pool = &book().pools[key];
            let expected = pool[Random::new(seed).below(pool.len())];
            g.rng = Random::new(seed);
            g.hand_start(0);
            assert_eq!(g.e[x].name(), expected);
            if cid == "DRG_096" {
                assert_eq!((g.e[x].atk, g.e[x].hp, g.e[x].local_cost()), (5, 5, 5));
            }
        }
    }
    let mut g = fixture(&["TTN_741", "GIL_142"]);
    let deck = g.alloc("CS2_065").unwrap();
    g.p[1].deck = vec![deck];
    let held = g.alloc("CORE_CS2_029").unwrap();
    g.p[1].hand = vec![held];
    g.e[held].discount = 2;
    let (x, y) = (g.p[0].hand[0], g.p[0].hand[1]);
    g.hand_start(0);
    assert_eq!(
        (g.e[x].name(), g.e[y].name(), g.cost(0, y)),
        ("CS2_065", "CORE_CS2_029", 2)
    );
    g.p[1].hand = vec![deck];
    g.p[1].deck = vec![held];
    g.hand_start(0);
    assert_eq!((g.e[x].name(), g.e[y].name()), ("CORE_CS2_029", "CS2_065"));
}

#[test]
fn custody_death_from_deck_or_discard() {
    let mut g = fixture(&["TRL_409"]);
    let x = g.alloc("AT_101").unwrap();
    g.p[0].deck = vec![x];
    play(&mut g, 1, 0);
    let y = g.p[0].board[0];
    assert_eq!((g.e[y].atk, g.e[y].hp), (7, 8));
    g.damage(y, 8);
    g.deaths().unwrap();
    assert_eq!(g.cost(0, g.p[0].hand[0]), 5);
    let mut g = fixture(&["RLK_540", "FP1_014", "AT_101"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].discards, 1);
    let y = g.p[0].board[0];
    g.damage(y, 3);
    g.deaths().unwrap();
    assert!(g.controlled(0, "FP1_014"));
    let mut g = fixture(&["CS3_003"]);
    let target = g.alloc("AT_101").unwrap();
    g.p[1].hand = vec![target];
    play(&mut g, 1, 0);
    assert!(g.p[1].hand.is_empty());
    let y = g.p[0].board[0];
    g.damage(y, 6);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[1].hand[0]].name(), "AT_101");
}

#[test]
fn custody_weapon_silence_and_early_activation() {
    for silent in [true, false] {
        let mut g = fixture(&["CS2_106", "DEEP_012"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!((g.e[x].atk, g.e[x].hp, g.p[0].weapon), (4, 3, 0));
        if silent {
            g.silence_minion(x);
        } else {
            g.death_effects(0, x, 1, [0, 0], g.order).unwrap();
            g.deaths().unwrap();
        }
        let equipped = g.p[0].weapon;
        assert_eq!(equipped == 0, silent);
        assert_ne!(equipped, w);
        g.damage(x, 3);
        g.deaths().unwrap();
        assert_eq!(g.p[0].weapon, equipped);
    }
}
