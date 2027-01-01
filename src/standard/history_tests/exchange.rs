use super::*;

#[test]
fn exchanges_keep_positions_buffs_and_original_entities() {
    for c in ["RLK_950", "MAW_004"] {
        let mut g = fixture(&[c]);
        let i = usize::from(c == "RLK_950");
        let x = if i == 1 {
            g.spawn(1, "BOT_031", 0).unwrap()
        } else {
            g.p[0].hand[0]
        };
        let y = g.alloc("CS2_065").unwrap();
        g.buff(y, 3, 2);
        let spell = g.alloc("CORE_CS2_029").unwrap();
        g.p[1].deck = vec![spell, y];
        play(&mut g, 1, if i == 1 { 20 } else { 0 });
        assert_eq!(g.p[i].board, [y]);
        assert_eq!(g.p[1].deck, [spell, x]);
        assert_eq!(g.e[y].atk, 4);
        assert_eq!(g.e[g.p[0].hero].hp, 30);
        assert!(!g.e[x].known);
    }
}

#[test]
fn exchanges_sight_offers_same_name_as_distinct_physical_cards() {
    let mut g = fixture(&["BT_323"]);
    let ids = (0..4)
        .map(|_| g.alloc("AT_101").unwrap())
        .collect::<Vec<_>>();
    g.p[0].deck = ids.clone();
    play(&mut g, 1, 0);
    let wait = g.wait.as_ref().unwrap();
    assert_eq!(wait.options.len(), 3);
    let chosen = wait.options[1].1;
    g.apply([5, 0, 0, 2]).unwrap();
    let mut expected = ids;
    expected.retain(|&x| x != chosen);
    expected.insert(0, chosen);
    assert_eq!(g.p[0].deck, expected);
}

#[test]
fn exchanges_borrow_returns_only_the_same_unplayed_card() {
    for use_it in [true, false] {
        let mut g = fixture(&["GDB_129"]);
        let x = g.alloc("CS2_065").unwrap();
        let y = g.alloc("AT_101").unwrap();
        g.p[1].deck = vec![x, y];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, [x]);
        assert_eq!(g.p[1].deck, [y]);
        if use_it {
            play(&mut g, 1, 0);
        }
        g.end().unwrap();
        assert!(g.p[0].hand.is_empty());
        assert_eq!(g.p[1].hand.contains(&x), !use_it);
        assert_eq!(g.p[0].board.contains(&x), use_it);
    }
}

#[test]
fn exchanges_swap_prices_only_for_two_received_draws() {
    for fill in [true, false] {
        let mut g = fixture(&["DRG_084"]);
        let x = g.alloc("CS2_065").unwrap();
        let y = g.alloc("AT_101").unwrap();
        g.p[0].deck = vec![x];
        g.p[1].deck = vec![y];
        g.p[1].hand.clear();
        if fill {
            for _ in 0..10 {
                g.gain(1, "CS2_065").unwrap();
            }
        }
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].local_cost(), if fill { 1 } else { 5 });
        assert_eq!(g.e[y].local_cost(), if fill { 5 } else { 1 });
    }
}

#[test]
fn exchanges_nemsy_links_the_drawn_demon_only() {
    for remove in [true, false] {
        let mut g = fixture(&["TOY_524", "CS2_065"]);
        let x = g.alloc("CS2_065").unwrap();
        g.p[0].deck = vec![x];
        let id = g.p[0].hand[0];
        play(&mut g, 1, 0);
        if remove {
            g.discard_hand_card(0, x);
        }
        g.e[id].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].board.contains(&x), !remove);
        assert_eq!(g.p[0].hand.contains(&id), !remove);
        assert!(!g.e[x].has(DRAIN));
    }
}

#[test]
fn exchanges_healing_counts_actual_restoration_and_location_keeps_durability() {
    for amount in [4, 5] {
        let mut g = fixture(&["DAL_799"]);
        let h = g.p[0].hero;
        g.e[h].hp -= amount;
        g.heal(0, h, 12);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), if amount == 5 { 2 } else { 1 });
    }
    let mut g = fixture(&["VAC_529"]);
    let x = g.spawn(0, "CORE_REV_990", 0).unwrap();
    g.e[x].dur = 2;
    play(&mut g, 1, 0);
    let y = g.p[0].board[2];
    assert_ne!(x, y);
    assert_eq!((g.e[y].name(), g.e[y].dur), ("CORE_REV_990", 2));
}

#[test]
fn exchanges_extremes_include_source_and_hand_shots_check_opening() {
    let mut g = fixture(&["DED_500"]);
    let y = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.e[g.p[0].board[0]].atk, g.e[y].atk), (5, 2));
    for duplicate in [true, false] {
        let mut g = fixture(&["WW_401"]);
        g.p[0].original_deck = vec!["AT_101", if duplicate { "AT_101" } else { "WW_401" }].into();
        g.p[1].hand.clear();
        let x = g.gain(1, "BT_734").unwrap();
        let y = g.gain(1, "CORE_CS2_029").unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].hand.contains(&x), duplicate);
        assert!(g.p[1].hand.contains(&y));
        assert_eq!(g.p[1].discards, 0);
    }
}
