use super::*;
#[test]
fn redirect_guards_accept_the_packet_shield_and_poison() {
    for shield in [true, false] {
        let mut g = fixture(&[]);
        let a = g.spawn(0, "AT_101", 0).unwrap();
        let t = g.spawn(1, "CS2_065", 0).unwrap();
        let guard = g.spawn(1, "TRL_535", 1).unwrap();
        if shield {
            g.e[guard].flags |= SHIELD;
        }
        g.e[a].flags |= POISON;
        g.combat(0, a, t).unwrap();
        assert_eq!(g.e[t].hp, 3);
        assert_eq!(g.e[a].hp, 5);
        assert_eq!(g.p[1].grave.contains(&guard), !shield);
        assert!(!g.e[guard].has(SHIELD));
    }
}

#[test]
fn redirect_guard_silence_and_two_adjacent_guards() {
    let mut g = fixture(&["CORE_CS2_029"]);
    let a = g.spawn(1, "TRL_535", 0).unwrap();
    let b = g.spawn(1, "TRL_535", 1).unwrap();
    play(&mut g, 1, 20);
    assert_eq!((g.e[a].hp, g.e[b].hp), (8, 2));
    g.silence_minion(b);
    g.damage(a, 3);
    assert_eq!((g.e[a].hp, g.e[b].hp), (5, 2));
}

#[test]
fn redirect_hero_only_on_own_turn_and_only_damage() {
    let mut g = fixture(&[]);
    g.spawn(0, "VAC_501", 0).unwrap();
    let h = g.p[0].hero;
    let enemy = g.p[1].hero;
    g.p[0].armor = 2;
    g.damage(h, 5);
    assert_eq!((g.e[h].hp, g.p[0].armor, g.e[enemy].hp), (30, 2, 25));
    g.lose_health(0, 2);
    assert_eq!(g.e[h].hp, 28);
    g.end().unwrap();
    g.damage(h, 3);
    assert_eq!((g.e[h].hp, g.p[0].armor, g.e[enemy].hp), (27, 0, 25));
}

#[test]
fn redirect_ogres_exclude_declared_target_and_keep_single_declaration() {
    for c in [
        "DMF_068", "GVG_088", "TRL_532", "AT_088", "GVG_065", "GVG_066",
    ] {
        let mut seen = [false; 2];
        for seed in 1..=16 {
            let mut g = fixture(&[]);
            let a = g
                .spawn(0, if c == "TRL_532" { "AT_101" } else { c }, 0)
                .unwrap();
            let d = g
                .spawn(1, if c == "TRL_532" { c } else { "AT_101" }, 0)
                .unwrap();
            g.rng = Random::new(seed);
            let actual = g.attack_redirect(0, a, d).unwrap();
            seen[usize::from(d == actual)] = true;
            assert_ne!(actual, a);
            g.rng = Random::new(seed);
            g.fight(0, a, d).unwrap();
            assert_eq!(g.e[a].attacks, 1);
            assert_eq!(g.e[d].hp < g.e[d].max, actual == d);
        }
        assert_eq!(seen, [true, true]);
    }
}

#[test]
fn redirect_pirate_copy_attacks_then_dies_once() {
    let mut g = fixture(&["AT_029"]);
    g.spawn(0, "TOY_511", 0).unwrap();
    let orig = g.p[0].hand[0];
    let h = g.p[1].hero;
    play(&mut g, 1, 0);
    assert_eq!(g.e[h].hp, 30 - g.e[orig].atk);
    assert_eq!(g.p[0].board.len(), 2);
    assert!(g.p[0].board.contains(&orig));
    assert_eq!(g.p[0].deaths.len(), 1);
    assert_eq!(g.p[0].deaths[0].name, "AT_029");
}
