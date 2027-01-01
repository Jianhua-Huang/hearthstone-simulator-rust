use super::*;

#[test]
fn persistent_printed_stats_outlast_buffs_and_zone_reset() {
    for (cid, health) in [("BAR_031", 4), ("TSC_653", 5)] {
        let mut g = fixture(&[cid]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.buff(x, 3, 3);
        let n = if cid == "BAR_031" { 1 } else { 6 };
        g.damage(x, n);
        g.deaths().unwrap();
        assert_eq!(g.p[0].deck.len(), 1);
        let y = g.draw(0).unwrap();
        g.deaths().unwrap();
        play(&mut g, 1, 0);
        g.buff(y, 5, 5);
        g.silence_minion(y);
        assert_eq!((g.e[y].atk, g.e[y].max), (3, health));
        g.return_minion(0, y, 0, 0).unwrap();
        assert_eq!((g.e[y].atk, g.e[y].hp), (3, health));
        play(&mut g, 1, 0);
        g.damage(y, if cid == "BAR_031" { 1 } else { 5 });
        g.deaths().unwrap();
        let z = g.p[0].deck[0];
        assert_eq!((g.e[z].atk, g.e[z].hp), (5, health * 2 - 3));
    }
}

#[test]
fn persistent_summon_and_discard_bonuses() {
    let mut g = fixture(&["ETC_831", "ICC_841", "GAME_005"]);
    g.p[0].mana = 1;
    play(&mut g, 1, 0);
    let y = g.p[0].hand[1];
    g.discard_hand_card(0, y);
    g.p[0].mana = 5;
    play(&mut g, 1, 0);
    let queen = g.p[0].board[1];
    assert_eq!(g.attack(0, queen), 2);
    let a = g.spawn(0, "GIL_130", 0).unwrap();
    let b = g.spawn(0, "GIL_130", 0).unwrap();
    assert_eq!((g.e[a].atk, g.e[b].atk), (3, 2));
    let x = g.spawn(0, "TTN_401", 0).unwrap();
    g.spawn(0, "TTN_401", 0).unwrap();
    assert_eq!((g.attack(0, x), g.e[x].max), (2, 3));
    g.silence_minion(x);
    g.refresh_team(0);
    assert_eq!((g.attack(0, x), g.e[x].max), (1, 2));
}

#[test]
fn persistent_twice_only_for_gained_rattles_and_ship_filter() {
    let mut g = fixture(&["ICC_257"]);
    let x = g.spawn(0, "RLK_912", 0).unwrap();
    play(&mut g, 1, 10);
    g.damage(x, 3);
    g.deaths().unwrap();
    assert_eq!(
        g.p[0]
            .board
            .iter()
            .filter(|&&x| g.e[x].name() == "RLK_912")
            .count(),
        2
    );
    let mut g = fixture(&["GDB_340"]);
    let c = g.spawn(1, "SC_405", 0).unwrap();
    g.spawn(1, "CS2_065", 1).unwrap();
    assert!(!g.legal(0).contains(&[2, 1, 21, 0]));
    play(&mut g, 1, 20);
    assert!(!g.p[1].board.contains(&c));
    assert!(g.p[1].board.iter().any(|&x| g.e[x].building()));
}
