use super::*;

#[test]
fn portals_replace_refill_and_preserve_growth() {
    let mut g = fixture(&["GDB_145", "GDB_145"]);
    let old = g.p[0].deck.clone();
    play(&mut g, 1, 0);
    let check = |g: &Duel, n: i64| {
        assert_eq!(g.p[0].deck.len(), 30);
        for &x in &g.p[0].deck {
            let e = &g.e[x];
            assert!(!old.contains(&x) && e.tribe("demon"));
            assert_ne!(e.name(), "GDB_145");
            assert_eq!((e.atk - e.f.atk, e.max - e.f.hp), (n, n));
        }
    };
    check(&g, 0);
    let y = g.draw(0).unwrap();
    g.flush().unwrap();
    assert!(g.p[0].hand.contains(&y));
    check(&g, 0);
    g.end().unwrap();
    check(&g, 2);
    g.end().unwrap();
    check(&g, 2);
    let ids = g.p[0].deck.clone();
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, ids);
    g.mill(0, 8, false);
    g.shuffle_generated(0, 0, std::iter::once(("CORE_CS2_029", None)))
        .unwrap();
    g.flush().unwrap();
    check(&g, 2);
    assert_eq!(g.p[0].fatigue, 0);
}

#[test]
fn portals_power_chords_keep_both_players_and_all_six_warriors() {
    let mut cards = std::collections::HashSet::new();
    let mut warriors = std::collections::HashSet::new();
    for seed in 0..64 {
        let mut g = fixture(&["PRO_001"]);
        g.p[1].hand.clear();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        for p in &g.p {
            assert_eq!(p.hand.len(), 1);
            cards.insert(g.e[p.hand[0]].name());
        }
        let mut g = fixture(&["PRO_001c"]);
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        warriors.insert(g.e[x].name());
        if g.e[x].name() == "EX1_390" {
            g.damage(x, 1);
            assert_eq!(g.attack(0, x), 5);
        }
    }
    assert_eq!(cards.len(), 3);
    assert_eq!(warriors.len(), 6);
    let mut g = fixture(&["PRO_001a", "PRO_001b"]);
    play(&mut g, 1, 0);
    assert!((3..=5).contains(&g.p[0].board.len()));
    assert!(g.p[0].board.iter().all(|&x| g.e[x].name() == "PRO_001at"));
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    assert_eq!(g.p[0].hand.len(), 1);
}
