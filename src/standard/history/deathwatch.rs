//! Historical Deathrattles, including effects that persist after the carrier leaves.
use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn install_ragnaros(&mut self, i: Seat) -> Checked {
        let old = self.p[i].hero;
        if self.e[old].hp <= 0 {
            return Ok(());
        }
        let x = self.alloc("BRM_027h")?;
        self.order += 1;
        self.e[x].order = self.order;
        self.p[i].grave.push(old);
        self.p[i].hero = x;
        self.p[i].clear_armor(self.turn);
        self.install(i, "BRM_027p")?;
        self.event(19, i, 0);
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "YOP_012" => Card {
            aura: Aura::StopRattles,
            ..passive
        },
        "BRM_027" => passive.on(Death, Historical(Ability::Majordomo)),
        "BRM_027h" => Card {
            manual_locked: true,
            ..passive
        },
        "BRM_027p" => Card::play(RandomEnemy(8)),
        "RLK_591" => passive.on(Death, Historical(Ability::Bonelord)),
        "BOT_038" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.buff(t, 1, 1);
                g.reactions
                    .push_back(Reaction::TriggerRattle(i, t, g.e[t].order));
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("mech")),
        "SCH_147" => passive.on(Death, SummonMany("SCH_147t", 2)),
        "SCH_147t" => passive,
        "DEEP_030" => Card {
            before: Draw(1),
            ..Card::play(OwnHeroDamage(2)).on(Death, OwnHeroDamage(2))
        },
        "GIL_664" => passive.on(SpellStart, FromPool("cycle2")),
        "ETC_073" => Card::script(|g, Play { i, id, .. }| {
            let n = (g.p[i].extra().combo_total - 1).max(0);
            g.buff(id, n, n);
            Ok(())
        })
        .when(Condition::Combo),
        "VAC_532" => passive, // wave_attack_listeners checks the attacker's position
        "WW_384" => Card::script(|g, Play { i, id, .. }| {
            let owner = if g.e[id].hand_entry_turn == g.turn {
                1 - i
            } else {
                i
            };
            let spells: Vec<_> = g.p[owner]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            let offers = g.distinct_copies(&spells, false);
            g.offer_for(i, Choice::ShadowVisions, id, offers);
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
    fn deathwatch_minions_and_tokens() {
        crate::standard::history_tests::verify_history_plays(
            |c| {
                if matches!(c, "BRM_027h" | "BRM_027p") {
                    None
                } else {
                    definition(c)
                }
            },
            [10, 1],
        );
    }
    #[test]
    fn deathwatch_both_sides_and_same_batch_removal() {
        for simultaneous in [true, false] {
            let mut g = fixture(&[]);
            let ward = g.spawn(1, "YOP_012", 0).unwrap();
            let a = g.spawn(0, "WW_044", 0).unwrap();
            let b = g.spawn(1, "WW_044", 1).unwrap();
            let sizes = [g.p[0].hand.len(), g.p[1].hand.len()];
            g.e[a]
                .extra_mut()
                .granted_rattles
                .push(Effect::Gain("GAME_005"));
            g.e[a].flags |= REBORN;
            g.e[a].hp = 0;
            g.e[b].hp = 0;
            if simultaneous {
                g.e[ward].hp = 0;
            }
            g.deaths().unwrap();
            assert_eq!(
                g.p[0].hand.len(),
                sizes[0] + if simultaneous { 2 } else { 0 }
            );
            assert_eq!(g.p[1].hand.len(), sizes[1] + usize::from(simultaneous));
            assert!(g.controlled(0, "WW_044"));
        }
    }

    #[test]
    fn deathwatch_suppression_does_not_erase_grants_or_other_effects() {
        let mut g = fixture(&["BOT_038", "BOT_038", "SCH_147"]);
        let ward = g.spawn(1, "YOP_012", 0).unwrap();
        let x = g.spawn(0, "BOT_312", 0).unwrap();
        play(&mut g, 1, 10);
        assert_eq!(g.e[x].atk, 4);
        assert_eq!(g.p[0].board.len(), 2);
        g.discard_hand_card(0, g.p[0].hand[1]);
        g.flush().unwrap();
        assert!(!g.controlled(0, "SCH_147t"));
        g.silence_minion(ward);
        play(&mut g, 1, 10);
        assert_eq!(g.p[0].board.len(), 6);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&y| g.e[y].name() == "BOT_312t")
                .count(),
            3
        );
    }
    #[test]
    fn deathwatch_majordomo_replaces_health_and_power_only() {
        let mut g = fixture(&[]);
        g.p[0].armor = 8;
        let old = g.p[0].hero;
        let weapon = g.alloc("CS2_082").unwrap();
        g.install_weapon(0, weapon);
        let power = g.p[0].power;
        g.e[power].used = 1;
        let x = g.spawn(0, "BRM_027", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        let hero = g.p[0].hero;
        assert!(g.p[0].grave.contains(&old));
        assert_eq!(
            (g.e[hero].name(), g.e[hero].hp, g.e[hero].max, g.p[0].armor),
            ("BRM_027h", 8, 8, 0)
        );
        assert_eq!(g.p[0].weapon, weapon);
        assert_eq!(g.e[g.p[0].power].name(), "BRM_027p");
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 22);
    }

    #[test]
    fn deathwatch_bonelord_gives_three_turns_and_one_discount_each() {
        let mut g = fixture(&["CS2_182", "CS2_182", "CS2_182", "CS2_182", "CS2_182"]);
        let x = g.spawn(0, "RLK_591", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.cost(0, g.p[0].power), 2);
        for k in 0..4 {
            assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
            play(&mut g, 1, 0);
            assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
            g.apply([1, 0, 0, 0]).unwrap();
            if k < 3 {
                assert_eq!(g.winner, 0);
                g.apply([1, 0, 0, 0]).unwrap();
            }
        }
        assert_eq!(g.winner, 2);
    }
    #[test]
    fn deathwatch_crystal_combo_and_banker() {
        let mut g = fixture(&["DEEP_030"]);
        play(&mut g, 1, 0);
        let h = g.p[0].hero;
        assert_eq!((g.e[h].hp, g.p[0].hand.len()), (28, 1));
        g.e[g.p[0].board[0]].hp = 0;
        g.deaths().unwrap();
        assert_eq!((g.e[h].hp, g.p[0].hand.len()), (26, 2));
        let mut g = fixture(&["ETC_073", "ETC_073"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[1]].atk, 2);
        let mut g = fixture(&["WW_384", "WW_384"]);
        let a = g.alloc("GAME_005").unwrap();
        let b = g.alloc("CS2_024").unwrap();
        g.p[0].deck = vec![a];
        g.p[1].deck = vec![b];
        g.e[g.p[0].hand[1]].hand_entry_turn = 0;
        for want in [b, a] {
            play(&mut g, 1, 0);
            assert_eq!(g.wait.as_ref().unwrap().options[0].1, want);
            g.apply([5, 0, 0, 1]).unwrap();
            assert_eq!(g.e[*g.p[0].hand.last().unwrap()].name(), g.e[want].name());
        }
        assert_eq!(g.p[0].deck, [a]);
        assert_eq!(g.p[1].deck, [b]);
    }
}
