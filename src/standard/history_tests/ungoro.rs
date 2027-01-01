use super::*;
#[test]
fn pack_adapt_follows_residence_and_eligible_group() {
    for (c, n) in [
        ("UNG_001", 1),
        ("UNG_002", 2),
        ("UNG_009", 0),
        ("UNG_082", 0),
        ("UNG_109", 0),
        ("UNG_925", 1),
    ] {
        let mut g = fixture(&[c]);
        play(&mut g, 1, 0);
        for _ in 0..n {
            assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert!(g.wait.is_none());
    }
    let mut g = fixture(&["UNG_047"]);
    g.spawn(0, "UNG_083", 0).unwrap();
    play(&mut g, 1, 10);
    for _ in 0..2 {
        g.apply([5, 0, 0, 1]).unwrap();
    }
    assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == "UNG_083t1"));
    for (c, token) in [
        ("UNG_089", "UNG_201t"),
        ("UNG_962", "CS2_101t"),
        ("UNG_834", "UNG_834t1"),
    ] {
        let mut g = fixture(&[c]);
        let old = g.spawn(0, "UNG_834t1", 0).unwrap();
        if c != "UNG_834" {
            g.spawn(0, token, 1).unwrap();
        }
        let target = g.spawn(1, "UNG_071", 0).unwrap();
        play(&mut g, 1, if c == "UNG_834" { 20 } else { 0 });
        let w = g.wait.as_mut().unwrap();
        w.options[0].0 = "UNG_999t3";
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.e[old].atk, 1);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| x != old && g.e[x].name() == token && g.e[x].atk == 4)
                .count(),
            if c == "UNG_834" { 3 } else { 1 }
        );
        if c == "UNG_834" {
            assert_eq!(g.e[target].hp, 9);
        }
    }
}

#[test]
fn pack_own_deck_and_draw_effects() {
    let mut g = fixture(&["UNG_840"]);
    let other = g.p[1].deck.clone();
    let cheap = g.alloc("UNG_001").unwrap();
    let expensive = g.alloc("UNG_002").unwrap();
    g.p[0].deck = vec![cheap, expensive];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [expensive]);
    assert_eq!(g.p[1].deck, other);
    assert!(g.p[0].grave.contains(&cheap));
    let mut g = fixture(&["UNG_913", "UNG_113"]);
    let a = g.alloc("UNG_019").unwrap();
    let b = g.alloc("UNG_205").unwrap();
    let spell = g.alloc("UNG_923").unwrap();
    g.p[0].deck = vec![a, spell, b];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [spell]);
    assert!(g.p[0].hand.contains(&a) && g.p[0].hand.contains(&b));
    play(&mut g, 1, 0);
    assert!(g.p[0].hand.contains(&spell));
    assert_eq!(g.cost(0, spell), 5);
}

#[test]
fn pack_rattles_keep_physical_cards_and_followups() {
    let mut g = fixture(&["UNG_086", "UNG_071", "UNG_001", "UNG_800"]);
    let strong = g.p[0].hand[1];
    play(&mut g, 1, 0);
    play(&mut g, 3, 10);
    assert_eq!(g.p[0].board[1], strong); // immediately after the triggered minion
    assert_eq!(g.p[0].hand.len(), 1);
    let mut g = fixture(&["UNG_027"]);
    for next in ["UNG_027t2", "UNG_027t4"] {
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.damage(x, 20);
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), next);
    }
    for (c, token, n) in [
        ("UNG_010", "UNG_201t", 3),
        ("UNG_076", "UNG_076t1", 2),
        ("UNG_083", "UNG_083t1", 1),
    ] {
        let mut g = fixture(&[c]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.damage(x, 20);
        g.deaths().unwrap();
        assert_eq!(g.p[0].board.len(), n);
        assert!(g.p[0].board.iter().all(|&x| g.e[x].name() == token));
    }
}

#[test]
fn pack_elementals_damage_and_stats() {
    for b in [false, true] {
        let mut g = fixture(&["UNG_070", "UNG_847"]);
        g.p[0].previous_elementals = u32::from(b);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!(g.e[x].has(SHIELD), b);
        assert_eq!(g.e[x].has(TAUNT), b);
        play(&mut g, 1, if b { 2 } else { 0 });
        assert_eq!(g.e[g.p[1].hero].hp, if b { 25 } else { 30 });
    }
    let mut g = fixture(&["UNG_015"]);
    let a = g.spawn(0, "UNG_071", 0).unwrap();
    let b = g.spawn(1, "UNG_071", 0).unwrap();
    play(&mut g, 1, 0);
    for x in [a, b] {
        assert_eq!((g.e[x].atk, g.e[x].hp), (3, 3));
    }
    let mut g = fixture(&["UNG_025"]);
    let x = g.spawn(0, "UNG_071", 0).unwrap();
    g.buff(x, 0, 10);
    play(&mut g, 1, 0);
    assert_eq!((g.e[x].hp, g.p[0].owed), (7, 1));
    let mut g = fixture(&["UNG_910"]);
    for _ in 0..3 {
        g.spawn(1, "UNG_071", 0).unwrap();
    }
    play(&mut g, 1, 21);
    assert_eq!(
        g.p[1].board.iter().map(|&x| g.e[x].hp).collect::<Vec<_>>(),
        [11, 9, 11]
    );
}
