//! Generated card scripts. Unregistered identities remain unsupported.
use super::*;

pub(super) fn definition(name: Name) -> Card {
    match name {
        "CORE_EX1_238" | "EX1_238" | "WW_001t" => Card::script(|game, Play { i, id, t, .. }| {
            if game.e[id].name() != "WW_001t" {
                game.overload(i, 1);
            }
            game.ability_damage(i, id, t, game.spell(i, 3));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "TIME_431" => Card::script(|game, Play { i, id, t, .. }| {
            game.heal(i, t, game.e[id].hp);
            Ok(())
        })
        .target(Target::Character),
        "EDR_463" => Card::script(
            |game,
             Play {
                 both, i, t, first, ..
             }| {
                if (first || both) && t != 0 {
                    game.e[t].hp = 0;
                    game.deaths()?;
                }
                if !first || both {
                    let c = game.pick("cycle2", 1, true)?[0];
                    game.spawn_by_card(i, i, c, usize::MAX)?;
                }
                Ok(())
            },
        )
        .target(Target::SmallOrSummon),
        "CORE_AT_055" => Card::script(|game, Play { i, t, .. }| {
            game.heal_spell(i, t, 5);
            Ok(())
        })
        .target(Target::SpellCharacter),
        "CORE_EX1_005" => Card::script(|game, Play { t, .. }| {
            if t != 0 {
                game.destroy_by(game.effect_source, t);
            }
            Ok(())
        })
        .target(Target::LargeIfAny)
        .hand(HandAction::Trade),
        "CATA_564" => Card::script(|game, Play { t, .. }| {
            if t != 0 {
                game.e[t].wingman = true
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "BE_171" => Card::script(|game, Play { i, id, .. }| {
            let name = game.e[id].name();
            if game.e[id].progress == 2 {
                game.spawn_by_card(i, i, name, usize::MAX)?;
            }
            Ok(())
        }),
        "EDR_814" => Card::script(|game, Play { i, id, t, .. }| {
            game.ability_damage(i, id, t, game.spell(i, 2));
            game.deaths()?;
            game.spawn_by_card(i, i, "EDR_810t", usize::MAX)?;
            Ok(())
        })
        .target(Target::SpellCharacter),
        "CORE_UNG_809" => Card::script(|game, Play { i, .. }| {
            game.gain(i, "UNG_809t1")?;
            Ok(())
        }),
        "JAIL_432" => Card::script(|game, Play { i, id, .. }| {
            if game.e[id].progress > 0 {
                for x in game.minions(1 - i) {
                    game.ability_damage(i, id, x, 2)
                }
            }
            Ok(())
        }),
        "TLC_222" => Card::script(|game, Play { i, .. }| {
            let mut used = vec![];
            for _ in 0..2 {
                let candidates: Vec<_> = game.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter_map(|x| {
                        let f = game.e[x].f;
                        (f.kind == "minion"
                            && f.tribes != "-"
                            && !f.tribes.split(',').any(|t| used.contains(&t)))
                        .then_some((x, f.tribes))
                    })
                    .collect();
                if candidates.is_empty() {
                    break;
                }
                let (x, tribe) = candidates[game.rng.below(candidates.len())];
                used.extend(tribe.split(','));
                game.p[i].deck.retain(|&d| d != x);
                game.draw_id(i, x);
                game.buff(x, 1, 1)
            }
            Ok(())
        }),
        "JAIL_801" => Card::script(|game, Play { i, id, t, .. }| {
            game.ability_damage(i, id, t, game.spell(i, 4));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "BE_724" => Card::play(Effect::Larvae(3, false)),
        "BE_720t1" | "BE_720t2" | "BE_720t3" | "BE_720t4" | "BE_720t5" | "BE_720t6"
        | "BE_720t7" | "BE_720t8" | "BE_720t9" | "BE_720t10" | "BE_720t11" => {
            Card::script(|game, Play { i, id, t, .. }| {
                let name = game.e[id].name();
                if game.p[i].played > 1 {
                    match name {
                        "BE_720t1" => game.heal(i, t, 2),
                        "BE_720t2" => {
                            let n = game.rng.below(4);
                            game.spawn_by_card(i, i, TOTEMS[n], usize::MAX)?;
                        }
                        "BE_720t3" => {
                            game.break_weapon(i);
                            let weapon = game.alloc("CS2_082")?;
                            game.install_weapon(i, weapon);
                        }
                        "BE_720t4" => {
                            game.spawn_by_card(i, i, "CS2_101t", usize::MAX)?;
                        }
                        "BE_720t5" => game.ability_damage(i, id, game.p[1 - i].hero, 2),
                        "BE_720t6" => {
                            game.gain_armor(i, 1);
                            game.e[game.p[i].hero].atk += 1
                        }
                        "BE_720t7" => {
                            game.draw(i);
                            game.damage(game.p[i].hero, 2)
                        }
                        "BE_720t8" => game.damage(t, 1),
                        "BE_720t9" => game.gain_armor(i, 2),
                        "BE_720t10" => game.e[game.p[i].hero].atk += 1,
                        "BE_720t11" => game.spawn_by_card(i, i, "HERO_11bpt", usize::MAX)?,
                        _ => return Err(5),
                    }
                }
                Ok(())
            })
            .target(if matches!(name, "BE_720t1" | "BE_720t8") {
                Target::ComboCharacter
            } else {
                Target::None
            })
        }
        "BE_327" | "BE_327t" | "BE_327t1" | "BE_327t2" | "BE_327t3" => {
            Card::script(|game, Play { i, id, pos, .. }| {
                let name = game.e[id].name();
                let form = match name {
                    "BE_327t1" => 0,
                    "BE_327t" => 1,
                    "BE_327t3" => 2,
                    "BE_327t2" => 3,
                    _ => game.rng.below(4),
                };
                match form {
                    0 => game.add_price(i, Price::NextSpell(4)),
                    1 => {
                        for _ in 0..2 {
                            let c = game.pick("translator", 1, true)?[0];
                            game.spawn_by_card(i, i, c, usize::MAX)?;
                        }
                    }
                    3 => {
                        for _ in 0..6 {
                            let mut list = game.all();
                            list.retain(|&x| x != id);
                            if list.is_empty() {
                                break;
                            }
                            let x = list[game.rng.below(list.len())];
                            game.damage(x, 1);
                            game.deaths()?
                        }
                    }
                    2 => {
                        let adjacent: Vec<_> = game.p[i]
                            .board
                            .iter()
                            .enumerate()
                            .filter_map(|(k, &x)| {
                                (k.abs_diff(pos) == 1 && game.e[x].f.kind == "minion").then_some(x)
                            })
                            .collect();
                        if !adjacent.is_empty() {
                            let x = adjacent[game.rng.below(adjacent.len())];
                            game.buff(id, game.attack(i, x), game.e[x].hp)
                        }
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })
        }
        "BE_553t" => Card::script(|game, Play { t, .. }| {
            game.buff(t, 2, 0);
            game.e[t].flags |= RUSH;
            game.e[t].end_die = true;
            Ok(())
        })
        .target(Target::FriendlyMech),
        "CATA_563" => Card::script(|game, Play { i, id, t, .. }| {
            if t != 0 {
                game.p[i].hand.retain(|&x| x != t);
                game.retire_hand_entry(i, t);
                game.e[id].extra_mut().absorbed = Some(t);
            }
            Ok(())
        })
        .target(Target::CheapSpell)
        .on(Window::Death, Effect::CastStored),
        "TIME_041" => Card::script(|game, Play { i, id, .. }| {
            game.guess(i, id);
            Ok(())
        }),
        "TIME_032" => Card::script(|game, Play { i, .. }| {
            for highest in [true, true, false, false] {
                let pool = game.p[i].deck.clone();
                let sign = if highest { 1 } else { -1 };
                let price = |x: Id| sign * game.e[x].stored_price(game.e[x].f.cost);
                let Some(extreme) = pool.iter().map(|&x| price(x)).max() else {
                    continue;
                };
                let possible: Vec<_> = pool.into_iter().filter(|&x| price(x) == extreme).collect();
                let x = possible[if possible.len() == 1 {
                    0
                } else {
                    game.rng.below(possible.len())
                }];
                game.p[i].deck.retain(|&d| d != x);
                game.draw_id(if highest { i } else { 1 - i }, x)
            }
            Ok(())
        }),
        "TIME_033" => Card::script(|game, Play { i, .. }| {
            for _ in 0..2 {
                let c = game.pick("regrowth", 1, true)?[0];
                game.cast_stored(i, c)?;
            }
            Ok(())
        })
        .rewind(),
        "OG_320" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.buff(id, g.p[i].hand.len() as i32, 0);
            }
            Ok(())
        }),
        "EDR_846t1" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 5, 5);
            g.e[t].immune_turn = g.turn;
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_846t2" => Card::script(|g, Play { i, t, .. }| {
            g.shuffle_board_minion(i, t);
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_846t4" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 5), true), usize::MAX)
        }),
        "EDR_846t5" => Card::default(),
        "DREAM_02" => Card::script(|game, Play { i, id, .. }| {
            let n = game.spell(i, 5);
            for j in 0..2 {
                for x in game.characters(j) {
                    game.ability_damage(i, id, x, n)
                }
            }
            Ok(())
        }),
        "DREAM_04" => Card::script(|game, Play { t, .. }| {
            let j = game.side(t);
            game.return_minion(j, t, game.e[t].original_controller.unwrap_or(j), 0)
        })
        .target(Target::SpellMinion),
        "DREAM_05" => Card::script(|game, Play { t, .. }| {
            game.buff(t, 5, 5);
            game.e[t].doom = game.turn + 2;
            Ok(())
        })
        .target(Target::SpellMinion),
        "TIME_611" => Card::script(|game, Play { i, id, t, .. }| {
            game.ability_damage(i, id, t, game.spell(i, 3));
            game.deaths()?;
            for x in game.sample(&game.minions(1 - i), 2) {
                game.apply_freeze(x);
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "END_027" | "FIR_920" => Card::script(|game, Play { i, id, .. }| {
            let name = game.e[id].name();
            let key = if name == "END_027" {
                "wings".to_owned()
            } else {
                format!("smoke{}", game.role(i) + 1)
            };
            game.discover_gift(i, id, &key)
        }),

        "SCH_232" => Card {
            spellburst: Effect::SpellBuff,
            ..Card::default()
        },
        "TIME_707" => Card::script(|game, Play { i, .. }| {
            let hand = std::mem::take(&mut game.p[i].hand);
            let deck = std::mem::take(&mut game.p[i].deck);
            for c in game.pick("reality", hand.len(), true)? {
                let x = game.gain(i, c)?;
                game.e[x].discount = 1
            }
            for c in game.pick("reality", deck.len(), true)? {
                let x = game.alloc(c)?;
                game.e[x].discount = 1;
                game.p[i].deck.push(x)
            }
            Ok(())
        }),
        "SW_422" => Card::script(|game, Play { i, first, both, .. }| {
            if first || both {
                game.spawn_by_card(i, i, "SW_422t", usize::MAX)?;
            }
            if !first || both {
                for x in game.minions(i) {
                    game.buff(x, 1, 0)
                }
            }
            Ok(())
        })
        .target(Target::ChooseSummon),
        "BRM_010" | "GIL_188" | "DED_001" | "ICC_051" | "UNG_101" | "AT_042" | "EX1_165" => {
            Card::script(
                |g,
                 Play {
                     id, i, first, both, ..
                 }| {
                    if !g.living(i, id) {
                        return Ok(());
                    }
                    let forms = match g.e[id].name() {
                        "BRM_010" => ["BRM_010t", "BRM_010t2", "OG_044b"],
                        "GIL_188" => ["GIL_188t", "GIL_188t2", "GIL_188t3"],
                        "AT_042" => ["AT_042t", "AT_042t2", "OG_044c"],
                        "EX1_165" => ["EX1_165t1", "EX1_165t2", "OG_044a"],
                        "ICC_051" => ["ICC_051t", "ICC_051t2", "ICC_051t3"],
                        "UNG_101" => ["UNG_101t", "UNG_101t2", "UNG_101t3"],
                        "DED_001" => ["DED_001at", "DED_001bt", "DED_001c"],
                        _ => return Err(5),
                    };
                    g.transform_into(id, forms[if both { 2 } else { usize::from(!first) }])
                },
            )
            .target(Target::Choose)
        }
        "MAW_025" => Card::script(|game, Play { t, first, both, .. }| {
            if t != 0 {
                if first || both {
                    game.silence_minion(t);
                }
                if !first || both {
                    game.e[t].immune_turn = game.turn;
                }
            }
            Ok(())
        })
        .target(Target::ChooseMinion),
        "SCH_607" => Card::script(
            |game,
             Play {
                 i,
                 id,
                 t,
                 first,
                 both,
                 ..
             }| {
                if !first || both {
                    for x in game.p[i].deck.clone() {
                        if game.e[x].tribe("beast") {
                            game.buff(x, 1, 1);
                        }
                    }
                }
                if (first || both) && t != 0 && game.living(i, id) && game.living(i, t) {
                    game.transform_material(id, game.e[t].name(), Some(t))?;
                }
                Ok(())
            },
        )
        .target(Target::ChooseBeast),
        "ULD_292" => Card::script(
            |game,
             Play {
                 i, id, first, both, ..
             }| {
                if first || both {
                    game.buff(id, 2, 2);
                }
                if !first || both {
                    game.copy_current(i, id, usize::MAX)?;
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "TTN_955" => Card::script(|game, Play { i, first, both, .. }| {
            if first || both {
                for c in game.pick("regrowth", 2, true)? {
                    game.gain(i, c)?;
                }
            }
            if !first || both {
                for &x in &game.p[i].hand {
                    if game.e[x].f.kind == "spell" {
                        game.e[x].discount += 1
                    }
                }
            }
            Ok(())
        })
        .target(Target::ChooseUpper),
        "EDR_261" => Card::script(|game, Play { t, .. }| {
            game.grant_passing(t, Passing::Spirit, 1);
            Ok(())
        })
        .target(Target::SpellMinion),
        "ICC_832" => Card::script(|game, Play { i, first, both, .. }| {
            for (active, token) in [(!first || both, "ICC_832t3"), (first || both, "ICC_832t4")] {
                if active {
                    game.summon_then(i, token, 2, reactions::GroupReward::None);
                }
            }
            Ok(())
        })
        .target(Target::Choose),
        "OG_195" => Card::script(|game, Play { i, first, both, .. }| {
            if first || both {
                for _ in 0..7 {
                    game.spawn_by_card(i, i, "OG_195c", usize::MAX)?;
                }
            }
            if !first || both {
                for x in game.minions(i) {
                    game.buff(x, 2, 2);
                }
            }
            Ok(())
        })
        .target(Target::Choose),
        "CFM_602" => Card::script(|game, Play { i, first, both, .. }| {
            let name = "CFM_602";
            if first || both {
                game.jade_golem(i, false)?;
            }
            if !first || both {
                if game.p[i].deck.len() < 99 {
                    game.note_shuffle(i);
                }
                for _ in 0..3 {
                    if game.p[i].deck.len() == 99 {
                        break;
                    }
                    let x = game.alloc(name)?;
                    let n = game.p[i].deck.len();
                    game.p[i].deck.insert(game.rng.below(n + 1), x);
                    game.shuffled_card(i, x);
                }
            }
            Ok(())
        })
        .target(Target::ChooseSummon),

        _ => basic::definition(name),
    }
}

impl Duel {
    pub(super) fn cast_stored(&mut self, i: Seat, c: Name) -> Checked {
        let id = self.alloc(c)?;
        self.automatic_spell(i, id)
    }
}
