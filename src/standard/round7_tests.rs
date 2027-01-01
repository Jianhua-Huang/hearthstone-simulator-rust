//! Round 7. Keep generated data on zone changes and reject stale transform recipients.
use super::reaction_tests::{fixture, play};
use super::*;

#[test]
fn round7_bones_redraw_preserves_only_the_generated_buff() {
    let mut g = fixture(&["TLC_252", "BE_566"]);
    g.p[0].deck.clear();
    g.spawn(0, "CS2_182", 0).unwrap();
    play(&mut g, 1, 10);
    let x = g.p[0].hand[1];
    assert_eq!(g.e[x].extra().stat_bonus, Some((4, 5)));
    g.e[x].discount = 2;
    g.e[x].spell_bonus = 3;
    play(&mut g, 1, 31);
    assert_eq!(g.draw(0), Some(x));
    assert_eq!((g.cost(0, x), g.e[x].spell_bonus), (1, 0));
    play(&mut g, 1, 11);
    let y = g.p[0].board[1];
    assert_eq!((g.e[y].atk, g.e[y].max), (7, 8));
}

#[test]
fn round7_shuffle_keeps_damage_summons_and_material() {
    let mut g = fixture(&["CATA_464t", "CAP_805t", "EDR_259e1", "TLC_841t"]);
    let xs = g.p[0].hand.clone();
    g.e[xs[0]].spell_base_value = Some(7);
    g.e[xs[1]].extra_mut().returns = vec!["CS2_231", "CS2_182"];
    for (x, name) in [(xs[2], "DS1_185"), (xs[3], "CS2_182")] {
        g.e[x].extra_mut().stored_material =
            Some(std::sync::Arc::new(Piece::new(book().face(name).unwrap())));
    }
    g.p[0].deck.clear();
    for &x in &xs {
        g.e[x].discount = 3;
        g.shuffle_hand_card(0, 0, x, true);
        assert_eq!(g.draw(0), Some(x));
        assert_eq!(g.e[x].discount, 0);
    }
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 23);
    play(&mut g, 1, 0);
    assert_eq!(
        g.p[0]
            .board
            .iter()
            .map(|&x| g.e[x].name())
            .collect::<Vec<_>>(),
        ["CS2_231", "CS2_182"]
    );
    assert_eq!(
        g.e[xs[2]].extra().stored_material.as_ref().unwrap().name(),
        "DS1_185"
    );
    play(&mut g, 2, 0);
    g.e[xs[3]].hp = 0;
    g.deaths().unwrap();
    g.flush().unwrap();
    assert_eq!(g.e[g.p[0].board[2]].name(), "CS2_182");
}

#[test]
fn round7_miner_uses_primary_rarity_and_only_destroys_the_top_card() {
    let b = book();
    for &name in b.assembled.keys() {
        assert_eq!(b.rarity(name), Ok(b.rarities[b.printing(name)]));
    }
    let mut g = fixture(&["TLC_109"]);
    let name = b.recipes[&("BE_255", "CORE_SW_072")][0];
    let x = g.alloc(name).unwrap();
    let y = g.alloc("CS2_231").unwrap();
    g.p[0].deck = vec![x, y];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [y]);
    assert!(g.p[0].grave.contains(&x));
    let opts = g.wait.as_ref().unwrap().options.clone();
    assert_eq!(opts.len(), 3);
    assert!(opts.iter().all(|(c, _)| b.rarities[c] == "common"));
    let before = (g.rng.clone(), g.training_view(0), g.training_view(1));
    assert!(g.apply([5, 0, 0, 8]).is_err());
    assert_eq!(
        before,
        (g.rng.clone(), g.training_view(0), g.training_view(1))
    );
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), opts[0].0);
    for names in [&b.crafted, &b.elise.faces, &b.trials.faces] {
        assert!(names.keys().all(|&c| b.rarity(c) == Ok("none")));
    }
    assert!(b.potion_faces.keys().all(|&c| b.rarity(c) == Ok("none")));
    assert_eq!(b.rarity("nonexistent_card"), Err(5));
}

#[test]
fn round7_wildclaw_only_transforms_a_surviving_entrant() {
    for lethal in [false, true] {
        let mut g = fixture(&["SCH_607"]);
        let id = g.p[0].hand[0];
        let target = g.spawn(0, "JAIL_421", 0).unwrap();
        g.spawn(1, "EDR_815", 0).unwrap();
        g.p[1].corpses = if lethal { 2 } else { 1 };
        let action = g
            .legal(0)
            .into_iter()
            .find(|a| a[0] == 2 && a[2] == 10)
            .unwrap();
        g.apply(action).unwrap();
        assert_eq!(g.e[target].name(), "JAIL_421");
        if lethal {
            assert_eq!(g.p[0].board, [target]);
            assert_eq!(g.p[1].corpses, 0);
            assert!(g.p[0].grave.contains(&id));
            assert_eq!(g.e[id].name(), "SCH_607");
            let rng = g.rng.clone();
            g.transform_from(id, "wave").unwrap();
            g.transform_into(id, "CS2_182").unwrap();
            assert_eq!(g.e[id].name(), "SCH_607");
            assert_eq!(rng, g.rng);
        } else {
            assert!(g.living(0, id));
            assert_eq!(g.e[id].name(), "JAIL_421");
        }
    }
}
