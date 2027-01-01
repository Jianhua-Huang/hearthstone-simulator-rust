use super::*;

#[test]
fn derivatives_actual_hand_plays_only() {
    let mut g = fixture(&["TOY_375", "TOY_813"]);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 20);
    assert_eq!(g.p[0].armor, 5);
    assert!(g.e[x].freeze);
    play(&mut g, 1, 20);
    assert_eq!((g.e[x].atk, g.e[x].hp), (3, 7));
    g.p[0].mana = 2;
    play(&mut g, 1, 20);
    play(&mut g, 1, 20);
    assert_eq!((g.p[0].armor, g.e[x].atk, g.e[x].hp), (8, 1, 1));
    assert!(g.p[0].hand.is_empty());
    let mut g = fixture(&["TOY_521", "AT_101"]);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, g.p[0].hand[0]), 3);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
    play(&mut g, 1, 0);
    assert!(g.p[0].hand.is_empty());
    let mut g = fixture(&["MIS_025", "AT_101"]);
    play(&mut g, 1, 0);
    assert_eq!(
        g.p[0]
            .hand
            .iter()
            .map(|&x| g.e[x].name())
            .collect::<Vec<_>>(),
        ["AT_101", "MIS_025t", "MIS_025t1"]
    );
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 3);
    assert_eq!(g.e[g.p[0].board[2]].name(), "AT_101");
}

#[test]
fn derivatives_timing_and_effects() {
    let mut g = fixture(&["TOY_341", "CORE_CS2_032"]);
    assert!(g.legal(0).contains(&[2, 1, 0, 0]));
    play(&mut g, 2, 0);
    g.p[0].mana = 10;
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    let mut g = fixture(&["TOY_828", "CS2_231", "CS2_065"]);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    g.damage(x, 6);
    g.deaths().unwrap();
    let attacks = g.p[0].hand.iter().map(|&x| g.e[x].atk).collect::<Vec<_>>();
    assert_eq!(attacks, [3, 1, 3]);
    let mut g = fixture(&["TOY_652"]);
    play(&mut g, 1, 0);
    g.apply([5, 0, 0, 1]).unwrap();
    let x = g.p[0]
        .hand
        .iter()
        .copied()
        .find(|&x| g.e[x].name() != "TOY_652t")
        .unwrap();
    assert!(g.e[x].tribe("demon"));
    assert_eq!((g.cost(0, x), g.e[x].atk, g.e[x].hp), (5, 6, 5));
}

#[test]
fn derivatives_growing_tokens_and_health_gained() {
    let mut g = fixture(&["TTN_856", "ETC_522"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let h = g.p[0].hero;
    g.damage(h, 3);
    g.heal(0, h, 6);
    g.deaths().unwrap();
    let y = g.p[0].board[2];
    assert_eq!((g.e[y].name(), g.e[y].hp), ("ETC_522t", 3));
    g.end().unwrap();
    g.end().unwrap();
    g.end().unwrap();
    let a = g.p[0].board[3];
    let b = g.p[0].board[4];
    assert_eq!((g.e[a].hp, g.e[b].hp), (2, 4));
    let mut g = fixture(&["TSC_919"]);
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 6);
    g.deaths().unwrap();
    let x = *g.p[0].deck.last().unwrap();
    assert_eq!(g.e[x].name(), "TSC_919t");
    assert_eq!(
        g.e[x].flags & (TAUNT | SHIELD | DRAIN),
        TAUNT | SHIELD | DRAIN
    );
}

#[test]
fn derivatives_sword_needs_ten_deaths() {
    let mut g = fixture(&[]);
    for n in 1..=10 {
        let x = g.spawn(0, "SW_075", 0).unwrap();
        g.damage(x, 1);
        g.deaths().unwrap();
        assert_eq!(g.p[0].weapon != 0, n == 10);
    }
    g.p[1].max = 9;
    g.p[1].mana = 3;
    g.apply([4, 1, 2, 0]).unwrap();
    assert_eq!((g.p[1].max, g.p[1].mana, g.e[g.p[1].hero].hp), (0, 0, 15));
}
