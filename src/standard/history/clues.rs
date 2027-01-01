//! Private guesses and counters, plus threshold-based minions.
use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn okani_counter(&mut self, i: Seat, kind: Name) -> bool {
        let first = self.p[i]
            .board
            .iter()
            .copied()
            .filter(|&x| {
                let e = &self.e[x];
                !e.silent && e.hp > 0 && e.dormant == 0 && e.extra().okani == Some(kind)
            })
            .min_by_key(|&x| self.e[x].order);
        if let Some(x) = first {
            self.e[x].extra_mut().okani = None;
            return true;
        }
        false
    }

    pub(in crate::standard) fn griftah(&mut self, i: Seat, id: Id, first: Option<Name>) -> Checked {
        let pool = self.class_pool(i, "ungoro_path")?;
        let options = self.pick(pool, 3, false)?;
        self.names(Choice::Griftah(first), id, options);
        Ok(())
    }

    pub(in crate::standard) fn holmes(&mut self, i: Seat, id: Id, solved: Vec<Name>) -> Checked {
        if solved.len() == 3 {
            for c in solved {
                let x = self.gain(i, c)?;
                self.e[x].copied = true;
            }
            return Ok(());
        }
        let j = 1 - i;
        let p = &self.p[j];
        let actual: Vec<Name> = match solved.len() {
            0 => p.starting_hand.as_deref().ok_or(5)?.to_vec(),
            1 => p.hand.iter().map(|&x| self.e[x].name()).collect(),
            _ => p.deck.iter().map(|&x| self.e[x].name()).collect(),
        };
        if actual.is_empty() {
            return Ok(());
        }
        let answer = actual[self.rng.below(actual.len())];
        let mut decoys = vec![];
        for &c in p.original_deck.iter() {
            if !actual.contains(&c) && !decoys.contains(&c) {
                decoys.push(c);
            }
        }
        if decoys.len() < 2 {
            for &c in &book().pools[self.class_pool(j, "ungoro_path")?] {
                if !actual.contains(&c) && !decoys.contains(&c) {
                    decoys.push(c);
                }
            }
        }
        let mut options = self.sample(&decoys, 2);
        options.push(answer);
        self.rng.shuffle(&mut options);
        // Only the pending choice stores the answer. No hidden zone ID or
        // position is attached to any option in either observation format.
        self.names(Choice::Holmes(answer, solved), id, options);
        Ok(())
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "REV_022" => Card::script(|g, Play { i, id, .. }| g.holmes(i, id, vec![])),
        "TRL_096" => Card::script(|g, Play { i, id, .. }| g.griftah(i, id, None)),
        "TSC_032" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && !g.e[id].silent {
                g.names(
                    Choice::Okani(g.e[id].residence),
                    id,
                    vec!["TSC_032t", "TSC_032t2"],
                );
            }
            Ok(())
        }),
        "CFM_617" | "TTN_080" => Card::script(|g, Play { i, id, .. }| {
            let needed = if g.rule_name(id) == "TTN_080" { 4 } else { 5 };
            if g.living(i, id) && g.minions(i).into_iter().any(|x| g.attack(i, x) >= needed) {
                g.buff(id, 2, 2);
            }
            Ok(())
        }),
        "WON_052" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.attack(i, id) >= 5 {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "GIL_685" => Card::default(), // board_flags
        "WW_809" => Card::default().on(Window::Death, Effect::Historical(Ability::Bovine)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn clues_reentry() {
        crate::standard::history_tests::verify_history_plays(definition, [8, 0]);
    }
    #[test]
    fn clues_counter_identity_and_opponent_privacy() {
        let mut g = fixture(&["TSC_032", "TSC_032"]);
        play(&mut g, 1, 0);
        let mut alternative = g.clone();
        alternative.apply([5, 0, 0, 2]).unwrap();
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.training_view(1), alternative.training_view(1));
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[1].hand.clear();
        g.p[1].mana = 10;
        let x = g.gain(1, "CS2_182").unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.p[1].mana, 6);
        assert!(g.p[1].grave.contains(&x));
        assert!(g.p[1].board.is_empty());
        let [a, b] = [g.p[0].board[0], g.p[0].board[1]];
        assert_eq!(g.e[a].extra().okani, None);
        assert_eq!(g.e[b].extra().okani, Some("minion"));
        g.silence_minion(b);
        let y = g.gain(1, "CS2_182").unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.p[1].board, [y]);
        alternative.apply([1, 0, 0, 0]).unwrap();
        alternative.p[1].hand.clear();
        alternative.p[1].mana = 5;
        alternative.gain(1, "GAME_005").unwrap();
        alternative.apply([2, 1, 0, -1]).unwrap();
        assert_eq!(alternative.p[1].mana, 5);
    }
    #[test]
    fn clues_wrong_guess_ends_early_and_only_three_correct_give_copies() {
        let mut g = fixture(&["REV_022"]);
        g.p[1].starting_hand = Some(["CS2_182"].into());
        g.p[1].hand.clear();
        g.gain(1, "CS2_172").unwrap();
        let x = g.alloc("GAME_005").unwrap();
        g.p[1].deck = vec![x];
        play(&mut g, 1, 0);
        for c in ["CS2_182", "CS2_172", "GAME_005"] {
            let w = g.wait.as_ref().unwrap();
            assert_eq!(w.options.len(), 3);
            assert!(w.options.iter().all(|row| row.1 == 0));
            let k = w.options.iter().position(|row| row.0 == c).unwrap();
            let mut bad = g.clone();
            bad.apply([5, 0, 0, 1 << ((k + 1) % 3)]).unwrap();
            assert!(bad.wait.is_none() && bad.p[0].hand.is_empty());
            g.apply([5, 0, 0, 1 << k]).unwrap();
        }
        assert_eq!(g.p[0].hand.len(), 3);
        assert_eq!(g.p[1].deck, [x]);
    }
    #[test]
    fn clues_thresholds_and_snapshot() {
        let mut g = fixture(&["CFM_617"]);
        let x = g.spawn(0, "GIL_685", 0).unwrap();
        let mask = TAUNT | DRAIN;
        assert_eq!(g.board_flags(0, x) & mask, 0);
        g.buff(x, 3, 0);
        assert_eq!(g.board_flags(0, x) & mask, mask);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[1]].atk, 5);
        g.silence_minion(x);
        assert_eq!(g.board_flags(0, x) & mask, 0);
        let y = g.spawn(0, "WW_809", 2).unwrap();
        g.buff(y, 1, 0);
        g.e[y].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[0].board[2]].name(), "WW_809");
    }
}
