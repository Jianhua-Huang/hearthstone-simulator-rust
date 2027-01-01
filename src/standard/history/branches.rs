use super::*;
use reactions::GroupReward;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "DRG_311t" | "TRL_254t" | "ULD_135at" | "RLK_654t" | "SCH_612t" | "GDB_882t"
        | "FP1_019t" | "RLK_819t" | "EX1_158t" => Card::default(),
        "EX1_164" | "WON_014" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                let nourish = matches!(g.e[id].name(), "EX1_164" | "EX1_164a" | "EX1_164b");
                if first || both {
                    let p = &mut g.p[i];
                    if nourish {
                        p.filled_crystals(2);
                    } else {
                        p.max = (p.max + 1).min(p.mana_cap);
                    }
                }
                if !first || both {
                    g.draw_sequence(i, if nourish { 3 } else { 1 })?;
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "YOG_529" => Card::script(|g, Play { i, first, both, .. }| {
            let n = g.p[i].mana;
            g.consume_mana(i, n);
            if first || both {
                g.e[g.p[i].hero].turn_bonus += i64::from(n);
            }
            if !first || both {
                g.gain_armor(i, 2 * n);
            }
            Ok(())
        })
        .target(Target::Choose),
        "RLK_654" => Card::script(|g, Play { i, both, first, .. }| {
            if first || both {
                g.gain_armor(i, 12);
            }
            if !first || both {
                g.summon_then(i, "RLK_654t", 2, GroupReward::None);
            }
            Ok(())
        })
        .target(Target::Choose),
        "SCH_612" => Card::script(|g, Play { i, both, first, .. }| {
            if first || both {
                g.summon_then(i, "SCH_612t", 4, GroupReward::None);
            }
            if !first || both {
                g.summon_then(i, "SCH_612t", 4, GroupReward::Rush);
                g.reactions.push_back(Reaction::Overload(i, 2));
            }
            Ok(())
        })
        .target(Target::Choose),
        "EX1_155" => Card::script(|g, Play { t, first, both, .. }| {
            g.buff(
                t,
                if first || both { 4 } else { 0 },
                if !first || both { 4 } else { 0 },
            );
            if !first || both {
                g.e[t].flags |= TAUNT;
            }
            Ok(())
        })
        .target(Target::ChooseSpellMinion),
        "DRG_311" | "TRL_254" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 both,
                 first,
                 ..
             }| {
                let raptor = matches!(g.e[id].name(), "TRL_254" | "TRL_254a" | "TRL_254b");
                if !first || both {
                    let (token, n) = if raptor {
                        ("TRL_254t", 2)
                    } else {
                        ("DRG_311t", 1)
                    };
                    g.summon_then(i, token, n, GroupReward::None);
                }
                if (first || both) && t != 0 {
                    let (a, h) = if raptor { (2, 4) } else { (0, 2) };
                    g.reactions.push_back(Reaction::GrantTauntStats(
                        g.side(t),
                        t,
                        g.e[t].residence,
                        a,
                        h,
                    ));
                }
                Ok(())
            },
        )
        .target(Target::BuffOrSummon),
        "DAL_350" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 both,
                 first,
                 ..
             }| {
                if (first || both) && g.e[t].f.kind == "minion" {
                    g.ability_damage(i, id, t, g.spell(i, 2));
                    g.deaths()?;
                }
                if !first || both {
                    g.reactions.push_back(Reaction::HealTarget(
                        i,
                        id,
                        t,
                        g.e[t].residence,
                        5,
                        true,
                    ));
                }
                Ok(())
            },
        )
        .target(Target::HitOrHeal),
        "ULD_135" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 both,
                 first,
                 ..
             }| {
                if first || both {
                    g.summon_then(i, "ULD_135at", 1, GroupReward::None);
                }
                if !first || both {
                    g.reactions.push_back(Reaction::HealTarget(
                        i,
                        id,
                        t,
                        g.e[t].residence,
                        12,
                        true,
                    ));
                }
                Ok(())
            },
        )
        .target(Target::SummonOrHeal),
        "NEW1_007" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 both,
                 first,
                 ..
             }| {
                if (first || both) && t != 0 {
                    g.ability_damage(i, id, t, g.spell(i, 5));
                    g.deaths()?;
                }
                if !first || both {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, EnemyMinionWave(2)));
                }
                Ok(())
            },
        )
        .target(Target::HitOrWave),
        "GDB_851" => Card::script(|g, play| {
            let Play {
                i, t, first, both, ..
            } = play;
            let entry = g.e[t].residence;
            if first || both {
                super::packets::sampled(g, play)?;
                g.deaths()?;
            }
            if (!first || both) && t != 0 {
                g.reactions
                    .push_back(Reaction::SleepTarget(1 - i, t, entry));
            }
            Ok(())
        })
        .target(Target::WaveOrSleep),
        "DAL_351" | "DAL_351ts" => Card::play(BuffAllied(1)),
        "UNG_057" => Card::play(GivePair("UNG_057t1", false)),
        "UNG_057t1" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "RLK_819" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell_base(i, id, 1).clamp(0, 7);
            if n > 0 {
                g.summon_then(i, "RLK_819t", n as u8, GroupReward::None);
            }
            Ok(())
        }),
        "ICC_054" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "ICC_832t4", 1, GroupReward::Plague);
            Ok(())
        }),
        "GDB_882" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "GDB_882t", 3, GroupReward::FullBoardBuff);
            Ok(())
        }),
        "EX1_158" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.e[x]
                    .extra_mut()
                    .granted_rattles
                    .push(SummonAtSource("EX1_158t"));
            }
            Ok(())
        }),
        "FP1_019" => Card::script(|g, Play { i, id, .. }| {
            let sides = [i, 1 - i].map(|owner| (owner, g.minions(owner)));
            for (_, group) in &sides {
                for &x in group {
                    g.destroy_by(id, x);
                }
            }
            g.deaths()?;
            for (owner, group) in sides {
                for _ in group {
                    g.reactions
                        .push_back(Reaction::Reincarnate(i, owner, "FP1_019t"));
                }
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
