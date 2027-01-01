use super::*;

fn stack(g: &mut Duel, names: &[Name]) -> Vec<Id> {
    let ids = names
        .iter()
        .map(|&c| g.alloc(c).unwrap())
        .collect::<Vec<_>>();
    g.p[0].deck = ids.clone();
    ids
}

#[test]
fn tutored_cards_use_actual_arrivals_and_costs() {
    let mut g = fixture(&["ETC_026"]);
    let ids = stack(&mut g, &["FIR_922", "AT_101", "DS1_185"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand, [ids[2], ids[1], ids[0]]);
    let mut g = fixture(&["ETC_026"]);
    g.spawn(0, "CS2_231", 0).unwrap();
    play(&mut g, 1, 0);
    assert!(g.p[0].hand.is_empty());

    let mut g = fixture(&["ETC_376"]);
    g.p[0].mana = 5;
    let ids = stack(&mut g, &["EX1_563", "DRG_310", "DS1_185"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 2);
    assert_eq!((g.cost(0, ids[0]), g.cost(0, ids[1])), (8, 6));
    let mut g = fixture(&["DRG_034"]);
    let ids = stack(&mut g, &["AT_101", "CS2_065", "CS2_231"]);
    g.e[ids[0]].starting_owner = Some(0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [ids[0]]);
    let mut g = fixture(&["TTN_723"]);
    let ids = stack(&mut g, &["OG_145", "CS2_065"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand, [ids[0]]);
    assert_eq!(g.cost(0, ids[0]), 3);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].mana, 2);

    let mut g = fixture(&["WW_351"]);
    let ids = stack(&mut g, &["LOOT_258", "CS2_065"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand, [ids[0]]);
    assert_eq!(g.cost(0, ids[0]), 0);
    let mut g = fixture(&["SW_111", "CORE_CS2_029"]);
    let ids = stack(&mut g, &["CS2_065", "DS1_185"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 2);
    assert_eq!(g.p[0].hand, [ids[1]]);
}

#[test]
fn history_life_costs_fatigue_and_spell_tutor() {
    let mut g = fixture(&["JAM_028", "ETC_068"]);
    g.p[0].mana = 2;
    let hero = g.p[0].hero;
    play(&mut g, 1, 0);
    assert_eq!((g.p[0].mana, g.e[hero].hp), (2, 25));
    g.p[0].fatigue = 2;
    play(&mut g, 1, 0);
    let imp = g.p[0].board[1];
    assert_eq!((g.e[hero].hp, g.e[imp].atk, g.e[imp].hp), (22, 5, 5));
    let mut g = fixture(&["DED_505"]);
    let hero = g.p[0].hero;
    stack(&mut g, &["CORE_CS2_029", "CORE_CS2_029"]);
    play(&mut g, 1, 0);
    assert_eq!(g.e[hero].hp, 26);
    g.damage(g.p[0].board[0], 3);
    g.deaths().unwrap();
    assert_eq!((g.e[hero].hp, g.p[0].hand.len()), (22, 2));
    let mut g = fixture(&["WC_023"]);
    play(&mut g, 1, 0);
    stack(&mut g, &["CS2_065", "CS2_065"]);
    g.end().unwrap();
    g.end().unwrap();
    g.draw(0);
    let hand = &g.p[0].hand;
    assert!(g.e[hand[0]].pay_health);
    assert!(!g.e[hand[1]].pay_health);
}

#[test]
fn temporary_opponent_rules_follow_the_hand_and_expire() {
    for cid in ["MAW_014", "YOD_033", "TID_719"] {
        let mut g = fixture(&[cid]);
        g.p[1].hand.clear();
        for c in ["CS2_231", "CS2_065", "CS2_231"] {
            g.gain(1, c).unwrap();
        }
        let cry = g.gain(1, "CS2_151").unwrap();
        g.p[1].max = 10;
        play(&mut g, 1, 0);
        g.end().unwrap();
        let middle = [2, 2, 0, 0];
        assert_eq!(g.legal(1).contains(&middle), cid != "MAW_014");
        assert_eq!(g.cost(1, cry), if cid == "YOD_033" { 10 } else { 5 });
        if cid == "TID_719" {
            g.apply(middle).unwrap();
            assert_eq!((g.p[1].mana, g.e[g.p[1].hero].hp), (10, 29));
        }
        if cid == "MAW_014" {
            g.apply([2, 1, 0, 0]).unwrap();
            assert!(g.legal(1).contains(&[2, 1, 0, 0]));
        }
        g.end().unwrap();
        g.end().unwrap();
        assert_eq!(g.cost(1, cry), 5);
        assert!(!g.health_payment(1, cry, 5));
        assert!(g.legal(1).contains(&middle));
    }
}

#[test]
fn secret_deck_and_cost_reductions() {
    for cid in ["AT_079", "WON_334"] {
        let mut g = fixture(&[cid]);
        stack(&mut g, &["CORE_EX1_287", "CORE_EX1_289", "CORE_EX1_287"]);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].secrets.len(), g.p[0].deck.len()), (2, 1));
    }
    let mut g = fixture(&["ICC_243", "CORE_EX1_012", "CS2_065"]);
    play(&mut g, 1, 0);
    assert_eq!(
        (g.cost(0, g.p[0].hand[0]), g.cost(0, g.p[0].hand[1])),
        (0, 1)
    );
    let mut g = fixture(&["CFM_652"]);
    for k in 0..3 {
        g.spawn(1, "CS2_065", k).unwrap();
    }
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].mana, 7);
    let mut g = fixture(&["RLK_207", "RLK_213"]);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, g.p[0].hand[0]), 6);
    let mut g = fixture(&["CS2_231", "CS2_231", "YOD_017"]);
    stack(&mut g, &["AT_101", "CS2_065", "EX1_563"]);
    for _ in 0..3 {
        play(&mut g, 1, 0);
    }
    assert_eq!((g.p[0].hand.len(), g.p[0].deck.len()), (2, 1));
    let mut g = fixture(&["EX1_558"]);
    let w = g.alloc("FIR_922").unwrap();
    g.install_weapon(1, w);
    play(&mut g, 1, 0);
    assert_eq!((g.p[1].weapon, g.p[0].hand.len()), (0, 2));
}
