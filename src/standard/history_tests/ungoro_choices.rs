use super::*;

#[test]
fn pack_class_discoveries_and_auto_cast() {
    for role in 0..11 {
        for c in ["UNG_854", "UNG_835", "UNG_088", "UNG_011", "UNG_937"] {
            let mut g = fixture(&[c]);
            g.p[0].role = role;
            if c == "UNG_937" {
                g.spawn(0, "UNG_201t", 0).unwrap();
            }
            play(&mut g, 1, 0);
            if c == "UNG_011" && !matches!(g.class_name(0), "hunter" | "mage") {
                assert!(g.wait.is_none());
                continue;
            }
            let opts = &g.wait.as_ref().unwrap().options;
            assert_eq!(opts.len(), 3);
            assert_eq!(g.view(1)[6], 0);
            let first = opts[0].0;
            let cost = book().faces[first].cost;
            for &(name, _) in opts {
                let f = &book().faces[name];
                assert!(f.neutral || book().card_roles[name] & (1 << role) != 0);
                match c {
                    "UNG_854" => assert!(f.kind == "minion" && f.cost >= 8),
                    "UNG_937" => assert!(book().pools["megafin"].contains(&name)),
                    _ => assert_eq!(f.kind, "spell"),
                }
            }
            if c == "UNG_088" {
                g.wait.as_mut().unwrap().options[0].0 = "UNG_923";
            }
            g.apply([5, 0, 0, 1]).unwrap();
            match c {
                "UNG_854" => assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == first)),
                "UNG_011" => assert_eq!(g.p[0].secrets.len(), 1),
                "UNG_088" => assert_eq!(g.p[0].armor, 5),
                "UNG_835" => assert_eq!(g.e[g.p[0].hero].hp, 30 - i64::from(cost)),
                _ => assert_eq!(g.e[g.p[0].hand[0]].name(), first),
            }
        }
    }
}
#[test]
fn pack_glimmerroot_original_deck_neutral_fallback_and_no_leak() {
    for neutral in [true, false] {
        let mut g = fixture(&["UNG_035"]);
        let real = if neutral {
            *book().pools["amalgam1"]
                .iter()
                .find(|&&c| book().faces[c].neutral)
                .unwrap()
        } else {
            book().pools[g.class_pool(1, "opponent_class").unwrap()][0]
        };
        g.p[1].original_deck = vec![real, real].into();
        g.p[1].deck.clear();
        play(&mut g, 1, 0);
        assert_eq!(g.view(1)[6], 0);
        let opts = &g.wait.as_ref().unwrap().options;
        assert_eq!(opts.len(), 3);
        assert!(opts
            .iter()
            .all(|&(c, _)| book().faces[c].neutral == neutral));
        let k = opts.iter().position(|&(c, _)| c == real).unwrap();
        let mut wrong = g.clone();
        wrong.apply([5, 0, 0, 1 << ((k + 1) % 3)]).unwrap();
        assert!(wrong.p[0].hand.is_empty());
        g.apply([5, 0, 0, 1 << k]).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), real);
    }
}
#[test]
fn pack_shadow_visions_is_one_copy_and_explore_replaces_deck() {
    let mut g = fixture(&["UNG_029", "UNG_922"]);
    let a = g.alloc("UNG_004").unwrap();
    let b = g.alloc("UNG_004").unwrap();
    let c = g.alloc("UNG_019").unwrap();
    g.p[0].deck = vec![a, b, c];
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options.len(), 1);
    g.apply([5, 0, 0, 1]).unwrap();
    assert!(g.wait.is_none());
    assert_eq!(g.p[0].deck, [a, b, c]);
    let copy = g.p[0].hand[1];
    assert!(copy != a && copy != b && g.e[copy].copied);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), 3);
    assert!(g.p[0].deck.iter().all(|&x| g.e[x].name() == "UNG_922t1"));
    g.draw(0);
    g.deaths().unwrap();
    play(&mut g, 2, 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
}

#[test]
fn pack_invocations_are_battlecries_not_spells() {
    for k in 0..4 {
        let mut g = fixture(&["UNG_211"]);
        g.p[0].previous_elementals = 1;
        g.spawn(0, "CORE_EX1_012", 0).unwrap();
        g.spawn(0, "UNG_963", 1).unwrap();
        let x = g.spawn(1, "UNG_071", 0).unwrap();
        g.e[g.p[0].hero].hp = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.wait.as_ref().unwrap().options.len(), 4);
        g.apply([5, 0, 0, 1 << k]).unwrap();
        match k {
            0 => assert_eq!(g.p[0].board.len(), 7),
            1 => assert_eq!(g.e[g.p[0].hero].hp, 22),
            2 => assert_eq!(g.e[g.p[1].hero].hp, 24),
            _ => assert_eq!(g.e[x].hp, 9),
        }
        assert!(g.p[0].hand.is_empty());
    }
    let mut g = fixture(&["UNG_211"]);
    play(&mut g, 1, 0);
    assert!(g.wait.is_none());
}
#[test]
fn pack_hand_history_and_fixed_providers() {
    let mut g = fixture(&["UNG_836"]);
    let x = g.p[0].hand[0];
    let a = g.e[x].atk;
    for n in [2, 4] {
        g.discard_hand_card(0, x);
        g.deaths().unwrap();
        assert_eq!(g.e[x].atk, a + n);
        assert_eq!(g.p[0].hand, [x]);
        assert!(!g.p[0].grave.contains(&x));
    }
    let mut g = fixture(&["UNG_963", "UNG_923"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert!(book().pools["moon_spell"].contains(&g.e[g.p[0].hand[0]].name()));
    let mut g = fixture(&["UNG_953", "UNG_004"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 10);
    let x = g.p[0].board[0];
    g.damage(x, 20);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), "UNG_004");
    let mut g = fixture(&["BOT_558", "UNG_923", "UNG_961"]);
    g.p[0].deck.clear();
    play(&mut g, 1, 0);
    play(&mut g, 2, 10);
    g.apply([5, 0, 0, 1]).unwrap();
    let x = g.p[0].board[0];
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 1);
    assert_eq!(g.e[g.p[0].deck[0]].name(), "UNG_961");
    let mut g = fixture(&["UNG_078", "UNG_846"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert!(g.e[g.p[0].hand[0]].atk >= 5);
    assert!(book().pools["mage_spells"].contains(&g.e[g.p[0].hand[1]].name()));
}
