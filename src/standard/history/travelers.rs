//! Temporary removal keeps physical identities out of both graveyards.
use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn return_travelers(&mut self, i: Seat) -> Checked {
        while self.p[i]
            .extra()
            .time_travel
            .first()
            .is_some_and(|r| r.0 <= self.p[i].turns_started)
        {
            let (_, group) = self.p[i].extra_mut().time_travel.remove(0);
            for (seat, x) in group {
                if self.p[seat].board.len() < 7 {
                    self.summon(seat, x, usize::MAX)?;
                }
            }
        }
        Ok(())
    }
    pub(in crate::standard) fn release_stolen(&mut self, i: Seat, id: Id) -> Checked {
        for x in self.e[id].extra().stolen_minions.clone() {
            if let Some(k) = self.p[i].hand.iter().position(|&t| t == x) {
                self.p[i].hand.remove(k);
                self.retire_hand_entry(i, x);
                self.give_from(1 - i, x, training::RETURN);
            }
        }
        Ok(())
    }
}

fn travel(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let mut group = vec![];
    for seat in [i, 1 - i] {
        let mut stay = vec![];
        for &x in &g.p[seat].board {
            let e = &mut g.e[x];
            if x == id || e.dormant > 0 || e.f.kind != "minion" || e.hp <= 0 {
                stay.push(x);
                continue;
            }
            e.max -= e.aura_health;
            e.hp = e.hp.min(e.max);
            e.aura_attack = 0;
            e.aura_health = 0;
            e.attacks = 0;
            e.attack_lock = [0; 2];
            e.turn_bonus = 0;
            e.penalty = 0;
            e.end_copies = 0;
            e.doom = 0;
            e.return_to = None;
            if e.extras.is_some() {
                let a = e.extra_mut();
                a.until_start_attack = [0; 2];
                a.additional_attacks = 0;
            }
            group.push((seat, x));
        }
        g.p[seat].board = stay;
        g.refresh_team(seat);
    }
    if !group.is_empty() {
        let due = g.p[i].turns_started + 2;
        g.p[i].extra_mut().time_travel.push((due, group));
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "RLK_919" => Card::script(travel),
        "TTN_330" => passive.on(Death, Historical(Ability::Kologarn)),
        "CFM_810" => Card::script(|g, Play { i, id, .. }| {
            if g.p[1 - i].hand.len() >= 6 {
                g.e[id].flags |= CHARGE;
            }
            Ok(())
        }),
        "GVG_095" => Card {
            attack_bonus: cards::AttackBonus::EnemySixCards,
            ..passive
        },
        "GVG_121" => passive,
        "DRG_060" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.buff(id, g.p[1 - i].hand.len() as i64, 0);
            }
            Ok(())
        }),
        "DMF_081" => Card::script(|g, Play { i, .. }| {
            for c in g.pick(book().minion_tiers[&4], 1, true)? {
                g.gain(1 - i, c)?;
            }
            Ok(())
        }),
        "EX1_091" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(1 - i, t) && g.attack(1 - i, t) <= 2 {
                g.take_control(i, t);
            }
            Ok(())
        })
        .target(Target::SmallEnemy),
        "BAR_312" => passive.on(Start, Historical(Ability::CopyDeck(true))),
        "RLK_845" => passive.on(Death, Historical(Ability::CopyDeck(false))),
        "JAM_023" => Card::script(|g, Play { i, .. }| {
            if let Some(&x) = g.p[1 - i].deck.first() {
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),
        "ETC_103" => Card::script(|g, Play { i, id, .. }| {
            let pool = g.class_pool(1 - i, "sands")?;
            let options = book().pools[pool]
                .iter()
                .copied()
                .filter(|&c| !g.p[1 - i].deck.iter().any(|&x| g.e[x].name() == c))
                .collect();
            let picks = g.pick_from(options, 3);
            g.names(Choice::Gain(0, false), id, picks);
            Ok(())
        }),
        "DAL_538" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            let spells: Vec<_> = g.p[j]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            if !spells.is_empty() {
                let x = spells[g.rng.below(spells.len())];
                g.p[j].hand.retain(|&y| y != x);
                g.retire_hand_entry(j, x);
                g.p[j].grave.push(x);
                g.automatic_spell(j, x)?;
            }
            Ok(())
        }),
        "DED_514" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().copy_next_enemy += 1;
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
    fn travelers_reentry() {
        crate::standard::history_tests::verify_history_plays(
            |c| if c == "GVG_121" { None } else { definition(c) },
            [13, 0],
        );
        let mut g = fixture(&[]);
        let x = g.spawn(0, "GVG_121", 0).unwrap();
        g.return_minion(0, x, 0, 0).unwrap();
        g.p[1].hand.clear();
        for _ in 0..6 {
            g.gain(1, "CS2_182").unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, 4);
    }
    #[test]
    fn travelers_return_after_two_owner_starts_without_deaths() {
        let mut g = fixture(&["RLK_919"]);
        let x = g.spawn(0, "SCH_709", 0).unwrap();
        g.buff(x, 1, 2);
        g.e[x].hp -= 1;
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        let z = g.spawn(1, "TTN_840", 1).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].board, [z]);
        assert!(g.p[0].hand.is_empty() && g.p[0].deaths.is_empty());
        for _ in 0..3 {
            g.apply([1, 0, 0, 0]).unwrap();
            assert!(!g.p[0].board.contains(&x));
        }
        for _ in 0..6 {
            g.spawn(1, "CS2_182", usize::MAX).unwrap();
        }
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].board.contains(&x));
        assert_eq!((g.e[x].atk, g.e[x].hp), (6, 8));
        assert!(!g.p[1].board.contains(&y));
        assert!(!g.p[1].grave.contains(&y));
        assert!(g.p[0].extra().time_travel.is_empty());
    }
    #[test]
    fn travelers_kologarn_retains_original_but_not_same_name() {
        let mut g = fixture(&["CS2_182"]);
        let own = g.p[0].hand[0];
        let x = g.spawn(0, "TTN_330", 0).unwrap();
        let target = g.spawn(1, "CS2_182", 0).unwrap();
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.p[0].hand, [own, target]);
        assert_eq!(g.e[x].hp, 10);
        play(&mut g, 2, 0);
        g.return_minion(0, target, 0, 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].hand, [own]);
        assert!(g.p[1].hand.contains(&target));
    }
    #[test]
    fn travelers_copy_only_next_play_and_small_attack() {
        let mut g = fixture(&["EX1_091", "DED_514"]);
        let a = g.spawn(1, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_172", 1).unwrap();
        g.e[b].atk = 2;
        assert!(!g
            .legal(0)
            .iter()
            .any(|a| a[0] == 2 && a[1] == 1 && a[2] == 20));
        play(&mut g, 1, 21);
        assert!(g.p[0].board.contains(&b) && g.p[1].board.contains(&a));
        play(&mut g, 1, 0);
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[1].hand.clear();
        for _ in 0..2 {
            g.gain(1, "GAME_005").unwrap();
            g.apply([2, 1, 0, -1]).unwrap();
        }
        assert_eq!(g.p[0].hand.len(), 1);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "GAME_005");
    }
}
