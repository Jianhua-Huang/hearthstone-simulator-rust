use super::combat::strike;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let dragon = |body| Card::play(body).when(Condition::Dragon);
    Some(match name {
        "AT_017" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.buff(id, 1, 0);
                g.e[id].flags |= TAUNT;
            }
            Ok(())
        })
        .when(Condition::Dragon),
        "BRM_034" | "WON_329" => Card::script(strike::<5>)
            .when(Condition::Dragon)
            .target(Target::DragonCharacter),
        "RLK_915" => Card::script(strike::<3>)
            .when(Condition::Dragon)
            .target(Target::DragonCharacter),
        "TRL_569" => Card::script(strike::<7>)
            .when(Condition::Dragon)
            .target(Target::DragonEnemy),
        "KAR_033" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(1 - i, t) && g.attack(1 - i, t) <= 3 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .when(Condition::Dragon)
        .target(Target::DragonSmallEnemy),
        "YOD_036" => dragon(RandomDestroy),
        "ONY_001" => dragon(SummonMany("ONY_001t", 2)),
        "DRG_201" => dragon(FriendlyFirstOtherCharactersDamage(3)),
        "DRG_304" => Card::default().on(Death, DragonWave),
        "LOOT_410" => dragon(FriendlyFirstOthersDamage(3)),
        "ONY_026" => Card::script(|g, Play { i, id, .. }| {
            if ["holy", "shadow"].into_iter().all(|school| {
                g.p[i].hand.iter().any(|&x| {
                    let f = g.e[x].f;
                    f.kind == "spell" && f.school == school
                })
            }) {
                g.perform(i, id, FriendlyFirstOthersDamage(3), usize::MAX)?;
            }
            Ok(())
        }),
        "BRM_018" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextDragon);
            Ok(())
        }),
        "WON_140" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "minion" && g.e[x].tribe("dragon") {
                    g.e[x].gain_stats(1, 1);
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "LEG_CS3_031" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                if g.side(t) == i {
                    g.heal(i, t, 8);
                } else {
                    g.ability_damage(i, id, t, 8);
                }
            }
            Ok(())
        })
        .target(Target::Character),
        "BT_495" => Card::script(strike::<4>).target(Target::AfterHeroAttack),
        "DRG_223" => Card::script(strike::<5>).target(Target::WhileOverloaded),
        "WW_434" => Card::script(strike::<6>)
            .target(Target::QuickdrawCharacter)
            .hand(HandAction::Trade),
        "BT_720" => Card::script(|g, Play { id, .. }| {
            g.e[id].turn_bonus += 4;
            Ok(())
        }),
        "BT_249" => Card::default().on(Death, AttackAsArmor),
        "BT_114" => Card::play(OthersDamage(2)).when(Condition::SpellLastTurn),
        "BT_110" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 8));
            Ok(())
        })
        .target(Target::SpellMinion),
        "WON_316" => Card::play(BuffSelf(4, 0)).when(Condition::Combo),
        "WON_137" => Card::play(BuffRandomHand(5, 5)),
        "WON_328" => Card::default().on(ManualPower, BuffOthers),
        "UNG_801" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i).into_iter().filter(|&x| x != id).count() >= 2 {
                g.e[id].flags |= TAUNT;
            }
            Ok(())
        }),
        "DED_007" => Card::script(|g, Play { i, id, .. }| {
            let beasts = g
                .minions(i)
                .iter()
                .filter(|&&x| g.e[x].tribe("beast"))
                .count();
            for _ in 0..=beasts {
                g.reactions
                    .push_back(Reaction::Effect(i, id, RandomEnemy(2)));
            }
            Ok(())
        }),
        "SCH_273" => Card::default().on(End, SpellPowerWave),
        "DEEP_004" => Card::default(), // accepted casts while held
        "WON_339" | "CFM_756" => Card {
            aura: Aura::DamageArmor,
            ..Card::default()
        },
        "WORK_019" => Card::default().on(Damaged, Gain("GAME_005")),
        "ULD_703" => Card::default().on(End, Obelisk),
        _ => return Option::None,
    })
}
