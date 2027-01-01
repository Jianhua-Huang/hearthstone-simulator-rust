//! Printed Choose One effects. Target selection is shared by manual plays
//! and automatic casts. A combined play keeps the original printed order.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use reactions::GroupReward;
    Some(match name {
        "GDB_854" => Card::script(uluu::play),
        "GVG_030" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                if g.living(i, id) {
                    g.buff(id, i32::from(first || both), i32::from(!first || both));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "AV_295" => Card::script(|g, Play { both, i, first, .. }| {
            if first || both {
                g.tutor_extreme(i, Some(false), |_| true);
            }
            if !first || both {
                g.tutor_extreme(i, Some(true), |_| true);
            }
            Ok(())
        })
        .target(Target::Choose),
        "DMF_061t2" => Card::default(),
        "DMF_061" | "DMF_061t" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                let both = both || g.rule_name(id) == "DMF_061t";
                if !first || both {
                    g.summon_then(i, "DMF_061t2", 1, GroupReward::None);
                }
                if first || both {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Draw(1)));
                }
                Ok(())
            },
        )
        .target(if name == "DMF_061" {
            Target::Choose
        } else {
            Target::None
        }),
        "TOY_801" | "TOY_801t" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                if (!first || both) && g.living(i, id) {
                    g.e[id].spell_bonus += 1;
                }
                if first || both {
                    g.tutor_matching(i, false, |e| e.f.kind == "spell");
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "TTN_940" => Card::script(
            |g,
             Play {
                 both, id, i, first, ..
             }| {
                if first || both {
                    for x in g.p[i].hand.clone() {
                        g.copy_to_hand(i, x)?;
                    }
                }
                if !first || both {
                    for x in g.minions(i) {
                        if x != id {
                            g.copy_current(i, x, usize::MAX)?;
                        }
                    }
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "GVG_041" => Card::script(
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
                    g.perform(i, id, Effect::SummonMany("CS2_231", 5), usize::MAX)?;
                }
                if (!first || both) && t != 0 {
                    g.buff(t, 5, 5);
                    g.e[t].flags |= TAUNT;
                }
                Ok(())
            },
        )
        .target(Target::SummonOrBuff),
        "CORE_EX1_154" | "EX1_154" => Card::script(
            |g,
             Play {
                 both,
                 i,
                 id,
                 t,
                 first,
                 ..
             }| {
                let base = if both {
                    4
                } else if first {
                    3
                } else {
                    1
                };
                g.ability_damage(i, id, t, g.spell(i, base));
                g.deaths()?;
                if !first || both {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Draw(1)));
                }
                Ok(())
            },
        )
        .target(Target::ChooseSpellMinion),
        "CORE_OG_047" | "OG_047" => Card::script(|g, Play { both, i, first, .. }| {
            if first || both {
                g.e[g.p[i].hero].turn_bonus += 4;
            }
            if !first || both {
                g.gain_armor(i, 8);
            }
            Ok(())
        })
        .target(Target::Choose),
        "CORE_ONY_018" | "ONY_018" => Card::script(
            |g,
             Play {
                 both,
                 id,
                 i,
                 t,
                 first,
                 ..
             }| {
                if first || both {
                    g.heal_from(i, id, g.p[i].hero, 8);
                }
                if !first || both {
                    g.ability_damage(i, id, t, 4);
                }
                Ok(())
            },
        )
        .target(Target::HealOrCharacter),
        "EDR_257" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                if g.living(i, id) {
                    if first || both {
                        g.buff(id, 3, 0);
                        g.e[id].flags |= SHIELD;
                    }
                    if !first || both {
                        g.buff(id, 0, 3);
                        g.e[id].flags |= DRAIN;
                    }
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "CORE_TSC_650" | "TSC_650" => Card::script(|g, Play { both, i, first, .. }| {
            if first || both {
                g.summon_then(i, "TSC_650t", 1, GroupReward::None);
            }
            if !first || both {
                g.summon_then(i, "TSC_650t4", 6, GroupReward::None);
            }
            Ok(())
        })
        .target(Target::Choose),
        "EDR_263" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                if first || both {
                    g.ability_damage(i, id, g.p[1 - i].hero, g.spell(i, 4));
                    g.deaths()?;
                }
                if !first || both {
                    g.summon_then(i, "EDR_850pe", 2, GroupReward::None);
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "EDR_490" => Card::script(
            |g,
             Play {
                 both, i, t, first, ..
             }| {
                if first || both {
                    g.summon_then(i, "EDR_490t", 2, GroupReward::None);
                }
                if (!first || both) && g.living(1 - i, t) {
                    g.reactions
                        .push_back(Reaction::DestroyCaptured(1 - i, t, g.e[t].residence));
                }
                Ok(())
            },
        )
        .target(Target::SummonOrDestroy),
        "EDR_570" => Card::script(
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
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::AllSpellDamage(1)));
                }
                if (!first || both) && t != 0 {
                    g.reactions.push_back(Reaction::BuffCaptured(
                        g.side(t),
                        t,
                        g.e[t].residence,
                        2,
                        2,
                    ));
                }
                Ok(())
            },
        )
        .target(Target::DamageOrBuff),
        "Core_LOE_115" | "LOE_115" | "EDR_872" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                let [a, b] = if !matches!(g.e[id].name(), "EDR_872" | "EDR_872A" | "EDR_872B") {
                    [
                        Effect::ClassDiscover("LOE_115a"),
                        Effect::ClassDiscover("LOE_115b"),
                    ]
                } else {
                    [Effect::Discover("EDR_872A"), Effect::Discover("EDR_872B")]
                };
                for (selected, effect) in [(first || both, a), (!first || both, b)] {
                    if !selected {
                        continue;
                    }
                    if g.auto_source == Some((id, i)) {
                        // Resolve this spell's offer before the enclosing replay
                        // advances to the next cost group.
                        g.perform(i, id, effect, usize::MAX)?;
                        g.resolve_automatic_choices(i, id)?;
                    } else {
                        g.reactions.push_back(Reaction::Effect(i, id, effect));
                    }
                }
                Ok(())
            },
        )
        .target(if name == "EDR_872" {
            Target::ChooseUpper
        } else {
            Target::Choose
        }),
        "TSC_650t" | "TSC_650t4" | "EDR_850pe" => Card::default(),
        "EDR_490t" => Card {
            cannot_attack: true,
            ..Card::default()
        },
        _ => return None,
    })
}
