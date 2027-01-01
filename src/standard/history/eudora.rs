use super::*;

// The two forms created by transformation and assembly aren't discovery options.
const LOOT: [Name; 28] = [
    "VAC_464t2",
    "VAC_464t3",
    "VAC_464t4",
    "VAC_464t5",
    "VAC_464t6",
    "VAC_464t7",
    "VAC_464t8",
    "VAC_464t9",
    "VAC_464t10",
    "VAC_464t11",
    "VAC_464t12",
    "VAC_464t14",
    "VAC_464t15",
    "VAC_464t16",
    "VAC_464t17",
    "VAC_464t18",
    "VAC_464t19",
    "VAC_464t20",
    "VAC_464t21",
    "VAC_464t22",
    "VAC_464t23",
    "VAC_464t24",
    "VAC_464t25",
    "VAC_464t26",
    "VAC_464t27",
    "VAC_464t28",
    "VAC_464t29",
    "VAC_464t30",
];

pub(super) fn original(c: Name) -> Name {
    match c {
        "VAC_464t10" => "ONY_005ta10",
        "VAC_464t11" => "ONY_005ta11",
        "VAC_464t12" => "ONY_005ta13",
        "VAC_464t14" => "ONY_005tb1",
        "VAC_464t15" => "ONY_005tb2",
        "VAC_464t16" => "ONY_005tb4",
        "VAC_464t17" => "ONY_005tb5",
        "VAC_464t18" => "ONY_005tb7",
        "VAC_464t19" => "ONY_005tb8",
        "VAC_464t2" => "ONY_005ta1",
        "VAC_464t20" => "ONY_005tb9",
        "VAC_464t21" => "ONY_005tb12",
        "VAC_464t22" => "ONY_005tb13",
        "VAC_464t23" => "ONY_005tc1",
        "VAC_464t24" => "ONY_005tc2",
        "VAC_464t25" => "ONY_005tc3",
        "VAC_464t26" => "ONY_005ta12",
        "VAC_464t27" => "ONY_005ta9",
        "VAC_464t27t" => "ONY_005ta9t",
        "VAC_464t28" => "ONY_005tb14",
        "VAC_464t29" => "ONY_005tc5",
        "VAC_464t3" => "ONY_005ta2",
        "VAC_464t30" => "ONY_005tc6",
        "VAC_464t31" => "ONY_005tc7",
        "VAC_464t4" => "ONY_005ta3",
        "VAC_464t5" => "ONY_005ta4",
        "VAC_464t6" => "ONY_005ta5",
        "VAC_464t7" => "ONY_005ta6",
        "VAC_464t8" => "ONY_005ta7",
        "VAC_464t9" => "ONY_005ta8",
        _ => c,
    }
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "ETC_408" => Card::script(|g, Play { i, id, .. }| {
            let n = amalgam::distinct_types(&g.p[i].completed_types) as i64;
            if g.living(i, id) {
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "VAC_464" => Card::script(|g, Play { i, .. }| {
            if g.quest_allowed(i, &book().faces["VAC_464t"]) {
                let x = g.alloc("VAC_464t")?;
                g.start_quest(i, x);
            }
            Ok(())
        }),
        "VAC_464t22" => Card::default().on(Window::Death, Effect::SummonAtSource("VAC_464t22")),
        _ if c.starts_with("VAC_464t") => return super::treasures::definition(original(c)),
        _ => return None,
    })
}
impl Duel {
    pub(in crate::standard) fn eudora_offer(&mut self, i: Seat, source: Id, first: bool) {
        let opts = self
            .pick_from(LOOT.to_vec(), 3)
            .into_iter()
            .map(|c| (c, 0))
            .collect();
        self.offer_for(i, Choice::Eudora(first), source, opts);
    }
    pub(in crate::standard) fn assemble_quel_delar(&mut self, i: Seat, id: Id) {
        let mate = if self.e[id].name() == "VAC_464t29" {
            "VAC_464t30"
        } else {
            "VAC_464t29"
        };
        let Some(other) = self.p[i]
            .hand
            .iter()
            .copied()
            .find(|&x| self.e[x].name() == mate)
        else {
            return;
        };
        self.p[i].hand.retain(|&x| x != other);
        self.retire_hand_entry(i, other);
        self.e[id] = Piece {
            starting_owner: self.e[id].starting_owner,
            face_replaced: true,
            cost_origin: self.order,
            ..Piece::new(&book().faces["VAC_464t31"])
        };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn eudora_other_class_sidequest_counts_only_later_plays() {
        let mut g = fixture(&["VAC_464", "CS2_171", "CS2_101t", "CS2_101t", "CS2_029"]);
        g.p[0].mana = 20;
        play(&mut g, 1, 0);
        let q = g.p[0].quests[0];
        assert!(!g.e[q].f.main_quest());
        play(&mut g, 1, 0);
        assert_eq!(g.e[q].progress, 0);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[q].progress, 2);
        let a = g.legal(0).into_iter().find(|a| a[0] == 2).unwrap();
        g.apply(a).unwrap();
        for _ in 0..2 {
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert!(g.p[0].quests.is_empty());
        assert!(g.p[0]
            .hand
            .iter()
            .all(|&x| LOOT.contains(&g.e[x].name()) || g.e[x].name() == "VAC_464t31"));
        assert!(!g.p[0].hand.is_empty());
    }
    #[test]
    fn eudora_loot_executes_and_assembles_in_either_order() {
        for &c in &LOOT {
            let mut g = fixture(&[c]);
            g.p[0].mana = 20;
            g.spawn(0, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("{c}"));
            g.apply(a).unwrap();
            if c == "VAC_464t22" {
                let x = *g.p[0].board.iter().find(|&&x| g.e[x].name() == c).unwrap();
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
                assert_eq!(g.p[0].board.len(), 2);
                assert!(g.p[0].board.iter().any(|&y| y != x && g.e[y].name() == c));
            }
        }
        for parts in [["VAC_464t29", "VAC_464t30"], ["VAC_464t30", "VAC_464t29"]] {
            let mut g = fixture(&parts);
            assert_eq!(g.p[0].hand.len(), 1);
            play(&mut g, 1, 0);
            assert_eq!(g.e[g.p[0].weapon].name(), "VAC_464t31");
        }
    }
    #[test]
    fn eudora_slider_counts_distinct_minion_types() {
        let mut g = fixture(&["CS2_171", "CS2_171", "CS2_168", "ETC_408"]);
        for _ in 0..4 {
            play(&mut g, 1, 0);
        }
        let e = &g.e[g.p[0].board[3]];
        assert_eq!((e.atk, e.hp), (4, 5));
    }
}
