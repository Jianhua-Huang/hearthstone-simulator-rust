use super::*;
#[test]
fn discovery_keeps_the_exact_original_and_expires() {
    for later in [true, false] {
        let mut g = fixture(&["DED_002"]);
        let a = g.alloc("CS2_065").unwrap();
        let b = g.alloc("CS2_065").unwrap();
        let other = g.alloc("CS2_231").unwrap();
        g.p[0].deck = vec![a, b];
        play(&mut g, 1, 0);
        let original = g.wait.as_ref().unwrap().options[0].1;
        g.apply([5, 0, 0, 1]).unwrap();
        g.p[0].deck.insert(0, other);
        let copy = g.p[0].hand[0];
        assert_ne!(copy, original);
        if later {
            g.end().unwrap();
            g.end().unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.contains(&original), later);
        assert_eq!(g.p[0].hand.contains(&original), !later);
    }
}

#[test]
fn discovery_hound_uses_stats_without_breaking_shields() {
    let mut g = fixture(&["SCH_354"]);
    let x = g.spawn(1, "DMF_064", 0).unwrap();
    let y = g.spawn(1, "CS2_231", 1).unwrap();
    g.e[y].atk = 0;
    play(&mut g, 1, 0);
    let h = g.p[0].board[0];
    g.end().unwrap();
    assert_eq!((g.e[h].atk, g.e[h].hp), (11, 12));
    assert_eq!((g.e[x].atk, g.e[x].hp), (4, 4));
    assert!(g.e[x].has(SHIELD));
    assert!(!g.p[1].board.contains(&y));
}

#[test]
fn discovery_class_offers_and_overload_count() {
    for (c, prefix) in [("TTN_317", "old_lightning"), ("WW_818", "old_cactus")] {
        for side in 0..11 {
            let mut g = fixture(&[c]);
            g.p[0].role = side;
            play(&mut g, 1, 0);
            let pool = &book().pools[format!("{prefix}{}", side + 1).as_str()];
            let options = &g.wait.as_ref().unwrap().options;
            assert_eq!(options.len(), pool.len().min(3));
            assert!(options.iter().all(|(name, _)| pool.contains(name)));
            g.apply([5, 0, 0, 1]).unwrap();
            if c == "WW_818" {
                let x = g.p[0].board[0];
                // A discovered Pyromancer is already in play at SpellPlayed.
                let hp = if g.e[x].name() == "CORE_NEW1_020" {
                    1
                } else {
                    2
                };
                assert_eq!(
                    (g.e[x].atk, g.e[x].hp, g.e[x].max),
                    (1, hp, 2),
                    "{} class {}",
                    g.e[x].name(),
                    side
                );
                assert_eq!(g.e[x].name(), g.e[g.p[0].hand[0]].name());
            }
        }
    }
    let mut g = fixture(&["TTN_317"]);
    g.p[0].role = 1;
    let pool = &book().pools["old_lightning2"];
    let n = pool.iter().position(|&c| c == "CORE_EX1_238").unwrap();
    let seed = (0..200)
        .find(|&s| Random::new(s).below(pool.len()) == n)
        .unwrap();
    g.rng = Random::new(seed);
    play(&mut g, 1, 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), "CORE_EX1_238");
    play(&mut g, 1, 2);
    assert!(g.wait.is_some());
    g.apply([5, 0, 0, 1]).unwrap();
    assert!(g.p[0].follow.is_empty());
    let mut g = fixture(&["SCH_615", "SW_035"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert!(g
        .wait
        .as_ref()
        .unwrap()
        .options
        .iter()
        .all(|(c, _)| book().faces[c].cost == 2));
}

#[test]
fn deck_reward_keeps_the_selected_entity_and_copies_only_with_spell_damage() {
    for (name, quiver) in [("RLK_817", true), ("TOY_851", false)] {
        let mut g = fixture(&[name]);
        g.spawn(0, "CORE_EX1_012", 0).unwrap();
        let a = g.alloc("CORE_CS2_023").unwrap();
        let b = g.alloc("CORE_CS2_023").unwrap();
        g.p[0].deck = vec![a, b];
        play(&mut g, 1, 0);
        let selected = g.wait.as_ref().unwrap().options[0].1;
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].hand[0], selected);
        assert_eq!(g.e[selected].spell_bonus, i32::from(quiver));
        assert_eq!(g.p[0].hand.len(), if quiver { 1 } else { 2 });
        if !quiver {
            let x = g.p[0].hand[1];
            assert!(x != a && x != b && g.e[x].copied);
        }
        assert_eq!(g.p[0].deck, if selected == a { [b] } else { [a] });
    }
}
