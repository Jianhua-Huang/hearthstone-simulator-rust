use super::*;
use reactions::GroupReward;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "OG_202c" | "EX1_573t" | "TTN_950t2" | "DEEP_027t" | "DED_001at" | "DED_001bt"
        | "DED_001c" | "AT_042t" | "AT_042t2" | "OG_044c" | "EX1_165t1" | "EX1_165t2"
        | "OG_044a" | "ICC_051t" | "ICC_051t2" | "ICC_051t3" | "UNG_101t" | "UNG_101t2"
        | "UNG_101t3" | "TRL_343at2" | "TRL_343bt2" | "TRL_343ct2" | "TRL_343dt2"
        | "TRL_343et1" => Card::default(),
        "TRL_343" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 both,
                 arg,
                 pos,
                 ..
             }| {
                if !g.living(i, id) {
                    return Ok(());
                }
                let form = if both {
                    "TRL_343et1"
                } else {
                    let k = (0..4)
                        .find(|&k| Target::FourForms.option("TRL_343", k, pos as i32) == arg)
                        .ok_or(5)?;
                    ["TRL_343at2", "TRL_343bt2", "TRL_343ct2", "TRL_343dt2"][k]
                };
                g.transform_into(id, form)
            },
        )
        .target(Target::FourForms),
        "OG_202" | "WON_302" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.summon_then(i, "OG_202c", 1, GroupReward::None);
            }
            if !first || both {
                g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            }
            Ok(())
        })
        .target(Target::Choose),
        "GVG_032" => Card::script(|g, Play { i, first, both, .. }| {
            for seat in [i, 1 - i] {
                if first || both {
                    g.p[seat].filled_crystals(1);
                }
                if !first || both {
                    g.reactions.push_back(Reaction::DrawMore(seat, 1));
                }
            }
            Ok(())
        })
        .target(Target::Choose),
        "EX1_178" => Card::script(
            |g,
             Play {
                 id, first, both, ..
             }| {
                if first || both {
                    g.buff(id, 5, 0);
                }
                if !first || both {
                    g.buff(id, 0, 5);
                    g.e[id].flags |= TAUNT;
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "JAM_026" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.e[g.p[i].power].used = 0;
            }
            if !first || both {
                g.add_price(i, Price::FreePower);
            }
            Ok(())
        })
        .target(Target::Choose),
        "JAM_027" => Card::script(|g, Play { t, first, both, .. }| {
            if t != 0 {
                if first || both {
                    g.buff(t, 2, 0);
                    g.e[t].flags |= RUSH;
                }
                if !first || both {
                    g.buff(t, 0, 2);
                    g.e[t].flags |= DRAIN;
                }
            }
            Ok(())
        })
        .target(Target::ChooseFriendly),
        "NEW1_008" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 first,
                 both,
                 ..
             }| {
                if first || both {
                    g.draw_sequence(i, 2)?;
                }
                if (!first || both) && t != 0 {
                    g.reactions.push_back(Reaction::HealTarget(
                        i,
                        id,
                        t,
                        g.e[t].residence,
                        7,
                        false,
                    ));
                }
                Ok(())
            },
        )
        .target(Target::HealOrCharacter),
        "EX1_166" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 first,
                 both,
                 ..
             }| {
                if t != 0 {
                    if !first || both {
                        g.silence_minion(t);
                    }
                    if first || both {
                        g.ability_damage(i, id, t, 2);
                    }
                }
                Ok(())
            },
        )
        .target(Target::HitOrSilence),
        "TTN_926" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                if first || both {
                    g.summon_then(i, "TTN_950t2", 3, GroupReward::None);
                }
                if !first || both {
                    g.reactions.push_back(Reaction::Effect(i, id, GrowTreants));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "BOT_422" | "EX1_573" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                let cenarius = g.e[id].name() == "EX1_573";
                if !first || both {
                    if cenarius {
                        let pos = g.p[i]
                            .board
                            .iter()
                            .position(|&x| x == id)
                            .unwrap_or(usize::MAX);
                        for k in [pos.saturating_add(1), pos] {
                            g.spawn_by_card(i, i, "EX1_573t", k)?;
                        }
                    } else {
                        g.summon_then(i, "GIL_663t", 2, GroupReward::None);
                    }
                }
                if first || both {
                    let reward = if cenarius {
                        BuffOtherAllies(2)
                    } else {
                        BuffOthers
                    };
                    g.reactions.push_back(Reaction::Effect(i, id, reward));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "DEEP_027" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                if first || both {
                    for _ in 0..2 {
                        g.reactions
                            .push_back(Reaction::Effect(i, id, DiscardRandom));
                    }
                }
                if !first || both {
                    g.reactions.push_back(Reaction::Effect(i, id, LoseCrystal));
                }
                Ok(())
            },
        )
        .target(Target::Choose)
        .hand(HandAction::Forge("DEEP_027t")),
        "GVG_014" | "TOY_896" | "TOY_894" | "OG_102" => {
            Card::script(exchange).target(if name == "OG_102" {
                Target::FriendlyIfAny
            } else {
                Target::AnyMinionIfAvailable
            })
        }
        "LOOT_529" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if x != id {
                    g.perform(g.side(x), x, SwapStats, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "VAC_423" => Card::script(|g, Play { i, .. }| {
            if let Some(&x) = g.p[i].deck.first() {
                g.e[x].set_cost(0);
            }
            Ok(())
        }),
        "ULD_435" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "spell" {
                    g.e[x].set_cost(5);
                }
            }
            Ok(())
        }),
        "GDB_863" => Card::script(|g, Play { i, id, .. }| {
            let mut spells: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            if !spells.is_empty() {
                spells.sort_unstable();
                let x = spells[g.rng.below(spells.len())];
                let cost = g.e[id].local_cost();
                g.e[x].set_cost(cost);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

fn exchange(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t == 0 || !g.living(i, id) || !g.living(g.side(t), t) {
        return Ok(());
    }
    let health = g.rule_name(id) != "TOY_894";
    let attack = g.rule_name(id) != "GVG_014";
    let (a, b) = (g.attack(i, id), g.attack(g.side(t), t));
    let (h, k) = (g.e[id].hp, g.e[t].hp);
    for (x, n, m) in [(id, b, k), (t, a, h)] {
        let e = &mut g.e[x];
        let old = (e.atk, e.max);
        if health {
            e.hp = m;
            e.max = m;
        }
        if attack {
            e.atk = n;
            e.penalty = 0;
        }
        let gains = (e.atk - old.0, e.max - old.1);
        e.champion_gain(gains.0, gains.1);
        g.stat_gain(x, gains.0, gains.1);
    }
    Ok(())
}
