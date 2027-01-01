//! One-cost historical minions. Direct summoning must skip their Battlecries.
use super::*;

const BOTS: [Name; 8] = [
    "TTN_719t",
    "TTN_719t1",
    "TTN_719t2",
    "TTN_719t3",
    "TTN_719t4",
    "TTN_719t5",
    "TTN_719t6",
    "TTN_719t7",
];

impl Side {
    pub(in crate::standard) fn clear_power_damage_bonus(&mut self) {
        if self.extra().next_power_damage != 0 {
            self.extra_mut().next_power_damage = 0;
        }
    }
}

fn feast(g: &mut Duel, Play { id, t, .. }: Play) -> Checked {
    if t != 0 && g.e[t].hp > 0 {
        g.destroy_by(id, t);
        g.buff(id, 2, 2);
    }
    Ok(())
}

fn cult(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let group = g.minions(i);
    if group.len() == 7
        && group
            .iter()
            .all(|&x| g.e[x].name() == "ULD_705" && g.e[x].hp > 0)
    {
        for x in group {
            g.destroy_by(id, x);
        }
        g.deaths()?;
        g.summon_then(i, "ULD_705t", 1, reactions::GroupReward::None);
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "AT_133" => Card::script(|g, Play { i, id, .. }| {
            if g.joust_cost(i) > g.joust_cost(1 - i) {
                g.buff(id, 1, 1);
            }
            Ok(())
        }),
        "BAR_854" | "BT_020" | "ETC_106" | "GDB_875" => Card::script(|g, Play { i, id, .. }| {
            let price = match g.rule_name(id) {
                "BAR_854" => Price::NextTribe("elemental", 1),
                "BT_020" => Price::Librams(1),
                "ETC_106" => Price::NextTribe("mech", 1),
                _ => Price::NextCombo,
            };
            g.add_price(i, price);
            Ok(())
        }),
        "CFM_650" | "TSC_632" => Card::script(|g, Play { i, id, .. }| {
            let kind = if g.rule_name(id) == "CFM_650" {
                "murloc"
            } else {
                "mech"
            };
            let pool: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].tribe(kind))
                .collect();
            if !pool.is_empty() {
                let x = pool[g.rng.below(pool.len())];
                g.buff(x, 1, 1);
            }
            Ok(())
        }),
        "DAL_077" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].flags |= POISON;
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("murloc")),
        "DMF_125" => Card::script(|g, Play { i, .. }| {
            let hand = &g.p[i].hand;
            if let Some(low) = hand.iter().map(|&x| g.cost(i, x)).min() {
                let tied: Vec<_> = hand
                    .iter()
                    .copied()
                    .filter(|&x| g.cost(i, x) == low)
                    .collect();
                let x = tied[g.rng.below(tied.len())];
                g.shuffle_hand_card(i, i, x, true);
            }
            g.draw(i);
            Ok(())
        }),
        "DRG_253" => Card {
            aura: Aura::AimedShot,
            ..Card::default()
        },
        "EX1_196" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.e[t].extra_mut().until_start_attack[i] -= 2;
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "GDB_461" => Card::script(|g, Play { i, .. }| {
            if let Some(c) = g.p[i].extra().last_draenei {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "ICC_092" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 1, 0);
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "ICC_903" => Card::script(feast).target(Target::FriendlyIfAny),
        "NEW1_017" => Card::script(feast).target(Target::AnyTribeIfAny("murloc")),
        "LEG_RLK_079" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 2);
            }
            g.ability_damage(i, id, g.p[i].hero, 2);
            Ok(())
        })
        .target(Target::EnemyCharacter),
        "LOE_116" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i).into_iter().filter(|&x| x != id).count() >= 6 {
                g.buff(id, 4, 4);
            }
            Ok(())
        }),
        "LOOT_014" => Card {
            before: Draw(1),
            ..Card::play(OwnHeroDamage(2))
        },
        "NX2_014" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.local_cost() == 1);
            Ok(())
        }),
        "OG_051" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].mana;
            g.consume_mana(i, n);
            g.buff(id, n, n);
            Ok(())
        }),
        "REV_000" | "REV_002" => Card::script(|g, Play { i, id, .. }| {
            let options = if g.rule_name(id) == "REV_000" {
                g.class_picks(i, "elise", |f| f.kind == "spell")?
            } else {
                g.class_picks(i, "amalgam", |f| f.legend && f.kind == "minion")?
            };
            g.names(Choice::Vault(super::vault::Menu::Peddler), id, options);
            Ok(())
        }),
        "REV_338" => Card::play(BuffHand(0, 1)),
        "RLK_110" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.school == "frost" && g.e[x].f.kind == "spell")
                .count();
            g.buff(id, n as i64, 0);
            Ok(())
        }),
        "RLK_821" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("zombie_first", 3, false)?;
            g.names(Choice::CraftFirst(craft::BEAST, 0), id, options);
            Ok(())
        }),
        "SC_010" => Card::play(Summon("SC_010")),
        "TOY_006" => Card::script(|g, Play { i, id, .. }| g.discover_cost(i, id, 2)),
        "TRL_390" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_power_damage += 2;
            Ok(())
        }),
        "TRL_522" => Card::script(|g, play| {
            let p = &g.p[play.i];
            if p.cast_history.len() >= p.casts_at_turn_start + 2 {
                super::combat::strike::<2>(g, play)?;
            }
            Ok(())
        })
        .target(Target::TwoSpellsCharacter),
        "TSC_642" => Card::play(Dredge),
        "TTN_860" => Card::script(|g, Play { i, .. }| {
            let c = BOTS[g.rng.below(BOTS.len())];
            g.gain(i, c)?;
            Ok(())
        }),
        "ULD_705" => Card::script(cult),
        "ULD_705t" => Card::default().on(Window::End, EnemyDamage(20, true)),
        "VAC_412" => Card::play(OpponentToken("VAC_412t")),
        "VAC_412t" => Card::default(),
        c if BOTS.contains(&c) => Card::default(),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn one_cost_flashback_pool_and_new_plays() {
        for &c in &book().pools["past_one"] {
            assert!(book().face(c).unwrap().card.playable(), "{c}");
        }
        crate::standard::history_tests::verify_history_plays(definition, [33, 10]);
    }

    #[test]
    fn one_cost_prices_survive_turn_but_only_match_their_cards() {
        for (source, card, persistent) in [
            ("BAR_854", "AV_257t", false),
            ("ETC_106", "TSC_632", false),
            ("BT_020", "BT_025", true),
            ("GDB_875", "AT_030", false),
        ] {
            let mut g = fixture(&[source, "CS2_121", card, card]);
            play(&mut g, 1, 0);
            let x = g.p[0].hand[1];
            let base = g.e[x].f.cost;
            g.p[0].expire_prices();
            assert_eq!(g.cost(0, x), base - 1, "{source}");
            play(&mut g, 1, 0);
            assert_eq!(g.cost(0, x), base - 1);
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap();
            g.apply(a).unwrap();
            assert_eq!(g.cost(0, g.p[0].hand[0]), base - i32::from(persistent));
        }
    }

    #[test]
    fn one_cost_shots_follow_aura_and_power_bonus_expires() {
        for (power, n) in [("HERO_05bp", 2), ("HERO_05bp2", 3)] {
            let mut g = fixture(&["TRL_390"]);
            g.install(0, power).unwrap();
            let a = g.spawn(0, "DRG_253", 0).unwrap();
            let b = g.spawn(1, "CS2_182", 0).unwrap();
            g.spawn(1, "TTN_719t5", 1).unwrap();
            play(&mut g, 1, 0);
            let targets: Vec<_> = g
                .legal(0)
                .into_iter()
                .filter(|x| x[0] == 3)
                .map(|x| x[2])
                .collect();
            assert_eq!(targets, [2, 10, 11, 20]);
            let mut expired = g.clone();
            expired.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(expired.p[0].extra().next_power_damage, 0);
            let mut normal = g.clone();
            normal.silence_minion(a);
            assert!(normal.legal(0).contains(&[3, 0, 0, 0]));
            assert!(!normal.legal(0).contains(&[3, 0, 20, 0]));
            g.apply([3, 0, 20, 0]).unwrap();
            assert!(g.e[b].hp <= 5 - n - 2);
            assert_eq!(g.p[0].extra().next_power_damage, 0);
        }
    }

    #[test]
    fn one_cost_target_windows_and_silence() {
        let mut g = fixture(&["BT_722", "BT_724", "EX1_196"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 20);
        assert!(g.e[x].has(SHIELD));
        play(&mut g, 1, 20);
        assert!(!g.e[x].has(SHIELD));
        assert_eq!((g.e[x].hp, g.board_spell_damage(1)), (4, 1));
        play(&mut g, 1, 20);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.attack(1, x), 2);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.attack(1, x), 4);
        g.silence_minion(x);
        assert_eq!(g.board_spell_damage(1), 0);

        let mut g = fixture(&["GAME_005", "GAME_005", "TRL_522"]);
        play(&mut g, 1, 0);
        assert!(g.legal(0).contains(&[2, 2, 0, 0]));
        play(&mut g, 1, 0);
        assert!(!g.legal(0).contains(&[2, 1, 0, 0]));
        let h = g.p[1].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 2);
        assert_eq!(hp - g.e[h].hp, 2);
    }

    #[test]
    fn one_cost_draw_physical_mech_and_copy_played_draenei() {
        let mut g = fixture(&["TSC_642", "GDB_720", "GDB_461"]);
        let x = g.alloc("TSC_632").unwrap();
        let y = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![x, y];
        play(&mut g, 1, 0);
        for &(_, target) in &g.wait.as_ref().unwrap().options {
            let mut branch = g.clone();
            let k = g
                .wait
                .as_ref()
                .unwrap()
                .options
                .iter()
                .position(|&(_, t)| t == target)
                .unwrap();
            branch.apply([5, 0, 0, 1 << k]).unwrap();
            assert_eq!(branch.p[0].hand.contains(&target), target == x);
            assert_eq!(branch.p[0].deck[0], y);
            play(&mut branch, 1, 0);
            branch.spawn(0, "BT_020", 0).unwrap();
            play(&mut branch, 1, 0);
            assert_eq!(
                branch.e[*branch.p[0].hand.last().unwrap()].name(),
                "GDB_720"
            );
        }
    }

    #[test]
    fn one_cost_tokens_go_to_the_correct_side_and_bots_attach() {
        let mut g = fixture(&["VAC_412", "SC_010"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["VAC_412", "SC_010", "SC_010"]
        );
        assert_eq!(g.p[1].board.len(), 1);
        assert_eq!(g.e[g.p[1].board[0]].name(), "VAC_412t");
        for c in BOTS {
            let mut g = fixture(&[c]);
            let host = g.spawn(0, "ETC_106", 0).unwrap();
            let (a, h) = (g.e[host].atk, g.e[host].hp);
            let bonus = book().faces[c].flags;
            assert_eq!(bonus.count_ones(), 1, "{c}");
            g.apply([2, 1, 0, 0]).unwrap();
            assert_eq!(g.p[0].board, [host], "{c}");
            assert_eq!((g.e[host].atk, g.e[host].hp), (a + 1, h + 1));
            assert!(g.e[host].has(bonus));
        }
    }

    #[test]
    fn one_cost_cult_requires_seven_and_ra_hits_all_enemies() {
        for other in ["CS2_121", "ULD_705"] {
            let mut g = fixture(&["ULD_705"]);
            g.spawn(0, other, 0).unwrap();
            for _ in 0..5 {
                g.spawn(0, "ULD_705", 0).unwrap();
            }
            g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, 0);
            if other == "CS2_121" {
                assert_eq!(g.p[0].board.len(), 7);
                continue;
            }
            assert_eq!(g.p[0].board.len(), 1);
            assert_eq!(g.e[g.p[0].board[0]].name(), "ULD_705t");
            let h = g.p[1].hero;
            let hp = g.e[h].hp;
            g.apply([1, 0, 0, 0]).unwrap();
            assert!(g.p[1].board.is_empty());
            assert_eq!(hp - g.e[h].hp, 20);
        }
    }

    #[test]
    fn one_cost_discovery_and_guesses() {
        for c in ["REV_000", "REV_002", "TOY_006"] {
            let mut g = fixture(&[c]);
            play(&mut g, 1, 0);
            let options = &g.wait.as_ref().unwrap().options;
            assert_eq!(options.len(), 3);
            for &(n, _) in options {
                let f = book().faces[n];
                assert!(match c {
                    "REV_000" => f.kind == "spell",
                    "REV_002" => f.kind == "minion" && f.legend,
                    _ => f.cost == 2,
                });
            }
            g.apply([5, 0, 0, 1]).unwrap();
            assert_eq!(
                g.p[1].extra().peddler_guesses.len(),
                usize::from(c != "TOY_006")
            );
        }
        let mut g = fixture(&["YOD_013", "YOD_013"]);
        let x = g.alloc("CS2_024").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert!(g.wait.is_none());
        let dragon = book().pools["amalgam_one"]
            .iter()
            .copied()
            .find(|&c| book().faces[c].tribes.contains("dragon"))
            .unwrap();
        g.gain(0, dragon).unwrap();
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].deck, [x]);
        assert_ne!(g.p[0].hand[1], x);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "CS2_024");
    }
}
