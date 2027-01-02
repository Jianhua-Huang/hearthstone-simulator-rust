//! Reviewed standard cards sharing simple effects. The default stays unsupported.
use super::*;

fn hit<const N: i32, const DRAW: bool>(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let amount = if g.e[id].f.kind == "spell" {
        g.spell(i, N)
    } else {
        N
    };
    g.ability_damage(i, id, t, amount);
    if DRAW {
        g.draw(i);
    }
    Ok(())
}

fn restore<const N: i32>(g: &mut Duel, Play { i, t, .. }: Play) -> Checked {
    g.heal_spell(i, t, N);
    g.deaths()?;
    g.draw(i);
    Ok(())
}

fn enhance<const A: i32, const H: i32, const FLAGS: i32>(
    g: &mut Duel,
    Play { t, .. }: Play,
) -> Checked {
    if t != 0 {
        g.buff(t, A, H);
        g.e[t].flags |= FLAGS;
    }
    Ok(())
}

impl Duel {
    pub(super) fn mask_stats(&mut self, t: Id, attack: i64, health: i64) {
        // A new set overrides prior local modifiers. Continuous board auras
        // are evaluated on top of the new values.
        self.e[t].turn_bonus = 0;
        self.e[t].penalty = 0;
        self.set_stats(t, attack, health + self.e[t].aura_health);
    }
    pub(super) fn holding_expensive_spell(&self, i: Seat) -> bool {
        self.p[i]
            .hand
            .iter()
            .any(|&x| self.e[x].f.kind == "spell" && self.cost(i, x) >= 5)
    }
}

pub(super) fn definition(name: Name) -> Card {
    use Target::{Character, FriendlyIfAny, SpellCharacter, SpellMinion};
    match name {
        "TLC_241t" => Card::script(enhance::<2, 2, SHIELD>).target(SpellMinion),
        "AT_096" => Card::script(enhance::<1, 1, 0>).target(Target::FriendlyTribeIfAny("mech")),
        "GVG_083" => Card::script(enhance::<0, 4, 0>).target(Target::FriendlyTribeIfAny("mech")),
        "EX1_623" => Card::script(enhance::<0, 3, 0>).target(FriendlyIfAny),
        "JAIL_395" | "OG_309" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.reactions
                    .push_back(Reaction::TriggerRattle(i, t, g.e[t].order));
            }
            Ok(())
        })
        .target(if name == "OG_309" {
            Target::FriendlyRattleIfAny
        } else {
            FriendlyIfAny
        })
        .hand(if name == "OG_309" {
            HandAction::None
        } else {
            HandAction::Prepare
        }),
        "EDR_481" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 && g.attack(i, id) >= 4 {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "TIME_703" => Card::script(|g, Play { i, id, .. }| {
            if g.e[g.p[i].hero].hp <= 10 && g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.buff(id, 5, 5);
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "BE_850t" => Card::script(|g, Play { i, id, .. }| {
            let (atk, hp) = (g.e[id].hp.max(0), g.attack(i, id));
            for _ in 0..g.summon_quantity(i) {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let x = g.alloc("BE_850")?;
                g.set_stats(x, atk, hp);
                g.summon(i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "CORE_BRM_013" => Card::script(|g, p| {
            let i = p.i;
            hit::<3, false>(g, p)?;
            if g.p[i].hand.is_empty() {
                g.draw(i);
            }
            Ok(())
        })
        .target(SpellCharacter),
        "CORE_CS2_074" | "CS2_074" => Card::script(|g, Play { i, .. }| {
            let weapon = g.p[i].weapon;
            if weapon != 0 {
                g.e[weapon].atk += 2;
            }
            Ok(())
        }),
        "CORE_RLK_062" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "TLC_888" => Card::script(|g, Play { i, .. }| {
            let pool: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| {
                    let e = &g.e[x];
                    e.f.kind == "minion" && (e.tribe("dragon") || e.tribe("elemental"))
                })
                .collect();
            if !pool.is_empty() {
                let x = pool[g.rng.below(pool.len())];
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),
        "CFM_751" | "CS2_064" => Card::script(|g, Play { i, id, .. }| {
            // These battlecries hit both heroes before either board.
            let n = if g.rule_name(id) == "CFM_751" { 3 } else { 1 };
            for x in [g.p[i].hero, g.p[1 - i].hero]
                .into_iter()
                .chain(g.minions(i))
                .chain(g.minions(1 - i))
            {
                if x != id {
                    g.ability_damage(i, id, x, n);
                }
            }
            Ok(())
        }),
        "UNG_810" => Card::default(),
        "CORE_UNG_952" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 2, 6);
            g.e[t].flags |= TAUNT;
            g.e[t]
                .extra_mut()
                .granted_rattles
                .push(Effect::SummonAtSource("UNG_810"));
            Ok(())
        })
        .target(SpellMinion),
        "DINO_427" => Card::script(
            |g,
             Play {
                 i, id, repeat_cry, ..
             }| {
                // The finite list is in Python candidate order. Only the last
                // battlecry output can receive this play's independent Combo.
                let masks = ["DINO_402", "DINO_403", "DINO_428", "DINO_429", "DINO_432"];
                let other = &book().other_spells[g.role(i)];
                let eligible: Vec<_> = masks.into_iter().filter(|c| other.contains(c)).collect();
                let name = eligible[g.rng.below(eligible.len())];
                let x = g.gain(i, name)?;
                if g.e[id].combo_active
                    && ((!g.e[id].double_cry && !g.repeats(i, Aura::RepeatBattlecry)) || repeat_cry)
                    && g.p[i].hand.contains(&x)
                {
                    g.e[x].discount += 2;
                }
                Ok(())
            },
        ),
        "DINO_402" => Card::script(|g, Play { i, t, .. }| {
            g.mask_stats(t, 1, 1);
            let slots = 7 - g.p[i].board.len();
            for _ in 0..slots {
                g.reactions.push_back(Reaction::CopyToEnd(i, t));
            }
            Ok(())
        })
        .target(Target::NonLegendaryMinion { friendly: true }),
        "DINO_403" => Card::script(|g, Play { t, .. }| {
            g.mask_stats(t, 8, 8);
            g.e[t].flags |= CHARGE;
            Ok(())
        })
        .target(SpellMinion),
        "DINO_428" => Card::script(|g, Play { i, t, .. }| {
            g.mask_stats(t, 8, 10);
            g.e[t].flags |= DRAIN;
            let mut attackers = g.minions(1 - i);
            attackers.retain(|&x| x != t && g.e[x].hp > 0);
            if !attackers.is_empty() {
                let x = attackers[g.rng.below(attackers.len())];
                g.combat(1 - i, x, t)?;
            }
            Ok(())
        })
        .target(SpellMinion),
        "DINO_429" => Card::script(|g, Play { t, .. }| {
            g.mask_stats(t, 1, 1);
            g.e[t]
                .extra_mut()
                .granted_rattles
                .push(Effect::AllDamage(2));
            Ok(())
        })
        .target(SpellMinion),
        "DINO_432" => Card::script(|g, Play { i, t, .. }| {
            g.mask_stats(t, 5, 4);
            g.e[t].flags |= STEALTH;
            g.draw_sequence(i, 2)?;
            Ok(())
        })
        .target(SpellMinion),
        "CATA_610" => Card::script(|g, Play { t, .. }| {
            g.e[t].extra_mut().granted_rattles.push(Effect::RecruitHand);
            Ok(())
        })
        .target(SpellMinion),
        "BT_142" => Card::play(Effect::HeroAttack(1)),
        "BT_732" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 6, HitTargets::OtherMinions))
        }
        "DED_507" => Card::script(|g, Play { i, id, .. }| {
            let enemies = g.minions(1 - i);
            for (k, &x) in enemies.iter().enumerate() {
                if k == 0 || k + 1 == enemies.len() {
                    g.ability_damage(i, id, x, 2);
                }
            }
            Ok(())
        }),
        "ETC_034" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i).into_iter().all(|x| x == id) {
                g.perform(i, id, Effect::EnemyDamage(3, false), usize::MAX)?;
            }
            Ok(())
        }),
        "DMF_110" => Card::script(|g, Play { i, id, .. }| {
            for x in g.all() {
                if x != id && !g.e[x].tribe("demon") {
                    g.ability_damage(i, id, x, 2);
                }
            }
            Ok(())
        }),
        "LOOT_018" => Card::script(|g, Play { i, id, .. }| {
            if g.e[g.p[i].hero].hp <= 15 {
                g.buff(id, 3, 3);
                g.e[id].flags |= TAUNT;
            }
            Ok(())
        }),
        "BT_496" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].hero_attack_turn == g.turn {
                g.buff(id, 1, 0);
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "SW_451" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].fel_turn == g.turn {
                g.buff(id, 2, 2);
            }
            Ok(())
        }),
        "WORK_009" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].flags |= DRAIN;
            }
            Ok(())
        })
        .target(FriendlyIfAny),
        "BE_559" => Card::script(|g, Play { i, id, t, .. }| {
            if g.p[i].armor_gain_turn == g.turn {
                g.e[t].hp = 0;
            } else {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
            Ok(())
        })
        .target(SpellMinion),
        "TLC_236" => Card::script(|g, Play { i, .. }| {
            let repeats = 1 + i32::from(std::mem::take(&mut g.p[i].next_kindred));
            let mut drawn = [None; 4];
            for (cost, slot) in drawn.iter_mut().enumerate() {
                *slot = g.tutor_matching(i, false, |e| {
                    e.f.kind == "minion" && e.local_cost() == cost as i32 + 1
                });
            }
            if g.p[i].played_school_last_turn("nature") {
                for x in drawn.into_iter().flatten() {
                    if g.p[i].hand.contains(&x) {
                        g.e[x].discount += repeats;
                    }
                }
            }
            Ok(())
        }),
        "DRG_069" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].clear_armor(g.turn);
            Ok(())
        }),
        "DRG_226" => Card::script(|g, Play { i, t, .. }| {
            g.heal(i, t, 8);
            Ok(())
        })
        .target(Character),
        "TIME_871" => Card::play(Effect::GrowPerWounded),
        "CATA_138" => Card::script(|g, Play { i, t, .. }| {
            let n = g.p[i]
                .board
                .iter()
                .filter(|&&x| g.e[x].f.kind == "minion")
                .count() as i32;
            g.buff(t, n, n);
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "CORE_CS2_024" | "CS2_024" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.freeze_target(t);
            Ok(())
        })
        .target(SpellCharacter),
        "DINO_417" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.buff(x, 1, 0);
                g.e[x].flags |= RUSH;
                g.e[x].end_die = true;
            }
            Ok(())
        }),
        "TIME_006" => Card::script(|g, Play { i, .. }| {
            g.spawn_by_card(i, i, "TIME_006t1", usize::MAX)?;
            if g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon")) {
                g.spawn_by_card(i, i, "TIME_006t1", usize::MAX)?;
            }
            Ok(())
        }),
        "CATA_201" => Card::script(|g, Play { i, .. }| {
            let targets: Vec<_> = g
                .minions(1 - i)
                .into_iter()
                .map(|x| (x, g.e[x].order))
                .collect();
            for (x, order) in targets {
                if g.p[1 - i].board.contains(&x) && g.e[x].order == order && g.e[x].hp > 0 {
                    let owner = g.e[x]
                        .original_controller
                        .or(g.e[x].played_by)
                        .or(g.e[x].starting_owner)
                        .unwrap_or(1 - i);
                    g.return_minion(1 - i, x, owner, 0)?;
                }
            }
            Ok(())
        }),
        "TSC_209" => Card::script(|g, _| {
            let targets: Vec<_> = g.all().into_iter().filter(|&x| g.e[x].hp > 0).collect();
            let names: Vec<_> = targets.iter().map(|&x| g.e[x].name()).collect();
            g.destroy_stored(true, |e| names.contains(&e.name()));
            for x in targets {
                g.e[x].hp = 0;
            }
            Ok(())
        }),
        "CORE_REV_946" | "REV_946" => Card::script(|g, _| {
            g.destroy_stored(false, |e| e.starting_owner.is_none());
            Ok(())
        }),
        "DEEP_026" => Card::script(|g, Play { i, id, .. }| {
            let candidates: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            let offers = g
                .sample(&candidates, 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect();
            g.offer(Choice::TakeMinionAndHeal, id, offers);
            Ok(())
        }),
        "CORE_EX1_198" | "CORE_ULD_165" | "ULD_165" => Card::script(|g, Play { i, id, t, .. }| {
            if t == 0 || g.e[t].hp <= 0 {
                return Ok(());
            }
            let hp = g.e[t].hp;
            let form = g.e[id].name();
            let residence = g.e[id].residence;
            g.destroy_by(g.effect_source, t);
            g.deaths()?;
            if matches!(form, "CORE_ULD_165" | "ULD_165") {
                g.ability_damage(i, id, g.p[i].hero, hp);
            } else if g.p[i].board.contains(&id) && g.e[id].residence == residence {
                g.buff(id, 0, hp);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "TLC_233" => Card::play(Effect::ProtectSmall),
        "TLC_606" => Card::play(Effect::Armor(5))
            .when(Condition::KillWithTwo)
            .target(Target::EnemyIfAny),
        "FIR_960" => Card::play(Effect::CopyCheapestBeast),
        // keyword-minions-v1. Only innate stats, tribes and supported flags.
        "CATA_558" | "CORE_BT_701" | "CORE_CS2_179" | "CORE_DRG_079" | "CORE_EX1_010"
        | "CORE_EX1_028" | "CORE_GIL_558" | "CORE_GVG_085" | "CORE_ICC_038" | "CORE_LOOT_137"
        | "CORE_NEW1_023" | "CORE_ULD_723" | "Core_CS2_200" | "EDR_272" | "EDR_486" | "EDR_598"
        | "TIME_045" | "TIME_053" | "TIME_056" | "TLC_248" => Card::default(),

        "CORE_CS1_130" | "CORE_BT_801" | "TLC_365" => {
            Card::script(hit::<3, false>).target(SpellMinion)
        }
        "CATA_452" => Card::play(Effect::Summon("CATA_452t")),
        "CATA_452t" => Card::default(),
        "RLK_024" => Card::script(hit::<6, false>).target(SpellMinion),
        "CS2_029" | "CORE_CS2_029" => Card::script(hit::<6, false>).target(SpellCharacter),
        "CORE_SW_442" => Card::script(hit::<4, false>).target(SpellCharacter),
        "CORE_CS2_094" => Card::script(hit::<3, true>).target(SpellCharacter),
        "CORE_DS1_185" | "DS1_185" | "BE_877" => {
            Card::script(hit::<2, false>).target(SpellCharacter)
        }
        "CORE_EX1_278" => Card::script(hit::<1, true>).target(SpellCharacter),
        "UNG_817" => Card::script(hit::<5, false>).target(SpellMinion),
        "CORE_CS2_042" => Card::script(hit::<4, false>).target(Character),
        "CORE_UNG_084" => Card::script(hit::<3, false>).target(Character),
        "CS2_189" | "TSC_963" | "CORE_CS2_189" => Card::script(hit::<1, false>).target(Character),
        "YOG_300" => Card::script(|g, Play { i, .. }| {
            g.p[i].convert_heal = Some(HealExpiry::UntilUsed);
            Ok(())
        }),
        "EX1_011" | "CORE_EX1_011" => Card::script(|g, Play { i, t, .. }| {
            g.heal(i, t, 2);
            Ok(())
        })
        .target(Character),
        "CORE_CFM_604" => Card::script(restore::<12>).target(Target::FriendlySpellCharacter),
        "CORE_TRL_307" => Card::script(restore::<4>).target(SpellCharacter),
        "EDR_231" => Card::script(|g, p| {
            let i = p.i;
            restore::<4>(g, p)?;
            g.imbue(i)
        })
        .target(SpellCharacter),
        "CORE_CS2_053" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.draw(i) {
                if g.p[i].hand.contains(&x) {
                    g.e[x].discount += 3;
                }
            }
            Ok(())
        }),
        "CORE_CS2_032" | "CORE_CS2_093" | "CS2_093" | "CORE_EX1_129" | "EX1_129" => {
            Card::script(|g, Play { i, id, .. }| {
                let (base, hero, draw) = match g.e[id].name() {
                    "CORE_CS2_032" => (5, false, false),
                    "CORE_CS2_093" | "CS2_093" => (2, true, false),
                    _ => (1, false, true),
                };
                g.perform(
                    i,
                    id,
                    Effect::EnemyDamage(g.spell(i, base), hero),
                    usize::MAX,
                )?;
                if draw {
                    g.draw(i);
                }
                Ok(())
            })
        }
        "CORE_CS2_062" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 3);
            for x in [g.p[i].hero, g.p[1 - i].hero]
                .into_iter()
                .chain(g.minions(i))
                .chain(g.minions(1 - i))
            {
                g.deal_from(i, id, x, n);
            }
            Ok(())
        }),
        "CORE_ULD_271" => Card::play(Effect::SelfHit(3)),
        "CORE_EX1_319" | "EX1_319" | "CORE_LOOT_013" | "LOOT_013" | "EX1_313" => {
            let n = match name {
                "EX1_313" => 5,
                "CORE_LOOT_013" | "LOOT_013" => 2,
                _ => 3,
            };
            Card::play(Effect::OwnHeroDamage(n))
        }
        "CORE_GIL_622" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[1 - i].hero, 3);
            g.heal(i, g.p[i].hero, 3);
            Ok(())
        }),
        "EDR_459" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.damage(x, 3);
                }
            }
            Ok(())
        })
        .on(Window::Death, Effect::EnemyDamage(3, false)),
        "FIR_923" => Card::script(|g, Play { i, id, .. }| {
            let big = g.p[i].hand.iter().any(|&x| g.cost(i, x) >= 8);
            g.perform(
                i,
                id,
                Effect::RandomHit(g.spell(i, if big { 8 } else { 4 })),
                usize::MAX,
            )
        }),
        "DINO_406" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 4));
            g.deaths()?;
            for x in g.minions(i) {
                if g.e[x].tribe("elemental") {
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        })
        .target(SpellCharacter),
        "CORE_UNG_205" => Card::script(|g, Play { t, .. }| {
            g.apply_freeze(t);
            Ok(())
        })
        .target(Target::EnemyCharacter),
        "CORE_EX1_002" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.destroy_by(g.effect_source, t);
            }
            Ok(())
        })
        .target(Target::EnemyTauntIfAny)
        .hand(HandAction::Trade),
        "CORE_EX1_309" | "EX1_309" => Card::script(|g, Play { i, t, .. }| {
            g.e[t].hp = 0;
            g.deaths()?;
            g.heal_spell(i, g.p[i].hero, 3);
            Ok(())
        })
        .target(SpellMinion),

        "JAIL_446hp" => Card::script(enhance::<3, 0, 0>).target(SpellMinion),
        "ULD_191" | "CORE_ULD_191" => Card::script(enhance::<0, 2, 0>).target(FriendlyIfAny),
        "CORE_EX1_362" => Card::script(enhance::<0, 0, SHIELD>).target(FriendlyIfAny),
        "JAIL_998" => Card::script(enhance::<2, 0, RUSH>)
            .target(FriendlyIfAny)
            .hand(HandAction::Prepare),
        "BE_152t" => Card::script(enhance::<2, 3, 0>).target(SpellMinion),
        "CORE_AT_052" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 1);
            Ok(())
        }),
        "CORE_ICC_407" => Card::play(Effect::RemoveEnemyTop),
        "TLC_255" => Card::script(|g, Play { i, .. }| {
            g.p[i].max = g.p[i].max.max(g.p[1 - i].max);
            Ok(())
        })
        .hand(HandAction::Trade),
        "EDR_226" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Some("beast"), false);
            g.imbue(i)
        }),
        "EDR_871" => Card::script(|g, Play { i, .. }| {
            g.gain(i, "EDR_851t")?;
            g.imbue(i)
        }),
        "CORE_CS2_009" | "CS2_009" => Card::script(enhance::<2, 3, TAUNT>).target(SpellMinion),
        "CAP_801" => Card::script(enhance::<2, 3, { TAUNT | REBORN }>).target(SpellMinion),
        "JAIL_913" => Card::script(enhance::<5, 5, DRAIN>)
            .target(SpellMinion)
            .hand(HandAction::Prepare),
        "CORE_CFM_753" => Card::play(Effect::BuffHand(1, 1)),
        "CORE_EX1_058" => Card::script(|g, Play { i, pos, .. }| {
            for x in g.neighbors(i, pos) {
                if x != 0 && g.e[x].f.kind == "minion" {
                    g.e[x].flags |= TAUNT;
                }
            }
            Ok(())
        }),
        "CORE_EX1_103" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].tribe("murloc") {
                    g.buff(x, 0, 2);
                }
            }
            Ok(())
        }),
        "RLK_048" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.buff(x, 1, 1);
                g.e[x].flags |= ELUSIVE;
            }
            Ok(())
        }),
        "TIME_015" => Card::script(|g, Play { i, .. }| {
            g.heal(i, g.p[i].hero, 3);
            g.e[g.p[i].hero].flags |= SHIELD;
            Ok(())
        }),
        "BE_169" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].weapon != 0 {
                g.buff(id, 1, 1);
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "CORE_WON_141" => Card::script(|g, Play { i, .. }| {
            g.buff_tribes(i, 3, 1);
            Ok(())
        }),
        "EDR_810" => Card::play(Effect::SummonMany("EDR_810t", 2)),
        "END_001" | "EDR_852" => Card::script(|g, Play { i, .. }| g.imbue(i)),
        "FIR_921" => Card::script(|g, Play { i, .. }| {
            if g.p[i].imbue >= 2 {
                g.draw(i);
                g.draw(i);
            }
            Ok(())
        }),
        "EDR_860" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].imbue >= 2 {
                g.ability_damage(i, id, t, 4);
            }
            Ok(())
        })
        .target(Target::ImbuedMinion),
        "EDR_472" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.holding_expensive_spell(i) {
                g.ability_damage(i, id, t, 3);
            }
            Ok(())
        })
        .target(Target::ExpensiveSpellCharacter),
        "FIR_961" => Card::script(|g, Play { i, id, .. }| {
            if g.holding_expensive_spell(i) {
                g.e[id].flags |= SHIELD | DRAIN;
            }
            Ok(())
        }),
        "FIR_777" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].used > 0 {
                g.buff(id, 3, 3);
            }
            Ok(())
        }),
        "CS3_022" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].weapon != 0 {
                g.ability_damage(i, id, t, 2);
            }
            Ok(())
        })
        .target(Target::WeaponCharacter),
        "CATA_111" => Card::play(Effect::RefreshMana(2)).when(Condition::Dragon),
        "CATA_302" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, g.e[t].max);
            g.deaths()?;
            g.draw(i);
            Ok(())
        })
        .target(SpellMinion),
        "CATA_485" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            g.perform(i, id, Effect::RandomHit(g.spell(i, 1)), usize::MAX)
        })
        .target(SpellCharacter),
        "DINO_137" => Card::script(
            |g,
             Play {
                 i, hand_neighbors, ..
             }| {
                for x in hand_neighbors.into_iter().flatten() {
                    if x != 0 && g.p[i].hand.contains(&x) {
                        g.e[x].discount += 1;
                    }
                }
                Ok(())
            },
        ),
        "TIME_057" => Card::script(|g, _| {
            for p in &g.p {
                for &id in &p.hand {
                    let e = &mut g.e[id];
                    e.set_cost(e.f.cost);
                }
            }
            Ok(())
        }),
        "TIME_004" => Card::script(|g, Play { i, id, .. }| {
            let mut targets = g.characters(1 - i);
            targets.retain(|&x| g.e[x].hp > 0);
            targets.sort_unstable();
            if !targets.is_empty() {
                let x = targets[g.rng.below(targets.len())];
                g.ability_damage(i, id, x, 7);
            }
            Ok(())
        })
        .rewind(),
        "EDR_468" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.e[t].hp > 0 {
                let owner = g.side(t);
                let entry = g.e[t].residence;
                g.ability_damage(i, id, t, 1);
                g.reactions
                    .push_back(Reaction::BuffCaptured(owner, t, entry, 4, 0));
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "EDR_813" => Card::script(
            |g,
             Play {
                 both,
                 i,
                 id,
                 t,
                 arg,
                 ..
             }| {
                if both || arg == branch("ants", 0) {
                    g.perform(i, id, Effect::SummonMany("EDR_813at", 2), usize::MAX)?;
                    if !both {
                        return Ok(());
                    }
                }
                if (both || arg == branch("bites", 0)) && t != 0 {
                    if g.spend_corpses(i, 2) {
                        g.ability_damage(i, id, t, g.spell(i, 4));
                    }
                } else {
                    return Err(5);
                }
                Ok(())
            },
        )
        .target(Target::Swarm),
        "RLK_707" => Card::script(|g, Play { i, .. }| {
            let atk = if g.spend_corpses(i, 5) { 3 } else { 1 };
            for x in g.minions(i) {
                g.buff(x, atk, 0);
            }
            Ok(())
        }),
        "CORE_RLK_712" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.spend_corpses(i, 2) { 2 } else { 1 };
            g.perform(i, id, Effect::BuffHand(n, n), usize::MAX)
        }),
        "END_007" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 1));
            g.e[g.p[i].hero].atk += 1;
            g.draw(i);
            g.gain_armor(i, 1);
            Ok(())
        })
        .target(SpellCharacter),
        "CORE_CS2_076" | "CORE_CS2_108" | "CATA_203" => {
            let destroy = Card::script(|g, Play { t, .. }| {
                g.e[t].hp = 0;
                Ok(())
            });
            match name {
                "CORE_CS2_076" => destroy.target(Target::EnemySpellMinion),
                "CORE_CS2_108" => destroy.target(Target::DamagedEnemy),
                _ => destroy
                    .target(Target::LegendaryMinion)
                    .hand(HandAction::Trade),
            }
        }
        "CORE_EDR_002" => {
            Card::script(enhance::<0, 0, POISON>).target(Target::FriendlyTribe("undead"))
        }
        "DINO_419" => {
            Card::script(enhance::<2, 2, RUSH>).target(Target::FriendlyTribeIfAny("beast"))
        }
        "RLK_958" => Card::script(enhance::<2, 0, 0>).target(Target::FriendlyTribeIfAny("undead")),
        "MEND_305" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 2, 2);
            let beasts: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                .collect();
            if !beasts.is_empty() {
                let x = beasts[g.rng.below(beasts.len())];
                g.buff(x, 2, 2);
            }
            Ok(())
        })
        .target(Target::FriendlyTribe("beast")),
        "CATA_570" => Card::script(|g, Play { i, .. }| {
            let mut budget = 10;
            while budget > 0 {
                let Some(x) = g.draw(i) else { break };
                if !g.p[i].hand.contains(&x) {
                    break;
                }
                let cost = g.cost(i, x);
                g.e[x].discount += budget;
                budget -= cost;
            }
            Ok(())
        }),
        "BE_842" => Card::script(|g, Play { i, t, .. }| {
            g.apply_freeze(t);
            g.gain_armor(i, 3);
            g.draw(i);
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "JAIL_941" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 4);
            g.deaths()?;
            g.gain(i, "JAIL_941t")?;
            Ok(())
        })
        .target(SpellCharacter),
        "JAIL_941t" => Card::script(hit::<4, false>).target(SpellCharacter),
        "TIME_215" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 1);
            for x in g.minions(i).into_iter().chain(g.minions(1 - i)) {
                g.ability_damage(i, id, x, n);
            }
            g.deaths()?;
            g.gain(i, "TIME_218")?;
            Ok(())
        }),
        "TIME_605" => Card::play(Effect::CopySelf),
        "FIR_940" => Card::script(|g, Play { i, .. }| {
            let mut costs = Vec::with_capacity(g.p[i].hand.len());
            for &x in &g.p[i].hand {
                let cost = g.quoted_cost(i, x);
                if costs.contains(&cost) {
                    return Ok(());
                }
                costs.push(cost);
            }
            for &x in &g.p[i].hand {
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "TLC_366" => Card::default(),
        "CORE_EX1_043" | "EX1_043" => Card::script(|g, Play { i, id, .. }| {
            g.buff(id, 0, g.p[i].hand.len() as i32);
            Ok(())
        }),
        "EX1_193" | "CORE_EX1_193" => Card::play(Effect::CopyEnemyDeckCard),
        "JAIL_866" => Card::script(|g, Play { i, .. }| {
            let drawn = [g.tutor(i, None, false), g.tutor(i, None, false)];
            if g.p[i].max >= 10 {
                for x in drawn.into_iter().flatten() {
                    g.buff(x, 3, 3);
                }
            }
            Ok(())
        }),
        "BE_725" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                let e = &mut g.e[x];
                if e.f.kind == "minion" && e.f.combo {
                    e.atk = 6;
                    e.hp = 6;
                    e.max = 6;
                }
            }
            Ok(())
        }),
        "CATA_724" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 3);
            Ok(())
        })
        .on(Window::Death, Effect::UnlockOverload),
        "EDR_453" => Card::default().on(Window::End, Effect::ExcessAttack),
        "EDR_477" | "CORE_NEW1_022" | "CAP_800" => Card::default(),
        // The clock only applies to the original opening decks. Neither preset has it.
        "CS3_035" => Card::default(),
        "JAIL_421" => Card::default(),
        "TIME_103" => Card::default().on(Window::Death, Effect::DrawPlayed),
        "EDR_421" => Card::default().on(Window::Death, Effect::DamageGrowth),
        "TIME_043" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.set_stats(t, 8, 8);
                let e = &mut g.e[t];
                e.penalty = 0;
                e.cannot_hit_hero_turn = g.turn;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "CAP_804" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                if g.e[t].has(REBORN) {
                    g.copy_current(i, t, usize::MAX)?;
                } else {
                    g.e[t].flags |= REBORN;
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "CORE_GIL_623" | "GIL_623" => Card::script(|g, Play { i, id, .. }| {
            g.buff(id, 0, -(g.p[1 - i].hand.len() as i64));
            Ok(())
        }),
        "TLC_901" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 3);
            g.ability_damage(i, id, t, n);
            if g.e[t].typed() {
                for x in g.all() {
                    if x != t
                        && g.e[x].typed()
                        && (g.e[t]
                            .tribes()
                            .any(|tribe| tribe == "all" || g.e[x].tribe(tribe)))
                    {
                        g.ability_damage(i, id, x, n);
                    }
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "END_019" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].hero_hit_turn == g.turn {
                g.buff(id, 3, 3);
            }
            Ok(())
        }),
        "TLC_633" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 6);
            }
            Ok(())
        })
        .target(Target::EnemyTypedIfAny),
        "DINO_411" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.atk == 0);
            Ok(())
        }),
        "JAIL_456" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.len() >= 25 {
                g.draw(i);
            }
            Ok(())
        }),
        "JAIL_513" => Card::play(Effect::HealthPerHand),
        "END_010" => Card::script(
            |g,
             Play {
                 both, id, first, ..
             }| {
                for x in g.all() {
                    let e = &mut g.e[x];
                    if x == id || e.f.kind != "minion" {
                        continue;
                    }
                    let gain = if first || both { 1 - e.atk } else { 0 };
                    if first || both {
                        e.atk = 1;
                        e.penalty = 0;
                    }
                    if !first || both {
                        e.max = 1;
                        e.hp = 1;
                    }
                    if gain > 0 {
                        g.e[x].champion_gain(gain, 0);
                        g.stat_gain(x, gain, 0);
                    }
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "TIME_714" => Card::script(|g, Play { i, .. }| {
            for (x, order) in g.p[1 - i].played_entries.clone() {
                if g.e[x].order == order && g.p.iter().any(|p| p.board.contains(&x)) {
                    g.destroy_by(g.effect_source, x);
                }
            }
            Ok(())
        }),
        "TIME_429" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                let e = &mut g.e[x];
                if e.f.kind == "minion" {
                    let high = e.atk.max(e.hp);
                    e.gain_stats(high - e.atk, high - e.hp);
                }
            }
            Ok(())
        }),
        "TLC_821" => Card {
            attack_healed_enemy: true,
            ..Card::default()
        },
        "CORE_WW_329" => Card::play(Effect::BuffTaunts),
        "TIME_603" => Card::default().on(Window::Death, Effect::RandomDestroy),
        "CORE_EX1_619" | "EX1_619" => Card::script(|g, _| {
            for x in g.all() {
                g.e[x].hp = 1;
                g.e[x].max = 1;
            }
            Ok(())
        }),
        "TIME_447" => Card::script(|g, Play { i, id, t, .. }| {
            g.e[t].flags |= SHIELD;
            g.perform(i, id, Effect::BuffHand(0, 2), usize::MAX)
        })
        .target(SpellCharacter),
        "TIME_449" => Card::script(|g, Play { i, id, .. }| {
            g.e[g.p[i].hero].atk += 4;
            if !g.p[i].deck.iter().any(|&x| g.e[x].f.kind == "minion") {
                g.perform(i, id, Effect::BuffHand(4, 0), usize::MAX)?;
            }
            Ok(())
        }),
        "JAIL_377" => Card::script(|g, Play { i, .. }| {
            if g.draw(i).is_some_and(|x| g.cost(i, x) <= 2) {
                g.draw(i);
            }
            Ok(())
        }),
        "END_003" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Some("undead"), false);
            g.imbue(i)?;
            g.imbue(i)
        }),
        "TLC_522" => Card::script(|g, Play { i, .. }| {
            let casts = 1 + usize::from(g.p[i].played > 1);
            for _ in 0..casts {
                g.cast_stored(i, "EX1_129")?;
            }
            Ok(())
        })
        .on(Window::Death, Effect::CastNamed("EX1_129")),
        "CORE_RLK_087" => Card::script(|g, Play { i, .. }| {
            let mut targets = g.minions(1 - i);
            if let Some(max) = targets.iter().map(|&x| g.attack(1 - i, x)).max() {
                targets.retain(|&x| g.attack(1 - i, x) == max);
                targets.sort_unstable();
                let t = if targets.len() == 1 {
                    targets[0]
                } else {
                    targets[g.rng.below(targets.len())]
                };
                g.e[t].hp = 0;
            }
            Ok(())
        }),
        "EDR_255" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                let mut targets = g.characters(1 - i);
                targets.retain(|&x| g.e[x].hp > 0);
                if let Some(min) = targets.iter().map(|&x| g.e[x].hp).min() {
                    targets.retain(|&x| g.e[x].hp == min);
                    targets.sort_unstable();
                    let t = if targets.len() == 1 {
                        targets[0]
                    } else {
                        targets[g.rng.below(targets.len())]
                    };
                    g.ability_damage(i, id, t, g.spell(i, 5));
                    g.deaths()?;
                }
            }
            Ok(())
        }),
        "TIME_716" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].next_play_tax[0] += 1;
            Ok(())
        }),
        "TLC_439" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), false), usize::MAX)?;
            g.p[1 - i].next_play_tax[1] += 2;
            Ok(())
        }),
        "JAIL_441" => Card::script(|g, Play { i, t, id, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.e[g.p[i].power].used = 0;
            Ok(())
        })
        .target(Target::SpellMinion),
        "BE_228" | "CS2_203" | "CORE_SW_066" | "CFM_657" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                let owner = g.side(t);
                if g.silence_minion(t) {
                    g.observe(owner, |w, _| w == Window::FriendlyShieldLost);
                }
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable)
        .hand(if name == "CORE_SW_066" {
            HandAction::Trade
        } else {
            HandAction::None
        }),
        "JAIL_942" => Card {
            cannot_attack: true,
            ..Card::default()
        },
        "CATA_200" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.e[t] = Piece::new(&book().faces["GAME_005"]);
            }
            Ok(())
        })
        .target(Target::OtherHand),
        _ => economy::definition(name),
    }
}
