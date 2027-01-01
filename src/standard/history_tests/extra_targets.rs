use super::*;

#[test]
fn extra_targets_adjacent_and_djinni_are_bodies_not_more_casts() {
    let mut g = fixture(&["YOG_522", "CS2_009"]);
    let a = g.spawn(0, "LOE_053", 0).unwrap();
    let b = g.spawn(0, "AT_101", 1).unwrap();
    let c = g.spawn(0, "AT_101", 2).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 11);
    assert_eq!((g.e[a].atk, g.e[b].atk, g.e[c].atk), (8, 7, 7));
    assert_eq!(g.p[0].spells_finished, 2);
    assert_eq!(g.p[0].hand_cast_count, 2);
    assert_eq!(g.p[0].mana, 6);
}

#[test]
fn extra_targets_draw_replaces_only_cast_when_drawn() {
    for cid in ["TTN_842", "VAC_443"] {
        let mut g = fixture(&[cid]);
        play(&mut g, 1, 0);
        let a = g.alloc("DS1_185").unwrap();
        let b = g.alloc("DS1_185").unwrap();
        g.p[0].deck = vec![a, b];
        g.rng = Random::new(2);
        g.draw(0);
        g.deaths().unwrap();
        if cid == "TTN_842" {
            assert_eq!(g.e[g.p[1].hero].hp, 28);
            assert_eq!(g.p[0].hand, [a]);
            g.draw(0);
            g.deaths().unwrap();
            assert_eq!(g.p[0].hand, [a, b]);
            assert_eq!(g.e[g.p[1].hero].hp, 28);
        } else {
            assert!(g.p[0].grave.contains(&a));
            assert_eq!(g.p[0].hand, [b]);
        }
        assert_eq!(g.p[0].spells_finished, 1);
    }
}

#[test]
fn extra_targets_inherited_spell_damage_survives_multiple_deaths() {
    let mut g = fixture(&[]);
    let mut x = g.spawn(0, "LEG_CS3_001", 0).unwrap();
    for _ in 0..2 {
        assert_eq!(g.board_spell_damage(0), 2);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.board_spell_damage(0), 0);
        let spell = g.alloc("DS1_185").unwrap();
        x = g.alloc("AT_101").unwrap();
        g.p[0].deck = vec![spell, x];
        g.draw(0);
        g.draw(0);
        let slot = g.p[0].hand.len() as i32;
        play(&mut g, slot, 0);
    }
    assert_eq!(g.board_spell_damage(0), 2);
}

#[test]
fn extra_targets_spellburst_raises_only_minions_killed_by_this_spell() {
    let mut g = fixture(&["CORE_CS2_029", "CORE_CS2_029"]);
    g.spawn(0, "SCH_224", 0).unwrap();
    let x = g.spawn(1, "AT_101", 0).unwrap();
    g.spawn(1, "CS2_065", 1).unwrap();
    for _ in 0..2 {
        play(&mut g, 1, 20);
    }
    assert_eq!(g.p[0].board.len(), 2);
    let y = g.p[0].board[1];
    assert_ne!(x, y);
    assert_eq!(g.e[y].name(), "AT_101");
}
