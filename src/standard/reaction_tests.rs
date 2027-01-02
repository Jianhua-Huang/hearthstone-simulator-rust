use super::tests::game;
use super::*;

pub(super) fn fixture(hand: &[Name]) -> Duel {
    let mut g = game();
    g.p[0].hand.clear();
    g.p[0].mana = 10;
    for &c in hand {
        g.gain(0, c).unwrap();
    }
    g
}
fn recipe(a: Name, b: Name, k: usize) -> Name {
    book().recipes[&(a, b)][k]
}
fn events(g: &Duel) -> Vec<i64> {
    g.events.iter().map(|e| e[0]).collect()
}
pub(super) fn play(g: &mut Duel, slot: i32, target: i32) {
    let id = g.p[0].hand[slot as usize - 1];
    let pos = if g.e[id].f.kind == "minion" {
        g.p[0].board.len() as i32
    } else {
        -1
    };
    let action = [2, slot, target, pos];
    assert!(g.legal(0).contains(&action), "{action:?}");
    g.apply(action).unwrap()
}

#[test]
fn repeated_merchant_discounts_only_its_last_delivered_mask() {
    for fillers in [0, 8] {
        let mut g = fixture(&["GAME_005", "DINO_427"]);
        for _ in 0..fillers {
            g.gain(0, "CS2_065").unwrap();
        }
        let merchant = g.p[0].hand[1];
        g.e[merchant].double_cry = true;
        play(&mut g, 1, 0);
        // With one free space, the last generated mask burns and the
        // first one must not receive its discount instead.
        if fillers == 8 {
            g.gain(0, "CS2_065").unwrap();
        }
        play(&mut g, 1, 0);
        let masks: Vec<_> = g.p[0]
            .hand
            .iter()
            .filter(|&&x| g.e[x].name().starts_with("DINO_4"))
            .map(|&x| g.e[x].discount)
            .collect();
        assert_eq!(masks, if fillers == 0 { vec![0, 2] } else { vec![0] });
    }
}

#[test]
fn guard_prefix_checks_the_revealed_physical_spell_only() {
    let gate = recipe("JAIL_379", "CATA_999", 1);
    for (discount, damage) in [(0, 4), (1, 0)] {
        let mut g = fixture(&[gate]);
        let x = g.alloc("BE_222").unwrap();
        g.e[x].discount = discount;
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [x]);
        assert_eq!(g.e[g.p[1].hero].hp, 30 - damage);
    }
    let mut g = fixture(&[recipe("JAIL_379", "CATA_999", 0)]);
    let target = g.spawn(1, "Core_CS2_200", 0).unwrap();
    g.buff(target, 0, 6);
    let hp = g.e[target].hp;
    g.p[0].deck.clear();
    play(&mut g, 1, 0);
    assert_eq!(g.e[target].hp, hp);
    g.end().unwrap();
    assert_eq!(g.e[target].hp, hp - 5);
    assert_eq!(g.e[g.p[1].hero].hp, 30);
}

#[test]
fn assembled_colossal_limbs_belong_to_prefix_not_stats() {
    let mut g = fixture(&[recipe("CATA_488", "EDR_464", 1)]);
    play(&mut g, 1, 0);
    let ids = g.p[0].board.clone();
    assert_eq!(ids.len(), 3);
    assert_eq!(g.e[ids[0]].name(), "CATA_488t");
    assert_eq!(g.e[ids[2]].name(), "CATA_488t2");
    assert_eq!(g.p[0].repeat_plays, 0);
    g.end().unwrap();
    assert_eq!(g.p[0].repeat_plays, 3);
    assert_eq!(g.e[ids[0]].hp, 5);
    assert!(g.p[0].hand.is_empty());
    let mut g = fixture(&[recipe("CATA_488", "EDR_464", 0)]);
    let x = g.spawn(0, "CATA_488t", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 2);
    assert_eq!(g.e[x].hp, 2);
    let spell = g.p[0].hand[0];
    assert!(book().pools["plume"].contains(&g.e[spell].name()));
    assert_eq!(g.e[spell].discount, 3);
}

#[test]
fn assembled_architect_grants_repeat_to_one_card_and_preserves_failed_choices() {
    let name = recipe("JAIL_123", "CORE_KAR_061", 0);
    let mut g = fixture(&[name]);
    play(&mut g, 1, 0);
    let options = g.wait.as_ref().unwrap().options.clone();
    assert_eq!(options.len(), 3);
    for (n, &(card, _)) in options.iter().enumerate() {
        assert!(book().pools["architect1"].contains(&card));
        let mut branch = g.clone();
        let action = [5, 0, 0, 1 << n];
        if !book().faces[card].card.playable() {
            assert_eq!(branch.apply(action), Err(5));
            assert_eq!(branch.wait.unwrap().options, options);
            assert_eq!(branch.rng, g.rng);
            continue;
        }
        branch.apply(action).unwrap();
        let chosen = branch.p[0].hand[0];
        let other = branch.gain(0, card).unwrap();
        assert!(branch.e[chosen].repeat_on_play);
        assert!(!branch.e[other].repeat_on_play);
    }
}

#[test]
fn assembled_librarian_retains_draw_and_spellcaster_checks_damage() {
    let mut g = fixture(&["CS2_008"]);
    let h = g.p[1].hero;
    let spellcaster = recipe("CATA_483", "CATA_999", 1);
    g.gain(0, spellcaster).unwrap();
    play(&mut g, 2, 0);
    assert_eq!(g.e[h].hp, 30);
    play(&mut g, 1, 2);
    assert_eq!(g.e[h].hp, 28);
    g.gain(0, spellcaster).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.e[h].hp, 24);
    let mut g = fixture(&[]);
    let librarian = recipe("TLC_226", "CATA_999", 1);
    let x = g.gain(0, librarian).unwrap();
    let spell = g.alloc("GAME_005").unwrap();
    g.p[0].deck = vec![spell];
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].hero].hp, 30);
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand, [spell]);
}

#[test]
fn assembled_copy_deathrattle_preserves_the_original_slot() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, "CORE_EX1_012", 0).unwrap();
    let copy = recipe("TLC_226", "BE_861", 0);
    let x = g.spawn(0, copy, 1).unwrap();
    let b = g.spawn(0, "CORE_EX1_012", 2).unwrap();
    g.buff(x, 2, 3);
    let expected = (g.e[x].atk, g.e[x].max);
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let reborn = g.p[0].board[1];
    let y = g.p[0].board[2];
    assert_ne!(x, y);
    assert_eq!(g.p[0].board, [a, reborn, y, b]);
    assert_eq!((g.e[reborn].name(), g.e[reborn].hp), (copy, 1));
    assert!(!g.e[reborn].has(REBORN));
    assert!(g.e[y].has(REBORN));
    assert_eq!(g.e[y].name(), copy);
    assert_eq!((g.e[y].atk, g.e[y].hp), expected);
    assert!(g.p[0].grave.contains(&x));
}

#[test]
fn assembled_draw_rewards_use_each_original_non_minion() {
    let mut g = fixture(&[]);
    let name = recipe("BE_270", "CATA_999", 1);
    for (deck, damage) in [
        (["GAME_005", "CORE_EX1_012"], 4),
        (["GAME_005", "CS2_008"], 8),
    ] {
        let mut branch = g.clone();
        branch.gain(0, name).unwrap();
        branch.p[0].deck = deck.map(|c| branch.alloc(c).unwrap()).to_vec();
        play(&mut branch, 1, 0);
        assert_eq!(branch.e[branch.p[1].hero].hp, 30 - damage);
        assert_eq!(branch.p[0].hand.len(), 2);
    }
    let opposite = recipe("BE_270", "CATA_999", 0);
    g.gain(0, opposite).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 1);
    g.end().unwrap();
    assert_eq!(g.e[g.p[0].board[1]].name(), "CS2_033");
}

#[test]
fn assembled_spell_damage_once_per_turn_per_carrier() {
    let mut g = fixture(&["CS2_008", "CS2_008"]);
    let name = recipe("CATA_487", "TLC_225", 1);
    g.spawn(0, name, 0).unwrap();
    g.spawn(0, name, 1).unwrap();
    play(&mut g, 1, 2);
    play(&mut g, 1, 2);
    assert_eq!(g.p[0].board.len(), 4);
    assert!(g.p[0].board[2..]
        .iter()
        .all(|&x| g.e[x].name() == "TLC_249"));
    g.apply([1, 0, 0, 0]).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    g.gain(0, "CS2_008").unwrap();
    play(&mut g, 2, 2);
    assert_eq!(g.p[0].board.len(), 6);
}

#[test]
fn shatter_preserves_left_discount() {
    let mut g = fixture(&["CATA_479", "GAME_005"]);
    let root = g.p[0].hand[0];
    g.e[root].discount = 2;
    g.settle_fragments().unwrap();
    let [a, b] = [g.p[0].hand[0], g.p[0].hand[2]];
    assert_eq!((g.cost(0, a), g.cost(0, b)), (2, 2));
    g.e[b].discount = 3;
    g.p[0].hand.swap(0, 2);
    play(&mut g, 2, 0);
    let whole = g.p[0].hand[0];
    assert_eq!(g.e[whole].name(), "CATA_479");
    assert_eq!(g.cost(0, whole), 2);
    assert_eq!(
        g.p[0]
            .grave
            .iter()
            .filter(|&&x| [root, a, b].contains(&x))
            .count(),
        3
    );
}

#[test]
fn bribe_binds_both_only_to_its_recipient_and_rejects_an_invalid_offer() {
    let mut g = fixture(&["JAIL_861"]);
    let source = g.p[0].hand[0];
    play(&mut g, 1, 0);
    for &name in &book().pools["bribe"] {
        let mut probe = g.clone();
        probe.names(Choice::Bribe, source, vec![name]);
        probe.apply([5, 0, 0, 1]).unwrap();
        let friendly = &probe.e[*probe.p[0].hand.last().unwrap()];
        let opposing = &probe.e[*probe.p[1].hand.last().unwrap()];
        assert_eq!((friendly.name(), opposing.name()), (name, name));
        assert!(friendly.both_choices && friendly.combined_branch().is_some());
        assert!(!opposing.both_choices);
    }
    // Deliberately inject a non-Choose One face for the rollback path.
    g.names(Choice::Bribe, source, vec!["CS2_065"]);
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply([5, 0, 0, 1]), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone()
        )
    );
}

#[test]
fn completed_play_includes_neutral_self_but_excludes_other_self() {
    for (a, hp) in [("BE_008", 26), ("BE_701", 30)] {
        let mut g = fixture(&[]);
        let c = recipe(a, "CATA_999", 1);
        g.gain(0, c).unwrap();
        play(&mut g, 1, 0);
        let enemy = g.p[1].hero;
        assert_eq!(g.e[enemy].hp, hp);
        g.spawn(0, "CATA_561t", 1).unwrap();
        assert_eq!(g.e[enemy].hp, hp);
        g.gain(0, "CORE_EX1_012").unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[enemy].hp, hp - 4);
        assert_eq!(events(&g), [0, 1, 2, 9, 6]);
    }
}

#[test]
fn spell_start_target_origin_and_enemy_death() {
    let mut g = fixture(&["TIME_218"]);
    g.spawn(0, recipe("CATA_476", "JAIL_718", 0), 0).unwrap();
    g.spawn(0, recipe("END_026", "CATA_999", 1), 1).unwrap();
    g.spawn(0, recipe("BE_996", "CATA_999", 1), 2).unwrap();
    g.spawn(1, "CATA_561t", 0).unwrap();
    play(&mut g, 1, 20);
    assert_eq!(events(&g), [0, 1, 2, 6, 7, 6, 6, 9]);
    assert_eq!(g.e[g.p[1].hero].hp, 22);
    assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), "CATA_476t");
}

#[test]
fn fatal_damage_is_captured_before_deathrattles() {
    let mut g = fixture(&["DREAM_02"]);
    g.spawn(0, recipe("CORE_EX1_007", "CATA_999", 1), 0)
        .unwrap();
    g.spawn(1, "CORE_EX1_012", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(events(&g), [0, 1, 6, 6, 6, 6, 7, 7, 6, 5, 9]);
    assert_eq!(g.e[g.p[1].hero].hp, 21);
}

#[test]
fn choice_defers_minion_play_and_power_until_completion() {
    let mut g = fixture(&[]);
    g.spawn(0, recipe("BE_701", "CATA_999", 1), 0).unwrap();
    g.gain(0, recipe("FIR_927", "CATA_999", 1)).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(events(&g), [0, 1, 2, 3]);
    g.wait.as_mut().unwrap().options[0] = ("CATA_308", 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(events(&g), [4, 6, 9, 6]);
    assert_eq!(g.e[g.p[1].hero].hp, 22);

    let mut g = fixture(&[]);
    g.spawn(0, recipe("EDR_470", "TLC_225", 1), 0).unwrap();
    g.install(0, "EDR_449p").unwrap();
    g.apply([3, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].board.len(), 1);
    g.wait.as_mut().unwrap().options[0] = ("CATA_308", 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(events(&g), [4, 2]);
    assert_eq!(g.e[g.p[0].board[1]].name(), "TLC_249");
}

#[test]
fn declared_and_adjacent_attack_windows() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, recipe("CATA_999", "CS3_025", 0), 0).unwrap();
    g.spawn(0, recipe("CATA_999", "CORE_CATA_004", 0), 1)
        .unwrap();
    g.spawn(0, recipe("CATA_999", "CORE_CATA_004", 0), 2)
        .unwrap();
    let enemy = g.p[1].hero;
    g.fight(0, a, enemy).unwrap();
    assert_eq!(g.e[enemy].hp, 18);
}

#[test]
fn hand_entries_and_held_nature_track_individual_entities() {
    let mut g = fixture(&["CATA_561"]);
    let c = recipe("TIME_213", "TLC_225", 1);
    let first = g.gain(0, c).unwrap();
    g.spawn(0, recipe("BE_997", "TLC_225", 1), 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 4);
    let late = g.gain(0, c).unwrap();
    assert_eq!((g.e[first].progress, g.e[late].progress), (1, 0));
}

#[test]
fn survival_and_draw_group_conditions() {
    for (target, n) in [("CATA_561t", 1), ("CORE_NEW1_021", 2)] {
        let mut g = fixture(&[]);
        g.gain(0, recipe("BE_994", "CATA_476", 1)).unwrap();
        g.spawn(1, target, 0).unwrap();
        play(&mut g, 1, 20);
        assert_eq!(g.p[0].board.len(), n);
    }
    for (second, hp) in [("CORE_EX1_012", 26), ("TIME_218", 30)] {
        let mut g = fixture(&[]);
        g.gain(0, recipe("CATA_999", "JAIL_462", 0)).unwrap();
        g.p[0].deck = vec![g.alloc("CORE_EX1_012").unwrap(), g.alloc(second).unwrap()];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        assert_eq!(g.e[g.p[1].hero].hp, hp);
    }
}

#[test]
fn devourer_multi_target_and_late_summon_failure_preserve_the_offer() {
    let mut g = fixture(&["BE_781t4"]);
    for _ in 0..7 {
        g.spawn(1, "CS2_065", usize::MAX).unwrap();
    }
    play(&mut g, 1, 0);
    let legal = g.legal(0);
    assert_eq!(legal.len(), 36); // 35 distinct triples plus concede
    assert_eq!(g.view(1)[6], 0);
    for mask in [0, 3, 15, 131] {
        assert_eq!(g.apply([5, 0, 0, mask]), Err(3));
        assert_eq!(g.legal(0), legal);
    }
    let old = g.p[1].board.clone();
    g.apply([5, 0, 0, 0b1001001]).unwrap();
    assert_eq!(g.p[1].board, [old[1], old[2], old[4], old[5]]);

    let pool = &book().pools["cycle3"];
    let seed = (0..10000).find(|&seed| {
        let mut rng = Random::new(seed);
        let mut pick = || book().faces[pool[rng.below(pool.len())]].card.play;
        pick() != Effect::Missing && pick() == Effect::Missing
    });
    // Once the whole summon pool is supported, use a missing post-choice draw.
    let mut g = fixture(&[if seed.is_some() {
        "BE_781t12"
    } else {
        "BE_781t11"
    }]);
    if let Some(seed) = seed {
        g.rng = Random::new(seed);
    } else {
        g.p[0].deck = vec![g.alloc(tests::unsupported_minion()).unwrap()];
    }
    g.spawn(1, "CS2_065", 0).unwrap();
    play(&mut g, 1, 0);
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply([5, 0, 0, 1]), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone()
        )
    );
}

#[test]
fn extra_power_cost_and_status_are_independent_of_the_primary() {
    let mut g = fixture(&["JAIL_446"]);
    g.p[0].corpses = 2;
    play(&mut g, 1, 0);
    let primary = g.p[0].power;
    let extra = g.p[0].extra_power.unwrap();
    let use_extra = [3, 1, 10, 0];
    assert!(!g.legal(0).contains(&use_extra));
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.events.clone(),
        g.rng.clone(),
    );
    assert_eq!(g.apply(use_extra), Err(3));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.events.clone(),
            g.rng.clone()
        )
    );
    g.gain_corpse(0);
    assert!(g.legal(0).contains(&use_extra));
    let mana = g.p[0].mana;
    g.apply(use_extra).unwrap();
    assert_eq!((g.p[0].mana, g.p[0].corpses), (mana, 0));
    assert_eq!((g.e[primary].used, g.e[extra].used), (0, 1));
    g.p[0].corpses = 3;
    assert!(!g.legal(0).contains(&use_extra));
    assert!(g.legal(0).contains(&[3, 0, 1, 0]));
}

#[test]
fn hero_rescue_resolves_both_sides_before_checking_the_winner() {
    for (left, right, winner) in [(7, 11, 0), (7, 0, 1), (0, 11, 2), (0, 0, 3)] {
        let mut g = fixture(&[]);
        for (i, corpses) in [left, right].into_iter().enumerate() {
            g.p[i].corpses = corpses;
            g.p[i].eternal_lives = 1;
            g.e[g.p[i].hero].hp = 1;
            g.damage(g.p[i].hero, 1);
        }
        g.deaths().unwrap();
        g.check_end();
        assert_eq!(g.winner, winner);
        for (i, hp) in [left, right].into_iter().enumerate() {
            let p = &g.p[i];
            assert_eq!(
                (p.corpses, p.eternal_lives, g.e[p.hero].hp),
                (0, 0, i64::from(hp))
            );
            assert_eq!(p.hero_healed_turn, 0);
        }
    }
}

#[test]
fn aessina_counts_only_friendly_death_records_even_after_corpses_are_spent() {
    for n in [19, 20, 21] {
        let mut g = fixture(&["EDR_430"]);
        let victim = &book().faces["CS2_065"];
        g.p[0].deaths = vec![victim; n];
        g.p[1].deaths = vec![victim; 20];
        g.p[0].corpses = if n == 19 { 29 } else { 0 };
        let enemy = g.p[1].hero;
        let hp = g.e[enemy].hp;
        play(&mut g, 1, 0);
        assert_eq!(hp - g.e[enemy].hp, if n >= 20 { 20 } else { 0 });
    }
}

#[test]
fn corpse_discovery_rejects_the_entire_delivery_and_restores_payment() {
    for (card, seed, slot) in [("JAIL_451", 1, 2), ("TLC_434", 2, 0)] {
        let mut g = fixture(&[card]);
        g.p[0].corpses = 5;
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        let menu = g.wait.as_ref().unwrap().options.clone();
        // Keep-all can fail on the unchosen second card. Keep the failure
        // injectable after the corresponding printed cards are migrated.
        let rejected = if card == "TLC_434" { 1 } else { slot };
        if book().face(menu[rejected].0).unwrap().card.playable() {
            g.wait.as_mut().unwrap().options[rejected] = (tests::unsupported_minion(), 0);
        }
        let snapshot = (
            g.view(0),
            g.view(1),
            g.audit(),
            g.rng.clone(),
            g.events.clone(),
        );
        assert_eq!(g.apply([5, 0, 0, 1 << slot]), Err(5));
        assert_eq!(g.p[0].corpses, 5);
        assert!(g.p[0].hand.is_empty() && g.p[0].board.is_empty());
        assert_eq!(
            snapshot,
            (
                g.view(0),
                g.view(1),
                g.audit(),
                g.rng.clone(),
                g.events.clone()
            )
        );
    }
}

#[test]
fn frost_discoveries_have_distinct_source_exclusions() {
    let map = &book().pools["cavern_map"];
    let strike = &book().pools["rune_frost"];
    assert_eq!((map.len(), strike.len()), (18, 18));
    assert!(map.contains(&"RLK_025") && !map.contains(&"TLC_435"));
    assert!(strike.contains(&"TLC_435") && !strike.contains(&"RLK_025"));
    assert!(map
        .iter()
        .chain(strike)
        .all(|&c| book().faces[c].card.playable()));
}

#[test]
fn paid_discovery_retains_payment_on_rejected_choice_and_repeat() {
    let mut g = fixture(&["CORE_RLK_066"]);
    g.p[0].corpses = 2;
    let source = g.p[0].hand[0];
    g.e[source].double_cry = true;
    g.rng = Random::new(1);
    play(&mut g, 1, 0);
    let menu = g.wait.as_ref().unwrap().options.clone();
    assert_eq!(g.p[0].corpses, 1);
    assert_eq!(menu[0].0, "CATA_156");
    let mut rejected = g.clone();
    // Keep the original menu when a real candidate is still missing.
    if book().face(menu[1].0).unwrap().card.playable() {
        rejected.wait.as_mut().unwrap().options[1] = (tests::unsupported_minion(), 0);
    }
    let snapshot = (
        rejected.audit(),
        rejected.view(0),
        rejected.view(1),
        rejected.rng.clone(),
        rejected.events.clone(),
    );
    assert_eq!(rejected.apply([5, 0, 0, 2]), Err(5));
    assert_eq!(
        snapshot,
        (
            rejected.audit(),
            rejected.view(0),
            rejected.view(1),
            rejected.rng.clone(),
            rejected.events.clone()
        )
    );
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.p[0].corpses, 0);
    assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
    assert_eq!(g.p[0].hand.len(), 1);
    let mut one = fixture(&["CORE_RLK_066"]);
    one.p[0].corpses = 1;
    one.e[one.p[0].hand[0]].double_cry = true;
    one.rng = Random::new(1);
    play(&mut one, 1, 0);
    one.apply([5, 0, 0, 1]).unwrap();
    assert!(one.wait.is_none());
    assert_eq!(one.p[0].corpses, 0);
    assert_eq!(one.p[0].hand.len(), 1);
}

#[test]
fn other_class_options_keep_identity_across_rejected_selection() {
    for (role, seed, primary, donors) in [
        (0, 2, "BE_900", ["BE_701", "BE_734"]),
        (1, 8, "CORE_KAR_069", ["CORE_NEW1_021", "CORE_SCH_713"]),
    ] {
        let mut g = fixture(&["GAME_005", "BE_702"]);
        g.p[0].role = role;
        play(&mut g, 1, 0);
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        let options: Vec<_> = donors
            .iter()
            .flat_map(|&b| {
                book().recipes[&(primary, b)]
                    .iter()
                    .copied()
                    .map(|name| (name, 0))
            })
            .collect();
        assert_eq!(g.wait.as_ref().unwrap().options, options);
        assert_eq!(g.view(1)[6], 0);
        let before = (
            g.audit(),
            g.view(0),
            g.view(1),
            g.events.clone(),
            g.rng.clone(),
        );
        let mut valid = 0;
        for (k, &(name, _)) in options.iter().enumerate() {
            let action = [5, 0, 0, 1 << k];
            assert!(g.legal(0).contains(&action));
            if book().face(name).unwrap().card.playable() {
                let mut branch = g.clone();
                branch.apply(action).unwrap();
                assert_eq!(branch.e[branch.p[0].hand[0]].name(), name);
                valid += 1;
            } else {
                assert_eq!(g.apply(action), Err(5));
                assert_eq!(g.wait.as_ref().unwrap().options, options);
                assert_eq!(
                    before,
                    (
                        g.audit(),
                        g.view(0),
                        g.view(1),
                        g.events.clone(),
                        g.rng.clone()
                    )
                );
            }
        }
        assert!(valid > 0);
    }
}

#[test]
fn smoke_every_offered_recipe() {
    // One frozen initial position. No resampling or retrying a failed choice.
    let base = fixture(&[]);
    let mut ok = 0;
    let mut choice = 0;
    let mut blocked = std::collections::BTreeMap::new();
    let mut unhandled_hand = 0;
    let mut unhandled_body = std::collections::BTreeMap::new();
    let mut dependencies = std::collections::BTreeMap::new();
    let mut missing = 0;
    let preset = tests::preset_recipes(book());
    let mut preset_ok = 0;
    let mut rock_ragers = 0;
    let mut caravans = 0;

    for &name in book().assembled.keys() {
        let mut g = base.clone();
        let source = g.gain(0, name).unwrap();
        if !g.e[source].f.card.playable() {
            let before = (g.audit(), g.rng.clone());
            assert_eq!(g.apply([2, 1, 0, 0]), Err(5));
            assert_eq!(before, (g.audit(), g.rng.clone()));
            assert!(!preset.contains(name), "{name}");
            missing += 1;
            continue;
        }
        let mut action = [2, 1, 0, 0];
        for step in 0..10 {
            assert!(g.legal(g.actor()).contains(&action), "{name} {action:?}");
            let before = (
                g.audit(),
                g.view(0),
                g.view(1),
                g.events.clone(),
                g.rng.clone(),
            );
            match g.apply(action) {
                Ok(()) if g.wait.is_none() => {
                    assert!(g.reactions.is_empty());
                    assert_eq!(g.defer_deaths, 0);
                    ok += 1;
                    caravans += usize::from(g.e.iter().any(|e| e.name() == "BAR_871"));
                    if book().assembled[name].fragment_ids().1 == "TIME_444"
                        && g.p[0].hand.iter().any(|&x| g.e[x].name() == "DMF_111")
                    {
                        rock_ragers += 1;
                    }
                    preset_ok += usize::from(preset.contains(name));
                    break;
                }
                Ok(()) => {
                    if step == 0 {
                        choice += 1;
                    }
                    action = [5, 0, 0, 1];
                }
                Err(5) => {
                    assert_eq!(
                        before,
                        (
                            g.audit(),
                            g.view(0),
                            g.view(1),
                            g.events.clone(),
                            g.rng.clone()
                        )
                    );
                    // Diagnose the rejected attempt on a throwaway copy with the same RNG.
                    let mut probe = g.clone();
                    assert_eq!(probe.advance(action), Err(5));
                    let reason = probe.failure.site.unwrap_or(("resolution", "-"));
                    *dependencies.entry(reason).or_insert(0usize) += 1;
                    if reason.0 == "hand" {
                        unhandled_hand += 1;
                    } else {
                        *unhandled_body
                            .entry(format!(
                                "{:?}",
                                if g.e[source].f.card.play == Effect::None {
                                    g.e[source]
                                        .f
                                        .card
                                        .trigger
                                        .map(|(_, body)| body)
                                        .unwrap_or_default()
                                } else {
                                    g.e[source].f.card.play
                                }
                            ))
                            .or_insert(0usize) += 1;
                    }
                    *blocked.entry(step).or_insert(0) += 1;
                    break;
                }
                Err(code) => panic!("recipe {name}: {code}"),
            }
        }
    }
    println!("one play per recipe: {ok} settled; {choice} opened choices; rejected {blocked:?}");
    println!("unsupported hand {unhandled_hand}, body {unhandled_body:?}");
    println!("unsupported recipe bodies: {missing}");
    assert!(preset_ok + 1 >= preset.len());
    assert!(ok - preset_ok >= 6568, "lost an extended assembly effect");
    println!(
        "preset settled {preset_ok}/{}; extended settled {}",
        preset.len(),
        ok - preset_ok
    );
    // Keep the frozen past-minion ticket. It must resolve with its original roll.
    assert_eq!(rock_ragers, 8);
    assert_eq!(missing, 0);
    assert_eq!(caravans, 1);
    assert!(dependencies.is_empty(), "{dependencies:?}");
    assert_eq!(
        ok + missing + dependencies.values().sum::<usize>(),
        book().assembled.len()
    );
    for ((kind, name), count) in dependencies {
        println!("recipe dependency {kind} {name} {count}");
    }
    assert_eq!(
        ok + missing + blocked.values().sum::<usize>(),
        book().assembled.len()
    );
}

#[test]
fn turn_choice_preserves_seat_remaining_listeners_and_draw() {
    let mut g = fixture(&[]);
    let source = g.spawn(0, recipe("BE_999", "BE_204", 1), 0).unwrap();
    g.spawn(1, "CORE_NEW1_021", 0).unwrap();
    let before = g.p[1].deck.len();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!((g.active, g.actor()), (1, 0));
    assert!(g.p[0].grave.contains(&source));
    assert_eq!(g.p[1].deck.len(), before);
    assert_eq!((g.view(0)[6], g.view(1)[6]), (4, 0));
    assert_eq!(events(&g), [11, 10, 7, 7, 3]);
    let mut fork = g.clone();
    fork.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(events(&fork), [4, 2, 2, 5]);
    assert_eq!(fork.actor(), 1);
    assert_eq!(fork.p[1].deck.len(), before - 1);
    assert!(g.wait.is_some() && g.p[0].board.is_empty());
}

#[test]
fn death_choice_resumes_reborn_then_opponents_play() {
    let mut g = fixture(&["DREAM_02"]);
    let name = recipe("BE_861", "BE_204", 1);
    g.spawn(1, name, 0).unwrap();
    play(&mut g, 1, 0);
    assert!(g.p[1].board.is_empty());
    assert_eq!(g.actor(), 1);
    assert_eq!(events(&g).last(), Some(&3));
    g.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(events(&g), [4, 2, 2, 2, 8, 9]);
    assert_eq!(g.events.last().unwrap()[1], 1);
    let child = g.p[1].board[0];
    assert_eq!(g.e[child].name(), name);
    assert_eq!(g.e[child].hp, 1);
    assert!(!g.e[child].has(REBORN));
}

#[test]
fn declared_attack_waits_for_choice_before_damage() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, recipe("CS3_025", "BE_204", 1), 0).unwrap();
    let t = g.spawn(1, "CORE_NEW1_021", 0).unwrap();
    g.apply([4, 10, 20, 0]).unwrap();
    assert_eq!(g.e[t].hp, 7);
    g.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(g.e[t].hp, 7 - g.e[a].atk);
    assert_eq!(g.e[a].attacks, 1);
}

#[test]
fn spell_finish_choice_then_card_played_choice() {
    let mut g = fixture(&["GAME_005"]);
    g.spawn(0, recipe("TIME_013", "BE_204", 1), 0).unwrap();
    g.spawn(0, recipe("TLC_256", "TIME_013", 1), 1).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(events(&g), [0, 1, 3]);
    g.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(events(&g), [4, 2, 2, 9, 3]);
    assert_eq!(g.wait.as_ref().unwrap().options.len(), 2);
    g.wait.as_mut().unwrap().options[0] = ("CATA_308", 0);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(events(&g), [4]);
    assert!(g.wait.is_none());
}

#[test]
fn repeat_consumes_matching_policies_but_pays_once() {
    let mut g = fixture(&["EDR_464", "CORE_EX1_238", "WW_001t"]);
    g.spawn(0, "CORE_NEW1_020", 0).unwrap();
    g.spawn(1, "CATA_561t", 0).unwrap();
    play(&mut g, 1, 0);
    g.p[0].repeat_school = [true; 7];
    play(&mut g, 1, 20);
    assert_eq!(events(&g), [0, 1, 20, 6, 20, 6, 7, 9, 6, 6]);
    assert_eq!((g.p[0].mana, g.p[0].owed, g.p[0].repeat_plays), (2, 2, 2));
    assert_eq!(g.p[0].repeat_school.iter().filter(|&&x| x).count(), 6);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 24);
}

#[test]
fn top_deck_uses_physical_cards_without_battlecry_or_payment() {
    let mut g = fixture(&[]);
    g.spawn(0, "EDR_031", 0).unwrap();
    let ids = ["CORE_CFM_790", "CATA_561", "BE_349"].map(|c| g.alloc(c).unwrap());
    g.p[0].deck = ids.to_vec();
    g.apply([1, 0, 0, 0]).unwrap();
    assert!(g.p[0].deck.is_empty());
    assert_eq!(g.p[0].board[1], ids[0]);
    assert!(g.p[0].grave.contains(&ids[1]));
    assert_eq!(g.p[0].weapon, ids[2]);
    assert_eq!(events(&g), [11, 2, 13, 2, 16, 10, 5]);
}

#[test]
fn board_full_single_pool_summon_does_not_advance_rng() {
    let mut g = fixture(&[]);
    for _ in 0..6 {
        g.spawn(0, "CATA_561t", 0).unwrap();
    }
    g.gain(0, recipe("CORE_KAR_061", "CORE_GVG_114", 1))
        .unwrap();
    let rng = g.rng.clone();
    play(&mut g, 1, 0);
    assert_eq!(g.rng, rng);
    assert_eq!(g.p[0].board.len(), 7);
}

#[test]
fn adjacent_death_uses_original_neighbors_not_shifted_board() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, "CATA_561t", 0).unwrap();
    let b = g.spawn(0, "CATA_561t", 1).unwrap();
    let guard = g.spawn(0, "BE_151", 2).unwrap();
    let d = g.spawn(0, "CATA_561t", 3).unwrap();
    g.e[b].hp = 0;
    g.e[guard].hp = 0;
    g.deaths().unwrap();
    assert_eq!((g.e[a].atk, g.e[d].atk), (1, 3));
}

#[test]
fn colossal_limbs_heal_then_attack_without_spending_attacks() {
    let mut g = fixture(&["CATA_300"]);
    play(&mut g, 1, 0);
    let ids = g.p[0].board.clone();
    assert_eq!(
        ids.iter().map(|&x| g.e[x].name()).collect::<Vec<_>>(),
        ["CATA_300t1", "CATA_300", "CATA_300t2", "CATA_300t3"]
    );
    let enemy = g.spawn(1, "CATA_561t", 0).unwrap();
    g.e[g.p[0].hero].hp = 27;
    g.apply([1, 0, 0, 0]).unwrap();
    assert!(g.p[1].grave.contains(&enemy));
    assert_eq!(g.e[g.p[0].hero].hp, 30);
    assert_eq!(g.e[ids[1]].attacks, 0);
    // The forced attack is declared for Muradin's cost, but doesn't use a charge.
    assert_eq!(g.p[0].attacks, 1);
    assert_eq!(g.e[ids[1]].hp, g.e[ids[1]].max - 1);
    assert_eq!(events(&g).iter().filter(|&&x| x == 15).count(), 1);
}

#[test]
fn enemy_death_bonus_and_mirror_damage_are_source_specific() {
    let mut g = fixture(&["EDR_780"]);
    play(&mut g, 1, 0);
    let ids = g.p[0].board.clone();
    assert_eq!(ids.len(), 2);
    assert_ne!(g.e[ids[0]].fragile, g.e[ids[1]].fragile);
    let fragile = if g.e[ids[0]].fragile { ids[0] } else { ids[1] };
    g.e[fragile].flags |= SHIELD;
    g.damage(fragile, 1);
    assert_eq!(g.e[fragile].hp, 4);
    for &x in &ids {
        g.damage(x, 1);
    }
    g.deaths().unwrap();
    assert_eq!(g.p[0].board.len(), 1);
    assert!(g.p[0].grave.contains(&fragile));
    let watcher = g.spawn(0, "BE_996", 0).unwrap();
    let victim = g.spawn(1, "CATA_561t", 0).unwrap();
    g.damage(victim, 1);
    g.deaths().unwrap();
    assert_eq!(
        (
            g.e[watcher].atk,
            g.e[watcher].hp,
            g.e[watcher].flags.count_ones()
        ),
        (5, 7, 1)
    );
}

#[test]
fn maximum_distinct_tribes_and_previous_owner_turn() {
    let mut g = fixture(&["TLC_427", "TLC_429"]);
    play(&mut g, 1, 0);
    let second = g.spawn(0, "TLC_429t", 1).unwrap();
    let beast = g.spawn(0, "EDR_492t", 2).unwrap();
    let all = g.spawn(0, recipe("BE_734", "CATA_999", 1), 3).unwrap();
    g.spawn(0, "TLC_254", 4).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.e[g.p[0].board[0]].atk + g.e[second].atk, 3);
    assert_eq!((g.e[beast].atk, g.e[all].atk), (2, 4));
    g.apply([1, 0, 0, 0]).unwrap();
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 7);
    assert_eq!(g.e[g.p[0].board[6]].name(), "TLC_429t");
}

#[test]
fn weapon_replacement_and_last_charge_resolve_once() {
    for replace in [false, true] {
        let mut g = fixture(&["CORE_OG_031", "BE_349"]);
        play(&mut g, 1, 0);
        if replace {
            play(&mut g, 1, 0);
        } else {
            g.e[g.p[0].weapon].dur = 1;
            g.apply([4, 1, 2, 0]).unwrap();
        }
        assert_eq!(g.p[0].board.len(), 1);
        assert_eq!(g.e[g.p[0].board[0]].name(), "OG_031a");
        assert_eq!(events(&g).iter().filter(|&&x| x == 17).count(), 1);
    }
}

#[test]
fn deck_cast_uses_physical_discounts_and_rolls_back_missing_spells() {
    let mut g = fixture(&["TLC_438"]);
    let reduced = g.alloc("CORE_CS2_029").unwrap();
    let regular = g.alloc("CORE_CS2_029").unwrap();
    g.e[reduced].discount = 2;
    g.p[0].deck = vec![regular, reduced];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [regular]);
    assert!(g.p[0].grave.contains(&reduced));
    assert!(g.p[0].board.is_empty());

    let mut g = fixture(&["TLC_438"]);
    let missing = book()
        .faces
        .values()
        .filter(|f| f.kind == "spell" && !f.card.playable() && f.cost <= 2)
        .map(|f| f.name)
        .min()
        .unwrap();
    let spell = g.alloc(missing).unwrap();
    g.p[0].deck = vec![spell];
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply([2, 1, 0, 0]), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone()
        )
    );
}

#[test]
fn unsupported_summon_rolls_back_nested_deck_work() {
    let mut g = fixture(&[]);
    g.spawn(0, "EDR_031", 0).unwrap();
    g.p[0].deck = ["CATA_561", "BE_349", tests::unsupported_minion()]
        .map(|name| g.alloc(name).unwrap())
        .to_vec();
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply([1, 0, 0, 0]), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone()
        )
    );
    assert_eq!(g.p[0].herald, 0);
    assert!(g.reactions.is_empty());
}

#[test]
fn scullery_uses_patch_36_6_3_base_and_completed_attacks() {
    let mut start = fixture(&["JAIL_200"]);
    let hero = start.p[0].hero;
    start.e[hero].atk = 1;
    let mut after = start.clone();
    after.apply([4, 1, 2, 0]).unwrap();
    assert_eq!(after.p[0].completed_hero_attacks, 1);
    for (mut g, tier) in [(start, 2), (after, 3)] {
        let names = g.clone().pick(&format!("cycle{tier}"), 2, true).unwrap();
        play(&mut g, 1, 0);
        let board: Vec<_> = g.p[0].board.iter().map(|&x| g.e[x].name()).collect();
        assert_eq!(board, names);
        assert!(board.iter().all(|c| book().faces[c].cost == tier));
    }
}

#[test]
fn handoff_tokens_can_be_played_with_their_entry_or_end_effects() {
    for name in [
        "CATA_565t",
        "CATA_153t1",
        "CATA_780t",
        "CATA_134t3",
        "hexfrog",
        "EDR_810t",
        "CATA_300t1",
        "CS2_050",
        "CS2_051",
    ] {
        let mut g = fixture(&[name]);
        let x = g.p[0].hand[0];
        let hero = g.p[0].hero;
        g.p[0].herald = 2;
        g.e[hero].hp = 20;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board, [x]);
        match name {
            "CATA_565t" | "CATA_153t1" => assert_eq!(g.e[x].aura, 2),
            "CATA_780t" => {
                let gift = &g.e[g.p[0].hand[0]];
                assert_eq!((gift.f.cost, gift.health_cost_turn), (4, g.turn));
            }
            "CS2_051" => assert!(g.e[x].has(TAUNT)),
            "EDR_810t" | "CATA_300t1" => {
                g.apply([1, 0, 0, 0]).unwrap();
                if name == "EDR_810t" {
                    assert_eq!(g.e[hero].max, 31);
                } else {
                    assert_eq!(g.e[hero].hp, 23);
                }
            }
            _ => assert_eq!(g.e[x].name(), name),
        }
    }
}

#[test]
fn handoff_whelp_and_guide_only_trigger_on_play() {
    let mut g = fixture(&["TOY_386", "TOY_386", "SCH_312"]);
    let [first, other, _] = g.p[0].hand[..] else {
        panic!()
    };
    g.spawn(0, "TOY_386", 0).unwrap();
    g.spawn(0, "SCH_312", 1).unwrap();
    let power = g.p[0].power;
    assert_eq!(g.cost(0, power), 2);
    assert_eq!(g.e[first].atk, 2);
    play(&mut g, 1, 0);
    for x in [first, other] {
        assert_eq!((g.e[x].atk, g.e[x].hp), (3, 2));
    }
    play(&mut g, 2, 0);
    assert_eq!(g.cost(0, power), 0);
    let mana = g.p[0].mana;
    g.apply([3, 0, 1, 0]).unwrap();
    assert_eq!(g.p[0].mana, mana);
    assert_eq!(g.cost(0, power), 2);
}

#[test]
fn handoff_auto_discover_belongs_to_the_caster_even_on_enemy_turn() {
    for (name, count) in [("TIME_448", 2), ("TLC_434", 3)] {
        let mut g = fixture(&[]);
        let id = g.alloc(name).unwrap();
        g.p[1].hand.clear();
        g.p[1].corpses = 5;
        g.automatic_spell(1, id).unwrap();
        assert_eq!(g.active, 0);
        assert!(g.wait.is_none() && g.p[0].hand.is_empty());
        assert_eq!(g.p[1].hand.len(), count);
        assert_eq!(g.p[1].corpses, if name == "TLC_434" { 0 } else { 5 });
        assert_eq!(g.p[1].spells_finished, 1);
    }
}

#[test]
fn handoff_projection_finishes_automatic_discovery_before_next_cost() {
    let mut g = fixture(&["TOY_378"]);
    let first = g.alloc("EDR_872").unwrap();
    let second = g.alloc("CORE_CS2_029").unwrap();
    g.p[0]
        .cast_history
        .extend([(first, "EDR_872", true), (second, "CORE_CS2_029", true)]);
    play(&mut g, 1, 0);
    assert!(g.wait.is_none());
    assert_eq!(g.p[0].hand.len(), 1);
    let gained = g.e[g.p[0].hand[0]].name();
    assert!(["EDR_872A", "EDR_872B"]
        .iter()
        .any(|&key| book().pools[key].contains(&gained)));
    assert_eq!(g.p[0].spells_finished, 3);
    assert_eq!(g.e[g.p[1].hero].hp, 24);
}

#[test]
fn handoff_rewind_replays_both_casts_and_spends_once() {
    let mut g = fixture(&["TIME_001"]);
    g.p[0].repeat_any = true;
    play(&mut g, 1, 0);
    assert!(matches!(g.wait.as_ref().unwrap().kind, Choice::Rewind(..)));
    for option in [1, 2] {
        let mut trial = g.clone();
        trial.apply([5, 0, 0, option]).unwrap();
        assert!(trial.wait.is_none() && trial.p[0].hand.is_empty());
        assert_eq!(trial.p[0].mana, 7);
        assert_eq!(trial.e[trial.p[1].hero].hp, 18);
        assert_eq!(trial.p[0].spells_finished, 2);
        assert_eq!(trial.p[0].hand_cast_count, 1);
        assert!(!trial.p[0].repeat_any);
    }
}

#[test]
fn handoff_colossal_grants_one_copy_for_its_body_only() {
    let mut g = fixture(&[]);
    let pool = &book().pools["yshaarj"];
    let seed = (0..10000)
        .find(|&s| pool[Random::new(s).below(pool.len())] == "CATA_153")
        .unwrap();
    g.rng = Random::new(seed);
    let source = g.p[0].hero;
    g.summon_and_copy_pool(0, source, "yshaarj", false).unwrap();
    g.flush().unwrap();
    assert_eq!(g.p[0].board.len(), 3);
    assert_eq!(g.p[0].hand.len(), 1);
    assert_eq!(g.e[g.p[0].hand[0]].name(), "CATA_153");
    assert!(!g.p[0].board.contains(&g.p[0].hand[0]));
}

#[test]
fn handoff_trials_and_locations_do_not_advance_newest_set_dormancy() {
    let mut g = fixture(&["BE_193"]);
    let dragon = g.spawn(0, "TIME_063", 0).unwrap();
    assert_eq!(g.e[dragon].dormant, 5);
    for pool in [&book().trials.faces, &book().elise.faces] {
        let name = *pool.keys().min().unwrap();
        let x = g.alloc(name).unwrap();
        g.reactions
            .push_back(Reaction::Played(0, x, g.e[x].f, 0, None, None, false));
        g.flush().unwrap();
        assert_eq!(g.e[dragon].dormant, 5);
    }
    play(&mut g, 1, 0);
    assert_eq!(g.e[dragon].dormant, 4);
}

#[test]
fn handoff_toki_counts_only_the_three_issued_spell_entities() {
    let mut g = fixture(&["TIME_861"]);
    play(&mut g, 1, 0);
    let issued = g.p[0].extra().issued_spells[0];
    let duplicate = g.alloc(g.e[issued[0]].name()).unwrap();
    for x in [duplicate, issued[1], issued[2], issued[0]] {
        g.p[0].hand.retain(|&card| card != x);
        g.reactions
            .push_back(Reaction::Played(0, x, g.e[x].f, 0, None, None, false));
        g.flush().unwrap();
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .filter(|&&card| g.e[card].name() == "TIME_861")
                .count(),
            usize::from(x == issued[0])
        );
    }
    assert!(g.p[0].extra().issued_spells.is_empty());
}

#[test]
fn handoff_colossal_copy_failure_restores_skill_and_rng() {
    let mut g = fixture(&[]);
    let source = g.spawn(0, "BE_784", 0).unwrap();
    g.e[source].entered = 0;
    let key = [8, 10, 0, code("BE_784t2")];
    let pool = &book().pools["yshaarj"];
    let seed = (0..10000)
        .find(|&s| pool[Random::new(s).below(pool.len())] == "CATA_153")
        .unwrap();
    g.rng = Random::new(seed);
    g.reject_gain = Some("CATA_153");
    let before = (g.audit(), g.legal(0), g.rng.clone(), g.e.len());
    assert_eq!(g.apply(key), Err(5));
    assert_eq!((g.audit(), g.legal(0), g.rng.clone(), g.e.len()), before);
    g.reject_gain = None;
    g.apply(key).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), "CATA_153");
    assert!(!g.legal(0).contains(&key));
}

#[test]
fn round3_resurrection_uses_printed_taunt_including_assembled_faces() {
    let mut g = fixture(&["VAC_948"]);
    let dynamic = recipe("BE_861", "TIME_035", 0);
    assert_ne!(book().face(dynamic).unwrap().flags & TAUNT, 0);
    let granted = g.spawn(0, "AT_101", 0).unwrap();
    g.e[granted].flags |= TAUNT;
    for name in ["CS2_051", "CS2_179", "CS2_179", dynamic, "BE_013t5"] {
        let x = g.spawn(0, name, usize::MAX).unwrap();
        g.silence_minion(x);
        assert!(!g.e[x].has(TAUNT));
    }
    for &x in &g.p[0].board {
        g.e[x].hp = 0;
    }
    g.deaths().unwrap();
    assert!(g.p[0].board.is_empty());
    play(&mut g, 1, 0);
    let names: Vec<_> = g.p[0].board.iter().map(|&x| g.e[x].name()).collect();
    assert_eq!(names.len(), 3);
    for c in ["CS2_179", dynamic, "BE_013t5"] {
        assert!(names.contains(&c), "{names:?}");
    }
    assert!(g.p[0].board.iter().all(|&x| g.e[x].has(TAUNT)));
}

#[test]
fn round3_spirits_transfer_every_grant_without_exhausting_the_queue() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "CS2_231", 0).unwrap();
    let y = g.spawn(0, "CS2_231", 1).unwrap();
    g.e[x].extra_mut().granted_rattles = vec![Effect::Pass(Passing::Spirit, 1); 660];
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(
        g.e[y].extra().granted_rattles,
        [Effect::Pass(Passing::Spirit, 660)]
    );
    assert_eq!((g.e[y].atk, g.e[y].max), (1321, 1321));
    assert!(g.reactions.is_empty());
}

#[test]
fn round3_forced_attacks_do_not_reenter_but_can_trigger_again() {
    for (base, tail, body) in [
        ("CATA_469", "BE_999", Effect::AttackRandom(false)),
        ("CS3_025", "BE_999", Effect::AttackRandom(false)),
        ("CATA_469", "RLK_720", Effect::AttackLowest),
    ] {
        let mut g = fixture(&[]);
        let &name = book().recipes[&(base, tail)]
            .iter()
            .find(|&&c| {
                let f = book().face(c).unwrap();
                [f.card.trigger, f.second_trigger()].contains(&Some((Window::Declared, body)))
            })
            .unwrap();
        let x = g.spawn(0, name, 0).unwrap();
        let h = g.p[1].hero;
        for _ in 0..2 {
            let hp = g.e[h].hp;
            g.combat(0, x, h).unwrap();
            assert_eq!(hp - g.e[h].hp, 2 * g.e[x].atk);
            assert!(!g.e[x].extra().forcing_attack && g.reactions.is_empty());
        }
    }
}

#[test]
fn round3_barrage_limits_only_its_own_respawning_chain() {
    let mut g = fixture(&["JAIL_515", "JAIL_515"]);
    g.spawn(1, "TLC_234", 0).unwrap();
    play(&mut g, 1, 20);
    assert_eq!(g.p[1].deaths.len(), 30);
    assert_eq!(g.p[0].spells_finished, 30);
    assert_eq!(g.p[1].board.len(), 1);
    let x = g.p[1].board[0];
    g.silence_minion(x);
    play(&mut g, 1, 20);
    assert!(g.p[1].board.is_empty());
    assert_eq!(g.p[0].spells_finished, 31);
}

#[test]
fn round3_reload_stops_when_fixed_price_and_hand_cannot_progress() {
    let mut g = fixture(&["CS2_231"; 8]);
    g.add_price(0, Price::CardsOne);
    let x = g.alloc("BE_555").unwrap();
    g.offer_for(0, Choice::Reload(8), x, vec![("CORE_CS2_029", 0)]);
    for expected in [9, 10] {
        assert!(matches!(g.wait.as_ref().unwrap().kind, Choice::Reload(8)));
        assert_eq!(g.legal(1), [[0; 4]]);
        let a = g.legal(0).into_iter().find(|a| a[0] == 5).unwrap();
        g.apply(a).unwrap();
        assert_eq!(g.p[0].hand.len(), expected);
    }
    assert!(g.wait.is_none() && g.reactions.is_empty());
}

#[test]
fn round3_repeat_resumes_after_independent_finish_choices() {
    let mut g = fixture(&["GAME_005"]);
    g.spawn(0, recipe("TIME_013", "BE_204", 1), 0).unwrap();
    g.p[0].repeat_any = true;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].spells_finished, 1);
    for _ in 0..2 {
        let Some(w) = &g.wait else {
            break;
        };
        assert_eq!(w.player, 0);
        assert_eq!(g.legal(1), [[0; 4]]);
        let a = g.legal(0).into_iter().find(|a| a[0] == 5).unwrap();
        g.apply(a).unwrap();
    }
    assert!(g.wait.is_none() && g.reactions.is_empty());
    assert_eq!(g.p[0].spells_finished, 2);
    assert_eq!(g.p[0].hand_cast_count, 1);
    assert_eq!(g.defer_deaths, 0);
    assert!(g.p[0].cast_history.iter().all(|row| row.2));
}

#[test]
fn round3_spell_copy_keeps_generated_payload_but_not_cost_or_identity() {
    let mut g = fixture(&["TOY_378"]);
    let x = g.alloc("CATA_464t").unwrap();
    g.e[x].spell_base_value = Some(7);
    g.e[x].discount = 9;
    g.p[0].cast_history.push((x, "CATA_464t", true));
    let y = g.fresh_spell_copy(x).unwrap();
    assert_ne!(x, y);
    assert_eq!(g.e[y].discount, 0);
    assert_eq!(g.e[y].spell_base_value, Some(7));
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].hero].hp, 23);
    assert_eq!(g.p[0].spells_finished, 2);

    let mut g = fixture(&["CATA_464t", "ETC_532"]);
    let x = g.p[0].hand[0];
    g.e[x].spell_base_value = Some(7);
    play(&mut g, 1, 2);
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options, vec![("CATA_464t", x)]);
    assert_eq!(g.view(1)[6], 0);
    g.apply([5, 0, 0, 1]).unwrap();
    let copy = g.p[0].hand[0];
    assert_eq!(g.e[copy].spell_base_value, Some(7));
    assert_ne!(x, copy);
    g.p[0].hand.clear();
    g.apply([1, 0, 0, 0]).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    let id = g.alloc("CORE_TRL_345").unwrap();
    g.run_card(0, id, 0, 0, 0).unwrap();
    assert!(g.p[0]
        .hand
        .iter()
        .any(|&z| z != x && g.e[z].spell_base_value == Some(7)));
}

#[test]
fn round3_wave_turn_deaths_include_only_the_current_turn() {
    let mut g = fixture(&[]);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    g.begin().unwrap();
    g.spawn(1, "FP1_013", 0).unwrap();
    let y = g.spawn(1, "CS2_231", 1).unwrap();
    g.e[y].hp = 0;
    g.deaths().unwrap();
    g.turn_triggers(Window::End).unwrap();
    g.flush().unwrap();
    assert_eq!(
        g.p[1]
            .board
            .iter()
            .map(|&x| g.e[x].name())
            .collect::<Vec<_>>(),
        ["FP1_013", "CS2_231"]
    );
}

#[test]
fn round3_class_offers_follow_the_caster_and_retain_mage_order() {
    let mut g = fixture(&[]);
    for (role, c) in book().classes.iter().enumerate() {
        g.p[0].role = role;
        let mut original = g.clone();
        let small = g.class_picks(0, "elise", |f| f.cost <= 3).unwrap();
        let rattles = g.class_picks(0, "amalgam", |f| f.printed_death).unwrap();
        assert_eq!(small.len(), 3);
        assert_eq!(rattles.len(), 3);
        assert!(small
            .iter()
            .all(|&n| book().faces[n].kind == "spell" && book().faces[n].cost <= 3));
        assert!(rattles.iter().all(|&n| book().faces[n].printed_death));
        if c.name == "mage" {
            assert_eq!(small, original.pick("toki_small", 3, false).unwrap());
            assert_eq!(rattles, original.pick("argus_mage", 3, false).unwrap());
            assert_eq!(
                book().pools[g.class_pool(0, "creature").unwrap()],
                book().pools["toki_three"]
            );
        }
    }
}

#[test]
fn round3_dynamic_identity_does_not_require_a_static_printing() {
    let mut g = fixture(&[]);
    let dragon = g.spawn(0, "TIME_063", 0).unwrap();
    let location = g.alloc("BE_780").unwrap();
    g.summon(0, location, 1).unwrap();
    let c = recipe("CATA_469", "BE_999", 0);
    for name in ["nythendra.reformed.1", c] {
        let x = g.alloc(name).unwrap();
        let face = g.e[x].f;
        g.note_location_play(0, face).unwrap();
        g.reactions
            .push_back(Reaction::Played(0, x, face, 0, None, None, false));
        g.flush().unwrap();
    }
    assert_eq!(g.e[dragon].dormant, 4);
    assert_ne!(g.e[location].progress, 0);
}

#[test]
fn round3_wave_auras_prices_and_turns_stop_on_silence() {
    let mut g = fixture(&["CORE_CS2_029", "VAC_948"]);
    let spell = g.p[0].hand[0];
    let outside = g.p[0].hand[1];
    g.e[spell].starting_owner = Some(0);
    let x = g.spawn(0, "WW_430", 0).unwrap();
    assert_eq!((g.cost(0, spell), g.cost(0, outside)), (4, 4));
    g.silence_minion(x);
    assert_eq!(g.cost(0, outside), 8);
    let y = g.spawn(0, "BT_255", 1).unwrap();
    g.p[0]
        .spells_from_hand
        .extend([replay::Record::printed(book().face("GAME_005").unwrap()); 2]);
    assert_eq!(g.cost(0, spell), 1);
    g.silence_minion(y);
    assert_eq!(g.cost(0, spell), 4);
    let hero = g.p[0].hero;
    let max = g.e[hero].max;
    g.spawn(0, "WW_357", 2).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.active, 1);
    assert_eq!(g.p[0].corpses, 5);
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.active, 0);
    assert_eq!((g.p[0].corpses, g.e[hero].max), (0, max + 5));
}

#[test]
fn round3_wave_rin_seals_and_tess_hand_battlecry() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "LOOT_415", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    for k in 1..=5 {
        g.p[0].mana = 10;
        assert_eq!(g.e[g.p[0].hand[0]].name(), format!("LOOT_415t{k}"));
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[k - 1]].atk, k as i64 + 1);
    }
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    assert!(g.p[1].deck.is_empty());
    let mut g = fixture(&["GIL_598"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 1);
}

#[test]
fn round4_spirit_runs_preserve_rng_stats_and_unrelated_rattles() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, "JAIL_330", 0).unwrap();
    let b = g.spawn(0, "CS2_231", 1).unwrap();
    let mut naive = g.clone();
    for _ in 0..12000 {
        let x = [a, b][naive.rng.below(2)];
        naive.buff(x, 2, 2);
    }
    g.pass_grants(0, 0, Passing::Spirit, 12000).unwrap();
    assert_eq!(g.rng, naive.rng);
    let mut sum = 0;
    for x in [a, b] {
        assert_eq!(
            (g.e[x].atk, g.e[x].hp, g.e[x].max),
            (naive.e[x].atk, naive.e[x].hp, naive.e[x].max)
        );
        let [Effect::Pass(Passing::Spirit, n)] = g.e[x].extra().granted_rattles[..] else {
            panic!("uncompressed grants")
        };
        sum += n;
    }
    assert_eq!(sum, 12000);
    let mut isolated = fixture(&[]);
    let x = isolated.spawn(0, "CS2_231", 0).unwrap();
    isolated.grant_passing(x, Passing::Spirit, 4);
    isolated.e[x]
        .extra_mut()
        .granted_rattles
        .push(Effect::Summon("BE_013t5"));
    isolated.grant_passing(x, Passing::Spirit, 7);
    let mut fork = isolated.clone();
    fork.e[x].hp = 0;
    fork.deaths().unwrap();
    let y = fork.p[0].board[0];
    assert_eq!(
        fork.e[y].extra().granted_rattles,
        [Effect::Pass(Passing::Spirit, 7)]
    );
    assert_eq!(isolated.e[x].extra().granted_rattles.len(), 3);
    isolated.silence_minion(x);
    isolated.e[x].hp = 0;
    isolated.deaths().unwrap();
    assert!(isolated.p[0].board.is_empty());
}

#[test]
fn round4_spirit_budget_rejects_atomically_without_pruning() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "CATA_150", 0).unwrap();
    g.e[x]
        .extra_mut()
        .granted_rattles
        .push(Effect::Pass(Passing::Spirit, Duel::MAX_PASS_GRANTS + 1));
    let before = (
        g.view(0),
        g.view(1),
        g.audit(),
        g.legal(0),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply([1, 0, 0, 0]), Err(4));
    assert_eq!(
        before,
        (
            g.view(0),
            g.view(1),
            g.audit(),
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
    assert_eq!(
        g.e[x].extra().granted_rattles,
        [Effect::Pass(Passing::Spirit, Duel::MAX_PASS_GRANTS + 1)]
    );
}

#[test]
fn round4_attack_two_respects_independent_sibling_strikes() {
    let mut g = fixture(&[]);
    let name = book().recipes[&("CATA_469", "EDR_014")]
        .iter()
        .copied()
        .find(|&c| {
            let f = book().face(c).unwrap();
            [f.card.trigger, f.second_trigger()]
                .contains(&Some((Window::Declared, Effect::AttackTwo)))
        })
        .unwrap();
    let a = g.spawn(0, name, 0).unwrap();
    let b = g.spawn(1, "CS2_051", 0).unwrap();
    let c = g.spawn(1, "CS2_051", 1).unwrap();
    let h = g.p[1].hero;
    g.combat(0, a, h).unwrap();
    assert!(g.p[1].grave.contains(&b) && g.p[1].grave.contains(&c));
    assert_eq!(g.e[h].hp, 28);
    assert!(!g.e[a].extra().forcing_attack);
}

#[test]
fn round4_draw_copy_freezes_before_each_players_hand_transformation() {
    let mut g = fixture(&[]);
    g.p[1].hand.clear();
    g.spawn(1, "CORE_SCH_717", 0).unwrap();
    g.p[0].last_minion_play = Some(book().face("AT_101").unwrap());
    g.p[1].last_minion_play = Some(book().face("END_018").unwrap());
    let x = g.alloc("DINO_407").unwrap();
    g.p[0].deck.insert(0, x);
    g.draw(0);
    assert_eq!(g.e[x].name(), "END_018");
    g.flush().unwrap();
    let copy = g.p[1].hand[0];
    assert_ne!(copy, x);
    assert_eq!(g.e[copy].name(), "AT_101");
    assert_eq!(g.cost(1, copy), 1);
    assert!(!g.e[copy].known);
}

#[test]
fn round4_holy_recast_keeps_the_original_spell_and_timer() {
    let mut g = fixture(&["CORE_CS2_029"]);
    let x = g.spawn(0, "EDR_259", 0).unwrap();
    g.run_card(0, x, 0, 0, 0).unwrap();
    let y = g.spawn(0, "TLC_430", 1).unwrap();
    g.perform(0, y, Effect::RecastHoly, 0).unwrap();
    g.flush().unwrap();
    assert_eq!(g.p[0].timers.len(), 2);
    assert_eq!(g.p[0].holy_casts.len(), 2);
    let a = g.p[0].holy_casts[0].create(&mut g).unwrap();
    assert_eq!(
        g.e[a].extra().stored_material.as_ref().unwrap().name(),
        "CORE_CS2_029"
    );
}

#[test]
fn round4_recovered_generated_buffs_retain_their_stat_pair() {
    for name in ["UNG_953", "BOT_558"] {
        let mut g = fixture(&["TLC_829t"]);
        g.p[0].deck.clear();
        let target = g.spawn(0, name, 0).unwrap();
        let spell = g.p[0].hand[0];
        g.e[spell].extra_mut().stat_bonus = Some((3, 7));
        play(&mut g, 1, 10);
        g.e[target].hp = 0;
        g.deaths().unwrap();
        let copy = if name == "UNG_953" {
            g.p[0].hand[0]
        } else {
            g.p[0].deck[0]
        };
        assert_ne!(copy, spell);
        assert_eq!(g.e[copy].name(), "TLC_829t");
        assert_eq!(g.e[copy].extra().stat_bonus, Some((3, 7)));
        let body = g.spawn(0, "CS2_231", 0).unwrap();
        let stats = (g.e[body].atk, g.e[body].max);
        g.run_card(0, copy, body, 0, 0).unwrap();
        assert_eq!((g.e[body].atk, g.e[body].max), (stats.0 + 3, stats.1 + 7));
    }
}

#[test]
fn round4_replayed_hungry_tree_has_no_new_meal() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "EDR_494", 0).unwrap();
    g.e[x].extra_mut().returns.push("CS2_231");
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 1);
    let deck = g.p[0].deck.clone();
    g.historical_rattles(0, 5).unwrap();
    assert_eq!(g.p[0].deck, deck);
    assert_eq!(g.p[0].hand.len(), 1);
}

#[test]
fn round4_one_cost_reentry_with_choices_targets_and_tokens() {
    let mut g = fixture(&["ETC_359", "DRG_035", "BOT_079"]);
    let card = g.alloc("CORE_CS2_029").unwrap();
    g.p[0].deck = vec![card];
    g.p[0].owed = 1;
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options, [("CORE_CS2_029", card)]);
    assert_eq!(g.legal(1), [[0; 4]]);
    g.apply([5, 0, 0, 1]).unwrap();
    assert!(g.p[0].hand.contains(&card) && g.p[0].deck.is_empty());
    play(&mut g, 1, 0);
    assert_eq!(
        g.p[0]
            .hand
            .iter()
            .filter(|&&x| g.e[x].name() == "DRG_035t")
            .count(),
        2
    );
    play(&mut g, 1, 0);
    let x = g.p[0].board[2];
    g.gain(0, "BOT_079").unwrap();
    play(&mut g, 4, 12);
    assert_eq!((g.e[x].atk, g.e[x].hp), (2, 2));
}

#[test]
fn round4_vines_and_crowd_keep_their_own_target_rules_and_rng() {
    for kind in [Passing::Vine, Passing::Crowd] {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "CS2_231", 0).unwrap();
        let y = g.spawn(1, "AT_101", 0).unwrap();
        let z = g.spawn(0, "CS2_231", 1).unwrap();
        let mut old = g.clone();
        for _ in 0..600 {
            let target = if kind == Passing::Crowd {
                [y, z][old.rng.below(2)]
            } else {
                [x, z][old.rng.below(2)]
            };
            if kind == Passing::Vine {
                old.grant_bonus(0, target);
            } else {
                old.buff(target, 1, 1);
            }
        }
        g.pass_grants(0, x, kind, 600).unwrap();
        assert_eq!(g.rng, old.rng);
        let mut sum = 0;
        for id in [x, y, z] {
            assert_eq!(
                (g.e[id].atk, g.e[id].hp, g.e[id].flags),
                (old.e[id].atk, old.e[id].hp, old.e[id].flags)
            );
            for &grant in &g.e[id].extra().granted_rattles {
                let Effect::Pass(actual, n) = grant else {
                    panic!()
                };
                assert_eq!(kind, actual);
                sum += n;
            }
        }
        assert_eq!(sum, 600);
        let excluded = if kind == Passing::Vine { y } else { x };
        assert!(g.e[excluded].extra().granted_rattles.is_empty());
    }
}

#[test]
fn round4_wave_spells_and_auras_use_the_right_controller() {
    let mut g = fixture(&["CS2_189", "GAME_005"]);
    g.p[1].hand.clear();
    let a = g.spawn(0, "AT_045", 0).unwrap();
    let b = g.spawn(1, "GVG_028", 0).unwrap();
    let costly = g.gain(0, "AT_101").unwrap();
    assert_eq!(g.cost(0, costly), 1);
    g.silence_minion(a);
    assert_eq!(g.cost(0, costly), 5);
    play(&mut g, 2, 0);
    assert_eq!(g.p[1].hand.len(), 1);
    assert_eq!(g.e[g.p[1].hand[0]].name(), "GAME_005");
    let c = g.p[0].hand[2];
    assert_eq!(g.e[c].name(), "GVG_028t");
    play(&mut g, 3, 0);
    assert_eq!(g.p[1].hand.len(), 1);
    g.silence_minion(b);
    g.spawn(0, "TOY_515", 1).unwrap();
    play(&mut g, 1, 2);
    let copy = *g.p[0].hand.last().unwrap();
    assert_eq!(g.e[copy].name(), "CS2_189");
    assert_eq!(g.cost(0, copy), 0);
}

#[test]
fn round4_wave_shuffle_copies_and_deathrattle_material() {
    let mut g = fixture(&[]);
    g.spawn(0, "DAL_719", 0).unwrap();
    let x = g.spawn(0, "NX2_034", 1).unwrap();
    let before = g.p[0].deck.len();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].deck.len(), before + 3);
    assert_eq!(g.p[0].hand.len(), 3);
    assert_eq!(g.p[0].shuffles, 1);
    for &h in &g.p[0].hand {
        assert!(g.p[0]
            .deck
            .iter()
            .any(|&d| h != d && g.e[h].name() == g.e[d].name()));
    }
    let mut g = fixture(&[]);
    let x = g.spawn(0, "ONY_028", 0).unwrap();
    g.p[0].deck.clear();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].deck[0]].name(), "ONY_028t");
    let y = g.alloc("CS2_231").unwrap();
    g.p[0].deck.push(y);
    g.draw(0);
    g.flush().unwrap();
    assert_eq!(g.e[g.p[0].board[0]].name(), "ONY_028");
    assert_eq!(g.p[0].hand, [y]);
}

#[test]
fn round4_wave_damage_and_goreblade_survive_silence_correctly() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "VAC_426", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let y = g.spawn(0, "CS2_231", 0).unwrap();
    g.silence_minion(y);
    assert_eq!(g.attack(0, y), 2);
    let a = g.spawn(0, "AT_063", 1).unwrap();
    let b = g.spawn(1, "AT_101", 0).unwrap();
    g.deal_from(0, y, b, 1);
    g.deaths().unwrap();
    assert!(g.p[1].grave.contains(&b));
    g.silence_minion(a);
    let b = g.spawn(1, "AT_101", 0).unwrap();
    g.deal_from(0, y, b, 1);
    g.deaths().unwrap();
    assert!(g.living(1, b));
}
