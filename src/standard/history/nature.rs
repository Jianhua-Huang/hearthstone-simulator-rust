//! Older Nature spells and the printed bodies they create.
use super::*;

fn growth(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.p[i].max >= g.p[i].mana_cap {
        g.gain(i, "CS2_013t")?;
    } else {
        let n = if g.e[id].name() == "BT_130" { 2 } else { 1 };
        g.p[i].max = (g.p[i].max + n).min(g.p[i].mana_cap);
    }
    Ok(())
}

fn summon_overloaded(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    // The historical printing of Voltaic Burst overloads before summoning.
    let (debt, token, count) = match g.e[id].name() {
        "BOT_451" => (1, "BOT_102t", 2),
        "EX1_248" => (1, "EX1_tk11", 2),
        "TID_005" => (1, "TID_005t", 2),
        "YOD_041" => (3, "YOD_041t", 3),
        "TTN_722" => (1, "TTN_833t", 1),
        _ => return Err(5),
    };
    g.overload(i, debt);
    if token == "TTN_833t" {
        g.e[g.p[i].hero].turn_bonus += 3;
    }
    g.summon_then(i, token, count, reactions::GroupReward::None);
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Target::{SpellCharacter, SpellMinion};
    Some(match name {
        "WON_306" | "GVG_073" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 3);
            let packets = [t, g.p[1 - i].hero].map(|x| g.deal_from(i, id, x, n));
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, packets);
            }
            Ok(())
        })
        .target(SpellMinion),
        "BAR_533t" | "EX1_tk9" | "GIL_663t" | "REV_336t2" | "GIL_553t" | "TID_005t"
        | "TTN_833t" | "YOD_041t" | "WW_090t" => Card::default(),
        "CS2_013t" => Card::play(Draw(1)),
        "BOT_054" => Card::script(|g, Play { i, .. }| {
            for seat in [i, 1 - i] {
                g.p[seat].filled_crystals(2);
            }
            Ok(())
        }),
        "BT_130" | "CS2_013" => Card::script(growth),
        "SCH_427" => Card::script(|g, Play { i, .. }| {
            g.p[i].refresh_mana(2);
            g.overload(i, 2);
            Ok(())
        }),
        "CS2_007" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 8);
            Ok(())
        })
        .target(SpellCharacter),
        "LOOT_047" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 0, 3);
            g.gain_armor(i, 3);
            Ok(())
        })
        .target(SpellMinion),
        "UNG_108" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 1, 1);
            g.gain_armor(i, g.e[t].atk.max(0).try_into().map_err(|_| 5)?);
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "TOY_805" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.kind == "minion" {
                    g.e[x].atk -= 1;
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "EX1_161" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, OpponentDraw(2)));
            Ok(())
        })
        .target(SpellMinion),
        "BAR_533" => Card::play(SummonMany("BAR_533t", 2)),
        "BOT_420" => Card::play(SummonMany("EX1_tk9", 2)),
        "EX1_571" => Card::play(SummonMany("EX1_tk9", 3)),
        "GIL_553" => Card::script(|g, Play { i, .. }| {
            if g.p[i].hand.is_empty() {
                return Ok(());
            }
            g.summon_then(
                i,
                "GIL_553t",
                g.p[i].hand.len() as u8,
                reactions::GroupReward::None,
            );
            Ok(())
        }),
        "GIL_663" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(i, "GIL_663t")?;
            }
            Ok(())
        }),
        "YOP_026" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "DMF_061t2", 2, reactions::GroupReward::ArborUp);
            Ok(())
        }),
        "REV_307" | "TOY_508" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            let (token, n) = if g.e[id].name() == "REV_307" {
                ("REV_336t2", 1)
            } else {
                ("hexfrog", 2)
            };
            g.summon_then(i, token, n, reactions::GroupReward::None);
            Ok(())
        })
        .target(SpellCharacter),
        "BOT_451" | "EX1_248" | "TID_005" | "YOD_041" | "TTN_722" => {
            Card::script(summon_overloaded)
        }
        "WW_090" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, AllSpellDamage(6), usize::MAX)?;
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Summon("WW_090t")));
            Ok(())
        }),
        "ULD_171" => Card::play(TotemAttack),
        "DRG_215" | "TSC_923" | "SW_437" => Card::script(|g, Play { i, id, .. }| {
            let c = g.rule_name(id);
            if c == "DRG_215" {
                g.overload(i, 1);
            }
            for x in g.minions(i) {
                match c {
                    "DRG_215" => g.buff(x, 1, 1),
                    "TSC_923" => g.e[x].spell_bonus += 1,
                    "SW_437" => g.e[x].extra_mut().granted_rattles.push(Draw(1)),
                    _ => (),
                }
            }
            Ok(())
        }),
        "CS2_039" => Card::script(|g, Play { t, .. }| {
            g.e[t].flags |= WIND;
            Ok(())
        })
        .target(SpellMinion),
        "CS2_041" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, g.e[t].max);
            if g.e[t].hp > 0 {
                g.e[t].flags |= TAUNT;
            }
            Ok(())
        })
        .target(SpellMinion),
        "CS2_045" => Card::script(|g, Play { t, .. }| {
            g.e[t].turn_bonus += 3;
            Ok(())
        })
        .target(Target::FriendlySpellCharacter),
        "OG_023" => Card::script(|g, Play { i, t, .. }| {
            let n = g
                .minions(i)
                .into_iter()
                .filter(|&x| g.e[x].tribe("totem"))
                .count() as i32;
            if n > 0 {
                g.buff(t, n, n);
            }
            Ok(())
        })
        .target(SpellMinion),
        "EX1_245" => Card::script(|g, Play { i, id, t, .. }| {
            let owner = g.side(t);
            if g.silence_minion(t) {
                g.observe(owner, |w, _| w == Window::FriendlyShieldLost);
            }
            g.ability_damage(i, id, t, g.spell(i, 1));
            Ok(())
        })
        .target(SpellMinion),
        "GIL_600" | "OG_206" => Card::script(|g, Play { i, id, t, .. }| {
            g.overload(i, 1);
            let n = if g.e[id].name() == "GIL_600" { 2 } else { 4 };
            g.ability_damage(i, id, t, g.spell(i, n));
            Ok(())
        })
        .target(SpellMinion),
        "DMF_702" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, HeroAttack(3)));
            Ok(())
        })
        .target(SpellMinion),
        "SCH_535" => Card::play(AllSpellDamage(3)),
        "BOT_246" => Card::script(|g, Play { i, id, .. }| {
            g.overload(i, 2);
            g.perform(i, id, AllSpellDamage(1), usize::MAX)
        }),
        "ULD_181" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, AllSpellDamage(5), usize::MAX)?;
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, AllSpellDamage(2)));
            Ok(())
        }),
        "YOP_023" => Card::script(|g, Play { i, id, .. }| {
            let twice = g.p[i].owed > 0 || g.p[i].locked > 0;
            g.perform(i, id, EnemyDamage(g.spell(i, 1), false), usize::MAX)?;
            if twice {
                g.deaths()?;
                g.reactions
                    .push_back(Reaction::Effect(i, id, EnemyDamage(g.spell(i, 1), false)));
            }
            Ok(())
        }),
        "TID_001" => Card::script(|g, Play { i, id, t, .. }| {
            let entry = g.e[t].residence;
            g.ability_damage(i, id, t, g.spell(i, 1));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::RepeatSpellHit(i, id, t, entry, 1));
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "DRG_219" => Card::script(|g, Play { i, id, t, .. }| {
            let mut targets = vec![t];
            if g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
            {
                let board = &g.p[g.side(t)].board;
                let pos = board.iter().position(|&x| x == t).ok_or(5)?;
                targets.extend(board.iter().enumerate().filter_map(|(k, &x)| {
                    (k.abs_diff(pos) == 1
                        && g.e[x].f.kind == "minion"
                        && g.e[x].dormant == 0
                        && g.e[x].hp > 0)
                        .then_some(x)
                }));
            }
            let n = g.spell(i, 4);
            let mut dealt = [0; 3];
            for (k, x) in targets.into_iter().enumerate() {
                dealt[k] = g.deal_from(i, id, x, n);
            }
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, dealt);
            }
            Ok(())
        })
        .target(SpellMinion),
        "UNG_927" => Card::script(|g, Play { i, .. }| {
            let wounded: Vec<_> = g
                .minions(i)
                .into_iter()
                .filter(|&x| g.e[x].hp < g.e[x].max)
                .map(|x| (x, g.e[x].residence))
                .collect();
            for (x, entry) in wounded {
                if g.living(i, x) && g.e[x].residence == entry {
                    g.copy_current(i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "CFM_707" | "WON_082" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            g.reactions.push_back(Reaction::Effect(i, id, JadeGolem));
            Ok(())
        })
        .target(SpellCharacter),
        "CFM_713" => Card::script(|g, Play { i, .. }| {
            g.jade_golem(i, false)?;
            g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            Ok(())
        }),
        _ => return Option::None,
    })
}
