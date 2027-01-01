//! Printed Quickdraw cards, Flint's physical hand rewards and aimed volleys.
use super::wave::Ability;
use super::*;

const POOL: [Name; 16] = [
    "DEEP_024", "WW_325", "WW_348", "WW_358", "WW_360", "WW_363", "WW_365", "WW_377", "WW_384",
    "WW_403", "WW_417", "WW_434", "WW_436", "WW_808", "WW_823", "WW_900",
];

pub(in crate::standard) fn wanted(f: &Face) -> bool {
    f.legend
        || f.card.hand == HandAction::Trade
        || POOL.contains(&f.name)
        || matches!(
            f.name,
            "DEEP_007"
                | "DEEP_009"
                | "DEEP_018"
                | "DEEP_033"
                | "WW_001"
                | "WW_002"
                | "WW_009"
                | "WW_322"
                | "WW_334"
                | "WW_352"
                | "WW_378"
                | "WW_380"
                | "WW_412"
                | "WW_417"
                | "WW_426"
                | "WW_437"
                | "WW_442"
        )
}

pub(super) fn flint(g: &mut Duel, i: Seat) -> Checked {
    let c = POOL[g.rng.below(POOL.len())];
    let x = g.gain(i, c)?;
    if g.p[i].hand.contains(&x) {
        g.p[i].follow.push((x, Effect::Historical(Ability::Flint)));
    }
    Ok(())
}

impl Duel {
    // Select all arrows before damage. A repeated target retains its original
    // identity even when its first hit is lethal.
    pub(in crate::standard) fn volley(
        &mut self,
        i: Seat,
        source: Id,
        spell: bool,
        shots: Vec<Id>,
    ) -> Checked {
        if shots.len() < if spell { 3 } else { 5 } {
            let options = self
                .targets(i, spell)
                .into_iter()
                .filter(|&slot| spell || owner(slot) != i)
                .map(|slot| {
                    let x = self.at(slot);
                    (self.e[x].name(), x)
                })
                .collect();
            self.offer_for(i, Choice::Volley(spell, shots), source, options);
        } else {
            for (k, t) in shots.into_iter().enumerate() {
                let n = if spell {
                    self.spell(i, 3 - k as i32)
                } else {
                    2
                };
                self.ability_damage(i, source, t, n);
            }
            self.deaths()?;
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "WW_379" => Card::play(Historical(Ability::Flint)),
        "WW_003" => Card {
            aura: Aura::Bounty,
            ..Card::default()
        },
        "WW_411" => Card::script(|g, Play { i, id, .. }| {
            let candidates = POOL
                .iter()
                .copied()
                .filter(|c| {
                    book()
                        .card_roles
                        .get(c)
                        .is_some_and(|r| r & (1 << g.role(i)) == 0)
                })
                .collect();
            let picks = g.pick_from(candidates, 3);
            g.names(Choice::Gain(0, false), id, picks);
            Ok(())
        }),
        "DEEP_024" => Card::script(super::combat::strike::<5>)
            .target(Target::QuickdrawCharacter)
            .hand(HandAction::Forge("DEEP_024t")),
        "DEEP_024t" => Card::script(super::combat::strike::<5>).target(Target::Character),
        "WW_325" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.spell(i, 4));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "WW_348" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].hand_entry_turn == g.turn {
                return g.volley(i, id, true, vec![]);
            }
            for n in [3, 2, 1] {
                let mut v = g.all();
                v.retain(|&x| g.e[x].hp > 0);
                v.sort_unstable();
                if v.is_empty() {
                    break;
                }
                let t = v[g.rng.below(v.len())];
                g.ability_damage(i, id, t, g.spell(i, n));
            }
            Ok(())
        }),
        "DED_525" => Card::script(|g, Play { i, id, .. }| g.volley(i, id, false, vec![])),
        "WW_358" => Card::script(|g, Play { i, id, .. }| {
            let picks = g.class_picks(i, "amalgam", |f| {
                f.name != "WW_358" && f.tribes.split(',').any(|t| matches!(t, "all" | "undead"))
            })?;
            g.names(
                Choice::Gain(
                    if g.e[id].hand_entry_turn == g.turn {
                        2
                    } else {
                        0
                    },
                    false,
                ),
                id,
                picks,
            );
            Ok(())
        }),
        "WW_360" => Card::script(|g, Play { i, id, .. }| {
            let count = 1 + usize::from(g.e[id].hand_entry_turn == g.turn);
            if g.living(i, id) {
                for _ in 0..count {
                    g.copy_current(i, id, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "WW_365" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.mask_stats(t, 1, 1);
                if g.e[id].hand_entry_turn == g.turn {
                    g.ability_damage(i, id, t, g.spell(i, 1));
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion)
        .hand(HandAction::Trade),
        "WW_403" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
            if g.e[id].hand_entry_turn == g.turn {
                g.add_price(1 - i, Price::NextCard(-1));
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "WW_436" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].hand_entry_turn != g.turn {
                let spells: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell")
                    .collect();
                if let Some(cost) = spells.iter().map(|&x| g.cost(i, x)).min() {
                    let cheap: Vec<_> = spells
                        .into_iter()
                        .filter(|&x| g.cost(i, x) == cost)
                        .collect();
                    let x = cheap[g.rng.below(cheap.len())];
                    g.discard_hand_card(i, x);
                }
            }
            g.perform(i, id, SummonMany("WW_437t", 2), usize::MAX)
        }),
        "WW_808" => Card::script(|g, Play { id, .. }| {
            if g.e[id].hand_entry_turn == g.turn {
                g.e[id].immune_turn = g.turn;
            }
            Ok(())
        }),
        "WW_900" => Card::script(|g, Play { i, id, .. }| {
            if let Some(t) = g.random_minion(1 - i, 0) {
                let k = g.p[1 - i].board.iter().position(|&x| x == t).ok_or(5)?;
                let others: Vec<_> = g
                    .neighbors(1 - i, k)
                    .into_iter()
                    .filter(|&x| x != 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0)
                    .collect();
                g.ability_damage(i, id, t, 2);
                if g.e[id].hand_entry_turn == g.turn && !others.is_empty() {
                    let y = others[g.rng.below(others.len())];
                    g.ability_damage(i, id, y, 2);
                }
            }
            Ok(())
        }),
        "TRL_251" => Card::default().on(FriendlyDeath, BuffRandomHand(1, 1)),
        "ULD_727" => Card::script(|g, Play { i, id, .. }| {
            let mut pool = vec![];
            for f in &g.p[i].deaths {
                if !pool.contains(&f.name) {
                    pool.push(f.name);
                }
            }
            let picks = g.sample(&pool, 3);
            g.names(Choice::Wrap, id, picks);
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn quickdraw_generated_cards_and_returns() {
        crate::standard::history_tests::verify_history_plays(definition, [10, 7]);
        for c in POOL {
            assert!(book().face(c).unwrap().card.playable(), "{c}");
        }
    }
    #[test]
    fn quickdraw_reward_follows_exact_card_and_expires() {
        let mut g = fixture(&["WW_379"]);
        play(&mut g, 1, 0);
        let x = g.p[0].hand[0];
        assert!(POOL.contains(&g.e[x].name()));
        assert_eq!(g.p[0].follow[0].0, x);
        let a = g
            .legal(0)
            .into_iter()
            .find(|a| a[0] == 2 && a[1] == 1)
            .unwrap();
        g.apply(a).unwrap();
        while g.wait.is_some() {
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert_eq!(g.p[0].follow.len(), 1);
        let y = g.p[0].follow[0].0;
        assert!(g.p[0].hand.contains(&y) && y != x);
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].follow.is_empty());
    }
    #[test]
    fn quickdraw_target_identity_and_multi_shot_completion() {
        for (c, n, damage) in [("WW_348", 3, 6), ("DED_525", 5, 10)] {
            let mut g = fixture(&[c]);
            let a = g.spawn(1, "CS2_182", 0).unwrap();
            let b = g.spawn(1, "CS2_182", 1).unwrap();
            g.buff(b, 0, 10);
            play(&mut g, 1, 0);
            for _ in 0..n {
                assert_eq!(
                    g.wait.as_ref().unwrap().options,
                    [("CS2_182", a), ("CS2_182", b)]
                );
                g.apply([5, 0, 0, 2]).unwrap();
            }
            assert!(g.wait.is_none());
            assert_eq!((g.e[a].hp, g.e[b].hp), (5, 15 - damage));
        }
    }
    #[test]
    fn quickdraw_reduction_discard_and_copy_count() {
        for quick in [true, false] {
            let mut g = fixture(&["WW_436", "GAME_005", "WW_360", "WW_325"]);
            if !quick {
                for &x in &g.p[0].hand {
                    g.e[x].hand_entry_turn = 0;
                }
            }
            assert_eq!(g.cost(0, g.p[0].hand[3]), if quick { 1 } else { 3 });
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), if quick { 3 } else { 2 });
            play(&mut g, if quick { 2 } else { 1 }, 0);
            assert_eq!(g.p[0].board.len(), if quick { 5 } else { 4 });
        }
        let mut g = fixture(&["WW_003", "WW_434", "WW_417", "WW_325"]);
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.cost(0, x))
                .collect::<Vec<_>>(),
            [5, 3, 0]
        );
    }
}
