//! Replay Python scenarios against the Rust engine, without wiring a scenario loader into the ABI.
use super::*;

fn setup(columns: &[&str]) -> Duel {
    let name = columns[0];
    if name.starts_with("archive_start_")
        || name.starts_with("ds_open_")
        || name.starts_with("elise_open_")
        || name.starts_with("azure_open_")
        || name.starts_with("muradin_open_")
        || name.starts_with("argus_open_")
        || name.starts_with("rafaam_open_")
        || name.starts_with("aya_open_")
        || name.starts_with("gelbin_open_")
        || name.starts_with("talanji_open_")
        || name.starts_with("contraband_open_")
        || name.starts_with("garona_open_")
        || name.starts_with("sisters_open_")
        || name.starts_with("fighters_open_")
        || name.starts_with("azshara_open_")
        || name.starts_with("beatrix_open_")
        || name.starts_with("hogger_open_")
        || name.starts_with("hamuul_open_")
        || name.starts_with("food_quest_")
        || name.starts_with("fins_")
        || name.starts_with("ysera_start_")
    {
        let mut g =
            Duel::empty(4, columns[1].parse().unwrap(), columns[2].parse().unwrap()).unwrap();
        for i in 0..2 {
            let custom = if name.starts_with("azure_open_") {
                Some(("HERO_08", "HERO_08bp"))
            } else if name.starts_with("aya_open_") {
                Some(("HERO_03", "HERO_03bp"))
            } else if name.starts_with("rafaam_open_") {
                Some(("HERO_07", "HERO_07bp"))
            } else if name.starts_with("argus_open_") {
                Some(("HERO_10", "HERO_10bp"))
            } else if name.starts_with("talanji_open_") {
                Some(("HERO_11", "HERO_11bp"))
            } else if name.starts_with("gelbin_open_") {
                Some(("HERO_04", "HERO_04bp"))
            } else if name.starts_with("muradin_open_") {
                Some(("HERO_02", "HERO_02bp"))
            } else if name.starts_with("contraband_open_") {
                Some(("HERO_05", "HERO_05bp"))
            } else if name.starts_with("beatrix_open_") {
                Some(("HERO_04", "HERO_04bp"))
            } else if name.starts_with("garona_open_") {
                Some(("HERO_03", "HERO_03bp"))
            } else if name.starts_with("sisters_open_") {
                Some(("HERO_05", "HERO_05bp"))
            } else if name.starts_with("hogger_open_") || name.starts_with("fighters_open_") {
                Some(("HERO_01", "HERO_01bp"))
            } else if name.starts_with("hamuul_open_") || name.starts_with("azshara_open_") {
                Some(("HERO_06", "HERO_06bp"))
            } else if name.starts_with("food_quest_") {
                Some(("HERO_05", "HERO_05bp"))
            } else {
                None
            };
            let (hero, power) = custom
                .filter(|_| i == 0)
                .unwrap_or([("HERO_09", "HERO_09bp"), ("HERO_02", "HERO_02bp")][i]);
            g.starting_hero(
                i,
                book().classes.iter().position(|c| c.hero == hero).unwrap(),
            )
            .unwrap();
            assert_eq!(g.e[g.p[i].power].name(), power);
            let mut deck = book().decks[i].to_vec();
            if custom.is_some() {
                if i == 0 {
                    deck = columns[3]
                        .split(',')
                        .map(|c| book().faces[c].name)
                        .collect();
                }
            } else if name.starts_with("fins_") {
                for c in &mut deck {
                    if *c == "CORE_CFM_790" {
                        *c = "EDR_999";
                    }
                }
            } else if name.starts_with("elise_open_") {
                if i == 0 {
                    deck[0] = "TLC_100";
                    deck[5] = "CATA_476";
                    deck[6] = "CATA_613";
                    if name != "elise_open_nine" {
                        deck[9] = "CORE_EX1_010";
                    }
                }
            } else if name.starts_with("ds_open_") {
                if i == 0 || name == "ds_open_both" {
                    deck[[5, 0][i]] = "CATA_EVENT_110";
                }
            } else if name.starts_with("archive_start_") {
                if i == 0 {
                    deck[5] = "TIME_EVENT_999";
                    if name == "archive_start_pair" {
                        deck[6] = "TIME_EVENT_999";
                    }
                }
            } else if (i == 0 && name != "ysera_start_second")
                || (i == 1 && name != "ysera_start_single")
            {
                deck[[5, 0][i]] = "EDR_000";
            }
            let pick = (i == 0 && name.starts_with("beatrix_open_")).then_some("CORE_EX1_012");
            let beasts = (i == 0 && name.starts_with("contraband_open_")).then_some([
                "BE_230",
                "BE_721",
                "CORE_TRL_345",
            ]);
            g.selected_deck(i, &deck, pick, beasts).unwrap();
        }
        g.finish_opening_decks().unwrap();
        return g;
    }
    let mut g = Duel::empty(4, columns[1].parse().unwrap(), 1).unwrap();
    for i in 0..2 {
        let (hero, power) = if i == 1 {
            ("HERO_02", "HERO_02bp")
        } else if let Some(&hero) = columns.get(8) {
            let class = book().classes.iter().find(|c| c.hero == hero).unwrap();
            (class.hero, class.power)
        } else if name.starts_with("lesson_druid_") {
            ("HERO_06", "HERO_06bp")
        } else if name.starts_with("lesson_mage_") {
            ("HERO_08", "HERO_08bp")
        } else if name.starts_with("lesson_rogue_") {
            ("HERO_03", "HERO_03bp")
        } else {
            ("HERO_09", "HERO_09bp")
        };
        g.starting_hero(
            i,
            book().classes.iter().position(|c| c.hero == hero).unwrap(),
        )
        .unwrap();
        assert_eq!(g.e[g.p[i].power].name(), power);
        g.p[i].mana = 10;
        g.p[i].max = 10;
        if i == 0 {
            g.p[i].turns_started = 1; // A scenario starts inside the first turn.
            g.p[i].corpses = columns.get(7).map_or(0, |n| n.parse().unwrap());
        }
        for (kind, zone) in [
            columns[2],
            if i == 0 {
                columns[3]
            } else {
                columns.get(6).copied().unwrap_or("")
            },
            columns[4 + i],
        ]
        .into_iter()
        .enumerate()
        {
            for c in zone.split(',').filter(|c| !c.is_empty()) {
                let name = book()
                    .faces
                    .get(c)
                    .or_else(|| book().elise.faces.get(c))
                    .unwrap()
                    .name;
                let id = g.alloc(name).unwrap();
                if kind < 2 {
                    g.e[id].update_mana_rank(g.p[i].max);
                }
                match kind {
                    0 => {
                        g.e[id].starting_owner = Some(i);
                        g.p[i].deck.push(id)
                    }
                    1 => {
                        g.p[i].has_fragments |=
                            g.e[id].f.card.family.is_some() || g.e[id].balance_half();
                        g.p[i].hand.push(id)
                    }
                    _ => {
                        g.order += 1;
                        g.e[id].order = g.order;
                        g.e[id].residence = g.order;
                        g.e[id].dormant = g.e[id].f.card.dormant_turns;
                        g.p[i].board.push(id)
                    }
                }
            }
        }
    }
    // A generated Waygate needs the original hand marker.
    if name == "supplicant_2_2" {
        g.p[0].starting_hand = Some(vec!["CORE_EX1_606"].into());
    }
    g.sync_osk(0, false);
    g.sync_osk(1, false);
    g.refresh_team(0);
    g.refresh_team(1);
    g.settle_supplies().unwrap();
    g.settle_fragments().unwrap();
    g.check_parity();
    g
}

#[test]
fn shrine_keeps_every_cost_ticket_and_rolls_back_unsupported_casts() {
    tests::game();
    let mut seen = std::collections::BTreeSet::new();
    let mut settled = 0;
    let mut blocked = std::collections::BTreeMap::new();
    let mut rejected = Vec::new();
    for cost in 0..=10 {
        let key = format!("elemental{cost}");
        let candidates = &book().pools[key.as_str()];
        let mut seeds = vec![None; candidates.len()];
        for seed in 0..50000 {
            let k = Random::new(seed).below(candidates.len());
            seeds[k].get_or_insert(seed);
            if seeds.iter().all(Option::is_some) {
                break;
            }
        }
        let mut base = setup(&[
            "shrine",
            "1",
            "CORE_EX1_012,CS2_065,CORE_CS2_029",
            "",
            "EDR_520,CS2_065",
            "BT_734",
        ]);
        base.p[0].mana = cost;
        for (&name, seed) in candidates.iter().zip(seeds) {
            assert!(seen.insert(name), "{name}");
            assert_eq!(book().faces[name].cost, cost);
            // Waygate and Armaments require actual opening records.
            // Differential scenarios also check that a missing record rejects.
            let mut opened;
            let before = if matches!(name, "EDR_251" | "TLC_364") {
                opened = tests::game();
                opened.p[0].mana = cost;
                let shrine = opened.alloc("EDR_520").unwrap();
                opened.p[0].board.push(shrine);
                &opened
            } else {
                &base
            };
            let mut g = before.clone();
            g.rng = Random::new(seed.unwrap());
            assert!(g.legal(0).contains(&[7, 10, 0, 0]));
            let rng = g.rng.clone();
            let next = g.e.len();
            match g.apply([7, 10, 0, 0]) {
                Ok(()) => {
                    assert_eq!(g.e[next].name(), name);
                    settled += 1;
                }
                Err(5) => {
                    assert_eq!(g.audit(), before.audit());
                    assert_eq!(g.view(0), before.view(0));
                    assert_eq!(g.view(1), before.view(1));
                    assert_eq!(g.rng, rng);
                    assert_eq!(g.events, before.events);
                    *blocked.entry(cost).or_insert(0) += 1;
                    if book().faces[name].card.playable() {
                        let mut probe = base.clone();
                        probe.rng = rng.clone();
                        let result = probe.resolve([7, 10, 0, 0], 0);
                        let blocked: Vec<_> = probe.e[next..]
                            .iter()
                            .filter(|e| {
                                e.f.card.play == Effect::Missing
                                    || e.f.card.play == Effect::BoardOnly
                            })
                            .map(Piece::name)
                            .collect();
                        println!("shrine dependency {name}: {result:?} {blocked:?}");
                        rejected.push(name);
                    }
                }
                Err(code) => panic!("{name} rejected with {code}"),
            }
        }
    }
    assert_eq!(seen, book().pools["any_spell"].iter().copied().collect());
    assert_eq!(seen.len(), 429);
    println!("shrine trial: {settled} settled, rollback by cost {blocked:?}, registered rejections {rejected:?}");
    assert!(
        rejected.is_empty(),
        "registered shrine rejections: {rejected:?}"
    );
    assert_eq!(settled, seen.len());
}

#[test]
fn split_spell_preserves_pending_choice_on_late_failure() {
    tests::game();
    let action = [5, 0, 0, 1];
    // All spell tickets are now implemented. Keep a non-playable third hand
    // item to exercise a late hand rejection after both results arrive.
    let mut g = setup(&["split_rollback", "1", "", "CATA_979,BE_183,TLC_520", "", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    g.p[0].unknown_shuffle = true;
    let before = g.clone();
    let mut probe = g.clone();
    probe.resolve(action, 0).unwrap();
    assert_eq!(
        probe.p[0]
            .hand
            .iter()
            .map(|&x| probe.e[x].name())
            .collect::<Vec<_>>(),
        ["TLC_520", "CATA_465", "JAIL_510"]
    );
    assert_eq!(g.apply(action), Err(5));
    assert_eq!(g.audit(), before.audit());
    assert_eq!(g.rng, before.rng);
    assert_eq!(g.events, before.events);
    for i in 0..2 {
        assert_eq!(g.view(i), before.view(i));
        assert_eq!(g.legal(i), before.legal(i));
    }
}

#[test]
fn nethrek_tests_the_original_deck_and_counts_owner_ends_once() {
    tests::game();
    for first in 1..=2 {
        let mut g = Duel::empty(4, 45, first).unwrap();
        for i in 0..2 {
            g.p[i].hero = g.alloc(["HERO_09", "HERO_02"][i]).unwrap();
            g.p[i].power = g.alloc(["HERO_09bp", "HERO_02bp"][i]).unwrap();
            // Kernel fixture, independent of class legality.
            let mut deck = vec!["CS2_065"; 30];
            deck[0] = "JAIL_860";
            if i == 1 {
                deck[29] = "CORE_CS2_029";
            }
            g.opening_deck(i, &deck).unwrap();
        }
        g.finish_opening_decks().unwrap();
        g.apply([5, 0, 0, 0]).unwrap();
        g.apply([5, 0, 0, 0]).unwrap();
        let expensive = g.alloc("CORE_CS2_029").unwrap();
        g.p[0].deck.push(expensive);
        for _ in 0..8 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        if first == 2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert_eq!((g.active, g.p[0].max, g.p[0].turns_started), (0, 5, 5));
        g.p[0].mana = 0;
        g.p[0].locked = 2;
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!((g.p[0].max, g.p[0].mana), (10, 8));
        assert!(g.p[1].max <= 6);
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[0].mana = 1;
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].mana, 1);
        assert!(g.p[1].max <= 7);
    }
}

#[test]
fn chef_uses_maximum_mana_and_one_roll_per_request() {
    tests::game();
    for (max, tier) in [(9, 2), (10, 6)] {
        let mut g = setup(&["chef", "3", "", "JAIL_507", "CORE_DAL_575", ""]);
        g.p[0].max = max;
        g.p[0].mana = 4;
        g.apply([2, 1, 0, 1]).unwrap();
        let board = &g.p[0].board;
        assert_eq!(board.len(), 4);
        let face = g.e[board[2]].f;
        assert_eq!(face.cost, tier);
        assert_ne!(face.flags & TAUNT, 0);
        assert_eq!(face.name, g.e[board[3]].name());
    }
}

#[test]
fn repeated_bomber_tracks_the_selected_spell_after_source_exit() {
    tests::game();
    let mut g = setup(&[
        "bomber",
        "4",
        "",
        "CATA_209,CORE_CS2_029,CORE_CS2_029",
        "",
        "",
    ]);
    g.e[g.p[0].hand[0]].double_cry = true;
    g.apply([2, 1, 32, 0]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].spell_bonus, 0);
    assert_eq!(g.e[g.p[0].hand[1]].spell_bonus, 2);
    g.apply([2, 2, 2, -1]).unwrap();
    assert_eq!(g.e[g.p[1].hero].hp, 22);
}

#[test]
fn prison_choice_keeps_the_cursor_and_resumes_the_original_turn() {
    tests::game();
    let mut g = setup(&["prison", "11", "CS2_065", "JAIL_887,DREAM_02", "", ""]);
    let listener = book().recipes[&("BE_861", "BE_204")][1];
    g.spawn(1, listener, 0).unwrap();
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([7, 10, 30, 0]).unwrap();
    let prison = g.p[0].board[0];
    g.destroy_location(0, prison).unwrap();
    let rng = g.rng.clone();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.rng, rng);
    assert_eq!((g.active, g.actor()), (0, 1));
    assert_eq!(g.view(0)[6], 0);
    assert_eq!(g.view(1)[6], 4);
    let mut fork = g.clone();
    fork.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(fork.active, 1);
    assert!(fork.p[1].deck.is_empty());
    assert!(g.wait.is_some());
    assert_eq!(g.p[1].deck.len(), 1);
    for _ in 0..2 {
        fork.apply([1, 0, 0, 0]).unwrap();
    }
    assert!(fork.wait.is_none());
    assert_eq!(fork.e[fork.p[0].hero].hp, 25);
}

#[test]
fn prison_failed_cast_rolls_back_consumption_selection_and_turn() {
    tests::game();
    let mut g = setup(&["prison", "2", "CS2_065", "JAIL_887,TLC_517,CS2_106", "", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    let prison = g.p[0].board[0];
    for _ in 0..2 {
        g.e[prison].cooldown = 0;
        g.apply([7, 10, 30, 0]).unwrap();
    }
    g.destroy_location(0, prison).unwrap();
    g.p[0].unknown_shuffle = true;
    let before = g.clone();
    for _ in 0..2 {
        assert_eq!(g.apply([1, 0, 0, 0]), Err(5));
        assert_eq!(g.audit(), before.audit());
        assert_eq!(g.events, before.events);
        assert_eq!(g.rng, before.rng);
        for i in 0..2 {
            assert_eq!(g.view(i), before.view(i));
            assert_eq!(g.legal(i), before.legal(i));
        }
    }
    g.p[0].unknown_shuffle = false;
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].weapon, 0);
    let after = g.rng.clone();
    for _ in 0..2 {
        g.apply([1, 0, 0, 0]).unwrap();
    }
    assert_eq!(g.e[g.p[0].weapon].name(), "CS2_106");
    assert_eq!(g.rng, after);
}

#[test]
fn dream_repeats_freeze_the_condition_and_keep_both_permutations() {
    tests::game();
    for grown in [false, true] {
        let mut g = setup(&["tree", "5", "", "EDR_846", "", ""]);
        g.p[0].repeat_plays = 1;
        g.e[g.p[0].hand[0]].progress = i32::from(grown);
        g.apply([2, 1, 0, -1]).unwrap();
        assert_eq!(g.p[0].spells_finished, 2);
        assert_eq!(g.p[0].mana, 2);
        assert_eq!(g.p[0].hand.len(), 10);
        for set in g.p[0].hand.chunks_exact(5) {
            let mut names: Vec<_> = set.iter().map(|&x| g.e[x].name()).collect();
            names.sort_unstable();
            assert_eq!(
                names,
                if grown {
                    [
                        "EDR_846t1",
                        "EDR_846t2",
                        "EDR_846t3",
                        "EDR_846t4",
                        "EDR_846t5",
                    ]
                } else {
                    ["DREAM_01", "DREAM_02", "DREAM_03", "DREAM_04", "DREAM_05"]
                }
            );
        }
    }
}

#[test]
fn dream_shuffle_rejects_unknown_history_and_destroys_on_full_deck() {
    tests::game();
    let mut g = setup(&[
        "dream",
        "9",
        "",
        "EDR_846t2,TLC_517",
        "CORE_EX1_012",
        "BT_734",
    ]);
    let x = g.p[0].board[0];
    g.p[0].unknown_shuffle = true;
    let before = g.audit();
    assert_eq!(g.apply([2, 2, 20, -1]), Err(5));
    assert_eq!(g.audit(), before);
    g.p[0].unknown_shuffle = false;
    for _ in 0..99 {
        let id = g.alloc("CS2_065").unwrap();
        g.p[0].deck.push(id);
    }
    let rng = g.rng.clone();
    g.apply([2, 1, 10, -1]).unwrap();
    assert!(g.p[0].grave.contains(&x));
    assert_eq!(g.p[0].deck.len(), 98); // Deathrattle draws once.
    assert_eq!(g.p[0].shuffles, 0);
    assert_eq!(g.rng, rng);
}

#[test]
fn harbinger_only_triggers_on_return_and_full_hand_destroys() {
    tests::game();
    let mut g = setup(&["harbinger", "2", "", "", "EDR_781", ""]);
    let x = g.p[0].board[0];
    let rng = g.rng.clone();
    g.gain(0, "EDR_781").unwrap();
    for _ in 1..10 {
        g.gain(0, "CS2_065").unwrap();
    }
    g.return_minion(0, x, 0, 0).unwrap();
    g.flush().unwrap();
    assert!(g.p[0].grave.contains(&x));
    assert!(g.p[0].board.is_empty());
    assert_eq!(g.rng, rng);
}

#[test]
fn echo_restores_the_first_summon_and_debit_on_a_late_failure() {
    tests::game();
    let mut g = setup(&["echo", "225", "", "END_005", "", "", "", "4"]);
    // The real draw now succeeds. Inject a rejected second entry only in this duel.
    g.reject_summon = Some("CORE_OG_044");
    let action = [2, 1, 0, -1];
    let saved = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.rng.clone(),
        g.events.clone(),
    );
    let mut probe = g.clone();
    let result = probe.resolve(action, 0);
    assert_eq!(probe.e[probe.p[0].board[0]].name(), "EDR_459");
    assert_eq!(probe.p[0].corpses, 0);
    assert_eq!(result, Err(5));
    assert_eq!(probe.e.last().unwrap().name(), "CORE_OG_044");
    assert_eq!(g.apply(action), Err(5));
    assert_eq!(
        saved,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone()
        )
    );
    assert_eq!(g.p[0].corpses, 4);
    assert_eq!(g.p[0].mana, 10);
}

#[test]
fn serpent_uses_the_current_board_stay_including_forced_attacks() {
    tests::game();
    let mut g = setup(&["serpent", "1", "CS2_101t,CS2_101t", "", "TTN_907", ""]);
    let x = g.p[0].board[0];
    let hero = g.p[1].hero;
    g.combat(0, x, hero).unwrap();
    assert_eq!(g.e[x].attacks, 0);
    assert!(!g.qualifies(0, x, 0).unwrap());
    let mut returned = g.clone();
    g.apply([1, 0, 0, 0]).unwrap();
    assert!(g.p[0].hand.is_empty());
    returned.return_minion(0, x, 0, 0).unwrap();
    returned.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(returned.p[0].board[0], x);
    returned.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(returned.p[0].hand.len(), 2);
}

#[test]
fn supplied_spell_identity_tracks_board_stay_and_visibility() {
    tests::game();
    let mut g = setup(&["supply", "5", "", "", "TLC_241", ""]);
    let source = g.p[0].board[0];
    let spell = g.p[0].hand[0];
    assert!(!g.e[spell].known);
    let before = g.e.len();
    g.apply([2, 1, 10, -1]).unwrap();
    assert_eq!(g.e.len(), before);
    assert_eq!(g.p[0].hand, [spell]);
    assert!(g.e[spell].known);
    g.copy_to_hand(0, spell).unwrap();
    let copy = g.p[0].hand[1];
    assert!(!g.e[copy].known);
    g.take_control(1, source);
    g.flush().unwrap();
    assert_eq!(g.p[0].hand, [copy]);
    let replacement = g.p[1].hand[0];
    assert_ne!(replacement, spell);
    assert!(!g.e[replacement].known);
    assert_eq!(g.e[replacement].name(), "TLC_241t");
    g.p[1].hand.clear();
    g.p[1].deck.push(replacement);
    g.flush().unwrap();
    assert!(g.p[1].hand.is_empty());
    g.silence_minion(source);
    g.flush().unwrap();
    assert!(g.supplies.is_empty());
    assert!(g.p[1].deck.contains(&replacement));
    g.apply([2, 1, 20, -1]).unwrap();
    assert!(g.p[0].hand.is_empty());
    assert!(g.p[0].grave.contains(&copy));
}

#[test]
fn murloc_quote_and_rejected_play_keep_the_paid_keyword_and_order() {
    tests::game();
    let mut g = setup(&["prices", "29", "", "CORE_CS2_029", "WON_317", ""]);
    let id = g.p[0].hand[0];
    g.add_price(0, Price::NextSpell(2));
    g.add_price(0, Price::NextMurloc { shield: true });
    g.add_price(0, Price::MinionsFive);
    assert_eq!(g.cost(0, id), 2);
    let before = (
        g.audit(),
        g.p[0].prices.clone(),
        g.rng.clone(),
        g.view(0),
        g.view(1),
    );
    if !book().faces["JAIL_987"].card.playable() {
        assert_eq!(g.apply([2, 1, 10, -1]), Err(5));
        assert_eq!(
            before,
            (
                g.audit(),
                g.p[0].prices.clone(),
                g.rng.clone(),
                g.view(0),
                g.view(1)
            )
        );
    }
    let m = g.gain(0, "CS2_065").unwrap();
    g.e[m].added_tribe = Some("murloc");
    assert_eq!(g.cost(0, m), 5);
    assert_eq!(g.generated_cost(0, g.e[m].f, 0), 5);
    g.add_price(0, Price::NextMurloc { shield: false });
    assert_eq!(g.cost(0, m), 4);
    assert_eq!(g.generated_cost(0, g.e[m].f, 0), 5);
    let token = g.spawn(0, "CORE_EX1_509", 0).unwrap();
    assert!(!g.e[token].has(SHIELD));
    assert_eq!(g.cost(0, m), 4);
    g.apply([2, 2, 0, 0]).unwrap();
    assert!(g.e[m].has(SHIELD));
    assert_eq!(g.cost(0, id), 2);
    assert_eq!(g.generated_cost(0, &book().faces["CORE_EX1_509"], 0), 5);
    assert_eq!(g.p[0].prices.len(), 2);
}

#[test]
fn huckster_preserves_a_failing_opponent_class_ticket() {
    tests::game();
    let mut g = setup(&["huckster", "29", "", "CORE_CS2_029", "WON_317", ""]);
    let ticket = g.clone().pick("opponent_class2", 1, true).unwrap()[0];
    assert_eq!(ticket, "JAIL_987");
    if !book().faces[ticket].card.playable() {
        let before = (
            g.audit(),
            g.view(0),
            g.view(1),
            g.events.clone(),
            g.rng.clone(),
        );
        assert_eq!(g.apply([2, 1, 10, 0]), Err(5));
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

#[test]
fn forger_preview_is_private_and_never_skips_a_blocked_draw() {
    tests::game();
    let mut g = setup(&["forger", "5", "", "JAIL_986", "", ""]);
    let before = |g: &Duel| {
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.legal(0),
            g.rng.clone(),
            g.events.clone(),
        )
    };
    // Probe after payment and arrival. Pick the same physical ticket as Python.
    let mut preview = g.clone();
    let x = preview.p[0].hand.remove(0);
    preview.p[0].board.push(x);
    preview.p[0].mana -= 2;
    let snapshot = before(&preview);
    let offered = preview.temporary_spells(0).unwrap();
    assert_eq!(snapshot, before(&preview));
    assert_eq!(offered.len(), 403);
    assert!(!offered.contains(&"CORE_RLK_567"));
    let name = offered[preview.rng.below(offered.len())];
    assert_eq!(name, "TIME_016");
    assert!(book().faces[name].card.playable());
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), name);
    assert_eq!(g.forger_offers, [offered.clone()]);
    // The preview must still expose the original distribution, including
    // any remaining unsupported ticket, without committing a failed draw.
    if let Some(index) = offered
        .iter()
        .position(|c| !book().faces[c].card.playable())
    {
        let mut blocked = setup(&["forger", "5", "", "JAIL_986", "", ""]);
        let seed = (0..100000)
            .find(|&s| Random::new(s).below(offered.len()) == index)
            .unwrap();
        blocked.rng = Random::new(seed);
        let saved = before(&blocked);
        assert_eq!(blocked.apply([2, 1, 0, 0]), Err(5));
        assert_eq!(saved, before(&blocked));
        assert!(blocked.forger_offers.is_empty());
    }
    let mut g = setup(&["empty", "5", "", "JAIL_986", "", ""]);
    g.p[0].allowed_kind = Some("minion");
    let rng = g.rng.clone();
    g.apply([2, 1, 0, 0]).unwrap();
    assert!(g.forger_offers[0].is_empty());
    assert_eq!(rng, g.rng);
    assert!(g.p[0].hand.is_empty());
}

#[test]
fn watfin_offer_hides_mark_and_delivers_once() {
    tests::game();
    let offer = |seed| {
        let mut g = setup(&["wat", seed, "", "JAIL_EVENT_100", "", ""]);
        g.apply([2, 1, 0, 0]).unwrap();
        assert!(g.view(0).contains(&-5));
        assert!(!g.view(1).contains(&-5));
        g
    };
    let mut g = offer("1");
    let src = g.p[0].board[0];
    assert_eq!(g.wait.as_ref().unwrap().options[2].0, "CATA_185");
    if !book().faces["CATA_185"].card.playable() {
        let before = (
            g.audit(),
            g.view(0),
            g.view(1),
            g.rng.clone(),
            g.events.clone(),
        );
        assert_eq!(g.apply([5, 0, 0, 4]), Err(5));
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
    for _ in 0..10 {
        g.gain(0, "CS2_008").unwrap();
    }
    g.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.p[0].hand.len(), 10);
    let burned = *g.p[0].grave.last().unwrap();
    assert_eq!((g.e[burned].name(), g.e[burned].discount), ("TLC_244", 1));
    assert_eq!((g.e[src].atk, g.e[src].hp), (4, 3));
    assert!(!g.view(0).contains(&-5));

    let mut g = offer("46");
    g.apply([5, 0, 0, 4]).unwrap();
    let x = g.p[0].hand[0];
    assert_eq!(
        (g.e[x].name(), g.e[x].extra().display_name),
        ("BE_993", Some("碎裂扫荡者"))
    );
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.e[x].extra().display_name, Some("碎裂扫荡者"));
    g.silence_minion(x);
    assert_eq!(g.e[x].extra().display_name, None);
    for (seed, mask, extra) in [("83", 1, Some("beast")), ("67", 2, None), ("164", 2, None)] {
        let mut g = offer(seed);
        let src = g.p[0].board[0];
        g.apply([5, 0, 0, mask]).unwrap();
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].added_tribe, extra);
        assert_eq!((g.e[src].atk, g.e[src].hp), (4, 3));
    }
}

#[test]
fn starting_hand_is_frozen_and_returns_physical_cards_in_order() {
    tests::game();
    let mut g = setup(&["fins_test", "131", "1"]);
    for _ in 0..2 {
        g.apply([5, 0, 0, 0]).unwrap();
    }
    let first = g.p[0].starting_hand.clone().unwrap();
    assert_eq!(&*first, ["EDR_999", "TIME_EVENT_300", "CAP_805"]);
    assert_eq!(g.p[0].hand.len(), first.len() + 1);
    assert_eq!(
        g.p[1].starting_hand.as_ref().unwrap().last(),
        Some(&"GAME_005")
    );
    let saved = g.p[0].hand.clone();
    g.e[saved[1]].discount = 3;
    g.e[saved[2]].known = true;
    g.gain(0, "TIME_706").unwrap();
    g.p[0].mana = 10;
    g.apply([2, 5, 0, 0]).unwrap();
    assert_eq!(g.p[0].hand.len(), 3);
    for (&x, &name) in g.p[0].hand.iter().zip(first.iter()) {
        assert_eq!(g.e[x].name(), name);
        assert_eq!(g.e[x].discount, 0);
        assert!(!saved.contains(&x));
    }
    let added = g.draw(0).unwrap();
    let mut replay = g.clone();
    for d in [&mut g, &mut replay] {
        d.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(d.p[0].hand, saved);
        assert!(!d.e[saved[2]].known);
        assert_eq!(d.e[saved[1]].discount, 3);
        assert!(!d.p[0].grave.contains(&added));
        assert!(d.p[0].extra().saved_hands.is_empty());
    }
    assert_eq!(g.audit(), replay.audit());
}

#[test]
fn starting_hand_distinguishes_missing_opening_from_empty_and_rolls_back() {
    tests::game();
    let mut g = setup(&["absent", "2", "", "TIME_706,CS2_065", "", ""]);
    let before = (g.audit(), g.view(0), g.view(1), g.legal(0), g.rng.clone());
    assert_eq!(g.apply([2, 1, 0, 0]), Err(5));
    assert_eq!(
        before,
        (g.audit(), g.view(0), g.view(1), g.legal(0), g.rng.clone())
    );
    let saved = g.p[0].hand[1];
    g.p[0].starting_hand = Some(std::sync::Arc::from([]));
    g.apply([2, 1, 0, 0]).unwrap();
    assert!(g.p[0].hand.is_empty());
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].hand, [saved]);
}

#[test]
fn magmaw_finite_supply_and_board_stays() {
    tests::game();
    let mut g = setup(&["maw", "31", "", "CATA_550", "", ""]);
    assert!(!g.view(1).contains(&-4));
    g.apply([2, 1, 0, 0]).unwrap();
    let body = g.p[0].board[0];
    assert_eq!(g.e[body].remaining, 93);
    assert!(g.view(1).ends_with(&[-4, 1, 10, 93]));
    for dead in 1..=99 {
        let limb = g.p[0].board[1];
        g.e[limb].hp = 0;
        g.reaction_count = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[body].remaining, 93u8.saturating_sub(dead));
    }
    assert_eq!(g.p[0].board, [body]);
    assert_eq!(g.p[0].deaths.len(), 99);
    assert!(g.view(0).ends_with(&[-4, 1, 10, 0]));
    let copy = g.copy_current(1, body, 0).unwrap();
    assert_eq!(g.e[copy].remaining, 93);
    assert_eq!(g.p[1].board.len(), 7);
    assert_eq!(g.e[body].remaining, 0);
    g.silence_minion(body);
    let silent = g.copy_current(0, body, 1).unwrap();
    assert!(g.e[silent].silent);
    assert_eq!(g.p[0].board, [body, silent]);
    assert!(g.view(0).ends_with(&[-4, 1, 20, 93]));
}

#[test]
fn magmaw_rechecks_control_dormancy_and_stale_refills() {
    tests::game();
    let mut g = setup(&["maw", "31", "", "CATA_550", "", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    let body = g.p[0].board[0];
    g.e[body].dormant = 1;
    g.take_control(1, body);
    g.flush().unwrap();
    assert_eq!(g.p[1].board, [body]);
    assert_eq!(g.e[body].remaining, 93);
    g.e[body].dormant = 0;
    g.flush().unwrap();
    assert_eq!(g.e[body].remaining, 87);
    assert_eq!(g.p[1].board.len(), 7);
    let old = g.e[body].order;
    g.return_minion(1, body, 1, 0).unwrap();
    g.p[1].hand.clear();
    g.summon(1, body, 0).unwrap();
    assert_eq!(g.e[body].remaining, 99);
    assert!(!g.refill(1, body, old, 99).unwrap());
    assert_eq!(g.e[body].remaining, 99);
}

#[test]
fn upgraded_companion_pool_preserves_all_beast_tickets() {
    tests::game();
    let mut tested = 0;
    for tier in 4..=11 {
        let key = format!("cycle{tier}");
        for &name in &book().pools[key.as_str()] {
            if !book().faces[name]
                .tribes
                .split(',')
                .any(|x| matches!(x, "all" | "beast"))
            {
                continue;
            }
            let mut g = setup(&["companions", "31", "", "", "", ""]);
            g.summon_companion(0, name)
                .unwrap_or_else(|err| panic!("{name}: {err}"));
            g.flush().unwrap();
            assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == name));
            tested += 1;
        }
    }
    assert_eq!(tested, 87);
}

#[test]
fn trial_crafting_keeps_private_choices_and_checks_countdown_capacity() {
    tests::game();
    let mut g = setup(&["trial", "6", "CS2_065,CORE_EX1_012", "CAP_405", "", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    for mask in [1, 2] {
        assert!(g.view(0)[6] > 0);
        assert_eq!(g.view(1)[6], 0);
        let mut fork = g.clone();
        for game in [&mut fork, &mut g] {
            game.apply([5, 0, 0, mask]).unwrap();
        }
        assert_eq!(g.audit(), fork.audit());
        assert_eq!(g.view(0), fork.view(0));
        assert_eq!(g.rng, fork.rng);
    }
    let mut immediate = g.clone();
    g.apply([5, 0, 0, 2]).unwrap();
    immediate.apply([5, 0, 0, 4]).unwrap();
    assert_eq!(g.view(1), immediate.view(1));
    assert_eq!(g.p[0].discovered_turn, 0);
    for game in [&mut g, &mut immediate] {
        let hero = game.p[0].hero;
        for _ in 0..5 {
            game.install_timer(0, hero, Ongoing::Apple, 2);
        }
    }
    assert!(!g.legal(0).iter().any(|a| a[0] == 2));
    assert!(immediate.legal(0).contains(&[2, 1, 0, -1]));
}

#[test]
fn kong_zo_keeps_the_chosen_identity_private_until_delivery() {
    tests::game();
    let mut g = setup(&["kong", "1", "", "EDR_517", "TLC_483", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    let mut alternative = g.clone();
    g.apply([5, 0, 0, 1]).unwrap();
    alternative.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.view(1), alternative.view(1));
    assert!(g.p[0].hand.is_empty() && g.p[1].deck.is_empty());
    let mut keep = g.clone();
    g.apply([5, 0, 0, 2]).unwrap();
    keep.apply([5, 0, 0, 1]).unwrap();
    let x = g.p[1].deck[0];
    assert_eq!(g.e[x].name(), keep.e[keep.p[0].hand[0]].name());
    assert_eq!(g.e[x].discount, 1);
    assert_eq!(g.rng, keep.rng);
}

#[test]
fn replicator_requires_the_same_killer_through_death_resolution() {
    tests::game();
    let mut original = setup(&["replicator", "1", "", "", "BT_734", "CATA_185,FP1_031"]);
    let killer = original.p[0].board[0];
    let target = original.p[1].board[0];
    original.destroy_by(killer, target);
    for k in 0..4 {
        let mut g = original.clone();
        match k {
            0 => g.transform_into(killer, "BT_734").unwrap(),
            1 => g.take_control(1, killer),
            2 => {
                g.return_minion(0, killer, 0, 0).unwrap();
                g.p[0].hand.clear();
                g.summon(0, killer, 0).unwrap();
            }
            _ => {
                g.silence_minion(killer);
            }
        }
        let before = g.order;
        g.deaths().unwrap();
        if k == 3 {
            assert_eq!(g.e[killer].name(), "CATA_185");
            assert_eq!(g.order, before + 1);
        } else {
            assert_eq!(g.e[killer].name(), "BT_734");
        }
    }
}

#[test]
fn acolyte_cost_links_follow_the_original_only_and_restore_in_any_order() {
    tests::game();
    let mut g = setup(&["links", "1", "", "END_018,Core_CS2_200", "", ""]);
    let target = g.p[0].hand[1];
    g.e[target].discount = 2;
    g.apply([2, 1, 0, 0]).unwrap();
    let source = g.p[0].board[0];
    let copy = g.copy_to_hand(0, target).unwrap();
    assert_eq!(g.quoted_cost(0, copy), i64::from(i32::MAX));
    let carrier = g.copy_current(0, source, usize::MAX).unwrap();
    g.e[target].discount += 1;
    assert_eq!(g.cost(0, target), i32::MAX - 1);
    g.shuffle_hand_card(0, 0, target, false);
    assert_eq!(g.draw(0), Some(target));
    g.e[carrier].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.cost(0, target), 3);
    assert_eq!(g.cost(0, copy), i32::MAX);
    g.e[target].set_cost(0);
    g.e[source].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.cost(0, target), 0);
    let e = &mut g.e[target];
    e.set_cost(6);
    e.lock_cost(1);
    e.discount += 2;
    e.lock_cost(2);
    e.discount += 1;
    let mut other = e.clone();
    e.release_cost(1);
    assert_eq!(e.local_cost(), i32::MAX - 1);
    e.release_cost(2);
    assert_eq!(e.local_cost(), 3);
    other.release_cost(2);
    assert_eq!(other.local_cost(), i32::MAX - 3);
    other.release_cost(1);
    assert_eq!(other.local_cost(), 3);
}

#[test]
fn discovery_requires_the_same_residence_and_checks_listeners_after_entry() {
    tests::game();
    let mut g = setup(&["delivery", "3", "", "", "TLC_483", ""]);
    let x = g.gain(0, "CORE_EX1_012").unwrap();
    g.note_discovery(0, x);
    g.shuffle_hand_card(0, 0, x, false);
    assert_eq!(g.draw(0), Some(x));
    g.flush().unwrap();
    assert_eq!(g.e[x].discount, 0);
    g.note_discovery(0, x);
    let provider = g.p[0].board[0];
    g.silence_minion(provider);
    g.flush().unwrap();
    assert_eq!(g.e[x].discount, 0);
}

#[test]
fn raider_discounts_one_delivered_card_not_the_copy_or_burn() {
    tests::game();
    let mut g = setup(&["stalker", "7", "", "FIR_924,CORE_BT_156", "TLC_483", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([5, 0, 0, 2]).unwrap();
    let (top, copy) = (g.p[0].deck[0], g.p[0].hand[1]);
    assert_eq!(g.e[top].name(), g.e[copy].name());
    assert_eq!(g.e[top].discount, g.e[copy].discount + 1);
    let mut g = setup(&["conflux", "3", "", "TIME_436t2", "CORE_DAL_575,TLC_483", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([7, 10, 0, 0]).unwrap();
    g.apply([5, 0, 0, 1]).unwrap();
    let (one, two) = (g.p[0].board[3], g.p[0].board[4]);
    assert_eq!(g.e[one].name(), g.e[two].name());
    assert_eq!(
        (
            g.e[one].discount,
            g.e[two].discount,
            g.e[g.p[0].hand[0]].discount
        ),
        (1, 0, 0)
    );
    let mut g = setup(&[
        "burn",
        "1",
        "CORE_EX1_012",
        "CORE_DS1_184,CORE_EX1_012",
        "TLC_483",
        "",
    ]);
    // Tracking is a spell and has no board insertion position.
    g.apply([2, 1, 0, -1]).unwrap();
    while g.p[0].hand.len() < 10 {
        g.gain(0, "CORE_EX1_012").unwrap();
    }
    let original = g.p[0].deck[0];
    g.apply([5, 0, 0, 1]).unwrap();
    assert!(g.p[0].grave.contains(&original));
    assert!(g.p[0].hand.iter().all(|&x| g.e[x].discount == 0));
}

#[test]
fn jumpscare_shuffles_the_unselected_bindings_once_up_to_capacity() {
    tests::game();
    let mut g = setup(&["jump", "1", "", "EDR_882", "", ""]);
    g.apply([2, 1, 0, -1]).unwrap();
    let wait = g.wait.as_ref().unwrap();
    assert_eq!(g.view(1)[6], 0);
    let Choice::Gift(gifts, _) = wait.kind else {
        panic!()
    };
    let chosen = gifts.iter().position(|&k| k != 7).unwrap();
    let rest: Vec<_> = wait
        .options
        .iter()
        .zip(gifts)
        .enumerate()
        .filter_map(|(k, (&(name, _), gift))| (k != chosen).then_some((name, gift)))
        .collect();
    for spaces in 0..=2 {
        let mut trial = g.clone();
        for _ in 0..99 - spaces {
            let x = trial.alloc("CS2_065").unwrap();
            trial.p[0].deck.push(x);
        }
        let before = trial.e.len();
        trial.apply([5, 0, 0, 1 << chosen]).unwrap();
        assert_eq!(trial.p[0].shuffles, i32::from(spaces > 0));
        assert_eq!(trial.p[0].deck.len(), 99);
        assert_eq!(trial.e.len(), before + 1 + spaces);
        for (k, &(name, gift)) in rest.iter().take(spaces).enumerate() {
            let id = before + 1 + k;
            assert!(trial.p[0].deck.contains(&id));
            let expected = trial.alloc(name).unwrap();
            trial.grant_gift(expected, gift).unwrap();
            let stats = |x: Id| {
                let e = &trial.e[x];
                (
                    e.name(),
                    e.has_gift(),
                    e.flags,
                    e.hp,
                    e.atk,
                    e.discount,
                    e.double_cry,
                    e.nightmare,
                    e.reborn_full,
                )
            };
            assert_eq!(stats(id), stats(expected));
        }
    }
}

#[test]
fn gifts_preserve_deck_identity_and_allocate_independent_copies() {
    tests::game();
    let mut g = setup(&["xavius", "10", "CS2_008,CORE_EX1_012", "EDR_856", "", ""]);
    let original = g.p[0].deck[1];
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(
        g.wait.as_ref().unwrap().options,
        [("CORE_EX1_012", original)]
    );
    assert_eq!(g.view(1)[6], 0);
    let before = g.e.len();
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.e.len(), before);
    assert_eq!(g.p[0].deck[0], original);
    assert_eq!(g.e[original].starting_owner, Some(0));
    assert_eq!((g.e[original].atk, g.e[original].hp), (5, 6));
    assert!(g.e[original].has_gift());
    let mut g = setup(&["stalker", "7", "", "FIR_924,CORE_BT_156", "", ""]);
    let old = g.p[0].hand[1];
    g.apply([2, 1, 0, 0]).unwrap();
    let mut second = g.clone();
    g.apply([5, 0, 0, 2]).unwrap();
    second.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.audit(), second.audit());
    let (top, copy) = (g.p[0].deck[0], g.p[0].hand[1]);
    assert_ne!(top, copy);
    assert!(!g.e[old].has_gift());
    assert!(g.e[copy].has_gift() && g.e[top].has_gift());
    let stats = (g.e[top].atk, g.e[top].hp);
    assert_eq!(stats, (g.e[copy].atk, g.e[copy].hp));
    g.buff(copy, 1, 1);
    assert_eq!(stats, (g.e[top].atk, g.e[top].hp));
}

#[test]
fn theft_late_failure_rolls_back_only_the_second_choice() {
    tests::game();
    let mut g = setup(&["leviathan", "5", "", "CATA_699", "", "CS2_101t,BT_734"]);
    let target = g.p[1].board[0];
    g.e[target]
        .extra_mut()
        .granted_rattles
        .push(Effect::Summon(tests::unsupported_minion()));
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([5, 0, 0, 2]).unwrap();
    let body = g.p[0].board[0];
    assert_eq!(g.e[body].hp, 11);
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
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
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
    assert_eq!((g.e[target].hp, g.e[body].hp), (1, 11));
    for _ in 0..2 {
        g.apply([5, 0, 0, 2]).unwrap();
    }
    assert_eq!(g.e[body].hp, 17);
    assert!(g.wait.is_none());
}

#[test]
fn techysaurus_tracks_physical_hand_plays_not_summons_or_copies_in_hand() {
    tests::game();
    let mut g = setup(&["tech", "9", "", "", "", ""]);
    g.opening_deck(0, &["CS2_065"; 30]).unwrap();
    g.deal_opening(0);
    let x = g.gain(0, "DINO_409").unwrap();
    let original = g.p[0].hand[0];
    g.copy_to_hand(0, original).unwrap();
    let copy = *g.p[0].hand.last().unwrap();
    assert_eq!(g.cost(0, x), 7);
    g.spawn(0, "CS2_065", 0).unwrap();
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.cost(0, x), 7);
    let slot = g.p[0].hand.iter().position(|&id| id == copy).unwrap() + 1;
    g.apply([2, slot as i32, 0, 0]).unwrap();
    assert_eq!(g.cost(0, x), 6);
    g.return_minion(0, original, 0, 0).unwrap();
    g.apply([2, g.p[0].hand.len() as i32, 0, 0]).unwrap();
    assert_eq!(g.cost(0, x), 6);
}

#[test]
fn toki_ignite_is_delivered_and_forced_failure_keeps_rng_and_views() {
    tests::game();
    let mut g = setup(&[
        "lesson_mage_ignite",
        "71",
        "CORE_EX1_012",
        "TIME_861",
        "",
        "",
    ]);
    let mut probe = g.clone();
    assert!(probe
        .pick("toki_mage", 3, true)
        .unwrap()
        .contains(&"SW_110"));
    let mut accepted = g.clone();
    accepted.apply([2, 1, 0, 0]).unwrap();
    let issued = accepted.p[0].extra().issued_spells.last().unwrap();
    assert!(issued.iter().all(|x| accepted.p[0].hand.contains(x)));
    assert!(issued.iter().any(|&x| accepted.e[x].name() == "SW_110"));
    g.reject_gain = Some("SW_110");
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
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
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
}
#[test]
fn drestagath_yogg_native_failure_rolls_back_control_rng_and_play() {
    tests::game();
    let mut g = setup(&["drest", "2", "CORE_EX1_012", "", "BE_703", "BT_734"]);
    g.apply([4, 10, 20, 0]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), "BE_009");
    g.reject_summon = Some("CORE_EX1_012");
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
        g.rng.clone(),
        g.events.clone(),
    );
    let action = [2, 1, 0, 0];
    let mut probe = g.clone();
    probe.resolve(action, 0).unwrap();
    assert_eq!(probe.drive_controlled(), Err(5));
    assert!(probe.p[0].yogg_used);
    assert!(!g.p[0].yogg_used);
    assert_eq!(g.apply(action), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
}

#[test]
fn upgraded_companion_choices_keep_duplicates_and_fill_the_last_dependency() {
    tests::game();
    let mut g = setup(&["pack", "24", "", "MEND_307,MEND_307", "", ""]);
    g.apply([2, 1, 0, -1]).unwrap();
    g.apply([5, 0, 0, 1]).unwrap();
    g.p[0].mana = 10;
    g.apply([2, 1, 0, -1]).unwrap();
    let opts = g.wait.as_ref().unwrap().options.clone();
    assert_eq!(
        opts,
        [("CORE_AV_337", 0), ("CATA_550", 0), ("CORE_AV_337", 0)]
    );
    assert_eq!(g.view(1)[6], 0);
    let mut selected = g.clone();
    selected.apply([5, 0, 0, 2]).unwrap();
    let maw = selected.p[0].board[1];
    assert_eq!(selected.e[maw].name(), "CATA_550");
    assert_eq!(selected.e[maw].remaining, 94);
    assert_eq!(selected.p[0].board.len(), 7);
    let mut twin = g.clone();
    g.apply([5, 0, 0, 1]).unwrap();
    twin.apply([5, 0, 0, 4]).unwrap();
    assert_eq!(g.audit(), twin.audit());
    assert_eq!(g.rng, twin.rng);
    assert_eq!(g.p[0].discovered_turn, 0);
}

#[test]
fn vacant_companions_and_full_board_do_not_materialize_anything() {
    tests::game();
    let mut g = setup(&[
        "empty",
        "10",
        "",
        "MEND_307,MEND_307,MEND_307,MEND_307,MEND_307",
        "",
        "",
    ]);
    for _ in 0..4 {
        g.p[0].mana = 10;
        g.apply([2, 1, 0, -1]).unwrap();
        g.apply([5, 0, 0, 1]).unwrap();
    }
    assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), "TLC_248");
    g.p[0].mana = 10;
    let before = g.rng.clone();
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.wait.as_ref().unwrap().options, [("", 0); 3]);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.rng, before);
    assert_eq!(g.p[0].board.len(), 4);
    let mut g = setup(&[
        "full",
        "7",
        "",
        "MEND_304,CORE_NEW1_031",
        "CS2_065,CS2_065,CS2_065,CS2_065,CS2_065,CS2_065",
        "",
    ]);
    let before = g.rng.clone();
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.rng, before);
}

#[test]
fn leyline_resumes_after_an_opponents_deathrattle_without_requoting() {
    tests::game();
    let mut g = setup(&["ley", "1", "", "MEND_503,MEND_500", "", ""]);
    g.apply([2, 1, 0, 0]).unwrap();
    let carrier = book().recipes[&("TLC_249", "CORE_LOE_039")][1];
    g.spawn(1, carrier, 0).unwrap();
    let next = g.spawn(1, "BT_734", 1).unwrap();
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.actor(), 1);
    assert_eq!(g.e[next].hp, 12);
    assert_eq!(g.e[g.p[1].hero].hp, 27);
    assert_eq!(g.p[0].spells_finished, 0);
    assert_eq!(g.view(0)[6], 0);
    assert_eq!(g.view(1)[6], 3);
    let mut same = g.clone();
    // The first cast already accepted both units. A later upgrade affects only future casts.
    g.p[0].leyline.choose("MEND_505t3").unwrap();
    for d in [&mut g, &mut same] {
        d.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(d.e[next].hp, 8);
        assert_eq!(d.p[0].spells_finished, 1);
        assert_eq!(d.p[0].mana, 2);
        assert!(d.wait.is_none());
        assert_eq!(d.p[1].hand.len(), 1);
    }
    assert_eq!(g.rng, same.rng);
}

#[test]
fn pack_failure_keeps_payment_rng_and_public_views_unchanged() {
    tests::game();
    let mut g = setup(&["pack", "28", "", "CORE_WON_145", "", "BT_734,CS2_065"]);
    g.reject_summon = Some("JAIL_122");
    let action = [2, 1, 0, 0];
    let before = g.clone();
    let mut probe = g.clone();
    assert_eq!(probe.resolve(action, 0), Err(5));
    assert_eq!(probe.e.last().unwrap().name(), "JAIL_122");
    assert!(probe.p[0].board.len() >= 3);
    assert_eq!(g.apply(action), Err(5));
    assert_eq!(g.audit(), before.audit());
    assert_eq!(g.events, before.events);
    assert_eq!(g.rng, before.rng);
    for i in 0..2 {
        assert_eq!(g.view(i), before.view(i));
        assert_eq!(g.legal(i), before.legal(i));
    }
}

#[test]
fn leyline_second_summon_rolls_back_the_first_and_payment() {
    tests::game();
    let mut g = setup(&["ley", "2", "", "MEND_502", "", ""]);
    g.p[0].leyline.choose("MEND_505t").unwrap();
    g.p[0].leyline.choose("MEND_505t3").unwrap();
    // Tier eight is complete, so exercise the successful two-request path first.
    let mut good = g.clone();
    good.apply([2, 1, 0, -1]).unwrap();
    assert!(good.p[0].board.len() >= 2);
    assert_eq!(good.p[0].spells_finished, 1);
    let mut g = setup(&["ley", "2", "", "MEND_506,MEND_503,MEND_502", "", ""]);
    for _ in 0..2 {
        g.apply([2, 1, 0, 0]).unwrap();
    }
    g.p[0].mana = 10;
    let mut accepted = g.clone();
    accepted.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(
        accepted.e[*accepted.p[0].board.last().unwrap()].name(),
        "CAP_806"
    );
    g.rng = Random::new(10);
    g.reject_summon = Some("BE_557");
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
        g.rng.clone(),
        g.events.clone(),
    );
    let action = [2, 1, 0, -1];
    assert!(g.legal(0).contains(&action));
    let mut probe = g.clone();
    assert_eq!(probe.resolve(action, 0), Err(5));
    assert_eq!(probe.e[*probe.p[0].board.last().unwrap()].name(), "EDR_892");
    assert_eq!(probe.e.last().unwrap().name(), "BE_557");
    assert_eq!(g.apply(action), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
    assert_eq!(g.p[0].spells_finished, 0);
}

#[test]
fn leyline_empty_tier_and_full_board_have_different_rng_rules() {
    tests::game();
    let mut g = setup(&["ley", "2", "", "MEND_502", "", ""]);
    for _ in 0..3 {
        g.p[0].leyline.choose("MEND_505t3").unwrap();
    }
    let before = g.rng.clone();
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.rng, before);
    assert!(g.p[0].board.is_empty());
    let mut g = setup(&[
        "ley",
        "2",
        "",
        "MEND_502",
        "CS2_065,CS2_065,CS2_065,CS2_065,CS2_065,CS2_065,CS2_065",
        "",
    ]);
    let mut expected = g.rng.clone();
    expected.below(book().pools["cycle6"].len());
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.rng, expected);
    assert_eq!(g.p[0].board.len(), 7);
}

#[test]
fn wickerfang_captures_a_single_board_stay() {
    tests::game();
    let mut g = setup(&["wicker", "1", "", "", "CATA_139,CATA_139t", ""]);
    let src = g.p[0].board[0];
    let leg = g.p[0].board[1];
    g.buff(leg, 3, 4);
    g.return_minion(0, src, 0, 0).unwrap();
    g.p[0].hand.clear();
    g.summon(0, src, 0).unwrap();
    g.flush().unwrap();
    assert_eq!((g.e[src].atk, g.e[src].max), (0, 5));
}

#[test]
fn zombeast_menu_keeps_quest_slot_and_both_choices_private_until_delivery() {
    tests::game();
    let mut game = setup(&[
        "gate",
        "59",
        "",
        "TLC_EVENT_400,BE_193,CORE_ULD_723,BE_193",
        "",
        "",
    ]);
    let gate = game.p[0].hand[0];
    for action in [[2, 1, 0, -1], [2, 1, 0, 0], [2, 1, 0, 0], [2, 1, 0, 0]] {
        game.apply(action).unwrap();
    }
    for _ in 0..2 {
        assert_eq!(game.p[0].quests, [gate]);
        assert!(!game.p[0].grave.contains(&gate));
        assert_eq!(game.e[gate].progress, 3);
        assert_eq!(game.view(0)[6], 3);
        assert_eq!(game.view(1)[6], 0);
        assert_eq!(game.legal(1), [[0; 4]]); // Only conceding is public.
        assert_eq!(game.p[0].discovered_turn, 0);
        let mut other = game.clone();
        other.apply([5, 0, 0, 1]).unwrap();
        game.apply([5, 0, 0, 2]).unwrap();
        assert_ne!(other.view(0), game.view(0));
        assert_eq!(other.view(1), game.view(1));
    }
    assert!(game.p[0].quests.is_empty());
    assert_eq!(game.p[0].grave, [gate]);
    let x = game.p[0].hand[0];
    assert_eq!(game.e[x].f.parts, Some(["CORE_BT_201", "CS2_171"]));
    assert_eq!(game.cost(0, x), 1);
    assert_eq!(game.p[0].discovered_turn, 0);
}

#[test]
fn crafted_faces_are_playable_but_never_extra_printed_tickets() {
    tests::game();
    let b = book();
    assert_eq!(b.creations.len(), 344 + 1258);
    assert_eq!(b.crafted.len(), 344 + 1258 + 108 + 75);
    assert_eq!(
        b.creations
            .keys()
            .filter(|(kind, _, _)| *kind == craft::DRAGON)
            .count(),
        344
    );
    for (&(template, first, second), &name) in &b.creations {
        let f = b.face(name).unwrap();
        let (a, z) = (&b.faces[first], &b.faces[second]);
        assert_eq!(f.parts, Some([first, second]));
        assert_eq!(
            (f.cost, f.atk, f.hp),
            (a.cost + z.cost, a.atk + z.atk, a.hp + z.hp)
        );
        assert!(!b.faces.contains_key(name));
        if template == craft::BEAST {
            assert!(b.pools["zombie_first"].contains(&first));
            assert!(b.pools["zombie_second"].contains(&second));
            assert_eq!(
                f.tribes,
                if a.tribes == "all" || z.tribes == "all" {
                    "all"
                } else {
                    "beast,undead"
                }
            );
            assert_eq!(f.card.dormant_turns, z.card.dormant_turns);
            assert_eq!(f.flags, a.flags | z.flags);
            let mut g = setup(&["zombeast", "7", "CORE_EX1_012", "", "", "BT_734"]);
            let x = g.gain(0, name).unwrap();
            g.e[x].discount = 3;
            let action = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("no play for {first} + {second}"));
            g.apply(action)
                .unwrap_or_else(|e| panic!("{first} + {second}: {e}"));
            // A discounted Saber can immediately attack the 12/12 and die.
            assert!(
                g.p[0].board.contains(&x)
                    || (first == "EDR_014" && g.p[0].grave.contains(&x) && g.e[x].hp <= 0),
                "unexpected zone for {first} + {second}"
            );
            if f.card.dormant_turns > 0 {
                assert!(g.wait.is_none());
                assert_eq!(g.e[x].dormant, f.card.dormant_turns);
            }
            continue;
        }
        let mut g = setup(&["craft", "7", "", "", "", ""]);
        g.gain(0, name).unwrap();
        let action = [2, 1, 0, 0];
        assert!(g.legal(0).contains(&action), "{first} + {second}");
        g.apply(action)
            .unwrap_or_else(|e| panic!("{first} + {second}: {e}"));
        assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == name));
        assert_eq!(g.wait.is_some(), second == "CORE_WON_096");
    }
}

#[test]
fn crafting_is_private_and_nested_missing_reward_keeps_the_offer() {
    tests::game();
    let mut g = setup(&["craft", "86", "", "CATA_470", "", ""]);
    let mut other = g.clone();
    other.rng = Random::new(64);
    for action in [[2, 1, 0, 0], [5, 0, 0, 2]] {
        for d in [&mut g, &mut other] {
            d.apply(action).unwrap();
            assert_eq!(d.p[0].discovered_turn, 0);
            assert!(d.p[0].hand.is_empty());
        }
        assert_eq!(g.view(1), other.view(1));
        assert_ne!(g.view(0), other.view(0));
    }
    g.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.p[0].discovered_turn, 0);
    g.apply([2, 1, 0, 0]).unwrap();
    let first = g.wait.as_ref().unwrap().options[0].0;
    assert_eq!(first, "TLC_EVENT_400");
    let mut accepted = g.clone();
    accepted.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(
        accepted.e[*accepted.p[0].hand.last().unwrap()].name(),
        first
    );
    assert_eq!(accepted.p[0].discovered_turn, accepted.turn);

    // Keep testing failed nested delivery independently of the shrinking backlog.
    g.wait.as_mut().unwrap().options[0].0 = tests::unsupported_minion();
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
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
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
    g.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.p[0].discovered_turn, g.turn);
}

#[test]
fn archimonde_uses_the_original_opening_and_includes_its_generated_self() {
    tests::game();
    let mut g = Duel::empty(4, 31, 1).unwrap();
    for i in 0..2 {
        g.p[i].hero = g.alloc(["HERO_09", "HERO_02"][i]).unwrap();
        g.p[i].power = g.alloc(["HERO_09bp", "HERO_02bp"][i]).unwrap();
        g.opening_deck(i, &["CS2_065"; 30]).unwrap();
    }
    g.finish_opening_decks().unwrap();
    g.apply([5, 0, 0, 0]).unwrap();
    g.apply([5, 0, 0, 0]).unwrap();
    g.p[0].mana = 10;
    g.p[0].max = 10;
    let original = g.p[0].hand[0];
    let added = g.gain(0, "CS2_065").unwrap();
    let arch = g.gain(0, "GDB_128").unwrap();
    for x in [original, added, arch] {
        let slot = g.p[0].hand.iter().position(|&id| id == x).unwrap() + 1;
        let a = [2, slot as i32, 0, g.p[0].board.len() as i32];
        assert!(g.legal(0).contains(&a));
        g.apply(a).unwrap();
    }
    let faces: Vec<_> = g.p[0].board.iter().map(|&x| g.e[x].name()).collect();
    assert_eq!(
        faces,
        ["CS2_065", "CS2_065", "GDB_128", "CS2_065", "GDB_128"]
    );
    let mut unknown = setup(&["archimonde", "1", "", "GDB_128", "", ""]);
    let before = unknown.audit();
    assert_eq!(unknown.apply([2, 1, 0, 0]), Err(5));
    assert_eq!(unknown.audit(), before);
}

#[test]
fn mimiron_quotes_all_tech_without_peeking_or_advancing_rng() {
    tests::game();
    let pool = &book().pools["mimiron"];
    assert_eq!(pool.len(), 13);
    for &c in pool {
        assert!(book().faces[c].card.playable(), "{c}");
    }
    let mut a = setup(&["mim", "4", "CORE_EX1_012", "BE_588", "CORE_GVG_103", ""]);
    let mut b = setup(&[
        "mim",
        "4",
        "CORE_GVG_085",
        "BE_588",
        "CORE_GVG_103",
        "",
        "BT_734,CS2_065,CORE_DAL_575",
    ]);
    let rng = a.rng.clone();
    for g in [&mut a, &mut b] {
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.rng, rng);
        let menu = &g.wait.as_ref().unwrap().options;
        assert_eq!(menu.len(), 3);
        for k in 0..3 {
            let mut branch = g.clone();
            branch.apply([5, 0, 0, 1 << k]).unwrap();
            assert_eq!(branch.e[branch.p[0].hand[0]].name(), menu[k].0);
        }
    }
    assert_eq!(a.wait.unwrap().options, b.wait.unwrap().options);
}

// Replay one actual weapon replacement for every ticket without altering
// the pool. The seed search belongs only to the test, never to resolution.
#[test]
fn glaive_all_tickets_resolve_or_leave_the_original_duel_untouched() {
    tests::game();
    let pool = &book().pools["past_demon"];
    assert_eq!(pool.len(), 165);
    let mut seen = std::collections::BTreeSet::new();
    let mut playable = 0;
    let mut missing = 0;
    let play = [2, 1, 0, -1];
    for seed in 0..10000 {
        let mut rng = Random::new(seed);
        let slot = rng.below(pool.len());
        if !seen.insert(slot) {
            continue;
        }
        let name = pool[slot];
        let mut g = setup(&["glaive", &seed.to_string(), "", "TIME_444,FIR_922", "", ""]);
        g.apply(play).unwrap();
        let before = (
            g.audit(),
            g.view(0),
            g.view(1),
            g.legal(0),
            g.rng.clone(),
            g.events.clone(),
        );
        let result = g.apply(play);
        if book().faces.get(name).is_some_and(|f| f.card.playable()) {
            result.unwrap_or_else(|err| panic!("{name} rejected {err}"));
            assert_eq!(g.p[0].hand.len(), 1);
            assert_eq!(g.e[g.p[0].hand[0]].name(), name);
            assert_eq!(g.rng, rng);
            playable += 1;
        } else {
            missing += usize::from(!book().faces.contains_key(name));
            assert_eq!(result, Err(5), "{name}");
            assert_eq!(
                before,
                (
                    g.audit(),
                    g.view(0),
                    g.view(1),
                    g.legal(0),
                    g.rng.clone(),
                    g.events.clone()
                ),
                "{name}"
            );
        }
        if seen.len() == pool.len() {
            break;
        }
    }
    assert_eq!(seen.len(), pool.len());
    assert_eq!(missing, 0);
    assert_eq!(playable, 165);
    println!(
        "Glaive: {playable} delivered, {} unsupported, {missing} missing faces",
        pool.len() - playable - missing
    );
}

#[test]
fn fire_budget_rolls_back_after_an_unsupported_pick() {
    tests::game();
    // Hellfire resolves before Ironforge Portal rolls an unsupported summon.
    let mut g = setup(&["budget", "131468", "", "FIR_959", "", ""]);
    g.reject_summon = Some("CORE_OG_044");
    let mut probe = g.clone();
    assert_eq!(probe.resolve([2, 1, 0, 0], 0), Err(5));
    assert_eq!(probe.e[probe.p[0].hero].hp, 27);
    assert_eq!(probe.e.last().unwrap().name(), "CORE_OG_044");
    let before = (g.audit(), g.view(0), g.view(1), g.legal(0), g.rng.clone());
    let a = [2, 1, 0, 0];
    assert!(g.legal(0).contains(&a));
    assert_eq!(g.apply(a), Err(5));
    assert_eq!(
        before,
        (g.audit(), g.view(0), g.view(1), g.legal(0), g.rng.clone())
    );
    assert!(g.events.is_empty());
}

#[test]
fn dreamwarden_checks_physical_deck_membership() {
    tests::game();
    let mut g = setup(&["warden", "1", "CORE_EX1_012", "EDR_256", "", ""]);
    let mut native = g.clone();
    let original = g.p[0].deck[0];
    let generated = g.alloc("CORE_EX1_012").unwrap();
    g.p[0].deck.push(generated);
    let play = [2, 1, 0, 0];
    native.apply(play).unwrap();
    g.apply(play).unwrap();
    assert_eq!(g.p[0].hand, [generated]);
    assert_eq!(g.p[0].deck, [original]);
    assert!(native.p[0].hand.is_empty());
    let (a, b) = (&g.e[g.p[0].board[0]], &native.e[native.p[0].board[0]]);
    assert_eq!((a.atk, a.hp), (b.atk + 2, b.hp + 2));
}

#[test]
fn champion_preserves_local_rewards_and_does_not_reward_a_copy_or_silence() {
    tests::game();
    let mut g = setup(&["champion", "7", "JAIL_330", "JAIL_330", "JAIL_330", ""]);
    let id = g.p[0].board[0];
    let stats = |g: &Duel, x: Id| (g.e[x].atk, g.e[x].max);
    g.buff_stored_minions(0, 1, 1);
    for x in [g.p[0].deck[0], g.p[0].hand[0]] {
        assert_eq!(stats(&g, x), (5, 5));
    }
    g.buff(id, -1, 2);
    assert_eq!(stats(&g, id), (3, 6));
    g.buff(id, 0, 0);
    g.buff(id, -1, 0);
    assert_eq!(stats(&g, id), (2, 6));
    g.set_stats(id, 3, 1);
    assert_eq!(stats(&g, id), (4, 2));
    let copy = g.copy_current(0, id, usize::MAX).unwrap();
    assert_eq!(stats(&g, copy), (4, 2));
    g.silence_minion(copy);
    g.buff(copy, 1, 1);
    assert_eq!(stats(&g, copy), (4, 4));
}

#[test]
fn jar_copy_is_independent_and_silence_clears_the_captive() {
    tests::game();
    let mut g = setup(&["jar", "7", "", "TLC_841,CS2_065", "", ""]);
    let captive = g.p[0].hand[1];
    g.buff(captive, 3, 2);
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.p[0].hand, [captive]);
    assert_eq!(g.e[captive].name(), "TLC_841t");
    assert_eq!(g.cost(0, captive), 1);
    g.apply([2, 1, 0, 0]).unwrap();
    let copy = g.copy_current(0, captive, usize::MAX).unwrap();
    assert!(g.e[copy].extra().stored_material.is_some());
    g.silence_minion(captive);
    assert!(g.e[captive].extra().stored_material.is_none());
    g.e[captive].hp = 0;
    g.e[copy].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].board.len(), 2);
    let released = g.p[0].board[1];
    assert_ne!(released, captive);
    assert_eq!(
        (g.e[released].name(), g.e[released].atk, g.e[released].hp),
        ("CS2_065", 4, 5)
    );
}

#[test]
fn generated_spell_and_summon_pools() {
    let base = tests::game();
    let b = book();
    for (full, original, source) in [
        ("small_dragon", "whelp_original", "CATA_556"),
        ("dragon", "drake_original", "EDR_462"),
        ("cycle2", "maze_original", "CORE_REV_308"),
        ("legend", "sneed_original", "CORE_GVG_114"),
        ("discover_mech1", "gorilla_original1", "CORE_LOE_039"),
        ("discover_mech2", "gorilla_original2", "CORE_LOE_039"),
    ] {
        assert!(b.pools[full].contains(&source));
        assert!(
            b.pools[original]
                .iter()
                .copied()
                .eq(b.pools[full].iter().copied().filter(|&c| c != source)),
            "{original}"
        );
    }
    assert_eq!(b.pools["fyrakk"].len(), 36);
    assert_eq!(b.pools["plume"], b.pools["fyrakk"]);
    assert_eq!(b.pools["architect1"].len(), 12);
    assert_eq!(b.pools["architect2"].len(), 10);
    for &name in &b.pools["fyrakk"] {
        assert!(b.faces[name].card.playable(), "{name}");
    }
    assert!(b.latest.contains("BE_223"));
    assert!(!b.latest.contains("TIME_063"));
    assert_eq!(b.pools["suffusion"].len(), 50);
    assert!(!b.pools["brightwing"].contains(&"CORE_EX1_189"));
    assert!(b.pools["legend"].contains(&"CORE_EX1_189"));
    assert!(!b.pools["ysondre"].contains(&"EDR_465"));
    assert_eq!(b.pools["witch"].len(), 36);
    for &c in &b.pools["witch"] {
        assert!(b.face(c).unwrap().card.playable(), "{c}");
    }
    for (pool, count) in [
        ("taka", 29),
        ("amalgam_one", 72),
        ("past_one", 281),
        ("tower8", 42),
        ("glaciate1", 15),
        ("glaciate2", 14),
    ] {
        let mut supported = 0;
        assert_eq!(b.pools[pool].len(), count);
        for &c in &b.pools[pool] {
            let mut g = base.clone();
            let id = match g.spawn(0, c, 0) {
                Ok(id) => id,
                Err(5) if pool == "taka" => {
                    assert_eq!(b.face(c).unwrap().card.play, Effect::Missing, "{pool} {c}");
                    continue;
                }
                Err(e) => panic!("{pool} {c}: {e}"),
            };
            supported += 1;
            assert!(g.p[0].board.contains(&id), "{pool} {c}");
            assert_eq!(g.e[id].f.name, c);
        }
        println!("{pool} direct summons: {supported}/{count}");
        assert!(
            supported
                >= match pool {
                    "taka" => 29,
                    "past_one" => 281,
                    _ => count,
                }
        );
    }
}

#[test]
fn original_membership_survives_upgrades_but_not_transform_or_copy() {
    let mut g = tests::game();
    g.p[0].mana = 10;
    g.p[0].hand.clear();
    g.gain(0, "TLC_364").unwrap();
    let upgraded = g.gain(0, "CATA_551").unwrap();
    g.e[upgraded].starting_owner = Some(0);
    g.e[upgraded].upgrade_hand("CATA_551t", 1);
    let changed = g.alloc("CS2_065").unwrap();
    g.e[changed].starting_owner = Some(0);
    g.p[0].board.push(changed);
    g.transform_into(changed, "CATA_551t").unwrap();
    g.silence_minion(changed);
    g.return_minion(0, changed, 0, 0).unwrap();
    let copy = g.copy_to_hand(0, upgraded).unwrap();
    let foreign = g.gain(0, "CATA_551t").unwrap();
    g.e[foreign].starting_owner = Some(1);
    let mut other = g.clone();
    other.e[upgraded].face_replaced = true;
    assert_eq!(g.view(1), other.view(1));
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.cost(0, upgraded), 3);
    for x in [changed, copy, foreign] {
        assert_eq!(g.cost(0, x), 2);
    }

    for (owner, replaced) in [(None, false), (Some(0), true), (Some(1), false)] {
        let mut probe = tests::game();
        probe.p[0].hand.clear();
        probe.gain(0, "EDR_251").unwrap();
        let native = probe.alloc("CORE_CS2_029").unwrap();
        let extra = probe.alloc("CORE_CS2_029").unwrap();
        probe.e[native].starting_owner = Some(0);
        probe.e[extra].starting_owner = owner;
        probe.e[extra].face_replaced = replaced;
        probe.p[0].deck = vec![extra, native];
        probe.apply([2, 1, 0, -1]).unwrap();
        assert_eq!(probe.p[0].hand, [native, extra]);
    }
}

#[test]
fn scheduled_draw_pause_keeps_physical_offers_and_recovers_from_failure() {
    tests::game();
    for (source, pos) in [("BE_250", -1), ("CATA_591", 0)] {
        let mut g = setup(&["edges", "7", "CS2_065,CS2_065,CS2_065", source, "", ""]);
        let unknown = g.alloc(tests::unsupported_minion()).unwrap();
        g.p[0].deck[2] = unknown;
        g.apply([2, 1, 0, pos]).unwrap();
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        let pending = g.wait.as_ref().unwrap();
        assert_eq!(g.view(1)[6], 0);
        let bad = if pos < 0 {
            1
        } else {
            pending
                .options
                .iter()
                .position(|&(_, x)| x == unknown)
                .unwrap()
        };
        let mut replay = g.clone();
        assert_eq!(g.apply([5, 0, 0, 1 << bad]), Err(5));
        assert_eq!(g.audit(), replay.audit());
        assert_eq!(g.rng, replay.rng);
        for i in 0..2 {
            assert_eq!(g.view(i), replay.view(i));
            assert_eq!(g.legal(i), replay.legal(i));
        }
        for game in [&mut g, &mut replay] {
            game.apply([5, 0, 0, 1 << usize::from(bad == 0)]).unwrap();
        }
        assert_eq!(g.audit(), replay.audit());
        assert_eq!(g.p[0].deck.len(), if pos < 0 { 2 } else { 0 });
        assert_eq!(g.p[0].discovered_turn, if pos < 0 { 0 } else { g.turn });
    }
}

#[test]
fn shovel_tracks_the_original_deck_and_only_draws_added_spells() {
    tests::game();
    let play = [2, 1, 0, -1];
    let mut g = setup(&["shovel", "1", "CORE_CS2_062", "JAIL_380,FIR_922", "", ""]);
    let original = g.p[0].deck[0];
    let minion = g.alloc("CORE_EX1_012").unwrap();
    g.p[0].deck.push(minion);
    g.apply(play).unwrap();
    let mut empty = g.clone();
    empty.apply(play).unwrap();
    assert_eq!(empty.p[0].deck, [original, minion]);
    assert!(empty.p[0].hand.is_empty());
    let added = g.alloc("CORE_CS2_062").unwrap();
    g.p[0].deck.push(added);
    g.apply(play).unwrap();
    assert_eq!(g.p[0].hand, [added]);
    assert_eq!(g.p[0].deck, [original, minion]);
}

#[test]
fn rejected_past_demon_rolls_back_weapon_and_rng() {
    tests::game();
    let play = [2, 1, 0, -1];
    let mut g = setup(&["glaive", "223", "", "TIME_444,FIR_922", "", ""]);
    assert_eq!(book().pools["past_demon"].len(), 165);
    g.apply(play).unwrap();
    let mut probe = g.clone();
    assert_eq!(probe.pick("past_demon", 1, true).unwrap(), ["GDB_145"]);
    // Every real ticket is supported. Exercise the failed delivery independently.
    g.reject_gain = Some("GDB_145");
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.legal(0),
        g.rng.clone(),
        g.events.clone(),
    );
    assert_eq!(g.apply(play), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.legal(0),
            g.rng.clone(),
            g.events.clone()
        )
    );
}

#[test]
fn enhanced_thorns_has_one_legal_branch_and_both_effects() {
    tests::game();
    let mut g = setup(&[
        "thorns",
        "1",
        "",
        "EDR_525,FIR_922",
        "",
        "Core_CS2_200,Core_CS2_200",
    ]);
    let id = g.p[0].hand[0];
    g.e[id].both_choices = true;
    let plays: Vec<_> = g
        .legal(0)
        .into_iter()
        .filter(|a| a[0] == 2 && a[1] == 1)
        .collect();
    assert_eq!(plays, [[2, 1, 0, branch("EDR_525:combined", 0)]]);
    g.apply(plays[0]).unwrap();
    g.apply([4, 1, 20, 0]).unwrap();
    assert_eq!(g.p[1].board.len(), 1);
    g.apply([2, 1, 0, -1]).unwrap();
    assert_eq!(g.e[g.p[1].board[0]].hp, 5);
    assert_eq!(g.e[g.p[1].hero].hp, 28);
}

#[test]
fn dusk_draws_added_physical_cards_only() {
    tests::game();
    let mut g = setup(&["dusk", "11", "CS2_065,CS2_065", "TLC_513t", "", ""]);
    let originals = g.p[0].deck.clone();
    g.p[0].starting_hand = Some(vec!["CS2_065", "CS2_065"].into());
    g.e[originals[0]].face_replaced = true;
    let generated = g.alloc("CS2_065").unwrap();
    let foreign = g.alloc("CS2_065").unwrap();
    g.e[foreign].starting_owner = Some(1);
    g.p[0].deck.extend([generated, foreign]);
    g.apply([2, 1, 0, -1]).unwrap();
    g.apply([3, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].deck, originals);
    assert_eq!(g.p[0].hand.len(), 2);
    assert!(g.p[0].hand.contains(&generated) && g.p[0].hand.contains(&foreign));
}

#[test]
fn spell_scenarios() {
    check_scenarios("spells", include_bytes!("../../fixtures/spells.tsv.gz"));
}

#[test]
fn history_scenarios() {
    check_scenarios("history", include_bytes!("../../fixtures/history.tsv.gz"));
}

// Some original Python rejection traces now have valid Rust outcomes.
// Exercise that branch on a fork, then keep checking the recorded unchanged
// parent (including any later actions in the original trace).
fn check_supported_branch(name: &str, g: &Duel, seat: Seat, a: Action) -> bool {
    let mut live = g.clone();
    let before = &g.p[seat];
    match name {
        "morchie_discover_TIME_610"
        | "morchie_hold_TIME_610"
        | "morchie_discover_TIME_602"
        | "morchie_hold_TIME_602" => {
            let x = before.hand[0];
            live.apply(a).unwrap();
            let p = &live.p[seat];
            assert_eq!(p.spells_finished, before.spells_finished + 1);
            assert_eq!(before.mana - p.mana, g.e[x].f.cost);
            assert_eq!(p.hand, before.hand[1..]);
            let board: Vec<_> = p.board.iter().map(|&id| live.e[id].name()).collect();
            assert_eq!(board[0], "END_036");
            if name.ends_with("610") {
                assert_eq!(board[1..], ["TIME_610t2"; 6]);
            } else if name.contains("discover") {
                assert_eq!(board[1..], ["CAP_800"]);
            } else {
                assert_eq!(board.len(), 2);
                assert!(book().pools["wormhole"].contains(&board[1]));
            }
            assert!(live.wait.is_none() && live.reactions.is_empty());
        }
        "story_after_reject" | "umbra_1" => {
            // The changed menu now resolves this former failure. Verify the
            // selected minion, then inject a failure to exercise rollback.
            let c = g.wait.as_ref().unwrap().options[a[3].trailing_zeros() as usize].0;
            live.apply(a).unwrap();
            assert!(live.e[g.e.len()..].iter().any(|x| x.name() == c));
            let mut failed = g.clone();
            failed.reject_summon = Some(c);
            assert_eq!(failed.apply(a), Err(5));
            assert_eq!(failed.audit(), g.audit());
            assert_eq!(failed.rng, g.rng);
            assert_eq!(failed.legal(seat), g.legal(seat));
        }
        "king_repeat" => {
            live.apply(a).unwrap();
            let p = &live.p[seat];
            assert_eq!(p.deck.len() + 1, before.deck.len());
            assert_eq!(p.board.len(), 1);
            assert_eq!(live.e[p.board[0]].name(), "LOE_077");
            assert_eq!(p.hand.len(), 2);
            assert!(p.hand.iter().all(|&x| live.e[x].name() == "CORE_EX1_012"));
        }
        "student_priest" | "student_shaman" => {
            live.apply(a).unwrap();
            let w = live.wait.as_ref().unwrap();
            assert_eq!(w.player, seat);
            assert_eq!(w.options.len(), 3);
            assert!(w
                .options
                .iter()
                .all(|&(c, _)| book().pools["lesson_druid"].contains(&c)));
            let pupil = *live.p[seat].hand.last().unwrap();
            assert_eq!(live.e[pupil].name(), "TIME_704t");
            let choice = w.options[0].0;
            let pick = live
                .legal(seat)
                .into_iter()
                .find(|a| a[0] == 5 && a[1] == 0)
                .unwrap();
            live.apply(pick).unwrap();
            assert_eq!(live.e[pupil].extra().carved, Some(choice));
        }
        "ritual_double" => {
            live.apply(a).unwrap();
            let board: Vec<_> = live.p[seat]
                .board
                .iter()
                .map(|&x| live.e[x].name())
                .collect();
            assert_eq!(board[0], "CORE_DAL_575");
            assert_eq!(board[1..], ["BE_013t5"; 4]);
            assert!(live.wait.is_none());
        }
        "tyrande_return" => {
            let target = g.at(a[2]);
            let enemy = &live.p[1 - seat];
            assert!(enemy.board.contains(&target));
            live.apply(a).unwrap();
            let p = &live.p[1 - seat];
            assert!(!p.board.contains(&target));
            assert_eq!(p.deck.iter().filter(|&&x| x == target).count(), 1);
            assert_eq!(live.p[seat].spells_finished, before.spells_finished + 2);
            assert_eq!(live.defer_deaths, 0);
        }
        "toki_priest" | "toki_shaman" | "toki_fail" => {
            live.apply(a).unwrap();
            let spells = live.p[seat].extra().issued_spells.last().unwrap();
            assert!(spells.iter().all(|&x| live.p[seat].hand.contains(&x)
                && book().pools["toki_mage"].contains(&live.e[x].name())));
            assert_eq!(live.p[seat].hand.len(), before.hand.len() + 2);
        }
        "rajh_air" | "rajh_absent" | "rajh_late_rollback" => {
            live.apply(a).unwrap();
            let options = &live.wait.as_ref().unwrap().options;
            assert!(options.len() >= 2);
            for (k, &(c, _)) in options.iter().enumerate() {
                assert!(book().passive_powers.contains_key(c));
                let mut branch = live.clone();
                branch.apply([5, 0, 0, 1 << k]).unwrap();
                assert_eq!(branch.e[branch.p[seat].power].name(), c);
            }
        }
        "dusk_trade" => {
            let quest = before.quests[0];
            live.apply(a).unwrap();
            assert_eq!(live.e[quest].progress, g.e[quest].progress);
            assert_eq!(live.p[seat].shuffles, before.shuffles);
            assert!(live.p[seat].deck.contains(&before.hand[0]));
        }
        "crystal_grow_death" | "crystal_grow_dual" => {
            let target = g.at(a[2]);
            live.apply(a).unwrap();
            assert!(live.p[seat].grave.contains(&target));
        }
        "trial_46_3" | "trial_16_3" | "trial_96_3" | "trial_67_3" => {
            let spell = before.hand[a[1] as usize - 1];
            assert!(book().trials.faces.contains_key(g.e[spell].name()));
            live.apply(a).unwrap();
            assert!(live.p[seat].grave.contains(&spell));
            assert_eq!(live.p[seat].spells_finished, before.spells_finished + 1);
        }
        "kith_BE_005_2" | "kith_BE_085_2" | "kith_BE_726_2" => {
            live.apply(a).unwrap();
            let owner = 1 - seat;
            assert_eq!(live.active, owner);
            let copies: Vec<_> = live.p[owner]
                .hand
                .iter()
                .copied()
                .filter(|&x| {
                    x >= g.e.len()
                        && book().pools["dominance"].contains(&live.e[x].name())
                        && live.e[x].fixed == Some(1)
                })
                .collect();
            assert!(!copies.is_empty(), "{name}");
        }
        _ if name.starts_with("ysh_") && a[3] == code("BE_784t2") => {
            let source = g.at(a[1]);
            live.apply(a).unwrap();
            assert_ne!(live.e[source].used & 4, 0);
            let p = &live.p[seat];
            let count = if name == "ysh_full" {
                0
            } else if name == "ysh_mult" {
                2
            } else {
                1
            };
            assert_eq!(p.hand.len(), (before.hand.len() + count).min(10));
            if count == 0 {
                assert_eq!(p.board, before.board);
            }
            for &x in &p.hand[before.hand.len()..] {
                let c = live.e[x].name();
                assert!(book().pools["yshaarj"].contains(&c));
                assert!(p
                    .board
                    .iter()
                    .any(|&body| live.e[body].name() == c && body != x));
            }
        }
        _ => return false,
    }
    true
}

fn check_scenarios(key: &str, data: &[u8]) {
    tests::game();
    // Keep the original Python fixtures intact. Versioned rows replace only
    // affected cases. An old move that is no longer legal must be rejected.
    let source = tests::inflate(data);
    let delta = tests::inflate(if key == "history" {
        include_bytes!("../../fixtures/37.2.2/history.tsv.gz")
    } else {
        include_bytes!("../../fixtures/37.2.2/spells.tsv.gz")
    });
    let mut cases = std::collections::BTreeMap::new();
    for data in [&source, &delta] {
        let mut unique = std::collections::HashSet::new();
        for case in data.split("case\t").skip(1) {
            let name = case.split_once('\t').unwrap().0;
            assert!(unique.insert(name));
            cases.insert(name, case);
        }
    }
    let mut obsolete = 0;
    let mut failures = vec![];
    let mut steps = 0;
    let mut tested = std::collections::BTreeSet::new();
    let mut paid_one = std::collections::BTreeSet::new();
    let mut taught = std::collections::BTreeSet::new();
    let mut installed = std::collections::BTreeSet::new();
    let mut carved = std::collections::BTreeSet::new();
    let mut paid = std::collections::BTreeSet::new();
    let mut activated = std::collections::BTreeSet::new();
    for case in cases.into_values() {
        let mut lines = case.lines();
        let header: Vec<_> = lines.next().unwrap().split('\t').collect();
        let name = header[0];
        assert!(tested.insert(name), "duplicate scenario {name}");
        let mut g = setup(&header);
        let mut n = 0;
        for line in lines {
            let mut fields = line.split('\t');
            let what = fields.next().unwrap();
            let seat = fields.next().unwrap().parse::<usize>().unwrap();
            let expected: Vec<i64> = fields.map(|x| x.parse().unwrap()).collect();
            let actual = match what {
                "view" => g.view(seat),
                "legal" => g.legal(seat).into_iter().flatten().map(i64::from).collect(),
                "events" => g.visible_events(seat).flatten().copied().collect(),
                "audit" => g.audit().into_iter().map(i64::from).collect(),
                "forger" => g.forger_offers[seat]
                    .iter()
                    .map(|c| i64::from(code(c)))
                    .collect(),
                "illegal" => {
                    let a: Action = expected
                        .into_iter()
                        .map(|v| i32::try_from(v).unwrap())
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap();
                    assert!(!g.legal(seat).contains(&a), "{name} step {n}");
                    let before = g.audit();
                    assert_eq!(g.apply(a), Err(3));
                    assert_eq!(g.audit(), before);
                    obsolete += 1;
                    steps += 1;
                    continue;
                }
                "step" | "reject" => {
                    let a: Action = expected
                        .into_iter()
                        .map(|n| i32::try_from(n).unwrap())
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap();
                    assert!(g.legal(seat).contains(&a));
                    if what == "reject" {
                        if check_supported_branch(name, &g, seat, a) {
                            steps += 1;
                            n += 1;
                            continue;
                        }
                        // The frozen engine lacked these two summons. Check the exact
                        // live roll, then inject only that failure to verify rollback.
                        let summon = match name {
                            "story_ticket_1_5" => Some(("CS2_065", "YOD_017")),
                            "story_ticket_2_12" => Some(("BT_734", "CFM_854")),
                            _ => None,
                        };
                        if let Some((original, rolled)) = summon {
                            let mut live = g.clone();
                            let hand = live.p[seat].hand.clone();
                            let deck = live.p[seat].deck.clone();
                            live.apply(a).unwrap();
                            let board: Vec<_> = live.p[seat]
                                .board
                                .iter()
                                .map(|&x| live.e[x].name())
                                .collect();
                            assert_eq!(board, [original, "TIME_052", rolled]);
                            assert_eq!(live.p[seat].hand, hand);
                            assert_eq!(live.p[seat].deck, deck);
                            g.reject_summon = Some(rolled);
                        }
                        let before = g.clone();
                        assert_eq!(g.apply(a), Err(5), "{name} step {n}");
                        assert_eq!(g.audit(), before.audit());
                        assert_eq!(g.events, before.events);
                        assert_eq!(g.owner_only_events, before.owner_only_events);
                        assert_eq!(g.rng, before.rng);
                        for viewer in 0..2 {
                            assert_eq!(g.view(viewer), before.view(viewer));
                            assert_eq!(g.legal(viewer), before.legal(viewer));
                        }
                        steps += 1;
                        n += 1;
                        continue;
                    }
                    if a[0] == 7 {
                        activated.insert(g.e[g.at(a[1])].name());
                    }
                    if a[0] == 2 {
                        paid.insert(g.e[g.p[seat].hand[a[1] as usize - 1]].name());
                        let carrier = &g.e[g.p[seat].hand[a[1] as usize - 1]];
                        if carrier.name() == "TIME_704t" && name.starts_with("lesson_") {
                            taught.insert(carrier.extra().carved.expect("missing taught spell"));
                        }
                        if let Some(cid) = name.strip_prefix("carved_").filter(|_| n == 1) {
                            assert_eq!(carrier.extra().carved, Some(cid));
                            carved.insert(cid);
                        }
                    }
                    if let Err(e) = g.apply(a) {
                        failures.push(format!("{name} step {n}: rejected {a:?} code {e}"));
                        break;
                    }
                    if name.starts_with("rajh_power_") && n == 1 {
                        assert!(installed.insert(g.e[g.p[seat].power].name()), "{name}");
                    }
                    if let Some(cid) = name.strip_prefix("one_play_") {
                        assert_eq!((n, seat, a[0], a[1], header[3]), (0, 0, 2, 1, cid));
                        assert!(paid_one.insert(cid));
                    }
                    steps += 1;
                    n += 1;
                    continue;
                }
                _ => panic!("{what}"),
            };
            if expected != actual {
                let k = expected
                    .iter()
                    .zip(&actual)
                    .take_while(|(a, b)| a == b)
                    .count();
                failures.push(format!(
                    "{name} step {n} {what} {seat} [{k}] Python {:?} Rust {:?}",
                    &expected[k..expected.len().min(k + 6)],
                    &actual[k..actual.len().min(k + 6)]
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    if key == "history" {
        assert_eq!((tested.len(), steps), (887, 1507));
        println!("{} historical scenarios, {steps} actions", tested.len());
        return;
    }
    assert!(
        book()
            .elise
            .faces
            .keys()
            .all(|c| paid.contains(c) && activated.contains(c)),
        "missing a crafted location hand play or use"
    );
    assert_eq!(
        paid_one,
        book().pools["amalgam_one"].iter().copied().collect()
    );
    assert!(
        book().trials.faces.keys().all(|c| paid.contains(c)),
        "missing a manufactured trial hand play"
    );
    let unplayed: Vec<_> = book().pools["evolve2"]
        .iter()
        .filter(|&&c| !paid.contains(c))
        .collect();
    assert!(
        unplayed.is_empty(),
        "missing two-cost hand plays {unplayed:?}"
    );
    assert_eq!(
        carved,
        book().pools["carved_nature"].iter().copied().collect()
    );
    assert_eq!(
        taught,
        ["lesson_druid", "lesson_mage", "lesson_rogue"]
            .into_iter()
            .flat_map(|k| book().pools[k].iter().copied())
            .collect()
    );
    assert_eq!(book().passive_powers.len(), 144);
    assert_eq!(installed, book().passive_powers.keys().copied().collect());
    // Frozen deficit at batch 283. A name enters paid only on a real hand
    // submission in a differential scenario. Rejections never count.
    let cohort = [
        "BE_004",
        "BE_009",
        "BE_017",
        "BE_055",
        "BE_086",
        "BE_090",
        "BE_094",
        "BE_143",
        "BE_154",
        "BE_265",
        "BE_287",
        "BE_555",
        "BE_557",
        "BE_565",
        "BE_726",
        "BE_728",
        "BE_784",
        "BE_852",
        "BE_873",
        "CAP_401",
        "CAP_406",
        "CATA_136",
        "CATA_215",
        "CATA_481",
        "CATA_491",
        "CATA_493",
        "CATA_553",
        "CATA_554",
        "CATA_560",
        "CATA_615",
        "CATA_726",
        "CATA_EVENT_110",
        "CORE_AT_062",
        "CORE_BOT_222",
        "CORE_BT_072",
        "CORE_CATA_006",
        "CORE_EX1_312",
        "CORE_KAR_057",
        "CORE_OG_044",
        "CORE_RLK_706",
        "CORE_WON_350",
        "CORE_YOP_001",
        "DINO_414",
        "DINO_415",
        "DINO_424",
        "DINO_433",
        "EDR_060",
        "EDR_259",
        "EDR_271",
        "EDR_455",
        "EDR_468",
        "EDR_487",
        "EDR_519",
        "EDR_531",
        "EDR_845",
        "EDR_873",
        "EDR_941",
        "END_017",
        "END_020",
        "END_036",
        "FIR_928",
        "JAIL_122",
        "JAIL_205",
        "JAIL_303",
        "JAIL_313",
        "JAIL_321",
        "JAIL_330",
        "JAIL_384",
        "JAIL_397",
        "JAIL_474",
        "JAIL_500",
        "JAIL_504",
        "JAIL_510",
        "JAIL_706",
        "JAIL_719",
        "JAIL_831",
        "JAIL_879",
        "JAIL_909",
        "MEND_046",
        "MEND_302",
        "MEND_804",
        "TIME_005",
        "TIME_009",
        "TIME_016",
        "TIME_020",
        "TIME_022",
        "TIME_026",
        "TIME_030",
        "TIME_034",
        "TIME_209",
        "TIME_211",
        "TIME_442",
        "TIME_448",
        "TIME_602",
        "TIME_609",
        "TIME_619",
        "TIME_704",
        "TIME_710",
        "TIME_850",
        "TIME_852",
        "TIME_855",
        "TIME_858",
        "TIME_859",
        "TIME_861",
        "TIME_875",
        "TIME_EVENT_998",
        "TLC_100",
        "TLC_229",
        "TLC_230",
        "TLC_239",
        "TLC_334",
        "TLC_426",
        "TLC_433",
        "TLC_441",
        "TLC_446",
        "TLC_452",
        "TLC_460",
        "TLC_466",
        "TLC_513",
        "TLC_516",
        "TLC_601",
        "TLC_602",
        "TLC_622",
        "TLC_631",
        "TLC_817",
        "TLC_824",
        "TLC_828",
        "TLC_830",
        "TLC_841",
    ];
    for cid in cohort {
        assert!(paid.contains(cid), "missing migrated hand play {cid}");
    }
    for cid in &book().pools["lesson_druid_ten"] {
        assert!(paid.contains(cid), "missing Final Frontier hand play {cid}");
    }
    assert_eq!(tested.len(), 8371);
    assert_eq!(obsolete, 95);
    assert_eq!(steps, 27203);
    println!("{} versioned scenarios, {steps} actions", tested.len());
}
