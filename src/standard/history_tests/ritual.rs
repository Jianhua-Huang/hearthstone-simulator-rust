use super::*;

#[test]
fn ritual_fragment_is_destroyed_without_a_draw() {
    for c in ["SCH_343", "SCH_704"] {
        for available in [true, false] {
            let mut g = fixture(&[c]);
            let x = g
                .alloc(if available { "SCH_307t" } else { "CS2_065" })
                .unwrap();
            let h = g.p[0].hero;
            g.e[h].hp = 15;
            g.p[0].deck = vec![x];
            play(&mut g, 1, 0);
            let y = g.p[0].board[0];
            assert_eq!(g.e[h].hp, 15);
            assert_eq!(g.p[0].grave.contains(&x), available);
            assert_eq!(
                g.e[y].atk - g.e[y].f.atk,
                if available && c == "SCH_343" { 3 } else { 0 }
            );
            assert_eq!(
                g.e[h].turn_bonus,
                if available && c == "SCH_704" { 5 } else { 0 }
            );
        }
    }
}

#[test]
fn ritual_fel_cast_and_naga_progress() {
    let mut g = fixture(&["AV_286", "CORE_BT_035", "CORE_BT_801", "AT_101"]);
    let victim = g.spawn(1, "AT_101", 0).unwrap();
    let spell = g.p[0].hand[2];
    play(&mut g, 1, 0);
    assert!(!g.p[0].hand.contains(&spell));
    assert!(g.p[0].grave.contains(&spell));
    assert!(g.e[victim].hp == 3 || g.e[g.p[0].board[0]].hp == g.e[g.p[0].board[0]].max - 3);
    for count in [2, 3] {
        let mut g = fixture(&["NX2_026", "GAME_005", "GAME_005", "GAME_005"]);
        let same = g.alloc("NX2_026").unwrap();
        let other = g.alloc("CS2_065").unwrap();
        g.p[0].deck = vec![same, other];
        for _ in 0..count {
            play(&mut g, 2, 0);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.contains(&other), count == 3);
        assert!(g.p[0].deck.contains(&same));
    }
}

#[test]
fn ritual_magtheridon_waits_for_third_death() {
    let mut g = fixture(&["BT_850"]);
    let ally = g.spawn(0, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    let id = g.p[0].board[1];
    assert_eq!(g.p[1].board.len(), 3);
    for n in 0..3 {
        assert!(g.e[id].dormant > 0);
        let x = g.p[1].board[0];
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[1].board.len(), 2 - n);
    }
    assert_eq!(g.p[0].board, [id]);
    assert!(g.p[0].grave.contains(&ally));
    assert_eq!(g.e[id].dormant, 0);
}

#[test]
fn ritual_delayed_steed_and_health_return() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "AT_019", 0).unwrap();
    let y = g.spawn(0, "LEG_RLK_082", 1).unwrap();
    g.e[x].hp = 0;
    g.e[y].hp = 0;
    g.deaths().unwrap();
    assert!(g.p[0].board.is_empty());
    assert_eq!(g.p[0].hand, [y]);
    g.p[0].mana = 0;
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hero].hp, 25);
    g.end().unwrap();
    let z = g.p[0].board[1];
    assert_ne!(x, z);
    assert_eq!(g.e[z].name(), "AT_019");
}

#[test]
fn ritual_only_beasts_infuse_pack_attacker() {
    let mut g = fixture(&["MAW_009"]);
    for name in ["AT_101", "TSC_639t", "TSC_639t", "TSC_639t"] {
        let x = g.spawn(0, name, 0).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "MAW_009");
        g.e[x].hp = 0;
        g.deaths().unwrap();
    }
    let x = g.p[0].hand[0];
    assert_eq!(g.e[x].name(), "MAW_009t");
    let ally = g.spawn(0, "TSC_639t", 0).unwrap();
    g.spawn(1, "CS2_065", 0).unwrap();
    play(&mut g, 1, 0);
    g.apply([4, 11, 20, 0]).unwrap();
    assert_eq!(g.e[ally].atk, 4);
}

#[test]
fn ritual_secrets_expired_or_transformed_are_not_triggered() {
    let mut g = fixture(&["TOY_520"]);
    play(&mut g, 1, 0);
    assert!(!g.p[0].secrets.is_empty());
    g.end().unwrap();
    g.end().unwrap();
    assert!(g.p[0].secrets.is_empty());
    assert!(g.p[0].extra().triggered_secrets.is_empty());
    let mut g = fixture(&["CORE_EX1_289", "BAR_879", "MIS_914"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert!(g.p[0].secrets.is_empty());
    let soldier = g.p[0].board[1];
    assert_eq!(g.e[soldier].name(), "BAR_879t");
    g.e[soldier].hp = 0;
    g.deaths().unwrap();
    assert!(g.p[0].extra().triggered_secrets.is_empty());
    assert!(g.consume_secret(0, Secret::Barrier));
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].secrets[0].1, Secret::Barrier);
}
