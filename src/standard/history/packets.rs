use super::*;

pub(super) fn sampled(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let fork = g.e[id].name() == "EX1_251";
    let (mut pool, count, base) = if fork || matches!(g.e[id].name(), "GDB_851" | "GDB_851a") {
        (g.minions(1 - i), 2, 2)
    } else {
        (g.characters(1 - i), 3, 1)
    };
    pool.retain(|&x| g.e[x].hp > 0);
    pool.sort_unstable();
    if pool.len() > count {
        pool = g.sample(&pool, count);
    }
    let n = g.spell(i, base);
    let damage: Vec<_> = pool.into_iter().map(|x| g.deal_from(i, id, x, n)).collect();
    if g.board_flags(i, id) & DRAIN != 0 {
        g.drain_group(i, id, damage);
    }
    if fork {
        g.deaths()?;
        g.reactions.push_back(Reaction::Overload(i, 2));
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Target::{SpellCharacter, SpellMinion};
    Some(match name {
        "DRG_006" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 3);
            let held = g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon"));
            let hit = g.deal_from(i, id, t, n);
            let face = if held {
                g.deal_from(i, id, g.p[1 - i].hero, n)
            } else {
                0
            };
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, [hit, face]);
            }
            Ok(())
        })
        .target(SpellMinion),
        "ICC_049" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            if g.e[t].hp > 0 {
                g.e[t].flags |= POISON;
            }
            Ok(())
        })
        .target(SpellMinion),
        "GVG_038" => Card::script(|g, Play { i, id, t, .. }| {
            let base = 3 + g.rng.below(4) as i32;
            g.ability_damage(i, id, t, g.spell(i, base));
            g.deaths()?;
            g.reactions.push_back(Reaction::Overload(i, 1));
            Ok(())
        })
        .target(SpellCharacter),
        "RLK_818" | "EX1_251" => Card::script(sampled),
        "AT_051" => Card::script(|g, Play { i, id, .. }| {
            let mut pool = g.all();
            pool.sort_unstable();
            for x in pool {
                g.reactions
                    .push_back(Reaction::RollSpellHit(i, id, x, g.e[x].order));
            }
            g.reactions.push_back(Reaction::Overload(i, 2));
            Ok(())
        }),
        "DEEP_010" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, AllSpellDamage(1)));
            }
            Ok(())
        }),
        "TID_075" => Card::play(DecreasingShot(0)),
        "ETC_356" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 6));
            Ok(())
        })
        .target(SpellMinion),
        "TTN_831" => Card::play(EnemySpellWave(3)),
        "DMF_058" => Card::script(|g, Play { i, .. }| {
            g.p[i].repeat_any = true;
            Ok(())
        }),
        "DMF_057" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.add_price(i, Price::NextSpell(2));
            Ok(())
        })
        .target(SpellMinion),
        "TOY_800" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.deal_from(i, id, t, g.spell(i, 2));
            g.lifesteal(i, id, n);
            if n > 0 {
                g.add_price(i, Price::NextCardThisTurn(n.try_into().map_err(|_| 5)?));
            }
            Ok(())
        })
        .target(SpellCharacter),
        "RLK_804" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.deal_from(i, id, t, g.spell(i, 2));
            g.lifesteal(i, id, n);
            if g.p[i].max >= 6 {
                g.draw_sequence(i, n)?;
            }
            Ok(())
        })
        .target(SpellMinion),
        "YOG_082" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.p[i].moonlight += 2;
            Ok(())
        })
        .target(SpellCharacter),
        "WW_823" => Card::script(|g, Play { i, id, t, .. }| {
            g.heal_spell(i, t, 7);
            if g.e[id].hand_entry_turn == g.turn {
                g.p[i].refresh_mana(2);
            }
            Ok(())
        })
        .target(SpellCharacter),
        "VAC_508" => Card::script(|g, Play { i, .. }| {
            g.p[i].next_mana += 2;
            Ok(())
        }),
        "DRG_314" => Card::play(Draw(2)),
        "DRG_315" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                let e = &mut g.e[x];
                if e.f.kind == "minion" {
                    if e.local_cost() < 10 {
                        e.discount -= 1;
                    }
                    e.gain_stats(2, 2);
                }
            }
            Ok(())
        }),
        "BAR_549" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 2, 2);
            if g.board_flags(g.side(t), t) & TAUNT != 0 {
                g.gain(i, g.e[t].name())?;
            }
            Ok(())
        })
        .target(SpellMinion),
        "BT_132" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 1, 3);
            g.e[t].flags |= TAUNT;
            Ok(())
        })
        .target(SpellMinion),
        "BT_129" => Card::script(|g, Play { i, t, .. }| {
            g.copy_group(i, t, usize::MAX, |g, x| g.e[x].flags |= TAUNT)
        })
        .target(Target::FriendlySpellMinion),
        "BT_101" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.e[x].extra_mut().granted_rattles.push(ResummonBase);
            }
            Ok(())
        }),
        "FP1_025" | "WON_335" => Card::script(|g, Play { i, id, t, .. }| {
            let owner = g.side(t);
            let name = g.e[t].name();
            g.destroy_by(id, t);
            g.deaths()?;
            g.reactions.push_back(Reaction::Reincarnate(i, owner, name));
            Ok(())
        })
        .target(Target::NonLegendaryMinion { friendly: false }),
        "GVG_031" => Card::script(|g, Play { i, t, .. }| {
            g.shuffle_minion_into(i, t, 1 - i);
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "DAL_432" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 4);
            Ok(())
        })
        .target(SpellCharacter),
        _ => return Option::None,
    })
}
