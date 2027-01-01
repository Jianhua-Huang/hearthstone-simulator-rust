//! Pirates in hand, in play and summoned over the course of the game.
use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn plunder(&mut self, i: Seat, c: Name) -> Checked {
        let j = 1 - i;
        match c {
            "TSC_934t" => {
                for _ in 0..5 {
                    if self.p[j].deck.is_empty() {
                        break;
                    }
                    let x = self.p[j].deck.remove(0);
                    for reward in &mut self.p[j].trail_rewards {
                        reward.left_deck(x);
                    }
                    self.give(i, x);
                }
                self.check_parity();
            }
            "TSC_934t2" => {
                for _ in 0..2 {
                    let n = self.p[j].hand.len();
                    if n == 0 {
                        break;
                    }
                    let k = self.rng.below(n);
                    let x = self.p[j].hand.remove(k);
                    self.retire_hand_entry(j, x);
                    self.give(i, x);
                }
            }
            "TSC_934t3" => {
                let enemies = self.minions(j);
                if let Some(best) = enemies.iter().map(|&x| self.attack(j, x)).max() {
                    let v: Vec<_> = enemies
                        .into_iter()
                        .filter(|&x| self.attack(j, x) == best)
                        .collect();
                    let x = v[self.rng.below(v.len())];
                    self.take_control(i, x);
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
        "TSC_934" => Card::script(|g, Play { i, id, .. }| {
            // The current pirate has already entered the summon count.
            if g.p[i].pirates_summoned - i32::from(g.e[id].tribe("pirate")) >= 7 {
                g.names(
                    Choice::Plunder,
                    id,
                    vec!["TSC_934t", "TSC_934t2", "TSC_934t3"],
                );
            }
            Ok(())
        }),
        "DRG_056" | "VAC_938" => passive,
        "WON_138" => passive.on(Death, Historical(Ability::Shark)),
        "TRL_071" => Card::script(|g, Play { i, id, .. }| {
            let n = g
                .minions(i)
                .into_iter()
                .filter(|&x| x != id && g.e[x].tribe("pirate"))
                .count() as i64;
            if g.living(i, id) {
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "VAC_924" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .into_iter()
                .any(|x| x != id && g.e[x].tribe("pirate"))
            {
                if let Some(w) = g.select_tutor(i, Option::None, |e| e.f.kind == "weapon") {
                    let old = g.install_weapon(i, w);
                    g.retire_weapon(i, old);
                }
            }
            Ok(())
        }),
        "WW_359" => Card::script(|g, Play { i, .. }| {
            if g.e[g.p[i].hero].hp <= 20 && g.p[i].board.len() < 7 {
                g.spawn(i, "WW_359t", usize::MAX)?;
            }
            Ok(())
        }),
        "WW_359t" => Card::script(|g, Play { t, .. }| {
            if t != 0 && g.living(g.side(t), t) && g.e[t].dormant == 0 {
                g.e[t].dormant = 3;
                g.refresh_team(g.side(t));
            }
            Ok(())
        }),
        "BT_355" => passive.on(FriendlyDeath, RandomEnemy(3)),
        "WC_806" | "TSC_829" => passive, // intrinsic_cost
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn raiders_reentry() {
        crate::standard::history_tests::verify_history_plays(
            |c| if c == "TSC_829" { None } else { definition(c) },
            [9, 1],
        );
        let mut g = fixture(&[]);
        let x = g.spawn(0, "TSC_829", 0).unwrap();
        g.return_minion(0, x, 0, 0).unwrap();
        assert_eq!(g.cost(0, x), 20);
        g.p[0].spell_mana_spent = 12;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, 2);
    }
    #[test]
    fn raiders_plunder_moves_originals_and_needs_seven_others() {
        for mode in 0..4 {
            let mut g = fixture(&["TSC_934"]);
            g.p[0].pirates_summoned = if mode == 0 { 6 } else { 7 };
            g.p[1].hand.clear();
            g.p[1].deck.clear();
            let deck_card = g.alloc("CS2_182").unwrap();
            g.p[1].deck.push(deck_card);
            let hand_card = g.gain(1, "CS2_172").unwrap();
            let highest = g.spawn(1, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_172", 1).unwrap();
            play(&mut g, 1, 0);
            if mode == 0 {
                assert!(g.wait.is_none());
                continue;
            }
            g.apply([5, 0, 0, 1 << (mode - 1)]).unwrap();
            match mode {
                1 => {
                    assert!(g.p[1].deck.is_empty());
                    assert_eq!(g.p[0].hand, [deck_card]);
                }
                2 => {
                    assert!(g.p[1].hand.is_empty());
                    assert_eq!(g.p[0].hand, [hand_card]);
                }
                _ => assert!(g.p[0].board.contains(&highest)),
            }
        }
        let mut g = fixture(&[]);
        for _ in 0..10 {
            g.gain(0, "CS2_182").unwrap();
        }
        g.p[1].hand.clear();
        g.gain(1, "GAME_005").unwrap();
        g.plunder(0, "TSC_934t2").unwrap();
        assert!(g.p[1].hand.is_empty());
        assert_eq!(g.p[0].hand.len(), 10);
        for _ in 0..7 {
            g.spawn(0, "CS2_182", 0).unwrap();
        }
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.plunder(0, "TSC_934t3").unwrap();
        assert!(g.p[1].board.contains(&x));
    }
    #[test]
    fn raiders_enter_attack_and_jail() {
        let mut g = fixture(&["TRL_071", "DRG_056", "VAC_924"]);
        g.spawn(0, "VAC_938", 0).unwrap();
        let w = g.alloc("CS2_106").unwrap();
        g.p[0].deck = vec![w];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].pirates_summoned, 3);
        let x = g.p[0].board[1];
        assert_eq!(g.e[x].atk, 2);
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        g.apply([4, 11, 20, 0]).unwrap();
        assert_eq!(g.e[y].hp, 2);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].weapon, w);
        let mut g = fixture(&["WW_359"]);
        g.e[g.p[0].hero].hp = 20;
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.legal(0).contains(&[7, 11, 20, 0]));
        g.apply([7, 11, 20, 0]).unwrap();
        assert_eq!(g.e[y].dormant, 3);
    }
}
