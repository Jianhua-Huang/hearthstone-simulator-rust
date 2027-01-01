//! The Protoss spells, historical minions and their tokens.
//! A faction is printed metadata, independent of acquired minion types.
use super::*;
use prices::Price;
pub(super) const SUPPLY: [Name; 7] = [
    "SC_752", "SC_756", "SC_758", "SC_763", "SC_764", "SC_765", "SC_783",
];
pub(super) fn member(c: Name) -> bool {
    SUPPLY.contains(&c)
        || matches!(
            c,
            "SC_671t1"
                | "SC_756t"
                | "SC_762"
                | "SC_750"
                | "SC_751t"
                | "SC_753"
                | "SC_755"
                | "SC_757"
                | "SC_759"
                | "SC_760"
                | "SC_761"
        )
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "SC_751t" => Card::default(),
        "SC_750" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 2, draws::Reward::Protoss)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Summon("SC_751t")));
            Ok(())
        }),
        "SC_753" => Card::script(|g, Play { i, id, t, .. }| {
            let hp = g.e[t].hp;
            let dealt = g.deal_from(i, id, t, g.spell(i, 3));
            g.lifesteal(i, id, dealt);
            let killed = g.e[t].f.kind == "minion" && hp > 0 && dealt >= hp && g.e[t].hp <= 0;
            g.deaths()?;
            if killed {
                g.add_price(i, Price::ProtossMinions);
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "SC_755" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextProtoss);
            Ok(())
        }),
        "SC_757" => Card::script(|g, Play { i, t, .. }| {
            g.copy_group(i, t, usize::MAX, |g, x| g.e[x].hallucinations += 1)
        })
        .target(Target::FriendlyProtoss),
        "SC_759" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 6);
            g.add_price(i, Price::NextProtossSpell);
            Ok(())
        }),
        "SC_760" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 5));
            g.deaths()?;
            g.reactions.push_back(Reaction::Effect(
                i,
                id,
                Effect::GainRandom("protoss_spells"),
            ));
            Ok(())
        })
        .target(Target::SpellMinion),
        "SC_761" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) =
                g.tutor_matching(i, false, |e| e.f.kind == "minion" && member(e.name()))
            {
                if g.e[id].combo_active {
                    g.e[x].discount += 2;
                }
            }
            Ok(())
        }),
        _ => return historical(c),
    })
}

fn historical(c: Name) -> Option<Card> {
    use history::wave::Ability;
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match c {
        "SC_752" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "SC_765" => Card::play(EnemyDamage(2, true)),
        "SC_671t1" => passive.on(End, Historical(Ability::Archon)),
        "SC_756" => passive.on(End, Historical(Ability::ProtossFleet)),
        "SC_756t" => passive,
        "SC_758" => Card::script(|g, Play { i, id, .. }| {
            let n = 1 + g.p[i]
                .cast_history
                .iter()
                .filter(|(_, c, _)| member(c))
                .count() as i32;
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, EnemyDamage(n, true)));
            }
            Ok(())
        }),
        "SC_762" => Card::play(Historical(Ability::ProtossSupply))
            .on(Death, Historical(Ability::ProtossSupply)),
        "SC_763" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana >= 4 && g.living(i, id) {
                g.consume_mana(i, 4);
                g.perform(i, id, DoubleStats, usize::MAX)?;
            }
            Ok(())
        }),
        "SC_764" => passive.on(Death, Historical(Ability::ProtossDiscount)),
        "SC_783" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 hand_neighbors,
                 ..
             }| {
                if hand_neighbors.is_some() && g.p[i].last_play_cost == 0 && g.living(i, id) {
                    g.buff(id, 2, 2);
                }
                Ok(())
            },
        ),
        _ => return Option::None,
    })
}

impl Duel {
    pub(super) fn merge_templars(
        &mut self,
        i: Seat,
        a: Id,
        entry: i32,
        b: Id,
        played: i32,
    ) -> Checked {
        if self.e[a].silent
            || [(a, entry), (b, played)].iter().any(|&(x, order)| {
                !self.living(i, x)
                    || self.e[x].order != order
                    || self.e[x].dormant != 0
                    || !matches!(self.e[x].name(), "SC_752" | "SC_765")
            })
        {
            return Ok(());
        }
        let pos = self.p[i]
            .board
            .iter()
            .position(|&x| x == a || x == b)
            .ok_or(5)?;
        self.p[i].board.retain(|&x| x != a && x != b);
        self.refresh_team(i);
        self.spawn_by_card(i, i, "SC_671t1", pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn protoss_historical_return_and_cry() {
        for c in SUPPLY.into_iter().chain(["SC_762", "SC_671t1", "SC_756t"]) {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            g.flush().unwrap();
            assert!(g.p[0].hand.is_empty());
            g.return_minion(0, x, 0, 0).unwrap();
            g.p[0].mana = 12;
            play(&mut g, 1, 0);
            assert!(g.p[0].board.contains(&x));
            if c == "SC_762" {
                assert_eq!(g.p[0].hand.len(), 2);
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
                assert_eq!(g.p[0].hand.len(), 4);
                assert!(g.p[0].hand.iter().all(|&x| SUPPLY.contains(&g.e[x].name())));
            }
        }
    }
    #[test]
    fn protoss_discount_and_immortal_payment() {
        for paid in [false, true] {
            let mut g = fixture(&["SC_763"]);
            if paid {
                let x = g.spawn(0, "SC_764", 0).unwrap();
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
            }
            play(&mut g, 1, 0);
            let x = g.p[0].board[0];
            assert_eq!(
                (g.p[0].mana, g.e[x].atk, g.e[x].hp),
                if paid { (0, 10, 16) } else { (3, 5, 8) }
            );
        }
        let mut g = fixture(&["SC_783"]);
        g.e[g.p[0].hand[0]].discount = 3;
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[0]].atk, 5);
    }
    #[test]
    fn protoss_templars_merge_on_play_after_battlecry() {
        let mut g = fixture(&["SC_765"]);
        g.spawn(0, "SC_752", 0).unwrap();
        g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 1);
        assert_eq!(g.e[g.p[0].board[0]].name(), "SC_671t1");
        assert!(g.p[0].deaths.is_empty());
        assert_eq!(g.e[g.p[1].hero].hp, 28);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 20);
    }
    #[test]
    fn protoss_carrier_colossus_and_lowest_target() {
        let mut g = fixture(&["SC_755", "SC_758"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        g.spawn(0, "SC_756", 1).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 10);
        let mut g = fixture(&["TOY_642", "BRM_014"]);
        let x = g.spawn(0, "GDB_840", 0).unwrap();
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[y].hp, g.e[y].max - 3);
        g.e[g.p[0].hero].hp = 20;
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hero].hp, 23);
        play(&mut g, 1, 0);
        assert_eq!(g.e[*g.p[0].board.last().unwrap()].atk, 7);
    }
}
