use super::*;
impl Duel {
    pub(in crate::standard) fn redirect_spell(&self, i: Seat, t: Id) -> Id {
        if t == 0 || self.e[t].f.kind != "minion" || !self.living(self.side(t), t) {
            return t;
        }
        self.p[1 - i]
            .board
            .iter()
            .copied()
            .filter(|&x| {
                let e = &self.e[x];
                e.name() == "RLK_677" && !e.silent && e.dormant == 0 && e.hp > 0
            })
            .min_by_key(|&x| self.e[x].order)
            .unwrap_or(t)
    }
    pub(in crate::standard) fn track_hero_attack(&mut self) {
        if !self.watch_hero_attack {
            return;
        }
        for i in 0..2 {
            let amount = self.attack(i, self.p[i].hero);
            for pos in 0..self.p[i].board.len() {
                let x = self.p[i].board[pos];
                if self.e[x].name() == "SW_436"
                    && !self.e[x].silent
                    && self.e[x].hp > 0
                    && self.e[x].dormant == 0
                {
                    let prior = self.e[x].extra_mut().seen_attack.replace(amount);
                    if prior.is_some_and(|a| a < amount) {
                        self.buff(x, 2, 0);
                    }
                }
            }
        }
    }
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "MIS_303" => Card::default().on(Window::SpellFinish, super::responses::cast(0)),
        "REV_377" => Card {
            aura: Aura::CopyForeign,
            ..Card::default()
        },
        "REV_916" | "RLK_677" | "SW_436" | "ONY_020" => Card::default(),
        "TOY_809" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                if matches!(g.e[x].f.card.play, Effect::InstallAura(..))
                    || g.e[x].name() == "EDR_259e1"
                {
                    g.e[x].extra_aura_turn += 1;
                }
            }
            for timer in &mut g.p[i].timers {
                if timer.is_aura() {
                    timer.remaining += 1;
                }
            }
            Ok(())
        }),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn responders_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [7, 0]);
    }
    #[test]
    fn responders_attack_copy_silence() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "SW_436", 0).unwrap();
        g.flush().unwrap();
        let h = g.p[0].hero;
        g.buff(h, 3, 0);
        g.flush().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[x].atk, 3);
        let paint = g.spawn(0, "REV_916", 1).unwrap();
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[y].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[paint].name(), "CS2_182");
        assert_eq!(g.e[paint].hp, 5);
        let mut g = fixture(&[]);
        let z = g.spawn(0, "REV_377", 0).unwrap();
        g.gain(0, "CORE_CS2_029").unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 2);
        g.dispel_treasure(z);
        g.gain(0, "CORE_CS2_029").unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 3);
    }
    #[test]
    fn responders_target_and_replacement() {
        let mut g = fixture(&["CORE_CS2_004", "CORE_CS2_024"]);
        let x = g.spawn(0, "ONY_020", 0).unwrap();
        play(&mut g, 1, 10);
        assert_eq!(g.e[x].atk, 3);
        let y = g.spawn(1, "RLK_677", 0).unwrap();
        play(&mut g, 1, 10);
        assert!(g.e[y].freeze);
        assert_eq!(g.e[y].hp, 3);
        assert!(!g.e[x].freeze);
        assert_eq!(g.e[x].atk, 3);
    }
    #[test]
    fn responders_extra_spell_is_bounded() {
        let mut g = fixture(&["GAME_005"]);
        g.spawn(0, "MIS_303", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[0].cast_history.len() >= 2);
        assert!(g.reaction_count < 100);
    }
    #[test]
    fn responders_extend_active_held_and_deck_auras() {
        let mut g = fixture(&["CATA_480", "TOY_809", "BE_146"]);
        let d = g.alloc("TTN_851").unwrap();
        g.p[0].deck.push(d);
        play(&mut g, 1, 0);
        let first = g.p[0].timers[0].remaining;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].timers[0].remaining, first + 1);
        assert_eq!(g.e[d].extra_aura_turn, 1);
        assert_eq!(g.e[g.p[0].hand[0]].extra_aura_turn, 1);
    }
    #[test]
    fn historical_pool_battlecries_and_trades_are_live() {
        for c in ["AT_072", "BAR_080", "RLK_593"] {
            let mut g = fixture(&[c]);
            let watcher = g.spawn(0, "AT_121", 0).unwrap();
            play(&mut g, 1, if c == "BAR_080" { 10 } else { 0 });
            assert_eq!(g.e[watcher].atk, 5, "{c}");
        }
        for c in [
            "ETC_099", "EX1_002", "EX1_005", "GDB_340", "JAM_034", "REV_023", "SW_042", "SW_055",
            "SW_061", "SW_066", "SW_072", "SW_086", "SW_307", "SW_463", "TOY_509", "TOY_802",
            "TOY_880", "VAC_337", "WW_434",
        ] {
            let mut g = fixture(&[c]);
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 6 && a[1] == 1)
                .unwrap_or_else(|| panic!("no trade {c}"));
            g.apply(a).unwrap_or_else(|e| panic!("trade {c} {e}"));
        }
    }
    #[test]
    fn historical_pool_all_minions_have_expansions() {
        let b = book();
        for &c in b.faces.keys().chain(b.assembled.keys()) {
            let f = b.face(c).unwrap();
            if f.kind == "minion" && f.card.playable() {
                assert!(
                    b.minion_sets.contains_key(c) || b.minion_sets.contains_key(b.printing(c)),
                    "{c}"
                );
            }
        }
    }
    #[test]
    fn historical_pool_every_face_can_enter_and_return() {
        let b = book();
        for key in ["wave", "past_minion"] {
            assert_eq!(b.pools[key], b.playable_history[key]);
        }
        for &name in &b.pools["past_minion"] {
            let f = b.face(name).unwrap();
            assert!(
                f.card.playable() && f.kind == "minion" && b.minion_sets.contains_key(name),
                "{name}"
            );
            let mut g = fixture(&[]);
            let x = g
                .spawn(0, name, 0)
                .unwrap_or_else(|e| panic!("summon {name} {e}"));
            g.flush().unwrap_or_else(|e| panic!("flush {name} {e}"));
            if g.p[0].board.contains(&x) {
                g.return_minion(0, x, 0, 0)
                    .unwrap_or_else(|e| panic!("return {name} {e}"));
                assert!(g.p[0].hand.contains(&x), "{name}");
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_182", 0).unwrap();
            g.transform_into(x, name)
                .unwrap_or_else(|e| panic!("transform {name} {e}"));
            assert_eq!(g.e[x].name(), name);
        }
    }
}
