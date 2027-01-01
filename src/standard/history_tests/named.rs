use super::*;

#[test]
fn named_summons_keep_keywords_and_space() {
    for (cid, c, flag) in [
        ("LEG_RLK_077", "RLK_077t", REBORN | RUSH),
        ("LEG_RLK_752", "RLK_907t", 0),
        ("DMF_202", "DMF_523t", RUSH),
        ("WW_024", "WW_024t", RUSH),
        ("UNG_208", "UNG_208t", TAUNT),
    ] {
        let mut g = fixture(&[cid, "CS2_231", "CS2_065", "GAME_005"]);
        g.p[0].previous_elementals = 1;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        for &x in &g.p[0].board[1..] {
            assert_eq!((g.e[x].name(), g.e[x].flags & flag), (c, flag));
        }
        if cid == "LEG_RLK_752" {
            let x = g.p[0].board[1];
            g.damage(x, 1);
            g.deaths().unwrap();
            assert_eq!(g.e[g.p[1].hero].hp, 28);
        }
        if matches!(cid, "WW_024" | "UNG_208") {
            let mut g = fixture(&[cid]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].board.len(), 1);
        }
    }
    for (cid, c, flag) in [
        ("SW_463", "SW_463t", RUSH | POISON),
        ("TOY_908", "GVG_110t", 0),
        ("RLK_554", "RLK_554t", TAUNT),
    ] {
        let mut g = fixture(&[cid]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.damage(x, 9);
        g.deaths().unwrap();
        assert_eq!(g.p[0].board.len(), 2);
        let y = g.p[0].board.iter().find(|&&y| g.e[y].name() == c).unwrap();
        assert_eq!(g.e[*y].flags & flag, flag);
    }
}

#[test]
fn named_deaths_and_corpse_limit() {
    for n in [0, 3, 12] {
        let mut g = fixture(&["RLK_504"]);
        g.p[0].corpses = n;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].corpses, (n - 10).max(0));
        assert_eq!(g.p[0].board.len(), if n == 0 { 1 } else { 2 });
        if n > 0 {
            let x = g.p[0].board[1];
            assert_eq!(g.e[x].atk, i64::from(n.min(10)));
            assert_eq!(g.e[x].hp, g.e[x].atk);
            assert!(g.e[x].has(TAUNT));
            g.damage(x, 11);
            g.deaths().unwrap();
            assert_eq!(g.p[0].corpses, (n - 10).max(0));
        }
    }
    for i in [0, 1] {
        let mut g = fixture(&[]);
        for c in ["ICC_065", "ICC_019"] {
            let x = g.spawn(i, c, 0).unwrap();
            g.damage(x, 6);
            g.deaths().unwrap();
        }
        assert_eq!(
            g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].name() == "ICC_026t")
                .count(),
            2
        );
        assert_eq!(g.controlled(i, "ICC_019t"), i == 1);
    }
    let mut g = fixture(&["SCH_615", "LOOT_518"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].owed, 1);
    g.damage(g.p[0].board[0], 5);
    g.deaths().unwrap();
    assert!(TOTEMS.into_iter().all(|c| g.controlled(0, c)));
    play(&mut g, 1, 0);
    assert!(g.controlled(0, "NEW1_010"));
}

#[test]
fn named_cast_on_draw_and_prime() {
    for (cid, token, recipient, n) in [
        ("BOT_511", "BOT_511t", 1, 1),
        ("DAL_565", "DAL_582t", 0, 3),
        ("DAL_582", "DAL_582t", 0, 3),
        ("DRG_036", "DRG_036t", 0, 1),
    ] {
        let mut g = fixture(&[cid]);
        let normal = g.alloc("CS2_231").unwrap();
        g.p[recipient].deck.clear();
        play(&mut g, 1, 0);
        if cid == "DRG_036" {
            g.damage(g.p[0].board[0], 5);
            g.deaths().unwrap();
        }
        assert_eq!(g.p[recipient].deck.len(), n);
        assert!(g.p[recipient].deck.iter().all(|&x| g.e[x].name() == token));
        g.p[recipient].deck.push(normal);
        g.draw(recipient);
        g.deaths().unwrap();
        assert!(g.p[recipient].hand.contains(&normal));
        if cid == "BOT_511" {
            assert_eq!(g.e[g.p[1].hero].hp, 25);
        } else if cid == "DRG_036" {
            assert!(g.controlled(0, "DRG_036"));
        } else {
            assert_eq!(g.p[0].board.len(), 4);
        }
    }
    let mut g = fixture(&["BT_197t"]);
    play(&mut g, 1, 0);
    assert!(g.targets(0, true).contains(&10));
    g.end().unwrap();
    assert!(!g.targets(1, true).contains(&10));
    assert!(g.targets(1, false).contains(&10));
}

#[test]
fn named_dormant_and_lifesteal() {
    let mut g = fixture(&["TSC_007", "RLK_220"]);
    let h = g.p[0].hero;
    g.damage(h, 10);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    assert_eq!(g.e[x].dormant, 1);
    g.end().unwrap();
    g.end().unwrap();
    g.spawn(1, "AT_101", 0).unwrap();
    g.apply([4, 10, 20, 0]).unwrap();
    assert_eq!(g.e[x].hp, 4);
    g.apply([4, 11, 2, 0]).unwrap();
    assert_eq!((g.e[h].hp, g.e[g.p[1].hero].hp), (26, 24));
}
