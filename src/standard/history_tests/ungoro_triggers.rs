use super::*;

#[test]
fn pack_live_spell_floor_and_real_health_payment() {
    let mut g = fixture(&["UNG_034", "UNG_034", "UNG_916", "UNG_923", "UNG_004"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    let costs = |g: &Duel| {
        g.p[0]
            .hand
            .iter()
            .map(|&x| g.cost(0, x))
            .collect::<Vec<_>>()
    };
    assert_eq!(costs(&g), [0, 1, 5]);
    g.silence_minion(x);
    assert_eq!(costs(&g), [0, 1, 6]);
    let mut g = fixture(&["UNG_832", "UNG_803", "UNG_004", "UNG_923"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let h = g.p[0].hero;
    g.e[h].hp = 7;
    assert!(!g.legal(0).contains(&[2, 1, 10, -1]));
    g.e[h].hp = 8;
    play(&mut g, 1, 10);
    assert_eq!((g.e[h].hp, g.p[0].mana), (1, 5));
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].mana, 4);
    let mut g = fixture(&["UNG_832", "UNG_923"]);
    play(&mut g, 1, 0);
    g.end().unwrap();
    g.end().unwrap();
    assert!(!g.health_payment(0, g.p[0].hand[0], 1));
}

#[test]
fn pack_shard_counts_class_receipts_before_and_after_weapon() {
    let mut g = fixture(&[]);
    // The fixture already took its first turn draw.
    g.p[0].non_rogue_cards = 0;
    for c in ["UNG_001", "UNG_058", "UNG_923", "UNG_061"] {
        g.gain(0, c).unwrap();
    }
    let x = g.p[0].hand[3];
    assert_eq!(g.cost(0, x), 3);
    g.gain(0, "UNG_025").unwrap();
    assert_eq!(g.cost(0, x), 2);
    let y = g.alloc("UNG_917").unwrap();
    g.p[0].deck = vec![y];
    g.draw(0);
    g.deaths().unwrap();
    assert_eq!(g.cost(0, x), 1);
    while g.p[0].hand.len() < 10 {
        g.gain(0, "UNG_001").unwrap();
    }
    g.gain(0, "UNG_025").unwrap();
    assert_eq!(g.cost(0, x), 1);
}

#[test]
fn pack_seed_needs_four_fresh_plays_in_same_turn() {
    let mut g = fixture(&[
        "UNG_065", "UNG_800", "UNG_923", "UNG_923", "UNG_923", "UNG_923", "UNG_923",
    ]);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    play(&mut g, 1, 10);
    assert_eq!(g.p[0].board.len(), 2);
    assert_eq!(g.e[x].name(), "UNG_065t");
    play(&mut g, 1, 0);
    g.end().unwrap();
    g.end().unwrap();
    g.p[0].mana = 10;
    for _ in 0..3 {
        play(&mut g, 1, 0);
        assert!(g.e[x].dormant > 0);
    }
    play(&mut g, 1, 0);
    assert_eq!(
        (g.e[x].name(), g.e[x].dormant, g.e[x].hp),
        ("UNG_065", 0, 3)
    );
    g.damage(x, 5);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].board[0]].name(), "UNG_065t");
    assert!(g.p[0].grave.contains(&x));
}

#[test]
fn pack_mist_respects_silence_and_new_arrivals() {
    let mut g = fixture(&["UNG_831"]);
    let a = g.spawn(0, "UNG_071", 0).unwrap();
    let b = g.spawn(1, "UNG_071", 0).unwrap();
    let c = g.spawn(0, "UNG_071", 1).unwrap();
    play(&mut g, 1, 0);
    g.silence_minion(c);
    let d = g.spawn(1, "UNG_071", 1).unwrap();
    g.end().unwrap();
    assert!(g.living(0, a) && g.living(1, b));
    g.end().unwrap();
    assert_eq!(g.p[0].board, [c]);
    assert_eq!(g.p[1].board, [d]);
}

#[test]
fn pack_voraxx_repeats_on_plant_once_with_space() {
    for full in [false, true] {
        let mut g = fixture(&["UNG_843", "UNG_004"]);
        play(&mut g, 1, 0);
        if full {
            for _ in 1..7 {
                g.spawn(0, "UNG_019", usize::MAX).unwrap();
            }
        }
        play(&mut g, 1, 10);
        assert_eq!(g.p[0].spells_finished, 1);
        assert_eq!(g.p[0].board.len(), if full { 7 } else { 2 });
        if !full {
            let x = g.p[0].board[1];
            assert_eq!(
                (g.e[x].name(), g.e[x].atk, g.e[x].hp),
                ("UNG_999t2t1", 7, 14)
            );
        }
    }
}

#[test]
fn pack_stampede_and_power_only_apply_to_beasts() {
    let mut g = fixture(&["UNG_916", "UNG_916", "UNG_019", "UNG_075", "UNG_917"]);
    for _ in 0..3 {
        play(&mut g, 1, 0);
    }
    assert_eq!(g.p[0].hand.len(), 2);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 3);
    assert!(g.p[0].hand[1..].iter().all(|&x| g.e[x].tribe("beast")));
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].power].name(), "UNG_917t1");
    let y = g.spawn(1, "UNG_071", 0).unwrap();
    let legal = g.legal(0);
    assert!(!legal.contains(&[3, 0, 10, 0]));
    assert!(legal.contains(&[3, 0, 11, 0]));
    g.apply([3, 0, 20, 0]).unwrap();
    assert_eq!((g.e[y].atk, g.e[y].hp), (9, 15));
}

#[test]
fn pack_attack_windows_and_weapon_last_swing() {
    let mut g = fixture(&["UNG_812"]);
    let dred = g.spawn(1, "UNG_919", 0).unwrap();
    let token = g.spawn(0, "UNG_019", 0).unwrap();
    assert_eq!(g.e[dred].hp, 9);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board, [token]);
    assert_eq!(g.e[dred].hp, 1);
    for hero in [false, true] {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "UNG_075", 0).unwrap();
        let y = g.spawn(1, "UNG_201t", 0).unwrap();
        g.combat(0, x, if hero { g.p[1].hero } else { y }).unwrap();
        g.deaths().unwrap();
        assert_eq!(g.wait.is_some(), hero);
    }
    let mut g = fixture(&["UNG_950"]);
    play(&mut g, 1, 0);
    let w = g.p[0].weapon;
    g.e[w].dur = 1;
    g.apply([4, 1, 2, 0]).unwrap();
    assert_eq!(g.p[0].weapon, 0);
    assert_eq!(g.p[0].board.len(), 2);
    assert!(g.p[0].board.iter().all(|&x| g.e[x].name() == "CS2_101t"));
}
