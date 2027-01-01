//! Historical Epochs, Khadgar's end-of-turn weapon and the Zerg summon group.
use super::wave::Ability;
use super::*;

pub(in crate::standard) const EPOCHS: [Name; 4] =
    ["WON_041t", "WON_041t2", "WON_041t3", "WON_041t4"];
pub(super) const LARVA: [Name; 8] = [
    "SC_002", "SC_008", "SC_009", "SC_010", "SC_012", "SC_018", "SC_022", "SC_023",
];
impl Piece {
    pub(in crate::standard) fn zerg(&self) -> bool {
        LARVA.contains(&self.name())
            || matches!(self.name(), "SC_003" | "SC_003t" | "SC_006" | "SC_019t")
    }
}
impl Duel {
    // The server's helpfulness weights are unknown. Restrict to the documented
    // spell list, usable secret slots, legal enemy targets and real board space.
    pub(super) fn wisdomball(&mut self, i: Seat, id: Id) -> Checked {
        if self.p[i].weapon != id || self.e[id].dur <= 0 || self.e[id].silent {
            return Ok(());
        }
        let j = 1 - i;
        let enemies = self.minions(j);
        let targets: Vec<_> = self
            .targets(i, true)
            .into_iter()
            .filter(|&t| owner(t) == j)
            .map(|t| self.at(t))
            .collect();
        let hero = self.p[j].hero;
        let mut pool = vec![];
        if !targets.is_empty() {
            pool.push("CS2_022");
        }
        if !enemies.is_empty() {
            pool.extend(["CS2_028", "CS2_032"]);
        }
        if !self.board_immune(j, hero) || !targets.is_empty() {
            pool.extend(["CS2_024", "CS2_029"]);
        }
        if enemies.iter().any(|&t| self.e[t].hp == 1) || self.e[hero].hp <= 3 {
            pool.push("EX1_277");
        }
        if self.p[i].board.len() < 7 {
            pool.push("CS2_027");
        }
        if self.p[i].hand_space() >= 2 && self.p[i].deck.len() >= 2 {
            pool.push("CS2_023");
        }
        for c in ["EX1_287", "EX1_289"] {
            if let Effect::Secret(s) = book().faces[c].card.play {
                if self.can_set(i, s) {
                    pool.push(c);
                }
            }
        }
        if pool.is_empty() {
            pool.push("EX1_277");
        }
        let c = pool[self.rng.below(pool.len())];
        let pref = match c {
            "CS2_022" => casting::Preference::Explicit(targets[self.rng.below(targets.len())]),
            "CS2_024" | "CS2_029" => {
                let mut v = targets;
                if !self.board_immune(j, hero) {
                    v.push(hero);
                }
                casting::Preference::Explicit(v[self.rng.below(v.len())])
            }
            _ => casting::Preference::Any,
        };
        let x = self.alloc(c)?;
        self.cast_random_target(i, x, pref)?;
        if self.p[i].weapon == id {
            self.spend_durability(i, id);
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "TOY_373" => Card::play(Equip("TOY_373t")),
        "TOY_373t" => passive.on(End, Historical(Ability::Wisdomball)),
        "WON_041" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::Epoch, id, EPOCHS.to_vec());
            Ok(())
        }),
        "WON_041t" | "WON_041t3" => Card::script(|g, Play { i, id, .. }| {
            let pool = if g.e[id].name() == "WON_041t" {
                "legend"
            } else {
                "any_spell"
            };
            for c in g.pick(pool, 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "WON_041t2" => Card::play(BuffAllied(2)),
        "WON_041t4" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(g.spell(i, 2), true), usize::MAX)
        }),
        "WW_822" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].tribe("dragon"))
                .count();
            for _ in 0..n {
                if g.p[i].board.len() >= 7 || !g.living(i, id) {
                    break;
                }
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "TTN_441" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = g.random_hand_minion(i) {
                if g.living(i, id) {
                    g.transform_material(id, g.e[x].name(), Some(x))?;
                    g.mask_stats(id, 8, 8);
                }
            }
            Ok(())
        }),
        "SC_002" => passive.on(Death, Historical(Ability::Infestor)),
        "SC_003" => passive.on(End, Gain("SC_003t")),
        "SC_003t" | "SC_009" | "SC_022" => passive,
        "SC_008" => Card::script(|g, Play { i, id, .. }| {
            let n = 1 + g
                .minions(i)
                .into_iter()
                .filter(|&x| x != id && g.e[x].zerg())
                .count();
            for _ in 0..n {
                g.reactions
                    .push_back(Reaction::Effect(i, id, RandomEnemy(2)));
            }
            Ok(())
        }),
        "SC_012" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.minions(i).into_iter().any(|x| x != id && g.e[x].zerg()) {
                g.buff(id, 1, 2);
            }
            Ok(())
        }),
        "SC_018" => Card::script(|g, Play { i, id, .. }| {
            let j = 1 - i;
            if g.p[j].board.len() >= 7 {
                return Ok(());
            }
            if let Some(t) = g.random_hand_minion(j) {
                g.p[j].hand.retain(|&x| x != t);
                g.retire_hand_entry(j, t);
                g.recruit(i, j, t, usize::MAX)?;
                for x in g.minions(i) {
                    if x != id && g.e[x].zerg() {
                        g.e[x].flags |= REBORN;
                        g.reactions.push_back(Reaction::ForcedDuel(
                            i,
                            x,
                            g.e[x].order,
                            t,
                            g.e[t].order,
                            false,
                        ));
                    }
                }
            }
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
    fn epochs_return_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [11, 6]);
    }
    #[test]
    fn epochs_cast_one_shuffle_other_three_and_wisdomball_uses_one_charge() {
        for k in 0..4 {
            let mut g = fixture(&["WON_041"]);
            g.p[0].deck.clear();
            play(&mut g, 1, 0);
            let x = g.p[0].board[0];
            g.apply([5, 0, 0, 1 << k]).unwrap();
            assert_eq!(g.p[0].deck.len(), 3);
            for (n, c) in EPOCHS.iter().enumerate() {
                assert_eq!(g.p[0].deck.iter().any(|&x| g.e[x].name() == *c), k != n);
            }
            match k {
                0 => assert!(
                    g.p[0].hand.len() == 2
                        && g.p[0]
                            .hand
                            .iter()
                            .all(|&x| g.e[x].f.legend && g.e[x].f.kind == "minion")
                ),
                1 => assert_eq!(g.e[x].atk, 6),
                2 => assert_eq!(g.p[0].hand.len(), 2),
                _ => assert_eq!(g.e[g.p[1].hero].hp, 28),
            }
        }
        let mut g = fixture(&["TOY_373"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        assert_eq!(g.e[w].dur, 6);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[w].dur, 5);
        assert!(g.p[0].spell_last_turn);
        assert_eq!(g.p[0].cast_history.len(), 1);
        assert!(g.p[0].cast_history[0].2);
    }
    #[test]
    fn epochs_zerg_formation_and_draw_receipts() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "SC_022", 0).unwrap();
        g.e[x].entered -= 1;
        g.spawn(0, "SC_009", 1).unwrap();
        g.spawn(1, "CS2_182", 0).unwrap();
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 23);
        let y = g.alloc("SC_012").unwrap();
        g.draw_id(0, y);
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&t| g.e[t].name() == "SC_012"));
        let z = g.spawn(0, "SC_002", 0).unwrap();
        g.e[z].hp = 0;
        g.deaths().unwrap();
        let roach = g.p[0].hand[0];
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, roach), 4);
    }
    #[test]
    fn epochs_hand_transform_and_dragon_copies() {
        let mut g = fixture(&["TTN_441", "CS2_182"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!((g.e[x].name(), g.e[x].atk, g.e[x].hp), ("CS2_182", 8, 8));
        let mut g = fixture(&["WW_822", "EX1_043", "WW_824"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
    }
}
