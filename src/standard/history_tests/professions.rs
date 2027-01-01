use super::*;

#[test]
fn profession_foreign_cards_use_actual_class_and_exclude_neutral() {
    for role in [0, 1, 8] {
        let mut g = fixture(&["KAR_070", "AT_101", "CORE_CS2_029", "END_028", "CS2_065"]);
        g.p[0].role = role;
        play(&mut g, 1, 0);
        let cuts = g.p[0]
            .hand
            .iter()
            .map(|&x| g.e[x].discount)
            .collect::<Vec<_>>();
        assert_eq!(
            cuts,
            [
                0,
                if role == 8 { 0 } else { 2 },
                if role <= 1 { 0 } else { 2 },
                2
            ]
        );
    }
    for role in 0..11 {
        let mut g = fixture(&["AV_403", "AT_101", "CORE_CS2_029"]);
        g.p[0].role = role;
        let x = g.alloc("AT_101").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        for y in [x, g.p[0].hand[0]] {
            let c = g.e[y].name();
            assert_eq!(book().card_roles[c] & (1 << role), 0);
            assert_eq!(g.e[y].discount, 2);
        }
        assert_eq!(g.e[g.p[0].hand[1]].name(), "CORE_CS2_029");
    }
}

#[test]
fn profession_coin_and_dual_spell_remember_only_actual_choices() {
    let mut g = fixture(&["WW_415", "GAME_005"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let x = g.p[0].hand[0];
    assert_eq!(g.e[x].local_cost(), 1);
    let key = g.class_pool(0, "well_legend").unwrap();
    assert!(book().pools[key].contains(&g.e[x].name()));
    let mut g = fixture(&["YOP_018", "GAME_005", "GAME_005"]);
    play(&mut g, 1, 0);
    let c = g.wait.as_ref().unwrap().options[0].0;
    assert_eq!(book().card_roles[c].count_ones(), 2);
    g.apply([5, 0, 0, 1]).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 2);
    assert!(g.p[0].hand.iter().all(|&y| g.e[y].name() == c));
}

#[test]
fn profession_experimenter_only_marks_paid_deathrattles() {
    let mut g = fixture(&["BOT_566", "BOT_031"]);
    play(&mut g, 1, 0);
    let x = g.p[0].hand[0];
    assert_eq!(g.cost(0, x), 0);
    play(&mut g, 1, 0);
    let y = g.spawn(0, "BOT_031", 2).unwrap();
    g.end().unwrap();
    assert!(g.p[0].grave.contains(&x));
    assert!(g.p[0].board.contains(&y));
    assert_eq!(g.e[g.p[1].hero].hp, 28);
}

#[test]
fn profession_elemental_halves_and_three_school_forms() {
    let mut g = fixture(&["WW_429"]);
    let elem = g.alloc("GIL_156").unwrap();
    g.p[0].deck = vec![elem];
    play(&mut g, 1, 0);
    let hand = &g.p[0].hand;
    assert_eq!(hand.len(), 2);
    assert_eq!(hand.iter().map(|&x| g.e[x].local_cost()).sum::<i32>(), 5);
    assert_eq!(hand.iter().map(|&x| g.e[x].atk).sum::<i64>(), 5);
    assert_eq!(hand.iter().map(|&x| g.e[x].max).sum::<i64>(), 8);
    for school in ["arcane", "frost", "fire"] {
        let mut g = fixture(&["TID_709", "CORE_CS2_029"]);
        let victims = (0..3)
            .map(|k| g.spawn(1, "AT_101", k).unwrap())
            .collect::<Vec<_>>();
        g.progress_cast(0, "fire");
        g.progress_cast(0, school);
        play(&mut g, 1, if school == "fire" { 21 } else { 0 });
        match school {
            "arcane" => assert_eq!(g.cost(0, g.p[0].hand[0]), 3),
            "fire" => assert_eq!(
                victims.iter().map(|&x| g.e[x].hp).collect::<Vec<_>>(),
                [4, 1, 4]
            ),
            _ => assert_eq!(g.p[0].armor, 8),
        }
    }
}

#[test]
fn profession_weapon_order_damage_and_last_charge() {
    let mut g = fixture(&["ETC_078"]);
    play(&mut g, 1, 0);
    for i in 0..2 {
        let h = g.p[i].hero;
        g.damage(h, 2);
        assert_eq!(g.e[h].hp, if i == 0 { 28 } else { 27 });
    }
    let mut g = fixture(&["GAME_005", "GAME_005", "REV_940"]);
    for _ in 0..3 {
        play(&mut g, 1, 0);
    }
    assert_eq!(g.e[g.p[0].weapon].atk, 3);
    let mut g = fixture(&["WW_010"]);
    g.p[0].original_deck = vec!["AT_101", "WW_010"].into();
    play(&mut g, 1, 0);
    let w = g.p[0].weapon;
    g.e[w].dur = 2;
    for n in 1..=2 {
        g.combat(0, g.p[0].hero, g.p[1].hero).unwrap();
        let y = *g.p[0].board.last().unwrap();
        assert_eq!((g.e[y].atk, g.e[y].hp, g.e[y].has(TAUNT)), (n, n, true));
    }
    assert_eq!(g.p[0].weapon, 0);
}
