use super::*;

impl Duel {
    pub(in crate::standard) fn update_reflections(&mut self, i: Seat, f: &'static Face) {
        for &x in &self.p[i].hand {
            if self.e[x].extra().shadow_reflection {
                let old = &self.e[x];
                let mut next = Piece {
                    temporary: true,
                    face_replaced: true,
                    order: old.order,
                    hand_entry_turn: old.hand_entry_turn,
                    cost_origin: self.order,
                    ..Piece::new(f)
                };
                next.extra_mut().shadow_reflection = true;
                self.e[x] = next;
            }
        }
    }
    pub(in crate::standard) fn shadow_reflection(&mut self, i: Seat) -> Checked {
        if self.aura_active(0, Aura::PowerOff) || self.aura_active(1, Aura::PowerOff) {
            return Ok(());
        }
        let x = self.gain_temporary(i, "ICC_827t", 0)?;
        self.e[x].extra_mut().shadow_reflection = true;
        Ok(())
    }
    pub(in crate::standard) fn clear_reflections(&mut self, i: Seat) {
        let ids: Vec<_> = self.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| self.e[x].extra().shadow_reflection)
            .collect();
        for x in ids {
            self.p[i].hand.retain(|&y| x != y);
            self.retire_hand_entry(i, x);
        }
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "ICC_827" => Card::script(|g, Play { i, .. }| {
            let hero = g.p[i].hero;
            g.e[hero].flags |= STEALTH;
            g.e[hero].hide_until_start = true;
            Ok(())
        }),
        "ICC_827p" | "ICC_827t" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "AV_238" | "WW_300" => Card::default().on(Window::OpponentPlayed, AttackPlayed(0)),
        "SCH_708" => Card::default().on(Window::Death, Gain("SCH_708t")),
        "SCH_708t" | "YOD_006" | "TID_080" => Card::default(),
        "BT_717" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 2);
                if g.e[t].hp <= 0 && g.living(i, id) {
                    g.e[id].flags |= STEALTH;
                }
            }
            Ok(())
        })
        .target(Target::Character),
        "CFM_694" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 2, 2);
            }
            Ok(())
        })
        .target(Target::StealthIfAny),
        "NEW1_014" => Card::script(|g, Play { t, .. }| {
            if t != 0 && !g.e[t].has(STEALTH) {
                g.e[t].flags |= STEALTH;
                g.e[t].hide_until_start = true;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "SW_413" => Card::default().on(Window::AttackedMinion, Grant(STEALTH)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn stealth_valeera_first_reflection_and_hero_window() {
        let mut g = fixture(&["ICC_827", "CS2_171"]);
        play(&mut g, 1, 0);
        let x = g.p[0].hand[1];
        assert_eq!(g.e[x].name(), "ICC_827t");
        assert!(!g
            .legal(0)
            .iter()
            .any(|a| a[0] == 2 && a[1] == 2 || a[0] == 3));
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].name(), "CS2_171");
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(!g.p[0].hand.contains(&x));
        let y = g.gain(1, "CS2_029").unwrap();
        g.p[1].mana = 10;
        assert!(!g
            .legal(1)
            .iter()
            .any(|a| a[0] == 2 && g.p[1].hand[a[1] as usize - 1] == y && a[2] == 1));
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(!g.e[g.p[0].hero].has(STEALTH));
        assert_eq!(g.e[g.p[0].hand[0]].name(), "ICC_827t");
        g.install(0, "HERO_08bp").unwrap();
        assert!(!g.p[0]
            .hand
            .iter()
            .any(|&x| g.e[x].extra().shadow_reflection));
    }
    #[test]
    fn stealth_reflection_uses_fresh_price_and_can_be_played() {
        let mut g = fixture(&["CS2_182"]);
        g.e[g.p[0].hand[0]].discount = 2;
        g.install(0, "ICC_827p").unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 2);
        assert!(!g.e[g.p[0].board[1]].extra().shadow_reflection);
    }
    #[test]
    fn stealth_ambush_uses_enemy_entry_and_poison() {
        for c in ["WW_300", "AV_238"] {
            let mut g = fixture(&["CS2_182"]);
            let trap = g.spawn(1, c, 0).unwrap();
            play(&mut g, 1, 0);
            assert!(g.p[1].grave.contains(&trap));
            assert_eq!(g.p[0].board.len(), usize::from(c == "AV_238"));
        }
    }
    #[test]
    fn stealth_hero_minion_and_ambusher_attack() {
        for c in ["TID_080", "SW_413", "YOD_006"] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            let t = g.spawn(1, "CS2_182", 0).unwrap();
            g.e[t].atk = 1;
            g.combat(0, x, t).unwrap();
            g.flush().unwrap();
            match c {
                "TID_080" => assert_eq!((g.e[x].hp, g.e[t].hp), (2, 1)),
                "SW_413" => assert!(g.e[x].has(STEALTH)),
                _ => assert_eq!(g.p[0].temp, 1),
            }
        }
    }
    #[test]
    fn stealth_buffs_and_rattle() {
        let mut g = fixture(&["BT_717", "CFM_694", "NEW1_014"]);
        g.p[0].mana = 20;
        g.spawn(1, "CS2_171", 0).unwrap();
        play(&mut g, 1, 20);
        let x = g.p[0].board[0];
        assert!(g.e[x].has(STEALTH));
        play(&mut g, 1, 10);
        assert_eq!(g.e[x].atk, 7);
        play(&mut g, 1, 11);
        let y = g.p[0].board[1];
        assert!(g.e[y].hide_until_start);
        let z = g.spawn(0, "SCH_708", 0).unwrap();
        g.e[z].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "SCH_708t");
    }
}
