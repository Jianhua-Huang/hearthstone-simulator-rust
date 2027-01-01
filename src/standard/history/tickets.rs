//! Historical draw triggers and the cards shuffled by their sources.
use super::wave::Ability;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "DMF_514" => passive.on(Death, ShuffleCopies("DMF_514t", 3, false)),
        "DMF_514t" => Card::play(Summon("DMF_514t2")),
        "LOOT_026" => Card::play(ShuffleCopies("LOOT_026e", 3, false)),
        "LOOT_026e" => Card::play(Summon("LOOT_026t")),
        "SW_097" => passive.on(Damaged, ShuffleCopies("SW_097t", 2, false)),
        "SW_097t" => Card::play(Summon("skele21")),
        "TTN_083" => Card::play(ShuffleCopies("TTN_083t", 4, false)),
        "TTN_083t" | "BAR_888t" | "DMF_514t2" | "LOOT_026t" => passive,
        "LOE_110" => Card::play(ShuffleCopies("LOE_110t", 1, false)),
        "LOE_110t" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[i].hero, g.spell(i, 7));
            Ok(())
        }),
        "MAW_005" => Card::play(ShuffleCopies("MAW_005t", 3, true)),
        "MAW_005t" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 2);
            Ok(())
        }),
        "MIS_308" => passive.on(End, ShuffleCopies("BOT_511t", 1, true)),
        "MIS_711" => passive.on(Death, ShuffleCopies("BOT_511t", 3, true)),
        "GDB_434" => Card {
            spellburst: ShuffleCopies("GDB_430", 3, false),
            ..Card::script(|g, Play { i, .. }| {
                g.p[i].extra_mut().asteroid_bonus += 1;
                Ok(())
            })
        },
        "GDB_435" => Card::play(ShuffleCopies("GDB_430", 3, false)),
        "GDB_901" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 3);
            }
            g.perform(i, id, ShuffleCopies("GDB_430", 3, false), usize::MAX)
        })
        .target(Target::EnemyIfAny),
        "WC_805" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "spell") {
                if g.e[x].f.school == "frost" {
                    for _ in 0..2 {
                        g.spawn(i, "BAR_888t", usize::MAX)?;
                    }
                }
            }
            Ok(())
        }),
        "TTN_840" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..passive
        },
        "WW_824" => Card::script(|g, Play { i, .. }| {
            if g.singleton_opening(i) {
                g.spawn(i, "WW_824t", usize::MAX)?;
            }
            Ok(())
        }),
        "WW_824t" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..passive.on(Start, Historical(Ability::Nest))
        },
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn tickets_return_and_play() {
        crate::standard::history_tests::verify_history_plays(
            |c| if c == "WW_824t" { None } else { definition(c) },
            [14, 9],
        );
    }
    #[test]
    fn tickets_fan_sources_stack_and_lose_their_binding() {
        let mut g = fixture(&["ETC_107", "ETC_107", "ETC_108"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        let atk = g.attack(0, x);
        for _ in 0..3 {
            play(&mut g, 1, 10);
        }
        assert_eq!(g.attack(0, x), atk + 8);
        assert_ne!(g.board_flags(0, x) & STEALTH, 0);
        g.silence_minion(g.p[0].board[1]);
        assert_eq!(g.attack(0, x), atk + 4);
        g.return_minion(0, x, 0, 0).unwrap();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, x), atk);
        assert_eq!(g.board_flags(0, x) & STEALTH, 0);
    }
    #[test]
    fn tickets_draw_summons_and_wakes() {
        for (card, token, body, count) in [
            ("DMF_514", "DMF_514t", "DMF_514t2", 3),
            ("LOOT_026", "LOOT_026e", "LOOT_026t", 3),
            ("TTN_083", "TTN_083t", "TTN_083t", 4),
            ("SW_097", "SW_097t", "skele21", 2),
        ] {
            let mut g = fixture(&[card]);
            g.p[0].deck.clear();
            play(&mut g, 1, 0);
            let x = g.p[0].board[0];
            if card == "DMF_514" {
                g.e[x].hp = 0;
                g.deaths().unwrap();
            }
            if card == "SW_097" {
                g.ability_damage(1, g.p[1].hero, x, 1);
            }
            g.flush().unwrap();
            assert_eq!(g.p[0].deck.len(), count, "{card}");
            assert!(g.p[0].deck.iter().all(|&x| g.e[x].name() == token));
            let y = g.alloc("CS2_182").unwrap();
            g.p[0].deck.push(y);
            g.draw(0);
            g.flush().unwrap();
            assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), body);
            if token != body {
                assert_eq!(g.p[0].hand, [y]);
            }
        }
        let mut g = fixture(&[]);
        let x = g.spawn(0, "TTN_840", 0).unwrap();
        for n in 1..=4 {
            let y = g.alloc("CS2_182").unwrap();
            g.draw_id(0, y);
            g.flush().unwrap();
            assert_eq!(g.e[x].dormant == 0, n == 4);
        }
    }
    #[test]
    fn tickets_nest_and_asteroids() {
        let mut g = fixture(&["WW_824"]);
        g.p[0].original_deck = ["WW_824", "CS2_182"].into();
        play(&mut g, 1, 0);
        let nest = g.p[0].board[1];
        assert_eq!(g.e[nest].name(), "WW_824t");
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.wait.is_none());
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.wait.is_some());
        g.apply([5, 0, 0, 1]).unwrap();
        assert!(g.p[0]
            .hand
            .iter()
            .any(|&x| g.e[x].tribe("dragon") && g.e[x].discount == 4));
        let mut g = fixture(&["GDB_434", "GAME_005"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 3);
        let h = g.p[1].hero;
        let before = g.e[h].hp;
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(before - g.e[h].hp, 9);
    }
}
