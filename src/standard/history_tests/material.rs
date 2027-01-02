use super::*;
#[test]
fn material_distinguishes_recruit_copy_and_transform() {
    for cid in ["KAR_114", "DAL_052", "LOOT_375", "ONY_009"] {
        let mut g = fixture(&[cid]);
        let x = g.alloc("BAR_031").unwrap();
        let other = g.alloc("EX1_154").unwrap();
        g.p[0].deck = vec![other, x];
        g.buff(x, 1, 2);
        let id = g.p[0].hand[0];
        play(&mut g, 1, 0);
        let y = *g.p[0].board.last().unwrap();
        assert_eq!(g.e[y].name(), "BAR_031");
        let stats = match cid {
            "KAR_114" => {
                assert_ne!(x, y);
                (1, 1)
            }
            "DAL_052" => {
                assert_eq!(y, id);
                (4, 4)
            }
            _ => {
                assert_eq!(y, x);
                (2, 5)
            }
        };
        assert_eq!((g.e[y].atk, g.e[y].hp), stats);
        assert_eq!(g.p[0].deck.contains(&x), x != y);
        assert_eq!(g.p[0].deck[0], other);
    }
    let mut g = fixture(&["LOOT_412", "AT_101"]);
    let held = g.p[0].hand[1];
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 3);
    g.deaths().unwrap();
    let x = g.p[0].board[0];
    assert_eq!((g.e[x].name(), g.e[x].atk, g.e[x].hp), ("AT_101", 1, 1));
    assert_eq!(x, held);
    assert!(g.p[0].hand.is_empty());
}

#[test]
fn material_copy_keywords_and_target_identity() {
    let mut g = fixture(&["TSC_649", "DRG_076"]);
    let x = g.spawn(0, "DMF_121", 0).unwrap();
    g.buff(x, 1, 2);
    play(&mut g, 1, 10);
    let y = *g.p[0].board.last().unwrap();
    assert_eq!((g.e[y].atk, g.e[y].hp), (4, 5));
    assert_eq!(g.e[y].flags & (WIND | RUSH | SHIELD), WIND | RUSH | SHIELD);
    assert!(!g.e[x].has(SHIELD));
    play(&mut g, 1, 10);
    assert_eq!(g.e[x].name(), "DRG_076");
    assert_eq!(g.e[y].name(), "DMF_121");
    let mut g = fixture(&["MAW_000"]);
    g.spawn(0, "CS2_065", 0).unwrap();
    g.spawn(0, "CORE_EX1_319", 1).unwrap();
    assert!(!g.legal(0).contains(&[2, 1, 10, 2]));
    play(&mut g, 1, 11);
    assert_eq!(g.e[g.p[0].board[2]].name(), "CORE_EX1_319");
    assert_eq!(g.e[g.p[0].hero].hp, 30);
}

#[test]
fn material_hand_and_deck_conditions() {
    let mut g = fixture(&["OG_291", "ULD_288", "FP1_014", "AT_101"]);
    let x = g.spawn(0, "GIL_130", 0).unwrap();
    play(&mut g, 1, 10);
    play(&mut g, 1, 0);
    for k in [0, 2] {
        let y = g.p[0].hand[k];
        assert_eq!((g.e[y].atk, g.e[y].hp, g.cost(0, y)), (1, 1, 1));
    }
    assert_eq!(g.e[g.p[0].hand[1]].hp, 6);
    assert_eq!(g.e[x].hp, 6);
    for wins in [false, true] {
        let mut g = fixture(&["AT_104", "GIL_837"]);
        let h = g.p[0].hero;
        g.damage(h, 10);
        let a = g.alloc(if wins { "EX1_563" } else { "CS2_231" }).unwrap();
        let b = g.alloc("CS2_065").unwrap();
        g.p[0].deck = vec![a];
        g.p[1].deck = vec![b];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[h].hp, if wins { 27 } else { 20 });
        assert_eq!(g.e[g.p[0].board[0]].hp, if wins { 10 } else { 5 });
    }
}
