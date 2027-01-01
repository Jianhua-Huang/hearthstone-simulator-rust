//! Printed option spells retain their own cost, school and targeting.
//! They execute one branch without starting a second cast of the parent.
use super::*;

const PAIRS: [(Name, [Name; 2]); 39] = [
    ("AT_037", ["AT_037a", "AT_037b"]),
    ("AV_295", ["AV_295a", "AV_295b"]),
    ("CFM_602", ["CFM_602a", "CFM_602b"]),
    ("DAL_350", ["DAL_350a", "DAL_350b"]),
    ("DRG_311", ["DRG_311b", "DRG_311a"]),
    ("EDR_233", ["EDR_233a", "EDR_233b"]),
    ("EDR_263", ["EDR_263a", "EDR_263b"]),
    ("EDR_463", ["EDR_463a", "EDR_463b"]),
    ("EDR_490", ["EDR_490a", "EDR_490b"]),
    ("EDR_570", ["EDR_570A", "EDR_570B"]),
    ("EDR_813", ["EDR_813a", "EDR_813b"]),
    ("EDR_820", ["EDR_820a", "EDR_820b"]),
    ("EDR_843", ["EDR_843a", "EDR_843b"]),
    ("EDR_872", ["EDR_872A", "EDR_872B"]),
    ("ETC_373", ["ETC_373a", "ETC_373b"]),
    ("ETC_387", ["ETC_387b", "ETC_387c"]),
    ("EX1_154", ["EX1_154a", "EX1_154b"]),
    ("EX1_155", ["EX1_155a", "EX1_155b"]),
    ("EX1_160", ["EX1_160b", "EX1_160a"]),
    ("EX1_164", ["EX1_164a", "EX1_164b"]),
    ("GDB_851", ["GDB_851a", "GDB_851b"]),
    ("GVG_041", ["GVG_041b", "GVG_041a"]),
    ("JAIL_201", ["JAIL_201a", "JAIL_201b"]),
    ("LOE_115", ["LOE_115a", "LOE_115b"]),
    ("NEW1_007", ["NEW1_007b", "NEW1_007a"]),
    ("OG_047", ["OG_047a", "OG_047b"]),
    ("OG_195", ["OG_195a", "OG_195b"]),
    ("REV_311", ["REV_311t2", "REV_311t"]),
    ("RLK_654", ["RLK_654a", "RLK_654b"]),
    ("SCH_612", ["SCH_612a", "SCH_612b"]),
    ("SW_422", ["SW_422a", "SW_422b"]),
    ("TRL_254", ["TRL_254a", "TRL_254b"]),
    ("TSC_650", ["TSC_650a", "TSC_650d"]),
    ("TTN_955", ["TTN_955A", "TTN_955B"]),
    ("ULD_135", ["ULD_135a", "ULD_135b"]),
    ("WON_014", ["WON_014s", "WON_014s2"]),
    ("WW_821", ["WW_821t1", "WW_821t2"]),
    ("YOD_001", ["YOD_001b", "YOD_001c"]),
    ("YOG_529", ["YOG_529a", "YOG_529b"]),
];
fn parts(c: Name) -> Option<[Name; 2]> {
    let base = match c {
        "YOD_001ts" => "YOD_001",
        _ => c
            .strip_prefix("CORE_")
            .or_else(|| c.strip_prefix("Core_"))
            .unwrap_or(c),
    };
    PAIRS.iter().find(|r| r.0 == base).map(|r| r.1)
}
fn parent(child: Name) -> Option<(Name, usize)> {
    PAIRS
        .iter()
        .find_map(|(c, pair)| pair.iter().position(|&x| x == child).map(|k| (*c, k)))
}
fn cast_option(g: &mut Duel, p: Play) -> Checked {
    let (c, k) = parent(g.e[p.id].name()).ok_or(5)?;
    let f = book().face(c)?;
    let arg = if c == "EDR_813" {
        branch(["ants", "bites"][k], 0)
    } else {
        f.card.target.option(c, k, 0)
    };
    g.run_body(
        Play {
            first: k == 0,
            both: false,
            arg,
            ..p
        },
        f,
    )
}
impl Duel {
    pub(super) fn consume_combination(&mut self, i: Seat, id: Id) {
        if self.p[i].extra().next_both && self.e[id].combined_branch().is_some() {
            self.p[i].extra_mut().next_both = false;
        }
    }
    pub(super) fn remember_other_choice(&mut self, i: Seat, id: Id, arg: i32) {
        let e = &self.e[id];
        let Some(pair) = parts(e.name()) else { return };
        let k = if e.name() == "EDR_813" {
            usize::from(arg == branch("bites", 0))
        } else {
            usize::from(!e.f.card.target.first(e.name(), arg, 0))
        };
        self.p[i].extra_mut().other_choice = (!e.selected_both(arg, 0)).then_some(pair[1 - k]);
    }
    pub(super) fn reward_split(&mut self, i: Seat, id: Id) {
        let Some(pair) = parts(self.e[id].name()) else {
            return;
        };
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "DAL_732" && e.hp > 0 && e.dormant == 0 && !e.silent {
                for c in pair {
                    self.reactions
                        .push_back(Reaction::Effect(i, x, Effect::Gain(c)));
                }
            }
        }
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "DAL_732" => Card::default(),
        "DED_003" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| {
                e.f.kind == "spell" && parts(e.name()).is_some()
            }) {
                if let Some(k) = g.p[i].hand.iter().position(|&y| y == x) {
                    let [a, b] = parts(g.e[x].name()).ok_or(5)?;
                    g.p[i].hand.remove(k);
                    g.retire_hand_entry(i, x);
                    g.p[i].grave.push(x);
                    for c in [a, b] {
                        g.gain(i, c)?;
                    }
                }
            }
            Ok(())
        }),
        "AV_210" => Card::script(|g, Play { i, .. }| {
            if let Some(c) = g.p[i].extra().other_choice {
                let x = g.alloc(c)?;
                g.automatic_spell(i, x)?;
            }
            Ok(())
        }),
        "AV_296" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, prices::Price::NextChoose);
            Ok(())
        }),
        "TTN_503" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_both = true;
            Ok(())
        }),
        "ONY_019" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("bribe", 3, false)?;
            g.names(Choice::CombinedDiscovery, id, options);
            Ok(())
        }),
        _ => {
            let (base, k) = parent(c)?;
            let t = match base {
                "EDR_463" if k == 0 => Target::SmallSpellMinion,
                "EDR_813" if k == 1 => Target::SpellMinion,
                _ => cards::definition(base).target.choice_target(k),
            };
            Card::script(cast_option).target(t)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn split_choice_reentry_and_all_physical_options() {
        crate::standard::history_tests::verify_history_plays(
            |c| {
                if parent(c).is_some() {
                    None
                } else {
                    definition(c)
                }
            },
            [6, 0],
        );
        for (base, ab) in PAIRS {
            assert!(book().face(base).unwrap().card.playable(), "{base}");
            for c in ab {
                let mut g = fixture(&[c]);
                g.p[0].mana = 20;
                g.p[0].corpses = 4;
                let y = g.spawn(1, "CS2_231", 0).unwrap();
                let z = g.spawn(0, "CS2_182", 0).unwrap();
                g.e[z].hp -= 1;
                g.e[y].atk = 1;
                let a = g
                    .legal(0)
                    .into_iter()
                    .find(|a| a[0] == 2 && a[1] == 1)
                    .unwrap_or_else(|| panic!("no action {c}"));
                assert_eq!(a[3], -1, "{c}");
                g.apply(a).unwrap_or_else(|e| panic!("failed {c} {e}"));
                if g.wait.is_some() {
                    g.apply([5, 0, 0, 1]).unwrap();
                }
                assert!(g.wait.is_none(), "{c}");
            }
        }
    }
    #[test]
    fn split_choice_copies_are_not_choose_one_and_next_combination_is_consumed() {
        let mut g = fixture(&["TTN_503", "CORE_OG_047", "CORE_OG_047"]);
        g.spawn(0, "DAL_732", 0).unwrap();
        play(&mut g, 1, 0);
        g.apply([2, 1, 0, branch("both", 0)]).unwrap();
        assert_eq!(g.p[0].armor, 8);
        assert_eq!(g.attack(0, g.p[0].hero), 4);
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["CORE_OG_047", "OG_047a", "OG_047b"]
        );
        assert!(g.legal(0).contains(&[2, 1, 0, branch("first", 0)]));
        play(&mut g, 3, 0);
        assert_eq!(g.p[0].armor, 16);
        assert_eq!(g.p[0].hand.len(), 2);
    }
    #[test]
    fn split_choice_unselected_spell_target_and_discount() {
        let mut g = fixture(&["AV_296", "CORE_OG_047", "AV_210"]);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        g.apply([2, 1, 0, branch("first", 0)]).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 8);
        let mut g = fixture(&["DED_003"]);
        let spell = g.alloc("EX1_164").unwrap();
        g.p[0].deck = vec![spell];
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["EX1_164a", "EX1_164b"]
        );
    }
}
