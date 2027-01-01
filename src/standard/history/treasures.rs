use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn choose_treasure(
        &mut self,
        i: Seat,
        source: Id,
        picks: Vec<Name>,
    ) -> Checked {
        if picks.len() < 5 {
            let rows = book().pools["treasures"]
                .iter()
                .copied()
                .filter(|c| !picks.contains(c))
                .collect();
            let options = self
                .pick_from(rows, 3)
                .into_iter()
                .map(|c| (c, 0))
                .collect();
            self.offer_for(i, Choice::Treasure(picks), source, options);
        } else {
            // Originals arrive only after the final discovery. Reunite the
            // two sword pieces before creating the second set of five.
            let sword = picks.contains(&"ONY_005tc5") && picks.contains(&"ONY_005tc6");
            let mut other = vec![];
            for &c in &picks {
                let x = self.alloc(c)?;
                if !sword || !matches!(c, "ONY_005tc5" | "ONY_005tc6") {
                    self.p[i].deck.push(x);
                    self.shuffled_card(i, x);
                    other.push(c);
                }
            }
            if sword {
                other.extend(["ONY_005tc7"; 2]);
            }
            for c in other {
                let x = self.alloc(c)?;
                self.p[i].deck.push(x);
                self.shuffled_card(i, x);
            }
            self.rng.shuffle(&mut self.p[i].deck);
            self.note_shuffle(i);
        }
        Ok(())
    }

    pub(in crate::standard) fn dispel_treasure(&mut self, x: Id) {
        let owner = self.side(x);
        if self.silence_minion(x) {
            self.observe(owner, |w, _| w == Window::FriendlyShieldLost);
        }
        self.refresh_team(owner);
    }
}

fn rebuild(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.p[i]
        .completed_types
        .iter()
        .filter(|(printed, extra)| {
            printed
                .split(',')
                .chain(*extra)
                .any(|t| matches!(t, "dragon" | "all"))
        })
        .count()
        >= 4
    {
        g.p[i].deck.clear();
        g.choose_treasure(i, id, vec![])?;
    }
    Ok(())
}

fn mutate(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let targets: Vec<_> = [i, 1 - i]
        .into_iter()
        .flat_map(|j| g.minions(j))
        .map(|x| (x, g.e[x].residence))
        .collect();
    for (x, entry) in targets {
        if g.e[x].residence != entry || !g.living(g.side(x), x) || g.e[x].dormant != 0 {
            continue;
        }
        if g.e[id].name() == "MIS_701" {
            g.transform_from(x, "wave")?;
        } else {
            g.change_tier(x, 3)?;
        }
    }
    Ok(())
}

fn dogs(g: &mut Duel, Play { i, t, .. }: Play) -> Checked {
    let mut dogs = vec![];
    for _ in 0..6 {
        g.spawn_group(i, i, "ONY_005ta5t", usize::MAX, |g, x| {
            dogs.push((x, g.e[x].order));
            Ok(())
        })?;
    }
    if t != 0 {
        for (x, order) in dogs {
            g.reactions
                .push_back(Reaction::ForcedDuel(i, x, order, t, g.e[t].order, false));
        }
    }
    Ok(())
}

fn eliminate(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t == 0 {
        return Ok(());
    }
    let name = super::eudora::original(g.rule_name(id));
    let c = g.e[t].name();
    let hp = g.e[t].hp;
    let a = g.attack(g.side(t), t);
    if name == "ONY_005ta6" {
        g.dispel_treasure(t);
    }
    g.destroy_by(id, t);
    match name {
        "ONY_005ta7" if g.living(i, id) => g.buff(id, a.max(0), hp),
        "ONY_005tb14" => g.heal_spell(i, g.p[i].hero, hp),
        "ONY_005ta6" => {
            g.deaths()?;
            g.spawn_group(i, i, c, usize::MAX, |g, x| {
                g.mask_stats(x, 10, 10);
                Ok(())
            })?;
        }
        _ => {}
    }
    Ok(())
}

fn seal(demon: Name, next: Name) -> Card {
    Card {
        before: Effect::Summon(demon),
        ..Card::play(Effect::Gain(next))
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "ONY_028" => Card::default().on(Death, ShuffleCopies("ONY_028t", 1, false)),
        "ONY_028t" => Card::play(Summon("ONY_028")),
        "AV_293" => Card {
            aura: Aura::Wyverns,
            ..Card::default()
        },
        "AV_293t" => Card::default(),
        "AT_045" | "WON_012" => Card {
            aura: Aura::MinionsOne,
            ..Card::default()
        },
        "AT_063" | "WON_024" => Card {
            aura: Aura::Acidmaw,
            ..Card::default()
        },
        "AT_131" => Card::default().on(TargetedByOwnSpell, RandomEnemy(3)),
        "BAR_078" | "BAR_847" | "BAR_918" | "BT_937" | "GVG_028" | "RLK_913" | "TRL_241"
        | "YOD_035" => Card::default(), // damage, spell, attack and play listeners
        "BOT_258" => Card::default().on(Death, Historical(Ability::ResummonIfTargeted)),
        "BOT_433" => Card::default().on(Death, Historical(Ability::SwapDeckMinion)),
        "DAL_719" => Card {
            aura: Aura::CopyShuffled,
            ..Card::default()
        },
        "DED_522" => Card::default().on(Death, Equip("DED_522t")),
        "GDB_448" => Card {
            aura: Aura::Murmur,
            ..Card::default()
        },
        "JAM_019" => Card::default().on(HeroAttacked, BounceForOne),
        "LOOT_519" => Card::default().on(End, Historical(Ability::ArmorTier)),
        "NX2_034" => Card::default().on(Death, Historical(Ability::WarRiders)),
        "NX2_034t" | "NX2_034t1" | "NX2_034t2" => {
            Card::default().on(Death, Historical(Ability::RiderCheck))
        }
        "RLK_924" => Card::default().on(OtherSummoned, None),
        "SCH_126" => Card::default().on(OtherMinion, FailedStudent),
        "SW_024" => Card::default().on(End, AttackRandom(true)),
        "TOY_100" => Card::default().on(Death, EnemyDamage(2, true)),
        "TOY_515" => Card::default().on(OtherMinion, FreeMinionCopy),
        "TRL_329" => Card::default().on(Overkill, Historical(Ability::RushTutor)),
        "VAC_426" => Card::default().on(Death, Historical(Ability::Goreblade)),
        "WW_373" => Card::default().on(Death, TakeRandomEnemy),
        "YOG_520" => {
            Card::default().on(FriendlyUndeadDeath, Historical(Ability::ShadowPriestReward))
        }
        "DRG_095" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                g.set_stats(x, g.e[x].atk, 1);
            }
            Ok(())
        }),
        "SCH_526" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if x != id {
                    g.set_stats(x, g.e[x].atk, 1);
                }
            }
            Ok(())
        })
        .on(Death, AllDamage(1)),
        "MIS_712" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].max >= 10 && g.living(i, id) {
                g.buff(id, 7, 7);
            }
            Ok(())
        }),
        "ICC_851" | "AT_054" => Card::script(|g, Play { i, id, .. }| {
            let both = g.rule_name(id) == "AT_054";
            if !both && g.p[i].deck.iter().any(|&x| g.e[x].local_cost() == 2) {
                return Ok(());
            }
            let mut cards = g.p[i].deck.clone();
            if both {
                cards.extend_from_slice(&g.p[i].hand);
            }
            for x in cards {
                if g.e[x].f.kind == "minion" {
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        }),
        "AV_100" => Card::script(|g, Play { i, id, .. }| {
            let minions: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            if !minions.is_empty()
                && g.p[i].board.len() < 7
                && minions
                    .iter()
                    .all(|&x| g.e[x].local_cost() < g.e[id].local_cost())
            {
                let x = minions[g.rng.below(minions.len())];
                g.p[i].deck.retain(|&y| x != y);
                g.recruit(i, i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "SW_050" | "FP1_010" | "DED_522t" | "DRG_035t" | "SCH_126t" | "OG_340" | "GVG_113"
        | "ETC_526t" | "DRG_091t" => Card::default(),
        "VAC_340" => Card::default().on(End, EatEnemyDeckMinion),
        "FP1_013" => Card::default().on(EitherEnd, ReviveTurnDeaths),
        "GIL_128" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                if g.e[x].f.kind == "minion" {
                    g.buff(x, g.e[x].atk, g.e[x].max);
                }
            }
            Ok(())
        }),
        "BAR_540" => Card::default().on(FriendlyDeath, ReviveWithoutTaunt),
        "BT_255" => Card {
            aura: Aura::ThirdSpellOne,
            ..Card::default()
        },
        "DAL_376" => Card::default().on(Death, RecruitMechRattle),
        "BAR_720" => Card::default().on(NatureFinished, BuffAnother(2)),
        "GIL_691" => Card {
            aura: Aura::DrawMinionCopy,
            ..Card::default()
        },
        "WW_430" => Card {
            aura: Aura::OutsideDiscount,
            ..Card::default()
        },
        "WW_375" => Card {
            dormant_turns: 6,
            ..Card::default()
        },
        "DRG_091" => Card::default().on(End, FillBoard("DRG_091t")),
        "REV_319" => Card::default().on(Death, DrawDiscountMinion(8)),
        "ETC_526" => Card::default().on(Death, Summon("ETC_526t")),
        "WW_357" => Card::default().on(End, MawAndPawCorpses),
        "LOOT_415" => Card::default().on(Death, Gain("LOOT_415t1")),
        "LOOT_415t1t" | "LOOT_415t2t" | "LOOT_415t3t" | "LOOT_415t4t" | "LOOT_415t5t" => {
            Card::default()
        }
        "LOOT_415t1" => seal("LOOT_415t1t", "LOOT_415t2"),
        "LOOT_415t2" => seal("LOOT_415t2t", "LOOT_415t3"),
        "LOOT_415t3" => seal("LOOT_415t3t", "LOOT_415t4"),
        "LOOT_415t4" => seal("LOOT_415t4t", "LOOT_415t5"),
        "LOOT_415t5" => seal("LOOT_415t5t", "LOOT_415t6"),
        "LOOT_415t6" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].deck.clear();
            Ok(())
        }),
        "MIS_701" | "ONY_005ta13" => Card::script(mutate),
        "ONY_005" => Card::script(rebuild),
        "ONY_005ta1" | "ONY_005ta6" | "ONY_005tb14" => {
            Card::script(eliminate).target(Target::SpellMinion)
        }
        "ONY_005ta2" | "ONY_005tc6" => Card::script(|g, Play { id, t, .. }| {
            if super::eudora::original(g.rule_name(id)) == "ONY_005ta2" {
                g.buff(t, 4, 4);
                g.e[t].flags |= TAUNT;
            } else {
                g.buff(t, 3, 3);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "ONY_005ta3" | "ONY_005tb1" | "ONY_005tc5" | "ONY_005ta5t" | "ONY_005ta9t"
        | "ONY_005tb5t" | "GVG_085" => Card::default(),
        "ONY_005ta4" => Card::script(|g, Play { i, id, .. }| {
            let h = g.p[1 - i].hero;
            g.ability_damage(i, id, h, g.spell(i, 8));
            g.freeze_target(h);
            Ok(())
        }),
        "ONY_005ta5" => Card::script(dogs).target(Target::EnemyIfAny),
        "ONY_005ta7" => Card::script(eliminate).target(Target::AnyMinionIfAvailable),
        "ONY_005ta8" => Card::script(|g, Play { i, id, .. }| {
            g.draw_sequence(i, 2)?;
            g.reactions.push_back(Reaction::Effect(i, id, Armor(4)));
            Ok(())
        }),
        "ONY_005ta9" => Card::default(), // after_strike requires a surviving attacker
        "ONY_005ta10" => Card::script(|g, Play { i, .. }| {
            let held = &g.p[1 - i].hand;
            if !held.is_empty() {
                let y = held[g.rng.below(held.len())];
                let x = g.copy_to_hand(i, y)?;
                g.e[x].discount += 3;
            }
            Ok(())
        }),
        "ONY_005ta11" => Card::default(), // continuous spell-count bonus
        "ONY_005ta12" => Card::default().on(End, CopySelf),
        "ONY_005tb12" => Card::play(SummonMany("GVG_110t", 7)),
        "ONY_005tb13" => Card::default().on(Death, SummonAtSource("ONY_005tb13")),
        "ONY_005tb2" => Card::script(|g, Play { t, .. }| {
            g.e[t].flags |= RUSH | WIND | SHIELD | DRAIN | POISON | TAUNT | STEALTH;
            Ok(())
        })
        .target(Target::SpellMinion),
        "ONY_005tb4" => Card::script(|g, Play { i, id, .. }| {
            let targets = g.minions(1 - i);
            for &x in &targets {
                g.dispel_treasure(x);
            }
            for x in targets {
                g.destroy_by(id, x);
            }
            Ok(())
        }),
        "ONY_005tb5" => Card::play(SummonMany("ONY_005tb5t", 3)),
        "ONY_005tb7" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.e[x].extra_mut().granted_rattles.push(FromPool("legend"));
            }
            Ok(())
        }),
        "ONY_005tb8" => Card::script(|g, Play { i, t, .. }| {
            for _ in g.p[i].board.len()..7 {
                g.copy_group(i, t, usize::MAX, |g, y| g.mask_stats(y, 1, 1))?;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "ONY_005tb9" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 2, 2);
            for _ in 0..2 {
                g.copy_current(i, t, usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "ONY_005tc1" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions.push_back(Reaction::Effect(i, id, TreasureFire));
            }
            Ok(())
        }),
        "ONY_005tc2" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(g.spell(i, 7), true), usize::MAX)
        }),
        "ONY_005tc3" => Card::script(|g, Play { i, .. }| {
            for _ in g.p[i].board.len()..7 {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let c = g.pick("horn", 1, true)?[0];
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "ONY_005tc7" => Card::default().on(AfterAttack, EnemyEffect(4, true)),
        _ => return Option::None,
    })
}
