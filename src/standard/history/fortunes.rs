//! Held copies have a lifetime distinct from the spell/minion being played.
use super::custody::Shifter;
use super::*;

impl Duel {
    pub(in crate::standard) fn refresh_fortune(&mut self, i: Seat, x: Id) {
        let top = self.p[i].deck.first().map(|&t| (t, self.e[t].name()));
        let old = &self.e[x];
        if old.extra().fortune_top == top && (top.is_some() || old.name() == "VAC_420t") {
            return;
        }
        let mut next = match top {
            Some((t, _)) => self.e[t].physical_copy(),
            None => Piece::new(&book().faces["VAC_420t"]),
        };
        next.shifter = Some(Shifter::Fortune);
        next.extra_mut().fortune_top = top;
        next.starting_owner = old.starting_owner;
        next.hand_entry_turn = old.hand_entry_turn;
        next.known = false;
        next.face_replaced = true;
        self.order += 1;
        next.residence = self.order;
        next.cost_origin = self.order;
        self.p[i].has_fragments |= next.f.card.family.is_some();
        self.e[x] = next;
    }
    pub(in crate::standard) fn refresh_fortunes(&mut self) {
        if !self.has_fortunes {
            return;
        }
        self.has_fortunes = false;
        for i in 0..2 {
            for k in 0..self.p[i].hand.len() {
                let x = self.p[i].hand[k];
                if matches!(self.e[x].shifter, Some(Shifter::Fortune)) {
                    self.has_fortunes = true;
                    self.refresh_fortune(i, x);
                }
            }
        }
    }
    pub(in crate::standard) fn release_hand_form(&mut self, i: Seat, x: Id) -> Checked {
        if self.e[x].name() == "RLK_816t3" {
            self.gain(i, "RLK_816t3")?;
        }
        match self.e[x].shifter {
            Some(Shifter::Mirage) => {
                self.e[x].shifter = None;
                self.gain(i, "WW_337t")?;
            }
            Some(Shifter::Fortune) => {
                self.e[x].shifter = None;
                self.e[x].extra_mut().fortune_top = None;
            }
            _ => {}
        }
        Ok(())
    }
}

fn photograph(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    if g.p[i].extra().photographed {
        return Ok(());
    }
    g.p[i].extra_mut().photographed = true;
    let snapshot = g.p[i]
        .hand
        .iter()
        .map(|&x| g.e[x].physical_copy())
        .collect();
    let x = g.alloc("ETC_113t")?;
    g.e[x].extra_mut().snapshot = Some(snapshot);
    g.insert_shuffled(i, i, x, false);
    Ok(())
}

fn develop(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.p[i].extra().developed {
        return Ok(());
    }
    g.p[i].extra_mut().developed = true;
    if let Some(cards) = g.e[id].extra().snapshot.clone() {
        for card in cards.iter() {
            g.deliver_copy(i, card.physical_copy())?;
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "RLK_816" => Card::play(Gain("RLK_816t3")),
        "RLK_816t3" => Card::script(|g, Play { i, id, .. }| {
            let mut options = g.class_picks(i, "elise", |f| f.school == "shadow")?;
            if options.is_empty() {
                let pool: Vec<_> = book().pools["elise1"]
                    .iter()
                    .copied()
                    .filter(|&c| book().faces[c].school == "shadow")
                    .collect();
                options = g.pick_from(pool, 3);
            }
            g.names(Choice::Gain(0, false), id, options);
            Ok(())
        }),
        "WW_337" => Card::script(|g, Play { i, .. }| {
            if g.singleton_opening(i) {
                g.gain(i, "WW_337t")?;
            }
            Ok(())
        }),
        "VAC_420" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(i, "VAC_420t")?;
            }
            Ok(())
        }),
        "ETC_113" => Card::script(photograph),
        "ETC_113t" => Card::script(develop),
        "EX1_402" => Card::default().on(FriendlyMinionHit, Armor(1)),
        "REV_332" => Card::default().on(FriendlyMinionHit, BuffRandomHand(1, 1)),
        "TOY_505" => Card::default().on(PirateSummoned, Draw(1)),
        "DRG_023" | "GVG_075" => Card::default().on(PirateSummoned, RandomEnemy(2)),
        "GVG_025" => Card::default().on(PirateSummoned, Grant(STEALTH)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn fortunes_bounce_and_replay() {
        crate::standard::history_tests::verify_history_plays(definition, [10, 2]);
    }
    #[test]
    fn fortunes_darkness_repeats_only_on_plays_not_recasts() {
        let mut g = fixture(&["RLK_816"]);
        play(&mut g, 1, 0);
        g.p[0].mana = 10;
        for _ in 0..2 {
            let k = g.p[0]
                .hand
                .iter()
                .position(|&x| g.e[x].name() == "RLK_816t3")
                .unwrap();
            let id = g.p[0].hand[k];
            play(&mut g, k as i32 + 1, 0);
            let w = g.wait.as_ref().unwrap();
            assert!(
                !w.options.is_empty()
                    && w.options
                        .iter()
                        .all(|&(c, _)| book().faces[c].school == "shadow")
            );
            assert_eq!(
                g.p[0]
                    .hand
                    .iter()
                    .filter(|&&x| g.e[x].name() == "RLK_816t3")
                    .count(),
                1
            );
            assert!(!g.p[0].hand.contains(&id));
            let before = (g.rng.clone(), g.view(0), g.view(1));
            assert!(g.apply([5, 0, 0, 8]).is_err());
            assert_eq!(before, (g.rng.clone(), g.view(0), g.view(1)));
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert_eq!(g.p[0].mana, 4);
        g.cast_stored(0, "RLK_816t3").unwrap();
        g.flush().unwrap();
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .filter(|&&x| g.e[x].name() == "RLK_816t3")
                .count(),
            1
        );
    }
    #[test]
    fn fortunes_mirage_rechecks_owner_and_reverts_on_play() {
        let mut g = fixture(&["WW_337"]);
        g.p[0].original_deck = vec!["CS2_182", "GAME_005"].into();
        let x = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        let y = g.p[0].hand[0];
        assert_eq!(g.e[y].name(), "WW_337t");
        assert!(!g.legal(0).iter().any(|a| a[0] == 2));
        g.hand_start(0);
        assert_eq!(g.e[y].name(), "CS2_182");
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "WW_337t");
        assert!(g.e[y].shifter.is_none());
        assert_eq!(g.p[0].deck, [x]);
    }

    #[test]
    fn fortunes_track_top_privately_through_draw_empty_and_shuffle() {
        let mut g = fixture(&["VAC_420"]);
        let x = g.alloc("CS2_182").unwrap();
        let y = g.alloc("GAME_005").unwrap();
        g.p[0].deck = vec![x, y];
        let mut other = g.clone();
        other.p[0].deck.reverse();
        play(&mut g, 1, 0);
        play(&mut other, 1, 0);
        assert_eq!(g.view(1), other.view(1));
        assert_eq!(g.training_view(1), other.training_view(1));
        let copies = g.p[0].hand.clone();
        assert_eq!(copies.len(), 2);
        assert!(copies
            .iter()
            .all(|&id| g.e[id].name() == "CS2_182" && id != x));
        g.draw(0);
        g.flush().unwrap();
        assert!(copies.iter().all(|&id| g.e[id].name() == "GAME_005"));
        play(&mut g, 1, 0);
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(g.e[copies[1]].name(), "VAC_420t");
        g.shuffle_hand_card(0, 0, x, true);
        g.flush().unwrap();
        assert_eq!(g.e[copies[1]].name(), "CS2_182");
        assert!(g.e[copies[0]].shifter.is_none());
    }

    #[test]
    fn fortunes_snapshot_preserves_order_modifiers_and_one_use() {
        let mut g = fixture(&["ETC_113", "CS2_182", "GAME_005"]);
        g.p[0].deck.clear();
        let x = g.p[0].hand[1];
        g.buff(x, 1, 2);
        g.e[x].discount = 1;
        play(&mut g, 1, 0);
        let photo = g.draw(0).unwrap();
        let copy = g.fresh_spell_copy(photo).unwrap();
        g.give(0, copy);
        g.buff(x, 4, 4);
        play(&mut g, 3, 0);
        assert_eq!(g.p[0].hand.len(), 5);
        let y = g.p[0].hand[3];
        assert_ne!(x, y);
        assert_eq!(
            (g.e[y].name(), g.e[y].atk, g.e[y].hp, g.cost(0, y)),
            ("CS2_182", 5, 7, 3)
        );
        assert_eq!(g.e[g.p[0].hand[4]].name(), "GAME_005");
        play(&mut g, 3, 0);
        assert_eq!(g.p[0].hand.len(), 4);
        g.gain(0, "ETC_113").unwrap();
        play(&mut g, 5, 0);
        assert!(g.p[0].deck.is_empty());
    }
    #[test]
    fn fortunes_pirate_and_damage_listeners_require_real_events() {
        let mut g = fixture(&["CS2_182"]);
        for c in ["GVG_075", "DRG_023", "TOY_505", "GVG_025"] {
            g.spawn(0, c, usize::MAX).unwrap();
        }
        g.flush().unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        assert_eq!(g.p[0].hand.len(), 2);
        g.spawn(0, "AT_029", usize::MAX).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 22);
        assert!(g.e[g.p[0].board[3]].has(STEALTH));
        let mut g = fixture(&["CS2_182"]);
        let x = g.spawn(0, "REV_332", 0).unwrap();
        g.spawn(0, "EX1_402", 1).unwrap();
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        for target in [x, y, g.p[0].hero] {
            g.damage(target, 1);
        }
        g.flush().unwrap();
        // All three packets land before the armorsmith listener resolves.
        assert_eq!(g.p[0].armor, 1);
        assert_eq!(g.e[g.p[0].hero].hp, 29);
        assert_eq!(g.e[g.p[0].hand[0]].atk, 5);
    }
}
