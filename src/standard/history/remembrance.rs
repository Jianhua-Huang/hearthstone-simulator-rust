//! Legendary battlecries that use stored cards, turn history and player prices.
use super::*;

fn exchange_spells(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let spells: Vec<_> = g.p[i]
        .hand
        .iter()
        .copied()
        .filter(|&x| g.e[x].f.kind == "spell")
        .map(|x| (x, g.cost(i, x)))
        .collect();
    let Some(low) = spells.iter().map(|p| p.1).min() else {
        return Ok(());
    };
    let high = spells.iter().map(|p| p.1).max().unwrap();
    if low != high {
        for (from, to) in [(low, high), (high, low)] {
            let ties: Vec<_> = spells
                .iter()
                .filter_map(|&(x, c)| (c == from).then_some(x))
                .collect();
            let x = ties[if ties.len() == 1 {
                0
            } else {
                g.rng.below(ties.len())
            }];
            g.e[x].set_cost(to);
        }
    }
    Ok(())
}

fn balinda(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let mut stats = [g.attack(i, id), g.e[id].hp];
    for stat in &mut stats {
        if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "spell") {
            let cost = g.e[x].local_cost();
            if g.living(i, id) {
                g.e[x].set_cost((*stat).clamp(0, i64::from(i32::MAX)) as i32);
                *stat = cost.into();
            }
        }
    }
    if g.living(i, id) {
        g.mask_stats(id, stats[0], stats[1]);
    }
    g.deaths()
}

fn swap_decks(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let [a, b] = &mut g.p;
    std::mem::swap(&mut a.deck, &mut b.deck);
    if g.rule_name(id) == "LOOT_541" {
        g.gain(1 - i, "LOOT_541t")?;
    }
    Ok(())
}

fn keep_expensive(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    for owner in [i, 1 - i] {
        let deck = &g.p[owner].deck;
        if deck.len() <= 8 {
            continue;
        }
        let mut costs: Vec<_> = deck.iter().map(|&x| g.e[x].local_cost()).collect();
        costs.sort_unstable_by(|a, b| b.cmp(a));
        let threshold = costs[7];
        let count = 8 - costs.iter().take_while(|&&n| n > threshold).count();
        let ties: Vec<_> = deck
            .iter()
            .copied()
            .filter(|&x| g.e[x].local_cost() == threshold)
            .collect();
        let keep = if ties.len() == count {
            ties
        } else {
            g.sample(&ties, count)
        };
        // Preserve deck order and queue on-destruction effects after both decks change.
        g.destroy_stored_matching(owner, false, |x, e| {
            e.local_cost() <= threshold && !keep.contains(&x)
        });
    }
    Ok(())
}

fn copy_hand(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let original = g.hide_hand(i);
    if g.rule_name(id) == "SCH_159" {
        g.p[i].extra_mut().saved_hands.push((id, original));
    } else {
        for x in original {
            g.retire_hand_entry(i, x);
            g.p[i].grave.push(x);
        }
    }
    for x in g.p[1 - i].hand.clone() {
        g.copy_to_hand(i, x)?;
    }
    Ok(())
}

pub(super) fn replace_cards(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let kobold = matches!(g.rule_name(id), "LOOT_998k" | "VAC_702t4");
    let spells = g.rule_name(id) == "ICC_811";
    let key = if spells {
        g.class_pool(1 - i, "sands")?
    } else {
        "legend"
    };
    let pool = &book().pools[key];
    let mut ids = g.p[i].hand.clone();
    if spells {
        ids.retain(|&x| g.e[x].f.kind == "spell");
    } else if !kobold {
        ids.extend_from_slice(&g.p[i].deck);
    }
    for x in ids {
        let c = pool[g.rng.below(pool.len())];
        g.order += 1;
        g.e[x] = Piece {
            discount: i32::from(kobold),
            starting_owner: g.e[x].starting_owner,
            face_replaced: true,
            hand_entry_turn: g.e[x].hand_entry_turn,
            residence: g.order,
            cost_origin: g.order,
            ..Piece::new(book().face(c)?)
        };
    }
    Ok(())
}

fn erase_copies(g: &mut Duel, Play { id, t, .. }: Play) -> Checked {
    if t != 0 {
        let key = |c: Name| *book().same_name.get(c).unwrap_or(&c);
        let name = key(g.e[t].name());
        for x in g.all() {
            if key(g.e[x].name()) == name {
                g.destroy_by(id, x);
            }
        }
        g.destroy_stored(true, |e| e.f.kind == "minion" && key(e.name()) == name);
        g.deaths()?;
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "AV_284" => Card::script(balinda),
        "WORK_063" => Card::script(exchange_spells),
        "LOOT_541" | "LOOT_541t" => Card::script(swap_decks),
        "GDB_477" => Card::script(keep_expensive),
        "GIL_198" | "SCH_159" => Card::script(copy_hand),
        "DAL_422" | "ICC_811" => Card::script(replace_cards),
        "DRG_037" => Card::script(erase_copies).target(Target::AnyMinionIfAvailable),
        "BAR_552" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].combo_active {
                g.add_price(i, Price::NextTwoDiscount);
            }
            Ok(())
        }),
        "CFM_687" => Card::script(|g, Play { i, .. }| {
            if super::rewards::unique(g, i) {
                g.add_price(i, Price::NextSpellFree);
            }
            Ok(())
        }),
        "BT_131" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::TurnSpellSet(1));
            Ok(())
        }),
        "NEW1_029" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].extra_mut().free_spells_next_turn = true;
            Ok(())
        }),
        "VAC_524" => Card::script(|g, Play { i, .. }| {
            let due = g.p[i].turns_started + 1;
            for owner in 0..2 {
                g.add_price(owner, Price::SpellFiveUntil(i, due));
            }
            Ok(())
        }),
        "BAR_735" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].healing_this_turn;
            if n > 0 {
                for x in g.minions(1 - i) {
                    g.ability_damage(i, id, x, n);
                }
            }
            Ok(())
        }),
        "BAR_315" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(1 - i, t) {
                let steal = |a: i64, b: i64| if b >= a { (b - a) / 2 + 1 } else { 0 };
                let atk = steal(g.attack(i, id), g.attack(1 - i, t));
                let hp = steal(g.e[id].hp, g.e[t].hp);
                g.buff(t, -atk, -hp);
                g.buff(id, atk, hp);
                g.deaths()?;
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "DEEP_020" => Card::script(|g, Play { i, .. }| {
            if g.singleton_opening(i) {
                g.p[i].extra_mut().double_battlecries = true;
            }
            Ok(())
        }),
        "DEEP_007" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().digs >= 2 {
                for x in g.minions(1 - i) {
                    g.transform_into(x, "LOEA10_3")?;
                }
            }
            Ok(())
        }),
        "DMF_109" => Card::script(|g, Play { i, .. }| {
            g.draw_sequence(i, 1 + g.p[i].extra().triggered_secrets.len() as i64)
        }),
        "DMF_516" => Card::script(|g, Play { i, id, .. }| {
            let picks = g.deck_copy_options(i, false);
            g.offer_for(i, Choice::DrawAllCopies, id, picks);
            Ok(())
        }),
        "DMF_116" => Card::script(|g, p| {
            let Play { i, id, t, .. } = p;
            if t != 0 {
                if g.living(i, id) {
                    g.transform_material(id, g.e[t].name(), Some(t))?;
                    g.mask_stats(id, 4, 4);
                }
                super::targets::silence(g, p)?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "ICC_852" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && !g.p[i].deck.iter().any(|&x| g.e[x].local_cost() == 3) {
                g.transform_material(id, g.e[t].name(), Some(t))?;
                g.mask_stats(id, 3, 3);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "BRM_029" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0
                && g.e[t].f.legend
                && g.p[i]
                    .hand
                    .iter()
                    .any(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
            {
                g.destroy_by(id, t);
                g.deaths()?;
            }
            Ok(())
        })
        .target(Target::LegendaryMinion),
        "DRG_224" => Card::play(SummonPair("DRG_224t")),
        "DRG_224t" => Card::default().on(
            Window::Start,
            Historical(super::wave::Ability::HatchStormDragon),
        ),
        "DRG_224t2" | "LOOT_535t" | "YOD_038t" => Card::default(),
        "DRG_320" => Card::play(ShuffleCopies("DRG_320t", 7, false)),
        "DRG_320t" => Card::play(FromPool("dragon")),
        "ETC_541" => Card::script(|g, Play { i, .. }| {
            let old = std::mem::take(&mut g.p[i].deck);
            g.p[i].grave.extend(old);
            for source in g.p[1 - i].deck.clone() {
                let x = g.alloc(g.e[source].name())?;
                g.e[x] = Piece {
                    copied: true,
                    cost_origin: g.order,
                    ..g.e[source].physical_copy()
                };
                g.e[x].extra_mut().copied_from = Some(source);
                g.p[i].deck.push(x);
            }
            if g.p[i].mana == 0 {
                g.draw(i);
            }
            Ok(())
        }),
        "GDB_846" => Card::script(|g, Play { i, .. }| g.install(i, "GDB_846hp")),

        "TTN_717" => Card::script(|g, Play { i, .. }| g.install(i, "TTN_717t")),

        "LOOT_535" => Card::script(|g, Play { i, .. }| {
            for _ in 0..g.p[i].expensive_casts {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                g.spawn_by_card(i, i, "LOOT_535t", usize::MAX)?;
            }
            Ok(())
        }),
        "OG_121" | "WON_105" => Card::script(|g, Play { i, .. }| {
            for record in g.p[i].extra().discarded_cards.clone() {
                let x = record.create(g)?;
                g.e[x].pay_health = true;
                g.give(i, x);
            }
            Ok(())
        }),
        "RLK_608" => Card::script(|g, Play { i, .. }| {
            if let Some(record) = g.p[1 - i].last_played_spell {
                g.reactions
                    .push_back(Reaction::Replay(i, record, casting::Preference::Any));
            }
            Ok(())
        }),
        "RLK_832" => Card::script(|g, Play { i, .. }| {
            let mut rows: Vec<_> = g.p[i].deaths[g.p[i].deaths_at_end..]
                .iter()
                .filter(|f| f.tribes.split(',').any(|t| matches!(t, "undead" | "all")))
                .map(|f| f.name)
                .collect();
            while g.p[i].board.len() < 7 && !rows.is_empty() {
                let c = rows.remove(g.rng.below(rows.len()));
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "TSC_067" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("azshara_colossal", 3, false)? {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let x = g.alloc(c)?;
                g.p[i].deck.push(x);
            }
            Ok(())
        }),
        "TTN_857" => Card::script(|g, Play { i, .. }| {
            let mask = 1 << g.role(i);
            for atk in 2..=4 {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                let pool: Vec<_> = g.p[i]
                    .deaths
                    .iter()
                    .filter(|f| {
                        f.atk == atk && book().card_roles.get(f.name).is_some_and(|r| r & mask != 0)
                    })
                    .map(|f| f.name)
                    .collect();
                if !pool.is_empty() {
                    let c = pool[g.rng.below(pool.len())];
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "VAC_415" => Card::script(|g, Play { i, .. }| {
            for &r in &g.p[i].extra().last_cards {
                // A replay does not start another replay of the same turn.
                if r.face.name != "VAC_415" {
                    g.reactions
                        .push_back(Reaction::Replay(i, r, casting::Preference::Any));
                }
            }
            Ok(())
        }),
        "YOD_038" => Card::script(|g, Play { i, .. }| {
            if g.p[i].played_quest {
                g.spawn_by_card(i, i, "YOD_038t", usize::MAX)?;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn remembrance_abyss_keeps_eight_expensive_in_original_order() {
        let mut g = fixture(&["GDB_477"]);
        let deck = [
            "CS2_182", "AV_132", "CS2_182", "CS2_182", "CS2_182", "CS2_182", "CS2_182", "CS2_182",
            "CS2_182", "CS2_182",
        ]
        .map(|c| g.alloc(c).unwrap());
        for (k, x) in deck.iter().copied().enumerate() {
            g.e[x].set_cost(if k == 1 {
                1
            } else if k < 4 {
                2
            } else {
                4
            });
        }
        g.p[0].deck = deck.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 8);
        assert!(!g.p[0].deck.contains(&deck[1]));
        assert_eq!(g.p[0].deck[2..], deck[4..]);
        assert_eq!(g.p[1].deck.len(), 8);
    }

    #[test]
    fn remembrance_xyrella_uses_effective_healing_only_for_this_turn() {
        let mut g = fixture(&["BAR_735", "BAR_735"]);
        let h = g.p[0].hero;
        g.e[h].hp -= 2;
        g.heal(0, h, 10);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 3);
        g.apply([1, 0, 0, 0]).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 3);
    }

    #[test]
    fn remembrance_eggs_hatch_at_owner_start_and_portal_replaces_draw() {
        let mut g = fixture(&["DRG_224"]);
        play(&mut g, 1, 0);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == "DRG_224t")
                .count(),
            2
        );
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == "DRG_224t2" && g.e[x].has(RUSH))
                .count(),
            2
        );
        let mut g = fixture(&["DRG_320"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 7);
        let next = g.alloc("CS2_182").unwrap();
        g.p[0].deck.insert(1, next);
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(g.p[0].hand, [next]);
        assert!(g.p[0].board.iter().skip(1).any(|&x| g.e[x].tribe("dragon")));
    }

    #[test]
    fn remembrance_target_restrictions_and_copy_before_silence() {
        let mut g = fixture(&["BRM_029", "DMF_116"]);
        let x = g.spawn(1, "GVG_110", 0).unwrap();
        g.e[x].flags |= TAUNT;
        assert!(g.legal(0).contains(&[2, 1, 0, 0]));
        g.gain(0, "DAL_609").unwrap();
        assert!(!g.legal(0).contains(&[2, 1, 0, 0]));
        assert!(g.legal(0).contains(&[2, 1, 20, 0]));
        play(&mut g, 2, 20);
        let y = g.p[0].board[0];
        assert!(g.e[x].silent);
        assert!(g.e[y].has(TAUNT));
        assert_eq!((g.e[y].name(), g.e[y].atk, g.e[y].hp), ("GVG_110", 4, 4));
        assert_eq!(g.p[0].board.len(), 1);
    }

    #[test]
    fn remembrance_summon_and_return() {
        crate::standard::history_tests::verify_history_plays(definition, [37, 6]);
    }

    #[test]
    fn remembrance_inspect_and_tracking_hide_opponents_options() {
        for (name, expected) in [("TTN_717", "TTN_717t"), ("GDB_846", "GDB_846hp")] {
            let mut g = fixture(&[name]);
            play(&mut g, 1, 0);
            assert_eq!(g.e[g.p[0].power].name(), expected);
            let owner = usize::from(name == "TTN_717");
            let ids = ["CS2_182", "AV_132", "CS2_121"].map(|c| g.alloc(c).unwrap());
            g.p[owner].deck = ids.to_vec();
            g.apply([3, 0, 0, 0]).unwrap();
            assert_eq!(g.view(1)[6], 0);
            if owner == 1 {
                assert_eq!(g.view(0)[7], i64::from(code("CS2_182")));
                let mut keep = g.clone();
                keep.apply([5, 0, 0, 1]).unwrap();
                assert_eq!(keep.p[1].deck, ids);
                g.apply([5, 0, 0, 2]).unwrap();
                assert_eq!(g.p[1].deck, [ids[1], ids[2], ids[0]]);
            } else {
                let x = g.wait.as_ref().unwrap().options[0].1;
                g.apply([5, 0, 0, 1]).unwrap();
                assert_eq!(g.p[0].hand, [x]);
                assert!(!g.p[0].deck.contains(&x));
            }
        }
    }

    #[test]
    fn remembrance_scabbs_consumes_one_charge_per_paid_card() {
        let mut g = fixture(&["GAME_005", "BAR_552", "CS2_182", "CS2_182", "CS2_182"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let mana = g.p[0].mana;
        for k in 0..2 {
            assert_eq!(g.cost(0, g.p[0].hand[0]), 2);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].mana, mana - 2 * (k + 1));
        }
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
    }

    #[test]
    fn remembrance_tide_and_millhouse_end_at_different_boundaries() {
        for (c, own, opponent) in [("VAC_524", 5, 5), ("NEW1_029", 2, 0)] {
            let mut g = fixture(&[c, "CORE_CS2_024"]);
            let b = g.gain(1, "CORE_CS2_024").unwrap();
            play(&mut g, 1, 0);
            let a = g.p[0].hand[0];
            assert_eq!(g.cost(0, a), own);
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(g.cost(1, b), opponent);
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(g.cost(0, a), own);
            assert_eq!(g.cost(1, b), own);
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!((g.cost(0, a), g.cost(1, b)), (2, 2));
        }
    }

    #[test]
    fn remembrance_spent_mana_excludes_free_spells() {
        let mut g = fixture(&["TRL_300", "CORE_CS2_023", "CORE_CS2_023"]);
        let tiger = g.p[0].hand[0];
        assert_eq!(g.cost(0, tiger), 25);
        g.add_price(0, Price::NextSpellFree);
        play(&mut g, 2, 0);
        assert_eq!(g.cost(0, tiger), 25);
        let cost = g.cost(0, g.p[0].hand[1]);
        play(&mut g, 2, 0);
        assert_eq!(g.cost(0, tiger), 25 - cost);
        g.p[0].spell_mana_spent = 25;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board, [tiger]);
    }

    #[test]
    fn remembrance_separate_decks_and_temporary_hands() {
        let mut g = fixture(&["ETC_541"]);
        g.p[0].mana = 7;
        let cards = ["AV_132", "CS2_121"].map(|c| g.alloc(c).unwrap());
        g.p[1].deck = cards.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].deck, cards);
        let copy = g.p[0].hand[0];
        assert_ne!(copy, cards[0]);
        assert_eq!(g.e[copy].name(), "AV_132");
        assert_eq!(g.e[g.p[0].deck[0]].name(), "CS2_121");
        let mut g = fixture(&["SCH_159", "CS2_121"]);
        let original = g.p[0].hand[1];
        g.p[1].hand.clear();
        let x = g.gain(1, "CS2_182").unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_182");
        assert_ne!(g.p[0].hand[0], x);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].hand, [original]);
        assert!(g.p[1].hand.contains(&x));
    }

    #[test]
    fn remembrance_discard_restores_only_discarded_cards() {
        let mut g = fixture(&["OG_121", "CS2_182", "CORE_CS2_023"]);
        for _ in 0..2 {
            g.discard_hand_card(0, g.p[0].hand[1]);
        }
        let burned = g.alloc("CS2_121").unwrap();
        g.p[0].grave.push(burned);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&x| g.e[x].pay_health));
        let mana = g.p[0].mana;
        let h = g.p[0].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].mana, g.e[h].hp), (mana, hp - 4));
    }

    #[test]
    fn remembrance_battlecry_repeats_only_for_singleton_opening() {
        for combo in [false, true] {
            let mut g = fixture(&["DEEP_020", "TRL_504"]);
            g.p[0].original_deck =
                vec!["CS2_182", if combo { "CS2_121" } else { "CS2_182" }].into();
            let n = g.p[1].hand.len();
            play(&mut g, 1, 0);
            play(&mut g, 1, 0);
            assert_eq!(g.p[1].hand.len() - n, if combo { 2 } else { 1 });
        }
    }

    #[test]
    fn remembrance_ransom_swaps_exact_cards_and_shekzara_draws_all() {
        let mut g = fixture(&["LOOT_541"]);
        let decks = [g.p[0].deck.clone(), g.p[1].deck.clone()];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, decks[1]);
        let ransom = *g.p[1].hand.last().unwrap();
        assert_eq!(g.e[ransom].name(), "LOOT_541t");
        g.run_card(1, ransom, 0, -1, usize::MAX).unwrap();
        assert_eq!(g.p[0].deck, decks[0]);
        assert_eq!(g.p[1].deck, decks[1]);
        let mut g = fixture(&["DMF_516"]);
        let deck = ["AV_132", "CS2_182", "AV_132"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = deck.to_vec();
        play(&mut g, 1, 0);
        let k = g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|p| p.0 == "AV_132")
            .unwrap();
        g.apply([5, 0, 0, 1 << k]).unwrap();
        assert_eq!(g.p[0].hand, [deck[0], deck[2]]);
        assert_eq!(g.p[0].deck, [deck[1]]);
    }
}
