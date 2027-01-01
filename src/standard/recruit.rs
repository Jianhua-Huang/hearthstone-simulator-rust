//! Effects that summon existing cards or react to an actual draw.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "CAP_401" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.select_tutor(1 - i, Option::None, |e| e.name() == "CAP_400t2t") {
                g.e[x].gain_stats(2, 2);
                g.p[1 - i].deck.insert(0, x);
            }
            Ok(())
        }),
        "CAP_406" => Card::script(|g, Play { i, .. }| {
            g.p[i].imp_rewards += 1;
            Ok(())
        }),
        "TLC_810" => Card::script(|g, Play { i, .. }| g.recruit_fighters(i, Option::None)),
        "GDB_128" => Card::script(|g, Play { i, .. }| {
            // Submitted hand plays include this Archimonde if generated.
            let plays = g.p[i].outside_demons.as_ref().ok_or(5)?;
            let selected: Vec<_> = plays.iter().copied().take(7 - g.p[i].board.len()).collect();
            for c in selected {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "TLC_600" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 5);
            }
            g.gain_armor(i, 5);
            Ok(())
        })
        .target(Target::Character),
        "JAIL_516" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.pull_from_deck(i, |e| e.f.cost <= 2, RUSH)?;
            }
            Ok(())
        }),
        "DINO_131" => Card::default().on(Death, RecruitBeast),
        "JAIL_906" => Card::default()
            .on(Death, RecruitDemonReturn)
            .hand(HandAction::Prepare),
        "TIME_870" => Card::script(|g, Play { i, .. }| {
            g.pull_from_deck(i, |_| true, 0)?;
            g.spawn_by_card(i, 1 - i, "TIME_870t", usize::MAX)
        }),
        "BE_790" => Card::script(|g, Play { i, id, .. }| {
            let (mut attack, mut health) = (0, 0);
            for a in 0..=2 {
                g.pull_with(
                    i,
                    |e| e.atk == a,
                    |g, x| {
                        // Only actual deliveries count. Later recruits may change
                        // auras or add appendages that are not part of the reward.
                        attack += g.attack(i, x);
                        health += g.e[x].hp.max(0);
                    },
                )?;
            }
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.buff(id, attack, health);
            }
            Ok(())
        }),
        "DMF_240" => Card::script(|g, Play { i, .. }| {
            g.p[i].shield_recruits = true;
            Ok(())
        }),
        "CFM_750" | "WON_324" => Card::script(|g, Play { i, .. }| {
            let mut seen = std::collections::HashSet::new();
            let mut unique = true;
            for &x in &g.p[i].deck {
                let face = g.e[x].name();
                let identity = book().deck_ids.get(face).copied().unwrap_or(face);
                if identity == "-" {
                    return Err(5);
                }
                unique &= seen.insert(identity);
            }
            if unique {
                for &x in &g.p[i].hand {
                    if g.e[x].f.kind == "minion" && g.e[x].tribe("demon") {
                        g.reactions.push_back(Reaction::SummonStored(i, x));
                    }
                }
            }
            Ok(())
        }),
        "BE_093" => Card::script(|g, Play { i, id, .. }| g.copy_over_neighbors(i, id)),
        "DRG_402" => Card::script(|g, Play { i, t, .. }| {
            if t == 0 || !g.p[i].board.contains(&t) || g.e[t].hp <= 0 {
                return Ok(());
            }
            let c = g.e[t].name();
            let hand = g.gain(i, c)?;
            g.e[hand].copied = true;
            if g.p[i].deck.len() < 99 {
                let deck = g.alloc(c)?;
                g.e[deck].copied = true;
                let k = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(k, deck);
            }
            g.copy_current(i, t, usize::MAX)?;
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "DAL_607" => Card {
            copy_drawn_minions: true,
            ..Card::default()
        },
        "EX1_614" => Card::default().on(OtherPlayed, Summon("EX1_614t")),
        "END_008" => Card::default().on(ManualPower, RefreshMana(2)),
        "JAIL_386" => Card::script(|g, Play { i, id, .. }| {
            g.gain_armor(i, 2);
            g.perform(i, id, ShuffleCopies("JAIL_386t", 5, false), usize::MAX)
        }),
        "JAIL_386t" => Card::play(Armor(2)),
        "JAIL_442" => Card {
            disguised: true,
            ..Card::default().on(Death, ShuffleCopies("JAIL_443t", 4, false))
        },
        "JAIL_881" | "JAIL_881t" => Card::script(|g, Play { i, id, .. }| {
            g.split_hits(i, id, g.spell(i, 4))?;
            if g.e[id].name() == "JAIL_881" {
                g.reactions.push_back(Reaction::Effect(
                    i,
                    id,
                    ShuffleCopies("JAIL_881t", 2, false),
                ));
            }
            Ok(())
        }),
        "VAC_933" => Card::play(ShuffleCopies("VAC_933t", 6, false)),
        "VAC_933t" => Card::play(Summon("VAC_926t")),
        "SCH_700" => Card::play(ShuffleCopies("SCH_307t", 2, false)),
        "SCH_307t" => Card::script(|g, Play { i, .. }| {
            g.heal_spell(i, g.p[i].hero, 2);
            Ok(())
        }),
        "VAC_940" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.spawn_by_card(i, i, "VAC_940t", usize::MAX)?;
            }
            g.ability_damage(i, id, g.p[i].hero, 3);
            Ok(())
        }),
        "VAC_940t" | "VAC_926t" | "EX1_614t" | "TIME_870t" => Card::default(),
        _ => return Option::None,
    })
}

impl Duel {
    pub(super) fn recruit_fighters(&mut self, i: Seat, first: Option<(Id, i32)>) -> Checked {
        let mut original = None;
        self.pull_with(
            i,
            |e| e.f.printed_death || !e.extra().granted_rattles.is_empty(),
            |g, x| {
                original.get_or_insert((x, g.e[x].order));
            },
        )?;
        // Each physical recruit resolves entry reactions before the next step.
        // Extra copies from a summon multiplier are not combatants.
        if let Some(actor) = original {
            self.reactions.push_back(match first {
                None => Reaction::RecruitSecond(i, actor),
                Some(other) => Reaction::RecruitsFight(i, other, actor),
            });
        }
        Ok(())
    }

    pub(super) fn pull_from_deck(
        &mut self,
        i: Seat,
        accept: impl Fn(&Piece) -> bool,
        grant: i32,
    ) -> Checked {
        self.pull_with(i, accept, |g, x| g.e[x].flags |= grant)
    }
    pub(super) fn pull_with(
        &mut self,
        i: Seat,
        accept: impl Fn(&Piece) -> bool,
        entered: impl FnMut(&mut Self, Id),
    ) -> Checked {
        if self.p[i].board.len() == 7 {
            return Ok(());
        }
        let choices: Vec<_> = self.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == "minion" && accept(&self.e[x]))
            .collect();
        if choices.is_empty() {
            return Ok(());
        }
        let x = choices[self.rng.below(choices.len())];
        self.p[i].deck.retain(|&y| y != x);
        self.recruit_with(i, i, x, usize::MAX, entered)
    }
}
