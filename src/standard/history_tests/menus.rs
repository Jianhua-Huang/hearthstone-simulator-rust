use super::*;

#[test]
fn menus_stitch_nested_deathrattles_and_private_offers() {
    let mut g = fixture(&["TOY_830"]);
    play(&mut g, 1, 0);
    let mut picks = vec![];
    for tier in [5, 3, 1] {
        let opts = &g.wait.as_ref().unwrap().options;
        assert_eq!(opts.len(), 3);
        assert!(opts.iter().all(|&(c, _)| book().faces[c].cost == tier));
        assert_eq!(g.view(1)[6], 0);
        picks.push(opts[0].0);
        g.apply([5, 0, 0, 1]).unwrap();
    }
    let mut x = g.p[0].board[0];
    for c in picks {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        x = *g.p[0].board.iter().find(|&&x| g.e[x].name() == c).unwrap();
    }
}
#[test]
fn menus_distinct_enemies_and_hidden_illusion() {
    let mut g = fixture(&["TOY_101"]);
    let h = g.p[1].hero;
    let enemies = (0..3)
        .map(|k| g.spawn(1, "AT_101", k).unwrap())
        .collect::<Vec<_>>();
    play(&mut g, 1, 0);
    assert_eq!(g.legal(0).len(), 5);
    g.apply([5, 0, 0, 13]).unwrap();
    assert_eq!(g.e[h].hp, 27);
    assert_eq!(
        enemies.iter().map(|&x| g.e[x].hp).collect::<Vec<_>>(),
        [6, 3, 3]
    );
    let mut g = fixture(&["SCH_351"]);
    play(&mut g, 1, 0);
    let opts = &g.wait.as_ref().unwrap().options;
    assert_eq!(opts.len(), 2);
    let (x, y) = (opts[0].1, opts[1].1);
    let mut peer = g.clone();
    peer.apply([5, 0, 0, 2]).unwrap();
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.view(1), peer.view(1));
    assert!(g.e[x].fragile && !g.e[y].fragile);
    g.e[x].flags &= !SHIELD;
    g.damage(x, 1);
    g.deaths().unwrap();
    assert!(g.p[0].grave.contains(&x));
}
#[test]
fn menus_librams_and_stars_need_real_receipts() {
    let mut g = fixture(&["BT_026", "BT_025", "CORE_CS2_004"]);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
    assert_eq!(g.cost(0, g.p[0].hand[1]), 1);
    play(&mut g, 1, 10);
    let x = g.p[0].board[0];
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.cost(0, g.p[0].hand[1]), 0);
    let mut g = fixture(&["GDB_118", "GAME_005"]);
    let h = g.p[1].hero;
    let y = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 3);
    assert_eq!(g.e[h].hp, 30);
    play(&mut g, 2, 0);
    assert!(g.p[0].hand.is_empty());
    assert_eq!((g.e[h].hp, g.e[y].hp), (25, 1));
}
#[test]
fn menus_azshara_all_relics() {
    for k in 0..4 {
        let mut g = fixture(&["TSC_641", "GAME_005", "GAME_005", "GAME_005", "DS1_185"]);
        g.p[0].deck.clear();
        for _ in 0..3 {
            play(&mut g, 2, 0);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.wait.as_ref().unwrap().options.len(), 4);
        g.apply([5, 0, 0, 1 << k]).unwrap();
        let h = g.p[1].hero;
        if k != 0 {
            play(&mut g, 2, 0);
        }
        match k {
            0 => {
                play(&mut g, 1, 2);
                let x = g.p[0].hand[0];
                assert_eq!((g.e[x].name(), g.e[x].local_cost()), ("DS1_185", 1));
            }
            1 => {
                let x = g.p[0].hand[1];
                assert!(book().pools["azshara_colossal"].contains(&g.e[x].name()));
                assert_eq!(g.e[x].local_cost(), 1);
            }
            2 => {
                play(&mut g, 1, 2);
                assert_eq!(g.e[h].hp, 26);
                assert_eq!(g.e[g.p[0].weapon].dur, 4);
            }
            _ => {
                assert_eq!(g.p[0].deck.len(), 3);
                assert!(g.p[0].deck.iter().all(|&x| g.e[x].local_cost() == 1));
            }
        }
    }
}

#[test]
fn menus_gazer_only_marks_playable_and_hand_entry() {
    let mut g = fixture(&["YOD_027"]);
    g.p[1].hand.clear();
    let low = g.gain(1, "GAME_005").unwrap();
    let high = g.gain(1, "BT_734").unwrap();
    g.p[1].max = 0;
    play(&mut g, 1, 0);
    assert_eq!(g.p[1].extra().hand_deadlines[0].1, low);
    g.end().unwrap();
    g.end().unwrap();
    assert!(g.p[1].grave.contains(&low));
    assert!(g.p[1].hand.contains(&high));
}
