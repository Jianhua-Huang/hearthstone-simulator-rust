use super::*;

#[test]
fn strength_own_board_hand_and_deck() {
    for (c, atk, hp) in [("GIL_507", 4, 3), ("WW_342", 3, 5)] {
        let mut g = fixture(&[c, "CS2_065", "GAME_005"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!((g.e[x].atk, g.e[x].hp), (atk, hp));
    }
    for (c, atk) in [("CS2_065", 4), ("CS2_231", 2)] {
        let mut g = fixture(&["GIL_130"]);
        let x = g.alloc(c).unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[0]].atk, atk);
    }
    let mut g = fixture(&["SW_086"]);
    let demon = g.spawn(0, "CS2_065", 0).unwrap();
    let other = g.spawn(0, "CS2_231", 1).unwrap();
    let enemy = g.spawn(1, "CS2_065", 0).unwrap();
    assert!(g.legal(0).iter().any(|a| a[0] == 6));
    play(&mut g, 1, 0);
    assert_eq!((g.e[demon].atk, g.e[other].atk, g.e[enemy].atk), (3, 1, 1));
}

#[test]
fn strength_conditional_damage_and_grants() {
    for active in [false, true] {
        let mut g = fixture(&["ULD_293", "KAR_037"]);
        if active {
            let x = g.alloc("EX1_287").unwrap();
            g.set_secret(0, x, Secret::Counter);
        }
        play(&mut g, 1, if active { 2 } else { 0 });
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        assert_eq!(g.e[x].has(TAUNT), active);
        assert_eq!(g.e[x].atk, if active { 4 } else { 3 });
        assert_eq!(g.e[g.p[1].hero].hp, if active { 24 } else { 30 });
        let mut g = fixture(&["DAL_539", if active { "CORE_CS2_032" } else { "GAME_005" }]);
        play(&mut g, 1, if active { 2 } else { 0 });
        assert_eq!(g.e[g.p[1].hero].hp, if active { 26 } else { 30 });
        let mut g = fixture(&["GIL_565", "SW_071"]);
        let h = g.p[0].hero;
        g.e[h].hp = 16;
        if active {
            g.damage(h, 1);
        }
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[0]].has(DRAIN), active);
        assert_eq!(g.e[g.p[0].board[1]].has(TAUNT), active);
    }
    let mut g = fixture(&["GAME_005", "CS2_231", "ICC_910"]);
    let t = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    play(&mut g, 1, 20);
    assert_eq!(g.e[t].hp, 2);
}

#[test]
fn strength_friendly_deaths_only_while_held() {
    let mut g = fixture(&["GVG_063", "SCH_618"]);
    for i in [0, 0, 1] {
        let x = g.spawn(i, "CS2_231", 0).unwrap();
        g.e[x].hp = 0;
    }
    g.deaths().unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let a = g.p[0].board[0];
    let b = g.p[0].board[1];
    assert_eq!((g.e[a].atk, g.e[a].hp, g.e[b].atk, g.e[b].hp), (3, 7, 3, 3));
}

#[test]
fn strength_extra_attack_and_freeze() {
    let mut g = fixture(&[]);
    for c in ["ICC_088", "GDB_235", "GDB_235"] {
        g.spawn(0, c, usize::MAX).unwrap();
    }
    g.end().unwrap();
    g.end().unwrap();
    let hit = |slot| [4, slot, 2, 0];
    g.apply(hit(10)).unwrap();
    assert!(g.e[g.p[1].hero].freeze);
    assert!(!g.legal(0).contains(&hit(10)));
    g.apply(hit(11)).unwrap();
    g.apply(hit(10)).unwrap();
    assert!(!g.legal(0).contains(&hit(11)));
    g.apply(hit(12)).unwrap();
    g.apply(hit(10)).unwrap();
    assert!(!g.legal(0).iter().any(|a| a[0] == 4));
    g.end().unwrap();
    g.end().unwrap();
    g.apply(hit(10)).unwrap();
    assert!(!g.legal(0).contains(&hit(10)));
}
