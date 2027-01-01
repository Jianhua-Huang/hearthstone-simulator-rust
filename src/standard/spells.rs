//! Spell mechanics exercised by generated Shaman cards and their upgraded forms.
use super::*;

pub(super) const DREAMS: [Name; 5] = ["DREAM_01", "DREAM_02", "DREAM_03", "DREAM_04", "DREAM_05"];

pub(super) fn definition(name: Name) -> Card {
    if let Some(card) = choose_one::definition(name)
        .or_else(|| shatter::definition(name))
        .or_else(|| past_arcane::definition(name))
    {
        return card;
    }
    match name {
        "JAIL_319" => Card::script(|g, Play { i, id, .. }| g.skeleton_key(i, id)),
        "CAP_407" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(&format!("wanted{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::WantedPoster, id, options);
            Ok(())
        }),
        "TIME_EVENT_999" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 rewind_attempt,
                 ..
             }| {
                // Only the retried cast restricts the offer to the current class.
                let pool = if rewind_attempt {
                    g.class_pool(i, "sands")?
                } else {
                    "sands"
                };
                let options = g.pick(pool, 3, false)?;
                g.names(Choice::Gain(0, false), id, options);
                Ok(())
            },
        )
        .rewind(),
        "CORE_CS1_112" | "CS1_112" => Card::script(|g, Play { i, id, .. }| {
            let allies = g.characters(i);
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), false), usize::MAX)?;
            g.deaths()?;
            g.heal_group(i, allies, 2, true);
            Ok(())
        }),
        "TLC_818" => Card::script(|g, Play { i, id, .. }| {
            for cost in 1..=3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::ReviveTier(cost)));
            }
            Ok(())
        }),
        "TLC_334" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("relic", 3, false)?;
            g.names(Choice::GainAtCost(1), id, options);
            Ok(())
        }),
        "DINO_424" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(g.class_pool(i, "welcome")?, 3, false)?;
            g.names(Choice::Welcome, id, options);
            Ok(())
        }),
        "BE_555" => Card::script(|g, Play { i, id, .. }| g.reload(i, id, 8)),
        "JAIL_510" => Card::script(|g, Play { i, id, .. }| {
            for body in [Effect::DestroyAll, Effect::RecruitBottomDemons] {
                g.reactions.push_back(Reaction::Effect(i, id, body));
            }
            Ok(())
        }),
        "TIME_859" => Card::script(|g, Play { i, .. }| {
            // Both pool requests preselect targets, even if delivery will fail.
            let ten = g.pick("cycle10", 1, true)?[0];
            let one = g.pick("cycle1", 1, true)?[0];
            g.summon_then(i, ten, 1, reactions::GroupReward::Scramble(Some(one)));
            Ok(())
        }),
        "TLC_466" => Card {
            needs_area: true,
            ..Card::script(|g, Play { i, id, .. }| {
                g.install_timer(i, id, Ongoing::Lakkari, 3);
                Ok(())
            })
        },
        "CORE_BT_072" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.freeze_target(t);
            }
            g.summon_then(i, "CS2_033", 2, reactions::GroupReward::None);
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "CORE_EX1_312" | "EX1_312" => Card::script(|g, Play { i, id, .. }| {
            // All original targets are marked before any location reward can resolve.
            for owner in [i, 1 - i] {
                for x in g.p[owner].board.clone() {
                    if g.e[x].dormant != 0 {
                        continue;
                    }
                    if g.e[x].f.kind == "location" {
                        g.remove_location(owner, x);
                    } else {
                        g.destroy_by(id, x);
                    }
                }
            }
            Ok(())
        }),
        "EDR_060" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 5);
            if g.p[i].board.len() < 7 {
                let c = g.pick("cycle5", 1, true)?[0];
                let x = g.alloc(c)?;
                g.e[x].flags |= TAUNT;
                g.recruit(i, i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "BE_265" => Card::script(|g, Play { i, id, .. }| {
            g.summon_then(i, "BE_873t", 5, reactions::GroupReward::None);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::SummonEnemyOne));
            Ok(())
        }),
        "CATA_491" => Card::script(|g, Play { i, id, .. }| {
            // Spell damage is quoted once, before the first wave removes any source.
            for n in (1..=g.spell_base(i, id, 3)).rev() {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::DecliningWave(n)));
            }
            Ok(())
        }),
        "TLC_622" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "TLC_622t", 2, reactions::GroupReward::None);
            Ok(())
        }),
        "JAIL_879t" => Card::play(Effect::FromPool("tripwire")),
        "JAIL_879" => Card::script(|g, Play { i, id, .. }| {
            for effect in [
                Effect::FromPool("tripwire"),
                Effect::ShuffleCopies("JAIL_879t", 2, false),
            ] {
                g.reactions.push_back(Reaction::Effect(i, id, effect));
            }
            Ok(())
        }),
        "TLC_601" => Card::script(|g, Play { i, id, .. }| {
            let waves = g.p[i].armor.min(5);
            g.p[i].lose_armor(waves, g.turn);
            for _ in 0..waves {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::AllSpellDamage(1)));
            }
            Ok(())
        }),
        "TIME_616" => Card::play(Effect::HighestUndead),
        "TIME_441" => Card::script(|g, Play { i, id, .. }| {
            g.perform(
                i,
                id,
                Effect::RandomDamageBatch(2, g.spell(i, 4)),
                usize::MAX,
            )
        })
        .rewind(),
        "TLC_447" => Card::script(|g, Play { i, id, t, .. }| {
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            g.e[t].hp = 0;
            if g.p[i].played_school_last_turn("fel") {
                g.deaths()?;
                for _ in 0..=u8::from(twice) {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::AllSpellDamage(2)));
                }
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "CATA_621" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("gelbin", 1, true)?[0];
            let x = g.gain(i, c)?;
            g.e[x].extra_aura_turn += 1;
            Ok(())
        }),
        "CORE_AT_037" | "AT_037" => Card::script(
            |g,
             Play {
                 both,
                 i,
                 id,
                 t,
                 first,
                 ..
             }| {
                if first || both {
                    g.ability_damage(i, id, t, g.spell(i, 2));
                    g.deaths()?;
                }
                if !first || both {
                    g.summon_then(i, "AT_037t", 2, reactions::GroupReward::None);
                }
                Ok(())
            },
        )
        .target(Target::CharacterOrSummon),
        "CORE_EX1_160" | "EX1_160" => Card::script(|g, Play { both, i, first, .. }| {
            if !first || both {
                g.spawn_by_card(i, i, "EX1_160t", usize::MAX)?;
            }
            if first || both {
                for x in g.minions(i) {
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        })
        .target(Target::Choose),
        "TLC_519" | "TLC_815" => Card::script(|g, Play { i, id, .. }| {
            let matched = g.p[i].played_school_last_turn("shadow");
            let extra = 1 + u8::from(std::mem::take(&mut g.p[i].next_kindred));
            let count = if matched { 1 + extra } else { 1 };
            if g.e[id].name() == "TLC_519" {
                g.summon_then(i, "TLC_519t", count, reactions::GroupReward::None);
            } else {
                for _ in 0..count {
                    if g.p[i].board.len() == 7 {
                        break;
                    }
                    let c = g.pick("cycle4", 1, true)?[0];
                    g.spawn_group(i, i, c, usize::MAX, |g, x| {
                        g.e[x].flags |= TAUNT;
                        Ok(())
                    })?;
                }
            }
            Ok(())
        }),
        "TIME_039" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.p[1 - i].hand.clone();
            let picks = g.distinct_copies(&cards, false);
            for &(_, x) in &picks {
                g.e[x].known = true;
            }
            g.offer_for(i, Choice::Copy(1 - i), id, picks);
            Ok(())
        }),
        "BE_201" => Card::script(|g, Play { i, t, .. }| {
            g.freeze_target(t);
            if g.p[i].board.len() < 7 {
                let c = g.pick("cycle5", 1, true)?[0];
                g.spawn_group(i, i, c, usize::MAX, |g, x| {
                    g.freeze_target(x);
                    Ok(())
                })?;
            }
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "END_023" => Card::script(|g, Play { t, .. }| {
            let side = g.side(t);
            if let Some(k) = g.p[side].board.iter().position(|&x| x == t) {
                let [left, right] = g.neighbors(side, k);
                let members = [left, t, right];
                for x in members {
                    if x != 0 && g.e[x].f.kind == "minion" && g.e[x].hp > 0 && g.e[x].dormant == 0 {
                        g.freeze_target(x);
                        if g.e[x].hp < g.e[x].max {
                            g.e[x].hp = 0;
                        }
                    }
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TIME_EVENT_997" => Card::script(|g, Play { t, .. }| {
            g.e[t].cooldown = 0;
            g.e[t]
                .extra_mut()
                .granted_rattles
                .push(Effect::SummonTier(3, 1));
            Ok(())
        })
        .target(Target::SpellLocation),
        "TLC_620" => Card::script(|g, Play { i, id, t, .. }| {
            g.gain_armor(i, 3);
            g.ability_damage(i, id, t, g.spell(i, g.p[i].armor));
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "TIME_750" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            if g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.cost(i, x) >= 5)
            {
                g.tutor_matching(i, false, |e| e.f.kind == "minion");
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "JAIL_225" | "JAIL_515" => Card::script(|g, Play { i, id, t, .. }| {
            let hijack = g.e[id].name() == "JAIL_225";
            let original = g.e[t].name();
            let damage = g.spell(i, if hijack { 3 } else { 2 });
            let dealt = g.deal_from(i, id, t, damage);
            let lethal = dealt > 0 && g.e[t].hp <= 0;
            g.deaths()?;
            if lethal && g.p.iter().any(|p| p.grave.contains(&t)) {
                let after = if hijack {
                    Effect::ShuffleAtTwo(original)
                } else {
                    Effect::BarrageAgain
                };
                g.reactions.push_back(Reaction::Effect(i, id, after));
            }
            Ok(())
        })
        .target(if name == "JAIL_225" {
            Target::SpellMinion
        } else {
            Target::EnemySpellMinion
        }),
        "CAP_403" => Card::script(|g, Play { i, id, .. }| {
            let mut enemies = g.minions(1 - i);
            enemies.retain(|&x| g.e[x].hp > 0);
            if enemies.len() > 2 {
                enemies = g.sample(&enemies, 2);
            }
            for x in enemies {
                g.e[x].hp = 0;
            }
            g.deaths()?;
            let deck: Vec<_> = g.p[1 - i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            let opts = g
                .sample(&deck, 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect();
            g.offer_for(i, Choice::DiscoverDeckTop(1 - i), id, opts);
            Ok(())
        }),
        "MEND_100" => Card::play(Effect::Gain("MEND_100t")),
        "MEND_100t" => Card::script(|g, Play { i, id, .. }| {
            g.cast_spell_tier(i, 1 + i32::from(g.e[id].completions), 3)
        }),
        "CATA_498" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 2 + i32::from(g.e[id].completions));
            g.perform(i, id, Effect::HitMinions(2, n), usize::MAX)
        }),
        "EDR_846" => Card::script(|g, Play { i, id, .. }| {
            let dreams = if g.e[id].progress > 0 {
                [
                    "EDR_846t1",
                    "EDR_846t2",
                    "EDR_846t3",
                    "EDR_846t4",
                    "EDR_846t5",
                ]
            } else {
                DREAMS
            };
            for c in g.sample(&dreams, dreams.len()) {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "TLC_517" => Card::script(|g, Play { i, id, t, .. }| {
            #[cfg(test)]
            if g.p[i].unknown_shuffle {
                return Err(5);
            }
            g.ability_damage(i, id, t, g.spell(i, 1 + g.p[i].shuffles));
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_CS2_028" | "CS2_028" => Card::script(|g, Play { i, id, .. }| {
            let original: Vec<_> = g
                .minions(1 - i)
                .into_iter()
                .map(|x| (x, g.e[x].order))
                .collect();
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), false), usize::MAX)?;
            g.deaths()?;
            for (x, order) in original {
                g.reactions
                    .push_back(Reaction::FreezeCaptured(1 - i, x, order));
            }
            Ok(())
        }),
        "CORE_RLK_567" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "JAIL_200" => Card::script(|g, Play { i, .. }| {
            // Patch 36.6.3 reduced the starting tier from three to two.
            g.summon_from_tier(i, 2 + g.p[i].completed_hero_attacks, 2)
        }),
        "TIME_701" | "TLC_451" => Card::script(|g, Play { i, id, .. }| {
            let targets: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[id].name() == "TIME_701" || g.e[x].name() != "TLC_451")
                .collect();
            let opts = g
                .sample(&targets, 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect();
            let kind = if g.e[id].name() == "TIME_701" {
                Choice::BottomUnchosen
            } else {
                Choice::TemporaryFromDeck
            };
            g.offer(kind, id, opts);
            Ok(())
        }),
        "EDR_528" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.deck_copy_options(1 - i, true);
            if g.e[id].combo_active {
                g.offer_gifts(i, id, opts, gifts::Delivery::OpponentCopy)
            } else {
                g.offer(Choice::Copy(1 - i), id, opts);
                Ok(())
            }
        }),
        "JAIL_201" => Card::script(|g, Play { both, i, first, .. }| {
            if first || both {
                g.e[g.p[i].hero].atk += 2;
            }
            if !first || both {
                let c = g.pick("ingredient", 1, true)?[0];
                g.gain(i, c)?;
            }
            Ok(())
        })
        .target(Target::Choose),
        "JAIL_436" | "JAIL_436t" | "JAIL_436t2" => Card::script(|g, Play { i, id, .. }| {
            let (n, next) = match g.e[id].name() {
                "JAIL_436" => (1, Some("JAIL_436t")),
                "JAIL_436t" => (2, Some("JAIL_436t2")),
                _ => (4, None),
            };
            g.e[g.p[i].hero].atk += i64::from(n);
            g.gain_armor(i, n);
            if let Some(c) = next {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "BE_071" => Card::script(|g, Play { i, id, .. }| {
            let amount = g.spell(i, 1);
            let targets: Vec<_> = g
                .characters(1 - i)
                .into_iter()
                .filter(|&x| g.e[x].hp == g.e[x].max)
                .collect();
            for x in targets {
                g.ability_damage(i, id, x, amount);
            }
            Ok(())
        }),
        "TLC_835" | "UNG_940t8" => Card::script(|g, Play { i, .. }| {
            let hero = g.p[i].hero;
            if g.e[hero].max != 40 || g.e[hero].hp != 40 {
                g.p[i].hero_changed_turn = g.turn;
            }
            g.set_stats(hero, g.e[hero].atk, 40);
            g.check_full_health(i);
            Ok(())
        }),
        "MEND_042" => Card::script(|g, Play { i, .. }| {
            g.heal_group(i, g.characters(i), 8, true);
            g.deaths()?;
            for _ in 0..2 {
                g.reactions.push_back(Reaction::SummonForMana(i, 8));
            }
            Ok(())
        }),
        "CORE_GVG_061" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon("CS2_101t")));
            }
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Equip("CS2_091")));
            Ok(())
        }),
        "CATA_978" => Card::script(|g, Play { i, id, t, .. }| {
            let before = g.e[t].hp.max(0);
            let dealt = g.deal_from(i, id, t, g.spell(i, 8));
            g.lifesteal(i, id, dealt);
            if dealt > before && !g.p[i].hand.is_empty() {
                let slot = g.rng.below(g.p[i].hand.len());
                let card = g.p[i].hand[slot];
                g.e[card].discount += (dealt - before) as i32;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TIME_600" | "TIME_702" | "BE_854" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 hand_neighbors,
                 ..
             }| {
                let face = g.e[id].name();
                let base = if face == "TIME_600" && hand_neighbors.is_some() {
                    g.e[id].spell_base_value.unwrap_or(3)
                } else {
                    3
                };
                g.ability_damage(i, id, t, g.spell(i, base));
                let after = match face {
                    "TIME_702" if g.e[id].progress > 0 => Effect::Armor(5),
                    "BE_854" => Effect::FromPool("cycle3"),
                    _ => return Ok(()),
                };
                g.deaths()?;
                g.reactions.push_back(Reaction::Effect(i, id, after));
                Ok(())
            },
        )
        .target(Target::SpellCharacter),
        "CATA_557" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 3);
            if t == 0 {
                g.perform(i, id, Effect::EnemyDamage(n, true), usize::MAX)?;
            } else {
                g.ability_damage(i, id, t, n);
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "TLC_823" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            g.add_price(i, Price::NextBeast);
            Ok(())
        })
        .target(Target::SpellMinion),
        "JAIL_997" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(g.side(t), t) && g.e[t].dormant == 0 {
                let side = g.side(t);
                if side == i && g.e[t].tribe("demon") {
                    g.buff(t, 3, 3);
                } else {
                    g.e[t].dormant = 2;
                    g.refresh_team(side);
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_523" => Card::script(|g, Play { i, id, t, .. }| {
            if g.living(i, t) {
                g.return_minion(i, t, i, 0)?;
                if g.p[i].hand.contains(&t) {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Summon("EDR_523t")));
                }
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "CATA_EVENT_402" => Card::script(|g, Play { i, id, t, .. }| {
            g.e[t].hp = 0;
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(1 - i, id, Effect::Gain("GAME_005")));
            if g.e[id].combo_active {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Gain("GAME_005")));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "JAIL_387" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::BuffHand(1, 1), usize::MAX)?;
            for &x in &g.p[i].hand {
                let e = &mut g.e[x];
                if e.f.kind == "minion" && e.f.legend {
                    e.atk += 2;
                    e.hp += 1;
                    e.max += 1;
                }
            }
            Ok(())
        }),
        "BE_208" => Card::script(|g, Play { i, id, .. }| {
            g.tutor(i, None, false);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::BuffHeldBeasts));
            Ok(())
        }),
        "BE_802" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Gain("BE_802t")));
            }
            Ok(())
        }),
        "BE_802t" => Card::default().on(Window::Death, Effect::Summon("BE_002")),
        "BE_002" | "EDR_523t" => Card::default(),
        "BE_153" | "BE_153t" => Card::script(|g, Play { i, id, .. }| {
            let first = g.e[id].name() == "BE_153";
            g.perform(
                i,
                id,
                Effect::EnemyDamage(g.spell(i, if first { 1 } else { 3 }), false),
                usize::MAX,
            )?;
            if first {
                g.deaths()?;
                g.reactions.push_back(Reaction::Effect(
                    i,
                    id,
                    Effect::ShuffleCopies("BE_153t", 1, false),
                ));
            }
            Ok(())
        }),
        "TIME_027" => Card::script(|g, Play { i, id, .. }| {
            g.split_hits(i, id, 6 * g.spell_factor(i))?;
            g.reactions.push_back(Reaction::Effect(
                i,
                id,
                Effect::ShuffleCopies("TIME_025t", 2, false),
            ));
            Ok(())
        }),
        "BE_183" => Card::script(|g, Play { i, id, .. }| {
            // Halls ignores spell damage. Finish the entire split before the roll.
            g.split_hits(i, id, 8 * g.spell_factor(i))?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::FromPool("tower8")));
            Ok(())
        }),
        "BE_220" | "TIME_018" => {
            let card = Card::script(|g, Play { i, id, .. }| {
                let name = g.e[id].name();
                let mend = name == "TIME_018";
                let key = if mend { "holy" } else { "shadow" };
                let mut candidates = book().pools[key].clone();
                candidates.retain(|&c| c != name);
                let mut total = 0;
                for _ in 0..2 {
                    let c = candidates[g.rng.below(candidates.len())];
                    total += book().face(c)?.cost;
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Gain(c)));
                }
                if mend {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::HealSpellHero(total)));
                }
                Ok(())
            });
            if name == "TIME_018" {
                card.rewind()
            } else {
                card
            }
        }
        "CATA_533" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 hand_neighbors,
                 ..
             }| {
                // Each wave recaptures the endpoints after the previous death batch.
                let count = 1 + usize::from(hand_neighbors.is_some_and(|pair| pair.contains(&0)));
                for _ in 0..count {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::DamageEndpoints(5)));
                }
                g.flush()
            },
        ),
        "BE_284" => Card::script(|g, Play { i, id, t, .. }| {
            let side = g.side(t);
            let Some(k) = g.p[side].board.iter().position(|&x| x == t) else {
                return Ok(());
            };
            // Physical neighbors and both damage values belong to the same batch.
            let neighbors = g.neighbors(side, k);
            let splash = g.spell(i, 2);
            g.ability_damage(i, id, t, g.spell(i, 4));
            for x in neighbors {
                if x != 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0 {
                    g.ability_damage(i, id, x, splash);
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TLC_440" => Card::script(|g, Play { i, id, t, .. }| {
            let matched = g.p[i].played_school_last_turn("frost");
            let extra = 1 + i64::from(std::mem::take(&mut g.p[i].next_kindred));
            g.ability_damage(i, id, t, g.spell(i, 4));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::DrawMore(i, if matched { 1 + extra } else { 1 }));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "BE_086" => Card::script(|g, Play { i, id, .. }| {
            let waves = 1 + u8::from(g.e[id].highest_in_hand);
            for _ in 0..waves {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::EnemySpellWave(2)));
            }
            Ok(())
        }),
        "CATA_560" => Card::script(|g, Play { i, id, .. }| {
            for &name in &g.p[i].one_cost_plays {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon(name)));
            }
            Ok(())
        }),
        "BE_154" => Card::script(draws::judgment),
        "JAIL_706" => Card::script(|g, Play { i, .. }| {
            for name in g.pick("elemental4", 2, true)? {
                let x = g.alloc(name)?;
                g.e[x].discount += 2;
                g.give(i, x);
                // A Shatter delivery completes before the next card arrives.
                if g.p[i].has_fragments {
                    g.settle_fragments()?;
                }
            }
            Ok(())
        }),
        "CATA_215" => Card::script(|g, Play { i, t, .. }| {
            if g.living(1 - i, t) {
                let e = &g.e[t];
                let owner = e
                    .original_controller
                    .or(e.played_by)
                    .or(e.starting_owner)
                    .unwrap_or(1 - i);
                g.return_minion(1 - i, t, owner, 0)?;
                if g.p[owner].hand.contains(&t) {
                    g.e[t].locked_until[owner] = g.p[owner].turns_started + 2;
                }
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "EDR_941" => Card::script(|g, Play { i, id, t, .. }| {
            let deaths = g.p[i].deaths.iter().filter(|f| f.kind == "minion").count();
            g.ability_damage(i, id, t, g.spell(i, 1 + deaths as i32));
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_AT_062" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "FP1_011", 3, reactions::GroupReward::None);
            Ok(())
        }),
        "FP1_011" => Card::default().on(Window::Death, Effect::GainRandom("webspinner")),
        "DINO_433" => Card::script(|g, Play { i, id, .. }| {
            for pool in ["DINO_433.6", "DINO_433.4", "DINO_433.2"] {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::FromPool(pool)));
            }
            Ok(())
        }),
        "TIME_855" => Card::script(|g, Play { i, id, t, .. }| {
            let mut others = g.characters(1 - i);
            others.retain(|&x| x != t && g.e[x].hp > 0);
            others.sort_unstable();
            if others.len() > 2 {
                others = g.sample(&others, 2);
            }
            let primary = g.spell(i, 3);
            let secondary = g.spell(i, 2);
            let mut hits = [0; 3];
            hits[0] = g.deal_from(i, id, t, primary);
            for (k, x) in others.into_iter().enumerate() {
                hits[k + 1] = g.deal_from(i, id, x, secondary);
            }
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, hits);
            }
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "CORE_CATA_007" | "CATA_526" => Card::script(|g, Play { i, id, .. }| {
            let wave = g.e[id].name() == "CATA_526";
            let mut targets = if wave { g.all() } else { g.minions(1 - i) };
            if !wave {
                targets.sort_unstable();
                if targets.len() > 2 {
                    targets = g.sample(&targets, 2);
                }
            }
            let amount = g.spell(i, if wave { 1 } else { 3 });
            // Capture only this batch's lethal hits. Later Deathrattles and
            // aura removals cannot add another draw.
            let mut drains = [0; 14];
            let mut killed = Vec::new();
            for (slot, x) in targets.into_iter().enumerate() {
                if g.e[x].hp <= 0 {
                    continue;
                }
                drains[slot] = g.deal_from(i, id, x, amount);
                if drains[slot] > 0 && g.e[x].hp <= 0 {
                    killed.push(x);
                }
            }
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, drains);
            }
            g.deaths()?;
            let count = killed
                .iter()
                .filter(|x| g.p.iter().any(|p| p.grave.contains(x)))
                .count();
            if count > 0 {
                g.reactions.push_back(Reaction::DrawMore(i, count as i64));
            }
            Ok(())
        }),
        "TLC_442" | "TLC_900" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(&format!("{}.{}", g.e[id].name(), g.role(i) + 1), 3, false)?;
            g.names(Choice::Trail, id, options);
            Ok(())
        }),
        "CORE_DS1_184" | "TLC_515" | "JAIL_734" => Card::script(|g, Play { i, id, .. }| {
            let deck = g.p[i].deck.clone();
            if !deck.is_empty() {
                let options = g
                    .sample(&deck, 3)
                    .into_iter()
                    .map(|x| (g.e[x].name(), x))
                    .collect();
                let kind = if g.e[id].name() == "TLC_515" {
                    Choice::DeckMap
                } else {
                    Choice::TakeFromDeck
                };
                g.offer_for(i, kind, id, options);
            } else if g.rule_name(id) == "JAIL_734" && g.living(i, id) {
                g.buff(id, 4, 4);
            }
            Ok(())
        }),
        "CORE_EX1_145" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextSpell(2));
            Ok(())
        }),
        "BE_258" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..5 {
                g.reactions.push_back(Reaction::Starfall(i, id));
            }
            g.flush()
        }),
        "BE_EVENT_102" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell_base(i, id, 5);
            let board = &g.p[g.side(t)].board;
            let Some(center) = board.iter().position(|&x| x == t) else {
                return Ok(());
            };
            // Capture each original board presence before the first death moves its neighbors.
            let mut hits: Vec<_> = board
                .iter()
                .enumerate()
                .filter_map(|(k, &x)| {
                    let e = &g.e[x];
                    let distance = k.abs_diff(center) as i32;
                    (distance < n && e.f.kind == "minion" && e.dormant == 0 && e.hp > 0)
                        .then_some((distance, k, x, e.order))
                })
                .collect();
            hits.sort_unstable();
            for (d, _, x, order) in hits {
                g.reactions
                    .push_back(Reaction::Rift(i, id, x, order, n - d));
            }
            g.flush()
        })
        .target(Target::SpellMinion),
        "CATA_135" => Card::script(|g, Play { i, .. }| {
            let mut pair = Vec::with_capacity(2);
            for _ in 0..2 {
                g.spawn_group(i, i, "CATA_135t", usize::MAX, |_, x| {
                    pair.push(x);
                    Ok(())
                })?;
            }
            let n = g.p[i].mana;
            g.consume_mana(i, n);
            g.quest_event(i, "DRG_323", n);
            let bonus = i64::from(n);
            for x in pair {
                g.reactions
                    .push_back(Reaction::BuffCaptured(i, x, g.e[x].residence, bonus, bonus));
            }
            Ok(())
        }),
        "TIME_001" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Dagger));
            }
            g.flush()
        })
        .rewind(),
        "JAIL_891" | "CORE_SCH_512" | "CORE_EX1_391" | "CORE_EX1_302" => {
            Card::script(|g, Play { i, id, t, .. }| {
                let spell = g.e[id].name();
                let target = g.e[t].name();
                let base = match spell {
                    "CORE_EX1_302" => 1,
                    "JAIL_891" => 3,
                    "CORE_SCH_512" => 4,
                    _ => 2,
                };
                g.ability_damage(i, id, t, g.spell(i, base));
                let lethal = g.e[t].hp <= 0;
                g.deaths()?;
                match (spell, lethal) {
                    ("CORE_EX1_391", false) | ("CORE_EX1_302", true) => {
                        g.reactions.push_back(Reaction::ReplacementDraw(i));
                        g.flush()?;
                    }
                    ("CORE_SCH_512", true) => {
                        g.spawn_by_card(i, i, target, usize::MAX)?;
                    }
                    ("JAIL_891", true) => {
                        g.gain(i, "JAIL_732")?;
                    }
                    _ => {}
                }
                Ok(())
            })
            .target(Target::SpellMinion)
        }
        "JAIL_732" => Card::script(|g, Play { i, .. }| {
            let level = (g.p[i].souls + 1).min(10);
            if g.p[i].board.len() < 7 {
                for c in g.pick(&format!("soul{level}"), 1, true)? {
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            g.p[i].souls = level;
            Ok(())
        }),
        "JAIL_326" => Card::script(|g, Play { t, .. }| {
            let (atk, hp) = (g.e[t].atk, g.e[t].hp);
            for x in g.all() {
                g.set_stats(x, atk, hp);
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion)
        .hand(HandAction::Prepare),
        "CATA_554" | "DINO_414" => Card::script(|g, Play { i, id, t, .. }| {
            if !g.living(g.side(t), t) {
                return Ok(());
            }
            let roar = g.e[id].name() == "CATA_554";
            let choice = if roar {
                g.set_stats(t, g.e[t].atk, 1);
                if !g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon")) {
                    return Ok(());
                }
                Choice::Roar
            } else {
                Choice::CopyOnto(t, g.e[t].residence)
            };
            let mut targets: Vec<_> = g
                .targets(i, true)
                .into_iter()
                .map(|slot| g.at(slot))
                .filter(|&x| x != t && (!roar || g.side(x) != i))
                .collect();
            targets.sort_unstable();
            g.offer_for(
                i,
                choice,
                id,
                targets.into_iter().map(|x| (g.e[x].name(), x)).collect(),
            );
            Ok(())
        })
        .target(if name == "CATA_554" {
            Target::EnemySpellMinion
        } else {
            Target::SpellMinion
        }),
        "TLC_441" => Card::script(|g, Play { i, t, .. }| {
            if !g.living(i, t) {
                return Ok(());
            }
            let original = &g.e[t];
            let mut recipients = vec![t];
            for x in g.minions(i) {
                if x != t
                    && g.e[x].typed()
                    && (original.tribe("all") || original.tribes().any(|k| g.e[x].tribe(k)))
                {
                    recipients.push(x);
                }
            }
            for x in recipients {
                g.buff(x, 1, 2);
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "BE_094" => Card::script(|g, Play { i, id, t, .. }| {
            let amount = 2 * i64::from(g.e[id].cast_quote);
            if amount > 0 {
                if g.living(g.side(t), t) {
                    g.buff(t, amount, amount);
                }
                if let Some(x) = g.random_hand_minion(i) {
                    g.buff(x, amount, amount);
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_531" => Card::script(|g, Play { i, id, t, .. }| {
            if g.living(i, t) {
                g.e[t].hp = 0;
                g.deaths()?;
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Armor(8)));
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "CORE_BOT_222" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 4);
            let minion = g.deal_from(i, id, t, n);
            let hero = g.deal_from(i, id, g.p[i].hero, n);
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, [minion, hero]);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TIME_026" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                g.buff(x, 1, 1);
            }
            g.perform(
                i,
                id,
                Effect::ShuffleCopies("TIME_025t", 2, false),
                usize::MAX,
            )
        }),
        "TLC_230" => Card::script(|g, Play { i, t, .. }| {
            if g.living(g.side(t), t) {
                g.summon_then(
                    i,
                    "TLC_230t",
                    4,
                    reactions::GroupReward::Attack {
                        friendly_allowed: true,
                        target: t,
                        order: g.e[t].order,
                    },
                );
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TLC_230t" => Card::default(),
        "EDR_262" | "END_014" | "END_020" => Card::script(|g, Play { i, id, t, .. }| {
            let victim = g.e[t].f.kind == "minion" && g.e[t].hp > 0;
            let hardship = g.e[id].name() == "END_020";
            let dealt = g.deal_from(i, id, t, g.spell(i, if hardship { 1 } else { 3 }));
            g.lifesteal(i, id, dealt);
            let lethal = victim && dealt > 0 && g.e[t].hp <= 0;
            g.deaths()?;
            if hardship && g.living(g.side(t), t) && g.e[t].dormant == 0 {
                g.reactions.push_back(Reaction::DrawMore(i, 1));
            } else if lethal && g.p.iter().any(|p| p.grave.contains(&t)) {
                let reward = if hardship {
                    Effect::FromPool("cycle1")
                } else if g.e[id].name() == "EDR_262" {
                    Effect::Summon("EDR_850pe")
                } else {
                    Effect::SparkReward
                };
                g.reactions.push_back(Reaction::Effect(i, id, reward));
            }
            Ok(())
        })
        .target(if name == "END_014" {
            Target::EnemySpellCharacter
        } else {
            Target::SpellMinion
        }),
        "END_000" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Imbue));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "TLC_444" => Card::script(|g, Play { t, .. }| {
            let side = g.side(t);
            for _ in 0..3 {
                g.grant_bonus(side, t);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TIME_212" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            g.perform(i, id, Effect::RandomHit(g.spell(i, 4)), usize::MAX)
        })
        .target(Target::FriendlySpellMinion),
        "TIME_216" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 5));
            if g.e[t].hp > 0 {
                g.draw(i);
                g.draw(i);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TLC_221" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.deal_from(i, id, t, g.spell(i, 3));
            g.deaths()?;
            for _ in 0..n {
                g.spawn_by_card(i, i, "TLC_249", usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "BE_302" => Card::script(|g, Play { i, id, t, arg, .. }| {
            let n = g.spell(i, 2);
            for x in [t, arg as usize] {
                if x != 0 && (g.p[1 - i].hero == x || g.p[1 - i].board.contains(&x)) {
                    g.deal_from(i, id, x, n);
                }
            }
            g.deaths()?;
            g.overload(i, 1);
            Ok(())
        })
        .target(Target::TwoEnemies),
        "TLC_227" => Card::script(|g, Play { i, id, .. }| g.lava(i, id, 3)),
        "CORE_LOOT_373" | "LOOT_373" => Card::script(|g, Play { i, id, .. }| g.rain(i, id, 12)),
        "TIME_031" => Card::script(|g, Play { i, .. }| {
            g.reactions
                .push_back(Reaction::DrawDifferentCosts(i, [-1; 2]));
            Ok(())
        }),
        "BE_801" => Card::script(|g, Play { i, .. }| {
            if let Some(x) =
                g.select_tutor(i, None, |e| e.f.kind == "spell" && e.name() != "BE_801")
            {
                if g.e[x].f.school == "nature" {
                    g.e[x].repeat_on_cast = true;
                }
                g.draw_id(i, x);
            }
            Ok(())
        }),
        "EDR_482" => Card::script(|g, Play { i, id, .. }| {
            g.heal_spell(i, g.p[i].hero, 12);
            g.install_timer(i, id, Ongoing::Apple, 2);
            Ok(())
        }),
        "END_009" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "END_009t", 2, reactions::GroupReward::Treants);
            Ok(())
        }),
        "END_009t" => Card::default(),
        "CATA_496" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(1 - i, t) && g.p[i].board.len() < 7 {
                g.take_control(i, t);
                g.e[t].return_to = Some(1 - i);
                g.e[t].attack_lock[g.active] = 1;
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "EDR_234" => Card::script(draws::lock),
        "EDR_522" => Card::script(draws::mimic),
        "TLC_826" => Card::play(Effect::ShuffleCopies("UNG_920t2", 10, false)),
        "UNG_920t2" => Card::play(Effect::Draw(1)),
        "EDR_251" => Card::script(draws::armaments),
        "TLC_364" => Card::script(draws::waygate),
        "BE_250" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].deck.sort_by_key(|&x| g.e[x].f.kind != "spell");
            g.p[i].turn_draw = Some(draws::TurnDraw::Discs(id));
            Ok(())
        }),
        "CATA_591" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].turn_draw = Some(draws::TurnDraw::Geddon(id));
            Ok(())
        }),
        "JAIL_206" => Card::script(draws::bribe),
        "TIME_770" => Card::script(draws::forward),
        "EDR_804" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) && g.e[t].is_wisp() {
                g.e[t].hp = 0;
                g.deaths()?;
                g.reactions.push_back(Reaction::DrawMore(i, 3));
            }
            Ok(())
        })
        .target(Target::Wisp),
        "MEND_043" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..=usize::from(!g.p[i].previous_minion_play) {
                g.reactions.push_back(Reaction::DrawMore(i, 1));
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Armor(3)));
            }
            Ok(())
        }),
        "EDR_840" => Card::script(|g, Play { i, id, .. }| {
            g.draw(i);
            if g.e[g.p[i].hero].hp > 0 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Dreadseed));
            }
            Ok(())
        }),
        "EDR_820" => Card::script(
            |g,
             Play {
                 both, id, i, first, ..
             }| {
                if first || both {
                    for _ in 0..2 {
                        g.reactions
                            .push_back(Reaction::Effect(i, id, Effect::Dreadseed));
                    }
                }
                if !first || both {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::AllSpellDamage(2)));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "EDR_843" => Card::script(|g, Play { both, i, first, .. }| {
            if first || both {
                g.tutor_matching(i, false, |e| e.f.kind == "spell");
            }
            if !first || both {
                g.tutor(i, None, false);
            }
            Ok(())
        })
        .target(Target::Choose),
        "EDR_843t1" => Card::script(|g, Play { i, .. }| {
            for kind in ["spell", "minion"] {
                g.tutor_matching(i, false, |e| e.f.kind == kind);
            }
            Ok(())
        }),
        "CATA_785" => Card::script(|g, Play { i, id, t, .. }| {
            g.herald(i, id)?;
            if t != 0 && g.e[id].combo_active {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
            Ok(())
        })
        .target(Target::ComboCharacter),
        "CATA_156" => Card::script(|g, Play { i, id, .. }| {
            g.herald(i, id)?;
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 4), false), usize::MAX)
        }),
        "FIR_914" => Card::script(|g, Play { i: _, id, t, .. }| {
            let amount = 1 + i32::from(g.e[id].completions);
            g.buff(t, amount, amount);
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "FIR_916" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 1 + i32::from(g.e[id].completions));
            g.perform(i, id, Effect::EnemyDamage(n, false), usize::MAX)
        }),
        "FIR_911" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..=g.e[id].completions {
                g.draw(i);
            }
            Ok(())
        }),
        "EDR_233" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                if first || both {
                    g.perform(i, id, Effect::SummonMany("EX1_tk11", 3), usize::MAX)?;
                }
                if !first || both {
                    g.perform(i, id, Effect::SummonMany("EDR_233t2", 2), usize::MAX)?;
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "EX1_tk11" | "EDR_233t2" => Card::default(),
        "JAIL_803" | "JAIL_803t" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.apply_freeze(t);
            }
            g.draw(i);
            g.draw(i);
            Ok(())
        })
        .target(if name == "JAIL_803" {
            Target::EnemySpellCharacter
        } else {
            Target::EnemyCharacter
        }),
        "JAIL_801t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 4);
            }
            Ok(())
        })
        .target(Target::Character),
        "JAIL_805" | "JAIL_805t" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.e[id].f.kind == "spell" {
                g.spell(i, 2)
            } else {
                2
            };
            g.perform(i, id, Effect::EnemyDamage(n, false), usize::MAX)
        }),
        "EDR_460" | "EDR_460t" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 6));
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_461" | "EDR_461t" => Card::script(|g, Play { i, id, .. }| {
            let pool = if g.e[id].name() == "EDR_461" {
                "cycle3"
            } else {
                "cycle6"
            };
            for c in g.pick(pool, 2, true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "CORE_AV_107" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(&format!("glaciate{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::Glaciate, id, options);
            Ok(())
        }),
        "TLC_464" => Card::script(|g, Play { i, id, .. }| {
            let played = &g.p[i].played_tribes;
            if played.contains(&"all") {
                return Ok(());
            }
            let remaining: Vec<_> = book().pools[format!("trail{}", g.role(i) + 1).as_str()]
                .iter()
                .copied()
                .filter(|&c| {
                    let types = book().faces[c].tribes;
                    if types == "all" {
                        return played.len() < 12;
                    }
                    types.split(',').any(|t| !played.contains(&t))
                })
                .collect();
            let options = g.pick_from(remaining, 3);
            g.names(Choice::Trail, id, options);
            Ok(())
        }),
        "TIME_014" => Card::script(|g, Play { i, id, .. }| {
            g.reactions
                .push_back(Reaction::SummonBudget(i, id, 12, false, usize::MAX));
            g.reactions.push_back(Reaction::Overload(i, 3));
            g.flush()
        })
        .rewind(),
        "EDR_232" => Card::script(|g, Play { i, .. }| {
            for x in g.all() {
                let j = g.rng.below(2);
                if g.p[j].deck.len() >= 99 {
                    g.e[x].hp = 0;
                    g.deaths()?;
                    continue;
                }
                let old = g.side(x);
                g.p[old].board.retain(|&v| v != x);
                g.e[x] = Piece::new(g.e[x].f);
                g.e[x].cost_origin = g.order;
                let k = g.rng.below(g.p[j].deck.len() + 1);
                g.p[j].deck.insert(k, x);
                if i == j {
                    g.note_shuffle(i);
                    g.shuffled_card(i, x);
                }
            }
            Ok(())
        }),
        "CATA_567" | "JAIL_EVENT_102" => Card::script(|g, Play { i, id, .. }| {
            let remember = g.e[id].name() == "CATA_567";
            if !remember {
                for p in [i, 1 - i] {
                    for name in g.pick("cycle2", 2, true)? {
                        g.spawn_by_card(i, p, name, usize::MAX)?;
                    }
                }
            }
            let group: Vec<_> = g
                .minions(i)
                .into_iter()
                .map(|x| (x, g.e[x].clone()))
                .collect();
            for (x, old) in group {
                if g.e[x].residence != old.residence || !g.living(i, x) {
                    continue;
                }
                g.change_tier(x, 1)?;
                // No eligible result or a replacement summon leaves the old entry intact.
                if remember && g.e[x].residence != old.residence {
                    let index = g.stored_minions.len();
                    g.stored_minions.push(std::sync::Arc::new(old));
                    g.e[x]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::SummonStoredCopy(index));
                }
            }
            Ok(())
        }),
        "EDR_449" | "EDR_800" => Card::script(|g, Play { i, .. }| g.imbue(i)),
        "CS3_038" => Card::default(),
        "TIME_730" => Card::script(|g, Play { i, id, .. }| g.cultivate(i, id, 2)),
        "TLC_829" | "TLC_252" => Card::script(|g, Play { i, id, t, .. }| {
            let bones = g.rule_name(id) == "TLC_252";
            let twice = !bones && std::mem::take(&mut g.p[i].next_kindred);
            if t == 0 || g.e[t].hp <= 0 || !g.p.iter().any(|p| p.board.contains(&t)) {
                return Ok(());
            }
            let order = g.e[id].residence;
            let attack = g.attack(g.side(t), t);
            let health = g.e[t].hp;
            g.destroy_by(g.effect_source, t);
            g.deaths()?;
            if bones {
                g.reactions.push_back(Reaction::Bones(i, attack, health));
            } else if g.qualifies_kindred(i, id) {
                for _ in 0..=u8::from(twice) {
                    g.reactions
                        .push_back(Reaction::BuffCaptured(i, id, order, attack, health));
                }
            }
            Ok(())
        })
        .target(if name == "TLC_252" {
            Target::FriendlyIfAny
        } else {
            Target::AnyMinionIfAvailable
        }),
        "TLC_829t" => Card::script(|g, Play { id, t, .. }| {
            let (attack, health) = g.e[id].extra().stat_bonus.ok_or(5)?;
            g.buff(t, attack, health);
            Ok(())
        })
        .target(Target::SpellMinion),
        "JAIL_806" => Card::script(|g, Play { i, .. }| {
            let name = g.pick("officer", 1, true)?[0];
            let x = g.gain(i, name)?;
            if !g.p[i]
                .original_deck
                .iter()
                .any(|c| book().faces[c].kind == "spell")
            {
                g.e[x].discount += 5;
            }
            Ok(())
        }),
        "FIR_918" | "FIR_918t" => Card::script(|g, Play { i, id, t, .. }| {
            g.buff(t, 3, 3);
            if g.e[id].name() == "FIR_918t" {
                g.gain(i, "FIR_918")?;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "CATA_303" => Card::script(|g, Play { i, t, id, .. }| {
            let alive = g.e[t].hp > 0;
            g.ability_damage(i, id, t, g.spell(i, 5));
            let lethal = alive && g.e[t].hp <= 0;
            g.deaths()?;
            if lethal && g.p.iter().any(|p| p.grave.contains(&t)) {
                g.heal_spell(i, g.p[1 - i].hero, 5);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "JAIL_312" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                g.gain(i, "EX1_277")?;
            }
            Ok(())
        }),
        "EX1_277" => Card::script(|g, Play { i, id, .. }| g.split_hits(i, id, g.spell(i, 3))),
        _ => fire::definition(name),
    }
}

impl Duel {
    pub(super) fn held_end(&mut self, i: Seat) {
        let p = &mut self.p[i];
        for &x in p.deck.iter().chain(&p.hand) {
            if self.e[x].f.has_rule("TLC_827") {
                self.e[x].atk += 1;
            }
        }
        p.hand.retain(|&x| {
            let e = &mut self.e[x];
            if e.thaw || (e.name() == "ONY_002" && p.mana > 0) {
                e.discount += 1;
            }
            match e.name() {
                "EDR_843" => {
                    e.progress += 1;
                    if e.progress == 3 {
                        e.f = &book().faces["EDR_843t1"];
                    }
                }
                "CATA_498" | "MEND_100t" => e.completions += 1,
                "FIR_911" | "FIR_914" | "FIR_916" => {
                    e.completions += 1;
                    if e.completions == 3 {
                        p.grave.push(x);
                        return false;
                    }
                }
                _ => {}
            }
            true
        });
    }
    pub(super) fn progress_cast(&mut self, i: Seat, school: Name) {
        for &x in &self.p[i].hand {
            let e = &mut self.e[x];
            if matches!(e.name(), "TID_709" | "TID_709t" | "TID_709t2" | "TID_709t3") {
                let next = match school {
                    "arcane" => "TID_709t",
                    "fire" => "TID_709t2",
                    "frost" => "TID_709t3",
                    _ => continue,
                };
                e.upgrade_hand(next, 0);
                continue;
            }
            if matches!(e.name(), "NX2_026" | "TSC_641") {
                e.progress = (e.progress + 1).min(3);
                continue;
            }
            if e.name() == "BE_012" && school == "shadow" {
                e.progress = (e.progress + 1).min(2);
                continue;
            }
            let upgrade = match e.name() {
                "FIR_918" => "FIR_918t",
                "EDR_460" => "EDR_460t",
                "EDR_461" => "EDR_461t",
                "JAIL_801" => "JAIL_801t",
                "JAIL_803" => "JAIL_803t",
                "JAIL_805" => "JAIL_805t",
                _ => continue,
            };
            e.progress += 1;
            if e.progress == 3 {
                let f = &book().faces[upgrade];
                e.f = f;
                e.atk = f.atk;
                e.hp = f.hp;
                e.max = f.hp;
                e.flags = f.flags;
            }
        }
    }
    pub(super) fn rain(&mut self, i: Seat, source: Id, n: i32) -> Checked {
        for left in (0..n).rev() {
            let mut candidates = self.characters(i);
            candidates.retain(|&x| self.e[x].hp > 0 && self.e[x].hp < self.e[x].max);
            if candidates.is_empty() {
                break;
            }
            candidates.sort_unstable();
            let x = candidates[self.rng.below(candidates.len())];
            self.split_heal(i, source, x);
            self.deaths()?;
            if left > 0 && (self.wait.is_some() || !self.reactions.is_empty()) {
                self.reactions.push_back(Reaction::Rain(i, source, left));
                break;
            }
        }
        Ok(())
    }
    pub(super) fn lava(&mut self, i: Seat, id: Id, n: i32) -> Checked {
        for left in (0..n).rev() {
            let mut targets = self.characters(1 - i);
            targets.retain(|&x| self.e[x].hp > 0);
            let Some(hp) = targets.iter().map(|&x| self.e[x].hp).min() else {
                break;
            };
            targets.retain(|&x| self.e[x].hp == hp);
            targets.sort_unstable();
            let x = targets[self.rng.below(targets.len())];
            self.ability_damage(i, id, x, self.spell(i, 2));
            self.deaths()?;
            if self.wait.is_some() || !self.reactions.is_empty() {
                self.reactions.push_back(Reaction::Lava(i, id, left));
                return Ok(());
            }
        }
        self.overload(i, 1);
        Ok(())
    }
}
