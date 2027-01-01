//! Remixed minions change on entry and on their owner's following turns.
use super::*;

const MUSICIAN: [Name; 4] = ["JAM_033t", "JAM_033t2", "JAM_033t3", "JAM_033t4"];
const TOTEMCARVER: [Name; 4] = ["JAM_012t", "JAM_012t2", "JAM_012t3", "JAM_012t4"];
const DISPENSER: [Name; 4] = ["JAM_000t", "JAM_000t2", "JAM_000t3", "JAM_000t4"];

impl Piece {
    pub(in crate::standard) fn recruit_body(&self) -> bool {
        matches!(
            self.name(),
            "CS2_101t"
                | "CS2_101t2"
                | "CS2_101t3"
                | "CS2_101t4"
                | "CS2_101t5"
                | "CS2_101t6"
                | "CS2_101t7"
                | "CS2_101t8"
                | "VAN_CS2_101t"
        )
    }
}
impl Duel {
    pub(in crate::standard) fn remix_hand(&mut self, x: Id, entry: bool) {
        let c = self.e[x].name();
        if !c.starts_with("JAM_") {
            return;
        }
        let forms = match c {
            "JAM_033" => MUSICIAN,
            "JAM_012" => TOTEMCARVER,
            "JAM_000" => DISPENSER,
            _ if entry => return,
            _ if MUSICIAN.contains(&c) => MUSICIAN,
            _ if TOTEMCARVER.contains(&c) => TOTEMCARVER,
            _ if DISPENSER.contains(&c) => DISPENSER,
            _ => return,
        };
        let skip = forms.iter().position(|&v| v == c);
        let roll = self.rng.below(4 - usize::from(skip.is_some()));
        let next = forms[roll + usize::from(skip.is_some_and(|k| k <= roll))];
        self.e[x].upgrade_hand(next, 0);
        self.e[x].known = false;
    }
}

fn dispense(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let options: Vec<_> = match g.rule_name(id) {
        "JAM_000t" => book().pools["any_spell"]
            .iter()
            .copied()
            .filter(|&c| book().faces[c].school == "frost")
            .collect(),
        "JAM_000t2" => book().pools["toki_minions"]
            .iter()
            .copied()
            .filter(|&c| {
                book().faces[c]
                    .tribes
                    .split(',')
                    .any(|t| matches!(t, "mech" | "all"))
            })
            .collect(),
        "JAM_000t3" => vec!["GAME_005"],
        _ => book().pools["mage_secrets"].clone(),
    };
    for _ in 0..2 {
        let k = if options.len() == 1 {
            0
        } else {
            g.rng.below(options.len())
        };
        g.gain(i, options[k])?;
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    let passive = Card::default();
    Some(match name {
        "JAM_000" | "JAM_012" | "JAM_033" => passive, // forms are selected in hand
        c if MUSICIAN.contains(&c) => passive,
        c if DISPENSER.contains(&c) => Card::script(dispense),
        "JAM_012t" => Card::play(Summon("ETC_105")),
        "JAM_012t2" => Card::play(Summon("EX1_575")),
        "JAM_012t3" => Card::play(Summon("EX1_565")),
        "JAM_012t4" => Card::play(Summon("JAM_010")),
        "EX1_565" => Card {
            aura: Aura::Flametongue,
            ..passive
        },
        "ETC_105" => passive.on(Window::End, BuffRandomHand(2, 2)),
        "TOY_381" => Card {
            aura: Aura::FreePower,
            ..passive
        },
        "AT_032" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .into_iter()
                .any(|x| x != id && g.e[x].tribe("pirate"))
            {
                g.buff(id, 1, 1);
            }
            Ok(())
        }),
        "LOOT_313" => passive, // intrinsic cost
        "AT_075" => Card {
            aura: Aura::RecruitTraining,
            ..passive
        },
        "DMF_235" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                if g.e[x].recruit_body() {
                    g.buff(x, 1, 0);
                    g.e[x].flags |= SHIELD;
                }
            }
            Ok(())
        }),
        "REV_955" => passive.on(Window::Death, Historical(super::wave::Ability::Steward(1))),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn remix_all_faces_and_stored_prices() {
        crate::standard::history_tests::verify_history_plays(definition, [11, 12]);
        for (base, forms) in [
            ("JAM_000", DISPENSER),
            ("JAM_012", TOTEMCARVER),
            ("JAM_033", MUSICIAN),
        ] {
            let mut g = fixture(&[base]);
            let x = g.p[0].hand[0];
            assert!(forms.contains(&g.e[x].name()));
            g.e[x].discount = 1;
            g.buff(x, 2, 2);
            let stats = (g.e[x].atk, g.e[x].hp, g.cost(0, x));
            for _ in 0..12 {
                let prev = g.e[x].name();
                g.hand_start(0);
                assert_ne!(prev, g.e[x].name());
                assert!(forms.contains(&g.e[x].name()));
                assert_eq!(stats, (g.e[x].atk, g.e[x].hp, g.cost(0, x)));
                assert_eq!(g.e[x].flags, g.e[x].f.flags);
            }
        }
    }
    #[test]
    fn remix_dispenses_two_and_summons_exact_totems() {
        for c in DISPENSER {
            let mut g = fixture(&[c]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 2);
            for &x in &g.p[0].hand {
                let e = &g.e[x];
                assert!(match c {
                    "JAM_000t" => e.f.school == "frost",
                    "JAM_000t2" => e.tribe("mech"),
                    "JAM_000t3" => e.name() == "GAME_005",
                    _ => book().pools["mage_secrets"].contains(&e.name()),
                });
            }
        }
        for (c, t) in TOTEMCARVER
            .into_iter()
            .zip(["ETC_105", "EX1_575", "EX1_565", "JAM_010"])
        {
            let mut g = fixture(&[c]);
            play(&mut g, 1, 0);
            let x = g.p[0].board[0];
            let totem = g.p[0].board[1];
            assert_eq!(g.e[totem].name(), t);
            assert_eq!(g.attack(0, x), if t == "EX1_565" { 5 } else { 3 });
            g.silence_minion(totem);
            assert_eq!(g.attack(0, x), 3);
        }
    }
    #[test]
    fn remix_steward_moves_to_next_summoned_recruit_only() {
        let mut g = fixture(&["LOOT_313", "DMF_235"]);
        let s = g.spawn(0, "REV_955", 0).unwrap();
        g.e[s].hp = 0;
        g.deaths().unwrap();
        let trainer = g.spawn(0, "AT_075", 0).unwrap();
        let a = g.spawn(0, "CS2_101t", 1).unwrap();
        let b = g.spawn(0, "CS2_101t", 2).unwrap();
        assert_eq!((g.attack(0, a), g.e[a].hp, g.attack(0, b)), (6, 4, 3));
        assert_ne!(g.board_flags(0, a) & TAUNT, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
        play(&mut g, 2, 0);
        g.silence_minion(trainer);
        assert_eq!(g.attack(0, a), 5);
        assert_eq!(g.board_flags(0, a) & TAUNT, 0);
        assert!(g.e[a].has(SHIELD) && g.e[b].has(SHIELD));
        g.e[a].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[b].atk, 2);
        let next = g.spawn(0, "CS2_101t", 0).unwrap();
        assert_eq!(g.e[next].atk, 4);
    }
    #[test]
    fn remix_free_power_and_smuggler_require_live_providers() {
        let mut g = fixture(&["AT_032", "CS2_182", "CS2_182", "CS2_182", "CS2_182"]);
        let angel = g.spawn(0, "TOY_381", 0).unwrap();
        assert_eq!(g.cost(0, g.p[0].power), 0);
        g.silence_minion(angel);
        assert_eq!(g.cost(0, g.p[0].power), 2);
        g.spawn(0, "AT_029", 1).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[2]].atk, 5);
    }
}
