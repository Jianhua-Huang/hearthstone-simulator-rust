//! Historical upgrades use the existing Forge, Corrupt, Miniaturize and spellburst hooks.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Sludge,
    BeastCopy,
    Acolyte,
    TeamShield,
    StarGrazer,
}

impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat) -> Checked {
        match self {
            Self::Sludge => {
                if g.p[i].deck.len() < 99 {
                    let x = g.alloc("WW_044t")?;
                    g.p[i].deck.push(x);
                }
            }
            Self::BeastCopy => {
                let options: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                    .collect();
                if !options.is_empty() {
                    let x = options[g.rng.below(options.len())];
                    let y = g.copy_to_hand(i, x)?;
                    if y != 0 && g.p[i].hand.contains(&y) {
                        g.e[y].discount += 3;
                    }
                }
            }
            Self::Acolyte => {
                if g.p[i].board.len() < 7 {
                    let options: Vec<_> = g
                        .minions(1 - i)
                        .into_iter()
                        .filter(|&x| g.attack(1 - i, x) <= 2)
                        .collect();
                    if !options.is_empty() {
                        let x = options[g.rng.below(options.len())];
                        g.take_control(i, x);
                    }
                }
            }
            Self::TeamShield => {
                for x in g.minions(i) {
                    g.e[x].flags |= SHIELD;
                }
            }
            Self::StarGrazer => {
                g.gain_armor(i, 8);
                g.e[g.p[i].hero].turn_bonus += 8;
            }
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let reward = |r| Historical(Ability::Upgrade(r));
    Some(match name {
        "AV_123" => passive.on(HonorableKill, NextPowerFree),
        "AV_132" => passive.on(HonorableKill, DamageHero(8)),
        "BAR_328" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.tutor_matching(i, false, |e| {
                    e.f.kind == "minion"
                        && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                });
            }
            Ok(())
        })
        .when(Condition::Outcast),
        "BAR_748" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(1 - i) {
                if g.e[x].freeze {
                    g.ability_damage(i, id, x, 4);
                } else {
                    g.apply_freeze(x);
                }
            }
            Ok(())
        }),
        "WORK_023" => passive.on(Damaged, Armor(3)),
        "SW_056" => Card::script(|g, Play { i, .. }| {
            g.heal(i, g.p[i].hero, g.p[i].hand.len() as i32);
            Ok(())
        }),
        "ULD_212" => Card::script(|g, Play { i, id, .. }| {
            let j = 1 - i;
            if g.p[j].board.len() < 7 {
                if let Some(x) = g.random_hand_minion(j) {
                    g.p[j].hand.retain(|&y| y != x);
                    g.recruit(i, j, x, usize::MAX)?;
                    if g.living(i, id) && g.living(j, x) && g.e[x].dormant == 0 {
                        g.combat(i, id, x)?;
                    }
                }
            }
            Ok(())
        }),
        "YOG_521" => Card::script(|g, Play { i, .. }| {
            if g.p[i].cast_history.len() >= 5 {
                g.e[g.p[i].hero].turn_bonus += 4;
            }
            Ok(())
        }),
        "JAM_034" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].next_tax += 2;
            Ok(())
        })
        .hand(HandAction::Trade),
        "WW_041" => Card::play(reward(Reward::Sludge)).on(Death, reward(Reward::Sludge)),
        "WW_332" => passive.on(Death, ShuffleCopies("WW_331t", 2, true)),
        "SCH_241" => Card {
            spellburst: SplitEnemyMinions(4),
            ..passive
        },
        "SCH_120" => Card {
            spellburst: reward(Reward::Acolyte),
            ..passive
        },
        "YOP_010" => Card {
            dormant_turns: 2,
            spellburst: reward(Reward::TeamShield),
            ..passive
        },
        "GDB_855" => Card {
            spellburst: reward(Reward::StarGrazer),
            ..passive
        },

        "NX2_010" | "NX2_051" | "RLK_518" | "RLK_955" => Card::script(|g, Play { i, id, .. }| {
            let (threshold, n, flags) = match g.e[id].name() {
                "NX2_010" => (11, 4, CHARGE),
                "NX2_051" => (6, 0, REBORN),
                "RLK_518" => (8, 2, SHIELD),
                "RLK_955" => (7, 2, 0),
                _ => return Ok(()),
            };
            if g.p[i].max >= threshold && g.living(i, id) {
                g.buff(id, n, n);
                g.e[id].flags |= flags;
            }
            Ok(())
        }),
        "NX2_021" => Card::script(|g, Play { i, id, .. }| {
            g.perform(
                i,
                id,
                if g.p[i].max >= 7 {
                    HealHero(5)
                } else {
                    OwnHeroDamage(5)
                },
                usize::MAX,
            )
        }),
        "RLK_219" => Card::script(|g, Play { i, id, .. }| {
            g.perform(
                i,
                id,
                HealAllies(if g.p[i].max >= 6 { 6 } else { 3 }),
                usize::MAX,
            )
        }),
        "RLK_221" => Card::script(|g, Play { i, .. }| match g.p[i].max {
            10.. => g.summon_from_tier(i, 8, 1),
            5..=9 => g.summon_from_tier(i, 3, 1),
            _ => Ok(()),
        }),
        "RLK_951" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                if g.p[i].max >= 6 {
                    let lost = g.silence_minion(t);
                    g.refresh_team(1 - i);
                    if lost {
                        g.observe(1 - i, |w, _| w == FriendlyShieldLost);
                    }
                }
                g.apply_freeze(t);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),

        "TOY_312" | "TOY_312t" => passive.on(HonorableKill, Draw(1)),
        "TOY_351" | "TOY_351t" => passive.on(Death, reward(Reward::BeastCopy)),
        "TOY_811" | "TOY_811t" => passive,
        "TOY_915" | "TOY_915t" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_bonus += 2;
                g.e[t].immune_turn = g.turn;
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("demon")),
        "TTN_042" => passive.hand(HandAction::Forge("TTN_042t")),
        "TTN_042t" | "TTN_801t1" | "TTN_801t2" => passive,
        "TTN_801" => passive
            .on(NatureFinished, Summon("TTN_801t1"))
            .hand(HandAction::Forge("TTN_801t")),
        "TTN_801t" => passive.on(NatureFinished, Summon("TTN_801t2")),

        "DMF_073" | "DMF_073t" | "DMF_078" | "DMF_078t" | "DMF_083" | "DMF_083t" | "DMF_184"
        | "DMF_184t" | "DMF_517" | "DMF_517a" | "YOP_025" | "YOP_025t" | "DMF_703t2" => passive,
        "DMF_082" | "DMF_082t" => Card {
            friendly_attack: 1,
            ..passive
        },
        "DMF_163" => Card::play(TankCopies),
        "DMF_163t" => Card::script(|g, Play { i, id, .. }| {
            for _ in g.p[i].board.len()..7 {
                if !g.living(i, id) || g.p[i].board.len() == 7 {
                    break;
                }
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "DMF_174" => cards::definition("LOOT_291"),
        "DMF_174t" => Card::script(super::combat::strike::<4>).target(Target::Character),
        "DMF_703" => Card::play(Summon("DMF_703t2")),
        "DMF_703t" => Card::play(SummonMany("DMF_703t2", 2)),
        "YOP_003" => Card::play(ShuffleCopies("SCH_307t", 2, false)),
        "YOP_003t" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, ShuffleCopies("SCH_307t", 2, false), usize::MAX)?;
            g.draw(i);
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::{
        history_tests::verify_history_plays,
        reaction_tests::{fixture, play},
    };

    #[test]
    fn all_forms_are_playable() {
        verify_history_plays(definition, [40, 20]);
    }

    #[test]
    fn real_corrupt_upgrades_the_same_held_piece() {
        for (name, form) in [
            ("DMF_073", "DMF_073t"),
            ("DMF_078", "DMF_078t"),
            ("DMF_082", "DMF_082t"),
            ("DMF_083", "DMF_083t"),
            ("DMF_163", "DMF_163t"),
            ("DMF_174", "DMF_174t"),
            ("DMF_184", "DMF_184t"),
            ("DMF_517", "DMF_517a"),
            ("DMF_703", "DMF_703t"),
            ("YOP_003", "YOP_003t"),
            ("YOP_025", "YOP_025t"),
        ] {
            let mut g = fixture(&["CS2_232", name]);
            let x = g.p[0].hand[1];
            if g.e[x].f.cost >= 8 {
                g.e[x].discount = 2;
            }
            g.buff(x, 1, 1);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand, [x]);
            let f = book().faces[form];
            assert_eq!(
                (g.e[x].name(), g.e[x].atk, g.e[x].hp),
                (form, f.atk + 1, f.hp + 1),
                "{name}"
            );
            if name == "DMF_078" {
                assert_eq!(g.cost(0, x), 0);
            }
            if name == "DMF_163" {
                g.p[0].mana = 10;
                play(&mut g, 1, 0);
                assert_eq!(g.p[0].board.len(), 7);
            }
        }
    }

    #[test]
    fn miniatures_are_once_per_full_sized_play() {
        for (name, mini) in [
            ("TOY_811", "TOY_811t"),
            ("TOY_312", "TOY_312t"),
            ("TOY_351", "TOY_351t"),
            ("TOY_915", "TOY_915t"),
        ] {
            let mut g = fixture(&[name]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 1, "{name}");
            let x = g.p[0].hand[0];
            assert_eq!(
                (g.e[x].name(), g.e[x].atk, g.e[x].hp, g.cost(0, x)),
                (mini, 1, 1, 1)
            );
            play(&mut g, 1, 0);
            assert!(g.p[0].hand.is_empty());
        }
        let mut g = fixture(&[]);
        let beast = g.alloc("OG_152").unwrap();
        g.p[0].deck = vec![beast];
        let egg = g.spawn(0, "TOY_351t", 0).unwrap();
        g.e[egg].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].deck, [beast]);
        let copy = g.p[0].hand[0];
        assert_ne!(copy, beast);
        assert_eq!((g.e[copy].name(), g.cost(0, copy)), ("OG_152", 4));
    }

    #[test]
    fn forged_and_unforged_nature_triggers() {
        for forged in [false, true] {
            let mut g = fixture(&["TTN_801", "DMF_058"]);
            if forged {
                g.apply([6, 1, 0, 2]).unwrap();
            }
            play(&mut g, 1, 0);
            play(&mut g, 1, 0);
            let x = g.p[0].board[1];
            assert_eq!(
                g.e[x].name(),
                if forged { "TTN_801t2" } else { "TTN_801t1" }
            );
            assert_eq!(g.e[x].has(RUSH), forged);
        }
        let mut g = fixture(&["TTN_042"]);
        let x = g.p[0].hand[0];
        g.apply([6, 1, 0, 2]).unwrap();
        assert_eq!(
            (g.e[x].name(), g.e[x].atk, g.e[x].hp, g.p[0].mana),
            ("TTN_042t", 6, 5, 8)
        );
    }

    #[test]
    fn manathirst_uses_maximum_not_unspent_mana() {
        for (name, threshold, bonus, flag) in [
            ("NX2_010", 11, 4, CHARGE),
            ("NX2_051", 6, 0, REBORN),
            ("RLK_518", 8, 2, SHIELD),
            ("RLK_955", 7, 2, 0),
        ] {
            for max in [threshold - 1, threshold] {
                let mut g = fixture(&[name]);
                let x = g.p[0].hand[0];
                let atk = g.e[x].atk;
                g.p[0].max = max;
                g.p[0].mana = g.e[x].f.cost;
                play(&mut g, 1, 0);
                assert_eq!(
                    g.e[x].atk,
                    atk + if max == threshold { bonus } else { 0 },
                    "{name}"
                );
                if flag != 0 {
                    assert_eq!(g.e[x].has(flag), max == threshold, "{name}");
                }
            }
        }
        for max in [5, 6] {
            let mut g = fixture(&["RLK_951"]);
            g.p[0].max = max;
            let y = g.spawn(1, "OG_145", 0).unwrap();
            play(&mut g, 1, 20);
            assert!(g.e[y].freeze);
            assert_eq!(g.e[y].silent, max == 6);
            assert_eq!(g.e[y].has(SHIELD), max == 5);
        }
    }

    #[test]
    fn freeze_damage_recruitment_and_hand_size() {
        let mut g = fixture(&["BAR_748", "SW_056", "CS2_182"]);
        let hero = g.p[0].hero;
        g.e[hero].hp = 20;
        let frozen = g.spawn(1, "WORK_023", 0).unwrap();
        let other = g.spawn(1, "CS2_182", 1).unwrap();
        g.apply_freeze(frozen);
        play(&mut g, 1, 0);
        assert_eq!((g.e[frozen].hp, g.p[1].armor), (2, 3));
        assert!(g.e[other].freeze);
        assert_eq!(g.e[other].hp, 5);
        play(&mut g, 1, 0);
        assert_eq!(g.e[hero].hp, 21);
        let mut g = fixture(&["ULD_212"]);
        g.p[1].hand.clear();
        let enemy = g.gain(1, "AV_260").unwrap();
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 6);
        assert!(g.p[1].grave.contains(&enemy) && g.p[1].hand.is_empty());
    }
}
