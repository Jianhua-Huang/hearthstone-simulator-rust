use super::*;

#[test]
fn volleys_upgrades_keep_identity_and_cost() {
    let mut g = fixture(&["CORE_CS2_032", "DMF_080", "DMF_101"]);
    let a = g.p[0].hand[1];
    let b = g.p[0].hand[2];
    g.e[a].discount = 1;
    g.buff(a, 1, 2);
    play(&mut g, 1, 0);
    assert_eq!(
        (g.e[a].name(), g.e[a].atk, g.e[a].hp, g.cost(0, a)),
        ("DMF_080t", 9, 10, 4)
    );
    assert_eq!(g.e[b].name(), "DMF_101t");
    let x = g.spawn(1, "EX1_563", 0).unwrap();
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    play(&mut g, 1, 20);
    assert!(!g.p[1].board.contains(&x));
    assert_eq!(g.p[0].extra().corrupted_plays, ["DMF_080t", "DMF_101t"]);
    let mut g = fixture(&["YOP_007", "DMF_101", "DMF_080t", "CS2_065"]);
    let y = g.alloc("DMF_701").unwrap();
    g.p[0].deck = vec![y];
    play(&mut g, 1, 0);
    assert_eq!(g.e[y].discount, 2);
    assert_eq!(
        g.p[0]
            .hand
            .iter()
            .map(|&x| g.cost(0, x))
            .collect::<Vec<_>>(),
        [3, 3, 1]
    );
    let x = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 20);
    assert_eq!(g.e[x].hp, 3);
    let mut g = fixture(&["REV_013"]);
    let x = g.p[0].hand[0];
    for n in 1..=5 {
        let y = g.spawn(0, "CS2_231", 0).unwrap();
        g.damage(y, 1);
        g.deaths().unwrap();
        assert_eq!(g.e[x].name(), if n == 5 { "REV_013t" } else { "REV_013" });
    }
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 25);
}

#[test]
fn volleys_damage_respects_domains_and_forge() {
    for (cid, n) in [("BOT_104", 5), ("BOT_544", 6)] {
        let mut g = fixture(&[cid]);
        let x = g.spawn(0, "EX1_563", 0).unwrap();
        let mech = g.spawn(1, "DMF_064", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 12 - n);
        assert!(g.e[mech].has(SHIELD));
    }
    let mut g = fixture(&["GVG_090"]);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hero].hp + g.e[g.p[1].hero].hp, 54);
    assert_eq!(g.e[g.p[0].board[0]].hp, 4);
    for active in [false, true] {
        let mut g = fixture(&["YOG_519"]);
        g.p[0].previous_elementals = u32::from(active);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, if active { 23 } else { 30 });
        let mut g = fixture(&["TTN_458"]);
        let h = g.p[0].hero;
        g.damage(h, 9);
        let x = g.spawn(1, "AT_101", 0).unwrap();
        if active {
            g.apply([6, 1, 0, 2]).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 1);
        assert_eq!(g.e[h].hp, if active { 26 } else { 21 });
    }
}

#[test]
fn volleys_repeat_only_after_a_kill_and_use_shared_tribes() {
    let mut g = fixture(&["AV_222"]);
    g.spawn(1, "CS2_231", 0).unwrap();
    let x = g.spawn(0, "CS2_065", 0).unwrap();
    g.damage(x, 1);
    let y = g.spawn(1, "AT_101", 1).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.e[y].hp, 3);
    assert_eq!(g.e[g.p[0].board[0]].hp, 4);
    let mut g = fixture(&["BT_729"]);
    let a = g.spawn(1, "CS2_065", 0).unwrap();
    let b = g.spawn(0, "CS2_065", 0).unwrap();
    let c = g.spawn(1, "AT_101", 1).unwrap();
    play(&mut g, 1, 20);
    assert_eq!((g.e[a].hp, g.e[b].hp, g.e[c].hp), (0, 0, 6));
    let mut g = fixture(&["NEW1_041"]);
    g.spawn(1, "CS2_065", 0).unwrap();
    let x = g.spawn(1, "AT_101", 1).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[1].board, [x]);
}

#[test]
fn volleys_excess_damage_and_refresh() {
    for deployed in [false, true] {
        let mut g = fixture(&[]);
        g.p[0].launches = u32::from(deployed);
        g.gain(0, "SC_413").unwrap();
        g.spawn(1, "CS2_065", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[1].board.is_empty());
        assert_eq!(g.e[g.p[1].hero].hp, if deployed { 23 } else { 30 });
    }
    for cid in ["TOY_103", "DMF_087"] {
        let mut g = fixture(&[cid]);
        g.spawn(1, "CS2_065", 0).unwrap();
        g.spawn(1, "AT_101", 1).unwrap();
        play(&mut g, 1, 0);
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, if cid == "DMF_087" { 28 } else { 30 });
        assert_eq!(g.legal(0).contains(&[4, 10, 20, 0]), cid == "TOY_103");
    }
}
