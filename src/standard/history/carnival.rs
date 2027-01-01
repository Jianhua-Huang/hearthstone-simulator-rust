//! Board choices, summoned inventions and two-excavation payoffs.
use super::wave::Ability;
use super::*;

pub(super) fn invention(g: &mut Duel, i: Seat, id: Id) -> Checked {
    match g.e[id].name() {
        "Mekka1" => {
            g.destroy_by(id, id);
            g.perform(i, id, Effect::Draw(3), usize::MAX)?;
        }
        "Mekka2" => {
            let v: Vec<_> = (0..2)
                .flat_map(|j| g.characters(j))
                .filter(|&x| g.e[x].hp > 0 && g.e[x].hp < g.e[x].max)
                .collect();
            if !v.is_empty() {
                let x = v[g.rng.below(v.len())];
                g.heal_from(i, id, x, 6);
            }
        }
        "Mekka3" | "Mekka4" => {
            let v = g.all();
            if !v.is_empty() {
                let x = v[g.rng.below(v.len())];
                if g.e[id].name() == "Mekka3" {
                    g.buff(x, 1, 1);
                } else {
                    g.transform_into(x, "Mekka4t")?;
                }
            }
        }
        _ => return Err(5),
    }
    Ok(())
}

impl Duel {
    pub(in crate::standard) fn rotate_minions(&mut self, i: Seat, left: bool) {
        let j = 1 - i;
        let edge = |seat| {
            let ids = self.minions(seat);
            if left {
                ids.first().copied()
            } else {
                ids.last().copied()
            }
        };
        let (a, b) = (edge(i), edge(j));
        // Both outgoing slots are vacated at once even on two full boards.
        if a.is_none() && self.p[i].board.len() == 7 || b.is_none() && self.p[j].board.len() == 7 {
            return;
        }
        for (seat, outgoing) in [(i, a), (j, b)] {
            if let Some(x) = outgoing {
                self.p[seat].board.retain(|&y| x != y);
            }
        }
        for (seat, incoming) in [(i, b), (j, a)] {
            if let Some(x) = incoming {
                let k = if left { self.p[seat].board.len() } else { 0 };
                self.p[seat].board.insert(k, x);
                self.control_changed(seat, x);
            }
        }
        for seat in [i, j] {
            self.wake_on_full_board(seat);
            self.refresh_team(seat);
        }
    }

    pub(in crate::standard) fn grunty_shots(
        &mut self,
        i: Seat,
        id: Id,
        shooters: Vec<Id>,
        targets: Vec<Id>,
    ) {
        if targets.len() < shooters.len() {
            let options = self
                .targets(i, false)
                .into_iter()
                .filter(|&s| owner(s) != i)
                .map(|s| {
                    let t = self.at(s);
                    (self.e[t].name(), t)
                })
                .collect();
            self.offer_for(i, Choice::Grunty(shooters, targets), id, options);
        } else {
            for (x, t) in shooters.into_iter().zip(targets) {
                self.reactions.push_back(Reaction::ForcedDuel(
                    i,
                    x,
                    self.e[x].order,
                    t,
                    self.e[t].order,
                    false,
                ));
            }
        }
    }
    pub(in crate::standard) fn bartender(&mut self, i: Seat, id: Id, c: Name) -> Checked {
        match c {
            "BG31_BOBt" => {
                for x in self.minions(1 - i) {
                    self.freeze_target(x);
                }
            }
            "BG31_BOBt2" => {
                let v = self
                    .targets(i, false)
                    .into_iter()
                    .filter(|&s| owner(s) != i)
                    .map(|s| {
                        let x = self.at(s);
                        (self.e[x].name(), x)
                    })
                    .collect();
                self.offer_for(i, Choice::RecruitCopy, id, v);
            }
            "BG31_BOBt3" => {
                let picks =
                    self.class_picks(i, "amalgam", |f| f.kind == "minion" && f.cost == 3)?;
                self.names(Choice::Gain(0, false), id, picks);
                self.p[i].refresh_mana(3);
            }
            "BG31_BOBt4" => {
                if let Some(x) = self.tutor_matching(i, false, |e| e.f.kind == "minion") {
                    for _ in 0..2 {
                        self.copy_to_hand(i, x)?;
                    }
                }
            }
            _ => return Err(5),
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "WW_349" => Card::script(|g, Play { i, id, .. }| {
            let mut v = g.all();
            if v.len() > 1 {
                v.sort_unstable();
                let winner = if g.p[i].extra().digs >= 2 && v.contains(&id) {
                    id
                } else {
                    v[g.rng.below(v.len())]
                };
                for x in v {
                    if x != winner {
                        g.destroy_by(id, x);
                    }
                }
            }
            Ok(())
        }),
        "WW_356" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().digs >= 2 {
                g.add_price(i, Price::NextCardThisTurn(7));
            }
            Ok(())
        }),
        "WW_413" => Card::script(|g, Play { i, id, t, .. }| {
            if g.p[i].extra().digs >= 2 && t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::ExcavatedEnemy),
        "TOY_028" => Card {
            aura: Aura::TeamSpirit,
            ..passive
        },
        "DMF_074" => Card::script(
            |g,
             Play {
                 i, id, repeat_cry, ..
             }| {
                if repeat_cry {
                    let left = g.rng.below(2) == 0;
                    g.rotate_minions(i, left);
                } else {
                    g.names(Choice::Rotate, id, vec!["DMF_074a", "DMF_074b"]);
                }
                Ok(())
            },
        ),
        "SC_013" => Card::script(|g, Play { i, id, .. }| {
            let pool: Vec<_> = book().pools["toki_minions"]
                .iter()
                .copied()
                .filter(|c| {
                    book().faces[c]
                        .tribes
                        .split(',')
                        .any(|t| matches!(t, "murloc" | "all"))
                })
                .collect();
            let mut shooters = vec![];
            for _ in 0..4 {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let c = pool[g.rng.below(pool.len())];
                g.spawn_group(i, i, c, usize::MAX, |_, x| {
                    shooters.push(x);
                    Ok(())
                })?;
            }
            g.grunty_shots(i, id, shooters, vec![]);
            Ok(())
        }),
        "BG31_BOB" => Card::script(|g, Play { i, id, .. }| {
            let mut options = vec!["BG31_BOBt"];
            if g.targets(i, false).into_iter().any(|s| owner(s) != i) {
                options.push("BG31_BOBt2");
            }
            options.extend(["BG31_BOBt3", "BG31_BOBt4"]);
            g.names(Choice::Bartender, id, options);
            Ok(())
        }),
        "EX1_112" => Card::script(|g, Play { i, .. }| {
            let c = ["Mekka1", "Mekka2", "Mekka3", "Mekka4"][g.rng.below(4)];
            g.spawn_by_card(i, i, c, usize::MAX)
        }),
        "Mekka1" | "Mekka4" => passive.on(Start, Historical(Ability::Invention)),
        "Mekka2" | "Mekka3" => passive.on(End, Historical(Ability::Invention)),
        "Mekka4t" => passive,
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn carnival_return_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [8, 5]);
    }
    #[test]
    fn carnival_rotates_occupied_boards_around_sleepers() {
        for left in [true, false] {
            let mut g = fixture(&["DMF_074"]);
            let sleeper = g.spawn(0, "TTN_840", 0).unwrap();
            let a = g.spawn(0, "CS2_182", 1).unwrap();
            for _ in 0..4 {
                g.spawn(0, "CS2_182", usize::MAX).unwrap();
            }
            for _ in 0..7 {
                g.spawn(1, "CS2_182", usize::MAX).unwrap();
            }
            let b = g.p[1].board[if left { 0 } else { 6 }];
            let silas = g.p[0].hand[0];
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, if left { 1 } else { 2 }]).unwrap();
            let into = if left { 6 } else { 0 };
            assert_eq!(g.p[0].board[into], b);
            assert_eq!(g.p[1].board[into], if left { a } else { silas });
            assert!(g.p[0].board.contains(&sleeper));
            assert_eq!(g.p[0].board.len() + g.p[1].board.len(), 14);
        }
    }
    #[test]
    fn carnival_bob_and_grunty_use_selected_bodies() {
        let mut g = fixture(&["BG31_BOB"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.p[1].hand.clear();
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 2]).unwrap();
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[1].board, [x]);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_182");
        assert_eq!(g.p[1].hand.len(), 3);
        let mut g = fixture(&["SC_013"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.buff(x, 0, 80);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 5);
        for _ in 0..4 {
            assert_eq!(g.p[0].attacks, 0);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert!(g.p[0].attacks > 0);
    }
    #[test]
    fn carnival_inventions_and_excavation() {
        let mut g = fixture(&["WW_356", "WW_349"]);
        g.p[0].extra_mut().digs = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 1);
        assert_eq!(g.e[g.p[0].board[0]].name(), "WW_349");
        let mut g = fixture(&[]);
        let x = g.spawn(0, "Mekka4", 0).unwrap();
        invention(&mut g, 0, x).unwrap();
        assert_eq!(g.e[x].name(), "Mekka4t");
        let y = g.spawn(0, "Mekka2", 1).unwrap();
        g.e[g.p[1].hero].hp = 18;
        invention(&mut g, 0, y).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 24);
        let z = g.spawn(0, "Mekka1", 2).unwrap();
        for _ in 0..3 {
            let card = g.alloc("CS2_182").unwrap();
            g.p[0].deck.insert(0, card);
        }
        invention(&mut g, 0, z).unwrap();
        g.deaths().unwrap();
        assert!(!g.p[0].board.contains(&z));
        assert_eq!(g.p[0].hand.len(), 3);
    }
}
