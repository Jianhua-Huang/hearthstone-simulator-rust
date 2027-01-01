use super::*;

pub(super) fn unique(g: &Duel, i: Seat) -> bool {
    let mut seen = std::collections::HashSet::new();
    g.p[i].deck.iter().all(|&x| seen.insert(g.e[x].name()))
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let death = |body| Card::default().on(Death, body);
    Some(match name {
        "CFM_621" => Card::script(|g, Play { i, id, .. }| {
            if unique(g, i) {
                g.names(
                    Choice::PotionSize,
                    id,
                    vec!["CFM_621t11", "CFM_621t12", "CFM_621t13"],
                );
            }
            Ok(())
        }),
        "GIL_190t" | "GIL_683t" | "TOY_380t2" | "YOD_001t" => Card::default(),
        "BRM_026" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("cycle1", 1, true)?[0];
            g.spawn_by_card(i, 1 - i, c, usize::MAX)
        }),
        "GIL_683" => Card::play(OpponentToken("GIL_683t")),
        "TOY_380" | "TOY_380t" => death(SummonAtSource("TOY_380t2")),
        "BRM_020" => Card::default().on(TargetedByOwnSpell, BuffSelf(1, 1)),
        "GIL_190" => Card::default().on(AllyMinionHealed, Summon("GIL_190t")),
        "DRG_072" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("megafin", 2, true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        })
        .when(Condition::Dragon),
        "ETC_099" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::FinaleEnemy)
        .hand(HandAction::Trade),
        "ICC_027" | "GIL_816" => death(GainRandom("dragon")),
        "ULD_282" => death(GainRandom("cycle1")),
        "DAL_587" => death(GainRandom("wizard6")),
        "BT_341" => Card::default().on(End, GainRandom("dragon")),
        "TTN_715" => Card::default(), // on physical draw
        "LEG_CS3_033" => Card::script(|g, Play { i, .. }| {
            for c in g.sample(&spells::DREAMS, 5) {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "MAW_022" => death(CopyHandPair),
        "CFM_605" => Card::script(|g, Play { id, i, .. }| {
            g.copy_choice(id, 1 - i);
            Ok(())
        })
        .when(Condition::Dragon),
        "WON_066" => Card::script(|g, Play { i, id, .. }| {
            if unique(g, i) {
                let key = g.class_pool(i, "historian")?;
                let options = g.pick(key, 3, false)?;
                g.names(Choice::DragonWave, id, options);
            }
            Ok(())
        }),
        "DRG_089" => Card::script(|g, Play { i, .. }| {
            if unique(g, i) {
                for c in g.pick("dragon", 2, true)? {
                    let x = g.gain(i, c)?;
                    g.e[x].set_cost(0);
                }
            }
            Ok(())
        }),
        "SCH_350" => Card::play(Discover("wizard9")).when(Condition::Combo),
        "ETC_375" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                if first || both {
                    g.tutor(i, Some("beast"), false);
                }
                if !first || both {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, ClassDiscover("cultivator")));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "YOD_001" | "YOD_001ts" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.draw(i);
            }
            if !first || both {
                g.summon_then(i, "YOD_001t", 1, reactions::GroupReward::None);
            }
            Ok(())
        })
        .target(Target::Choose),
        "WW_821" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                for (yes, pool) in [(first || both, "old_small"), (!first || both, "old_large")] {
                    if yes {
                        for _ in 0..2 {
                            g.reactions
                                .push_back(Reaction::Effect(i, id, GainRandom(pool)));
                        }
                    }
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "GIL_586" => Card::script(|g, Play { i, id, t, .. }| {
            let elemental = g.e[t].tribe("elemental");
            g.buff(t, 2, 2);
            if elemental {
                g.reactions
                    .push_back(Reaction::Effect(i, id, GainRandom("old_elemental")));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "VAC_329" => Card::script(|g, Play { i, .. }| {
            for key in ["lesson_naga", "any_spell"] {
                let c = g.pick(key, 1, true)?[0];
                let x = g.gain(i, c)?;
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "DAL_352" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].hand.iter().any(|&x| g.e[x].f.kind == "minion") {
                g.discover(i, id, "old_druid")?;
            } else {
                for c in g.pick("old_druid", 3, false)? {
                    g.gain(i, c)?;
                }
            }
            Ok(())
        }),
        "REV_313" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(i, "coil")?;
            let opts = g.pick(key, 3, false)?;
            g.names(Choice::TurnDiscount, id, opts);
            Ok(())
        }),
        "WW_080" => Card::script(|g, Play { i, id, t, .. }| {
            g.heal_spell(i, t, 5);
            g.reactions
                .push_back(Reaction::Effect(i, id, ClassDiscover("coil")));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "SCH_333" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, ClassDiscover("coil"), usize::MAX)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, DiscountSpell));
            Ok(())
        }),
        "UNG_856" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(1 - i, "opponent_class")?;
            g.discover(i, id, key)
        }),
        "BRM_030" => Card::play(ClassSpellPair(true)),
        "DRG_075" => Card::script(|g, Play { i, .. }| {
            let key = g.class_pool(i, "old_single")?;
            for c in g.pick(key, 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "SCH_230" => Card {
            spellburst: ClassSpellPair(false),
            ..Card::default()
        },
        "VAC_955" => Card::play(Gain("VAC_955t")),
        "VAC_955t" => Card::script(|g, Play { i, id, .. }| {
            g.summon_from_tier(i, (1 + g.e[id].extra().held_upgrades).min(10), 3)
        }),
        "TTN_718" => Card::script(|g, Play { i, .. }| {
            let hand = g.p[i].starting_hand.clone().ok_or(5)?;
            if !hand.is_empty() {
                let c = hand[g.rng.below(hand.len())];
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "LOOT_538" => Card::script(|g, Play { i, .. }| {
            for turn in [1 - i, 1 - i, i, i] {
                g.schedule_turn(turn, Option::None);
            }
            Ok(())
        }),
        "TOY_385" => Card::script(|g, Play { i, .. }| {
            if !g.p[i].extra().zarimi
                && g.p[i]
                    .completed_types
                    .iter()
                    .filter(|(printed, extra)| {
                        printed
                            .split(',')
                            .chain(*extra)
                            .any(|t| matches!(t, "dragon" | "all"))
                    })
                    .count()
                    >= 8
            {
                g.p[i].extra_mut().zarimi = true;
                g.schedule_turn(i, Option::None);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
