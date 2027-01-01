use super::*;

#[test]
fn prime_shuffle_all_nine_and_keep_original_deck() {
    let mut all = std::collections::HashSet::new();
    for seed in 0..128 {
        let mut g = fixture(&[]);
        g.rng = Random::new(seed);
        let old = g.alloc("AT_101").unwrap();
        g.p[0].deck = vec![old];
        let x = g.spawn(0, "YOP_004", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].deck.len(), 4);
        assert!(g.p[0].deck.contains(&old));
        for &x in &g.p[0].deck {
            if x == old {
                continue;
            }
            assert!(history::primes::PRIMES.contains(&g.e[x].name()));
            assert!(g.e[x].f.card.playable());
            all.insert(g.e[x].name());
        }
    }
    assert_eq!(all.len(), 9);
}
#[test]
fn prime_draw_discounts_only_arrivals_and_fungus_combines() {
    let mut g = fixture(&["BT_109t"]);
    g.p[0].deck.clear();
    for c in [
        "CORE_CS2_029",
        "AT_101",
        "DS1_185",
        "CS2_009",
        "CORE_CS2_029",
    ] {
        let x = g.alloc(c).unwrap();
        g.p[0].deck.push(x);
    }
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 3);
    for &x in &g.p[0].hand {
        assert_eq!(g.e[x].discount, 3);
    }
    for &x in &g.p[0].deck {
        assert_eq!(g.e[x].discount, 0);
    }
    let mut g = fixture(&["BT_136t"]);
    let x = g.p[0].hand[0];
    g.e[x].both_choices = true;
    let a = g.legal(0).into_iter().find(|a| a[0] == 2).unwrap();
    g.apply(a).unwrap();
    assert_eq!(g.e[g.p[0].board[1]].name(), "BT_136tt3");
}
