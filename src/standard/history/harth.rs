//! Harth's fixed hands. Roll a class first, then a rune for Death Knight.
use super::*;
const HANDS: [[Name; 8]; 13] = [
    [
        "RLK_051",
        "RLK_125",
        "CORE_RLK_087",
        "RLK_730",
        "RLK_720",
        "LEG_RLK_071",
        "CORE_RLK_706",
        "RLK_741",
    ],
    [
        "RLK_042",
        "RLK_025",
        "RLK_015",
        "RLK_512",
        "TSC_052",
        "RLK_713",
        "RLK_223",
        "CORE_RLK_063",
    ],
    [
        "RLK_958", "TSC_069", "RLK_061", "RLK_018", "RLK_970", "RLK_062", "RLK_225", "RLK_707",
    ],
    [
        "TOY_400t3",
        "TOY_400t8",
        "TOY_401t2",
        "TOY_400t6",
        "TOY_400t4",
        "TOY_400t7",
        "TOY_401t",
        "TOY_400t5",
    ],
    [
        "EX1_161", "LOOT_051", "LOOT_054", "LOOT_392", "ICC_054", "GIL_198", "ICC_832", "LOOT_541",
    ],
    [
        "EX1_533", "EX1_610", "EX1_611", "LOOT_079", "KAR_004", "KAR_006", "LOOT_080", "ICC_828",
    ],
    [
        "CS2_031", "CS2_024", "EX1_295", "CS2_026", "CS2_029", "NEW1_021", "EX1_559", "EX1_561",
    ],
    [
        "BT_020", "SCH_248", "BT_025", "BT_011", "BT_026", "BT_334", "YOP_011", "BT_024",
    ],
    [
        "DRG_303", "DRG_300", "DRG_050", "DRG_242", "DRG_246", "DRG_099", "BT_198", "DRG_660",
    ],
    [
        "EX1_144",
        "CORE_EX1_145",
        "BRM_007",
        "EX1_049",
        "EX1_050",
        "LOE_077",
        "GVG_069",
        "NEW1_004",
    ],
    [
        "UNG_205", "LOOT_373", "LOOT_516", "GIL_622", "ICC_466", "UNG_025", "LOOT_358", "GIL_820",
    ],
    [
        "LOOT_017", "ICC_041", "EX1_310", "LOOT_161", "EX1_564", "LOOT_420", "LOOT_368", "ICC_831",
    ],
    [
        "EX1_607",
        "CORE_CS2_108",
        "EX1_400",
        "EX1_604",
        "EX1_084",
        "FP1_021",
        "BRM_028",
        "BRM_019",
    ],
];
const DEVASTATIONS: [Name; 4] = ["DRG_099t1", "DRG_099t2", "DRG_099t3", "DRG_099t4"];
impl Duel {
    fn legendary_hand(&mut self, i: Seat, hand: usize) -> Checked {
        self.p[i].extra_mut().harth_used = true;
        for x in self.hide_hand(i) {
            self.retire_hand_entry(i, x);
        }
        for c in HANDS[hand] {
            self.gain(i, c)?;
        }
        Ok(())
    }
    fn priest_minion(&mut self, i: Seat) -> Checked {
        let rows = book().pools["opponent_class1"]
            .iter()
            .copied()
            .filter(|c| book().faces[c].kind == "minion")
            .collect();
        if let Some(c) = self.pick_from(rows, 1).pop() {
            self.gain(i, c)?;
        }
        Ok(())
    }
    fn invoke_priest(&mut self, i: Seat) -> Checked {
        if !self.p[i].extra().priest_galakrond {
            return Ok(());
        }
        self.p[i].extra_mut().invokes += 1;
        let p = &self.p[i];
        for &x in p.hand.iter().chain(&p.deck) {
            let e = &mut self.e[x];
            let next = match e.name() {
                "DRG_660" if e.progress >= 1 => Some("DRG_660t2"),
                "DRG_660t2" if e.progress >= 1 => Some("DRG_660t3"),
                "DRG_660" | "DRG_660t2" => {
                    e.progress += 1;
                    None
                }
                _ => None,
            };
            if let Some(c) = next {
                e.upgrade_hand(c, 0);
            }
        }
        self.priest_minion(i)
    }
    pub(in crate::standard) fn devastation(&mut self, i: Seat, id: Id, c: Name) -> Checked {
        match c {
            "DRG_099t1" => {
                self.ability_damage(i, id, self.p[1 - i].hero, 5);
                self.heal(i, self.p[i].hero, 5);
            }
            "DRG_099t2" => self.spawn_by_card(i, i, "DRG_099t2t", usize::MAX)?,
            "DRG_099t3" => self.perform(i, id, Effect::BuffOtherAllies(2), usize::MAX)?,
            "DRG_099t4" => self.perform(i, id, Effect::OthersDamage(5), usize::MAX)?,
            _ => return Err(5),
        }
        self.deaths()
    }
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "DAL_095" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = g.p[i]
                    .hand
                    .iter()
                    .filter(|&&x| g.e[x].f.kind == "spell")
                    .count();
                g.buff(id, n as i64, 0);
            }
            Ok(())
        }),
        "DRG_058" | "DRG_099t2t" | "DRG_238ht" => Card::default(),
        "GIFT_01" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().harth_used {
                return Ok(());
            }
            let class = g.rng.below(11);
            let hand = if class == 0 {
                g.rng.below(3)
            } else {
                class + 2
            };
            g.legendary_hand(i, hand)
        }),
        "DRG_660" | "DRG_660t2" | "DRG_660t3" => Card::script(|g, Play { i, id, .. }| {
            let n = match g.rule_name(id) {
                "DRG_660t3" => 4,
                "DRG_660t2" => 2,
                _ => 1,
            };
            let targets = g.minions(1 - i);
            for t in g.pick_from(targets, n) {
                g.destroy_by(id, t);
            }
            if n == 4 {
                g.perform(i, id, Effect::Equip("DRG_238ht"), usize::MAX)?;
            }
            g.deaths()
        }),
        "DRG_238p5" => Card::script(|g, Play { i, .. }| g.priest_minion(i)),
        "DRG_303" | "DRG_050" | "DRG_242" => Card::script(|g, Play { i, .. }| g.invoke_priest(i)),
        "DRG_246" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.invoke_priest(i)?;
            g.deaths()
        })
        .target(Target::SpellMinion),
        "DRG_300" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().invokes >= 2 {
                for &x in &g.p[i].hand {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "DRG_099" => Card::script(|g, Play { i, id, .. }| {
            if g.e[g.p[i].hero].name().starts_with("DRG_660") {
                g.names(Choice::Devastation, id, DEVASTATIONS.to_vec());
            } else {
                g.tutor_matching(i, false, |e| e.name().starts_with("DRG_660"));
            }
            Ok(())
        }),
        "DRG_099t1" | "DRG_099t2" | "DRG_099t3" | "DRG_099t4" => {
            Card::script(|g, Play { i, id, .. }| g.devastation(i, id, g.rule_name(id)))
        }
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn harth_all_hands_registered_and_playable() {
        for (k, row) in HANDS.iter().enumerate() {
            let mut g = fixture(&["CS2_171"]);
            g.legendary_hand(0, k).unwrap();
            let names: Vec<_> = g.p[0].hand.iter().map(|&x| g.e[x].name()).collect();
            assert_eq!(&names, row);
            for &c in row {
                let mut g = fixture(&[c]);
                g.p[0].mana = 20;
                g.spawn(0, "CS2_182", 0).unwrap();
                let target = g.spawn(1, "CS2_182", 0).unwrap();
                // Execute requires a wounded enemy.
                if c == "CORE_CS2_108" {
                    g.e[target].hp -= 1;
                }
                let action = g
                    .legal(0)
                    .into_iter()
                    .find(|a| a[0] == 2 && a[1] == 1)
                    .unwrap_or_else(|| panic!("{c}"));
                g.apply(action).unwrap_or_else(|e| panic!("{c} {e}"));
            }
        }
    }
    #[test]
    fn harth_bounce_uses_player_limit() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "GIFT_01", 0).unwrap();
        assert!(g.p[0].hand.is_empty());
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 1, 0);
        let saved = g.p[0].hand.clone();
        assert_eq!(saved.len(), 8);
        g.gain(0, "GIFT_01").unwrap();
        g.p[0].mana = 10;
        play(&mut g, 9, 0);
        assert_eq!(g.p[0].hand, saved);
    }
    #[test]
    fn harth_invocations_upgrade_and_kronx_offers_four() {
        for k in 0..4 {
            let mut g = fixture(&[
                "DRG_303", "DRG_050", "DRG_242", "DRG_246", "DRG_660", "DRG_099",
            ]);
            g.p[0].mana = 40;
            for _ in 0..5 {
                g.spawn(1, "CS2_182", 0).unwrap();
            }
            play(&mut g, 1, 0);
            play(&mut g, 1, 0);
            assert_eq!(g.e[g.p[0].hand[2]].name(), "DRG_660t2");
            play(&mut g, 1, 0);
            play(&mut g, 1, 20);
            assert_eq!(g.e[g.p[0].hand[0]].name(), "DRG_660t3");
            assert_eq!(g.p[0].hand.len(), 6);
            play(&mut g, 1, 0);
            assert!(g.p[1].board.is_empty());
            assert_eq!(g.e[g.p[0].weapon].name(), "DRG_238ht");
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1 << k]).unwrap();
            match k {
                0 => assert_eq!(g.e[g.p[1].hero].hp, 25),
                1 => assert!(g.controlled(0, "DRG_099t2t")),
                2 => assert_eq!(g.e[g.p[0].board[0]].atk, 3),
                _ => assert_eq!(g.p[0].board.len(), 1),
            }
        }
    }
    #[test]
    fn harth_conditional_attack_tracks_hand_or_freezes_on_play() {
        let mut g = fixture(&["DAL_095", "GAME_005", "DRG_300"]);
        let x = g.spawn(0, "DRG_058", 0).unwrap();
        let base = g.e[x].atk;
        assert_eq!(g.attack(0, x), base + 2);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, x), base);
        assert_eq!(g.e[g.p[0].board[1]].atk, 2);
    }
}
