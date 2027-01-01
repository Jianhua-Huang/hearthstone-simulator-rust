use super::*;
use draws::{Group, Reward};

impl Piece {
    pub(in crate::standard) fn advance_spellstone(&mut self, n: i32, next: Name) {
        let goal = if matches!(self.name(), "LOOT_080" | "LOOT_080t2") {
            1
        } else {
            3
        };
        self.progress += n;
        if self.progress >= goal {
            let last = matches!(next, "LOOT_051t2" | "LOOT_064t2" | "LOOT_080t3");
            self.upgrade_hand(next, if last { goal } else { 0 });
            self.fixed = None;
            self.discount = 0;
            self.cost_lock = None;
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Target::{SpellCharacter, SpellMinion};
    Some(match name {
        "WORK_024t" | "REV_336t3" | "ETC_387bt" | "ETC_387ct" => Card::default(),
        "REV_019" => Card::play(Draw(1)),
        "REV_019t" | "NX2_011" | "NX2_011t" => Card::play(Draw(3)),
        "REV_336" => Card::play(SummonMany("REV_336t2", 2)),
        "REV_336t4" => Card::play(SummonMany("REV_336t3", 2)),
        "WORK_024" => Card::play(GivePair("WORK_024t", false)),
        "WORK_050" | "WORK_050t" => Card::script(|g, Play { i, id, .. }| {
            Group::start(g, i, id, 2, Reward::Brochure(g.e[id].name() == "WORK_050"))
        }),
        "TTN_951" | "TTN_951t" => Card {
            hand: if name == "TTN_951" {
                HandAction::Forge("TTN_951t")
            } else {
                HandAction::default()
            },
            ..Card::script(|g, Play { i, id, .. }| {
                Group::start(
                    g,
                    i,
                    id,
                    1,
                    Reward::ChooseBoth(g.e[id].name() == "TTN_951t"),
                )
            })
        },
        "TTN_930" | "TTN_930t" => Card::script(|g, Play { i, id, .. }| {
            let draws = if g.e[id].name() == "TTN_930" { 1 } else { 2 };
            g.draw_sequence(i, draws)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Armor(5 * draws as i32)));
            Ok(())
        }),
        "DAL_009" => Card::script(|g, Play { i, id, .. }| {
            g.perform(
                i,
                id,
                AllSpellDamage(1 + g.e[id].extra().held_upgrades),
                usize::MAX,
            )
        }),
        "TSC_651" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 4));
            if g.e[id].progress > 0 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, HeroAttack(4)));
            }
            Ok(())
        })
        .target(SpellMinion),
        "LOOT_051" | "LOOT_051t1" | "LOOT_051t2" => Card::script(|g, Play { i, id, t, .. }| {
            let base = match g.e[id].name() {
                "LOOT_051" => 2,
                "LOOT_051t1" => 4,
                _ => 6,
            };
            g.ability_damage(i, id, t, g.spell(i, base));
            Ok(())
        })
        .target(SpellMinion),
        "LOOT_064" | "LOOT_064t1" | "LOOT_064t2" => Card::script(|g, Play { i, id, t, .. }| {
            let n = match g.e[id].name() {
                "LOOT_064" => 1,
                "LOOT_064t1" => 2,
                _ => 3,
            };
            for _ in 0..n {
                g.reactions
                    .push_back(Reaction::CopyPlayed(i, t, g.e[t].order));
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "BAR_536" | "BAR_536t" | "BAR_536t2" => Card::script(|g, Play { i, id, .. }| {
            let reduction = match g.e[id].name() {
                "BAR_536" => 1,
                "BAR_536t" => 2,
                _ => 3,
            };
            if let Some(x) = g.tutor(i, Some("beast"), false) {
                g.e[x].discount += reduction;
            }
            Ok(())
        }),
        "BAR_044" | "BAR_044t" | "BAR_044t2" => Card::script(|g, Play { i, id, t, .. }| {
            let side = g.side(t);
            if let Some(pos) = g.p[side].board.iter().position(|&x| x == t) {
                let near: Vec<_> = [pos.wrapping_sub(1), pos + 1]
                    .into_iter()
                    .filter_map(|k| g.p[side].board.get(k).copied())
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0)
                    .collect();
                let base = match g.e[id].name() {
                    "BAR_044" => 2,
                    "BAR_044t" => 3,
                    _ => 4,
                };
                let n = g.spell(i, base);
                let next = match near.len() {
                    2 => Some(near[g.rng.below(2)]),
                    _ => near.first().copied(),
                };
                let a = g.deal_from(i, id, t, n);
                let b = next.map_or(0, |x| g.deal_from(i, id, x, n));
                if g.board_flags(i, id) & DRAIN != 0 {
                    g.drain_group(i, id, [a, b]);
                }
            }
            Ok(())
        })
        .target(SpellMinion),
        "GDB_883" => Card::script(|g, Play { i, id, .. }| {
            g.summon_from_tier(i, 2, 2)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, RefreshMana(2)));
            Ok(())
        }),
        "BT_100" => Card::script(|g, Play { i, id, t, .. }| {
            g.overload(i, 1);
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, FromPool("cycle3")));
            Ok(())
        })
        .target(SpellCharacter),
        "KAR_075" => Card::script(|g, Play { i, id, t, .. }| {
            g.heal_spell(i, t, 6);
            g.reactions
                .push_back(Reaction::Effect(i, id, FromPool("cycle6")));
            Ok(())
        })
        .target(SpellCharacter),
        "KAR_073" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyMinionWave(1), usize::MAX)?;
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, FromPool("cycle1")));
            Ok(())
        }),
        "DEEP_003" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.deal_from(i, id, t, g.spell(i, 1));
            g.lifesteal(i, id, n);
            g.deaths()?;
            g.reactions
                .push_back(Reaction::SummonForMana(i, n.try_into().map_err(|_| 5)?));
            Ok(())
        })
        .target(SpellCharacter),
        "ICC_047" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                if g.living(i, id) {
                    g.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(Fatespinner(first || both, !first || both));
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        "ETC_387" => Card::script(
            |g,
             Play {
                 i, id, first, both, ..
             }| {
                for (active, delay, token) in [
                    (first || both, 2, "ETC_387bt"),
                    (!first || both, 4, "ETC_387ct"),
                ] {
                    if active {
                        g.order += 1;
                        let due = (g.p[i].turns_started + delay, g.order, id, token);
                        g.p[i].extra_mut().rhythms.push(due);
                    }
                }
                Ok(())
            },
        )
        .target(Target::Choose),
        _ => return Option::None,
    })
}
