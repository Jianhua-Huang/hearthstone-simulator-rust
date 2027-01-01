use super::*;

#[test]
fn watchers_play_distinct_from_summon_and_reborn() {
    let mut g = fixture(&["AT_101"]);
    for c in ["GVG_016", "BOT_280", "ULD_702"] {
        g.spawn(1, c, usize::MAX).unwrap();
    }
    let n = g.p[1].deck.len();
    g.spawn(0, "CS2_065", 0).unwrap();
    assert_eq!(g.p[1].board.len(), 3);
    assert!(!g.e[g.p[0].board[0]].has(REBORN));
    play(&mut g, 1, 0);
    assert_eq!(g.p[1].deck.len(), n - 3);
    let x = g.p[0].board[1];
    let y = g.p[1].board[3];
    assert!(g.e[x].has(REBORN));
    assert_eq!((g.e[y].name(), g.e[y].atk, g.e[y].hp), ("AT_101", 1, 1));
    assert!(!g.e[y].has(REBORN));
    let mut g = fixture(&[]);
    g.spawn(0, "VAC_531", 0).unwrap();
    g.spawn(1, "FP1_012", 0).unwrap();
    g.deaths().unwrap();
    assert!(g.p[1].board.is_empty());
}

#[test]
fn watchers_spell_prices_and_repeat() {
    let mut g = fixture(&["LOOT_130", "ULD_138", "CORE_CS2_032", "VAC_418"]);
    let h = g.p[0].hero;
    g.damage(h, 3);
    g.damage(h, 1);
    assert_eq!(g.cost(0, g.p[0].hand[3]), 3);
    play(&mut g, 3, 0);
    for &x in &g.p[0].hand[..2] {
        assert_eq!(g.cost(0, x), 0);
    }
    g.end().unwrap();
    g.damage(h, 1);
    g.end().unwrap();
    assert_eq!(g.cost(0, g.p[0].hand[0]), 5);
    assert_eq!(g.cost(0, g.p[0].hand[2]), 3);
    let mut g = fixture(&["DS1_185", "CORE_CS2_029"]);
    g.spawn(0, "VAC_507", 0).unwrap();
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 20);
    let mut g = fixture(&["DS1_185"]);
    let t = g.spawn(0, "TRL_060", 0).unwrap();
    let s = g.alloc("EX1_154").unwrap();
    g.p[0].deck = vec![s];
    play(&mut g, 1, 2);
    assert_eq!(g.p[0].hand, [s]);
    g.end().unwrap();
    g.end().unwrap();
    assert!(!g.e[t].has(STEALTH));
    let mut g = fixture(&["CORE_CS2_029"]);
    g.spawn(0, "LOE_086", 0).unwrap();
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[0].board[1]].f.cost, 4);
}

#[test]
fn watchers_return_bottom_and_attack() {
    let mut g = fixture(&["GAME_005", "JAM_020", "TSC_933"]);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    let y = g.spawn(1, "CS2_065", 1).unwrap();
    g.buff(y, 5, 2);
    assert!(g.legal(0).contains(&[2, 2, 0, 0]));
    play(&mut g, 1, 0);
    play(&mut g, 1, 20);
    assert!(g.p[1].hand.contains(&x));
    let rng = g.rng.clone();
    play(&mut g, 1, 20);
    assert_eq!(g.p[1].deck.last(), Some(&y));
    assert_eq!(g.e[y].atk, 1);
    assert_eq!(g.rng, rng);
    let mut seen = 0;
    for seed in 1..=16 {
        let mut g = fixture(&["WW_420"]);
        g.rng = Random::new(seed);
        g.spawn(1, "CS2_065", 0).unwrap();
        play(&mut g, 1, 0);
        g.apply([4, 10, 20, 0]).unwrap();
        let x = g.p[0].board[0];
        if g.e[x].has(DRAIN) {
            assert_eq!(g.e[x].hp, 3);
            seen |= 1;
        } else {
            assert_eq!(g.e[x].hp, 4);
            seen |= 2;
        }
    }
    assert_eq!(seen, 3);
}

#[test]
fn watchers_spell_start_respects_owner_and_committed_cost() {
    let mut g = fixture(&["CORE_CS2_023"]);
    let friend = g.spawn(0, "LOOT_231", 0).unwrap();
    g.spawn(1, "LOOT_231", 0).unwrap();
    g.spawn(1, "CFM_669", 1).unwrap();
    let h = g.p[1].hand.len();
    let spell = g.p[0].hand[0];
    g.e[spell].discount = 1;
    play(&mut g, 1, 0);
    assert_eq!((g.p[0].armor, g.p[1].armor), (2, 0));
    assert_eq!(g.e[g.p[1].hand[h]].name(), "GAME_005");
    g.silence_minion(friend);
    g.cast_stored(0, "CORE_CS2_023").unwrap();
    g.flush().unwrap();
    assert_eq!(g.p[0].armor, 2);
    assert_eq!(g.p[1].hand.len(), h + 2);
}

#[test]
fn watchers_murloc_attack_counts_both_boards_until_silenced() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "EX1_062", 0).unwrap();
    g.spawn(0, "OG_006a", 1).unwrap();
    g.spawn(1, "OG_006a", 0).unwrap();
    assert_eq!(g.attack(0, x), 4);
    g.silence_minion(x);
    assert_eq!(g.attack(0, x), 2);
}
