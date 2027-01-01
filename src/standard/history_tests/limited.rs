use super::*;
fn first(pool: Name, name: Name) -> Random {
    let options = &book().pools[pool];
    let k = options.iter().position(|&c| c == name).unwrap();
    Random::new(
        (1..10000)
            .find(|&s| Random::new(s).below(options.len()) == k)
            .unwrap(),
    )
}

#[test]
fn limited_shapes_and_tribal_groups() {
    for active in [true, false] {
        let mut g = fixture(&["BAR_848"]);
        g.p[0].previous_elementals = u32::from(active);
        let x = g.spawn(1, "AT_101", 0).unwrap();
        play(&mut g, 1, if active { 20 } else { 0 });
        assert_eq!(g.e[x].name(), if active { "hexfrog" } else { "AT_101" });
        let mut g = fixture(&["MAW_028"]);
        g.p[0].armor = if active { 4 } else { 3 };
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[0]].atk, if active { 8 } else { 4 });
    }
    let mut g = fixture(&["GVG_080", "LOOT_150"]);
    let beast = g.spawn(0, "WW_024t", 0).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 10);
    assert_eq!(g.e[g.p[0].board[1]].name(), "GVG_080t");
    assert_eq!(g.e[beast].name(), "LOOT_150t1");
    let mut g = fixture(&["TRL_341"]);
    let x = g.spawn(0, "EX1_158t", 0).unwrap();
    let y = g.spawn(1, "EX1_158t", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.e[x].name(), g.e[y].name()), ("TRL_341t", "EX1_158t"));
    for cid in ["KAR_702", "WON_142"] {
        let mut g = fixture(&[cid]);
        for c in ["WW_024t", "MIS_307", "EX1_563"] {
            g.spawn(0, c, usize::MAX).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0].board[..3]
                .iter()
                .map(|&x| g.e[x].atk)
                .collect::<Vec<_>>(),
            [5, 3, 6]
        );
    }
    let mut g = fixture(&[
        "REV_961",
        "CORE_CS2_093",
        "CORE_CS2_093",
        "CORE_CS2_093",
        "CORE_CS2_093",
    ]);
    play(&mut g, 1, 0);
    let mask = RUSH | SHIELD | TAUNT | DRAIN;
    assert_eq!(g.e[g.p[0].board[0]].flags & mask, mask);
}

#[test]
fn limited_offers_keep_class_and_choice_flow() {
    let mut g = fixture(&["GDB_136"]);
    g.rng = first("key_spells1", "CORE_CS2_004");
    play(&mut g, 1, 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
    play(&mut g, 1, 10);
    assert!(g.wait.is_some());
    for cid in ["SCH_245", "ETC_088", "UNG_816", "GDB_132"] {
        let mut g = fixture(&[cid]);
        g.p[0].previous_elementals = 1;
        g.p[0].mana = 5;
        g.spawn(1, "CS2_231", 0).unwrap();
        play(&mut g, 1, if cid == "GDB_132" { 20 } else { 0 });
        g.apply([5, 0, 0, 1]).unwrap();
        if cid == "ETC_088" {
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert_eq!(g.p[0].hand.len(), if cid == "ETC_088" { 2 } else { 1 });
        let e = &g.e[g.p[0].hand[0]];
        match cid {
            "GDB_132" => assert!(e.tribe("demon")),
            "UNG_816" => assert!(e.tribe("elemental")),
            _ => assert_eq!(e.f.kind, "spell"),
        }
    }
    let mut g = fixture(&["DRG_086"]);
    play(&mut g, 1, 0);
    let c = g.wait.as_ref().unwrap().options[0].0;
    let mut other = g.clone();
    g.apply([5, 0, 0, 1]).unwrap();
    other.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.view(1), other.view(1));
    g.damage(g.p[0].board[0], 3);
    g.deaths().unwrap();
    assert!(g.controlled(0, c));
}

#[test]
fn limited_pool_summons_follow_casts() {
    for cid in ["WON_036", "OG_087"] {
        let mut g = fixture(&[cid]);
        g.rng = first("lesson_large", "BE_222");
        play(&mut g, 1, 0);
        assert!(g.p[0]
            .cast_history
            .iter()
            .any(|&(_, c, done)| c == "BE_222" && done));
    }
    let mut g = fixture(&["JAM_032", "ULD_327"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    for (k, pool) in ["old_fire_mage", "old_fire_warlock", "old_foreign_minion1"]
        .into_iter()
        .enumerate()
    {
        assert!(book().pools[pool].contains(&g.e[g.p[0].hand[k]].name()));
    }
    let mut g = fixture(&["MIS_314", "YOG_515"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(
        g.p[0]
            .hand
            .iter()
            .map(|&x| g.e[x].name())
            .collect::<Vec<_>>(),
        ["YOG_514", "YOG_514"]
    );
    g.damage(g.p[0].board[0], 3);
    g.deaths().unwrap();
    assert_eq!(
        g.p[0].board.iter().filter(|&&x| g.e[x].f.cost == 1).count(),
        3
    );
    let mut g = fixture(&["REV_373"]);
    let x = g.alloc("CORE_EX1_302").unwrap();
    g.p[0].cast_history.push((x, "CORE_EX1_302", true));
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 3);
    for &y in &g.p[0].board[1..] {
        assert_eq!(
            g.e[y].extra().granted_rattles.as_slice(),
            [Effect::CastNamed("CORE_EX1_302")]
        );
    }
}
