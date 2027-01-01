//! Standalone effects used by the hands from Harth Stonebrew.
use super::*;

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "AV_321" | "BAR_317" | "EX1_598" => Card::default(),
        "EX1_597" => Card::default().on(Window::End, ImpMaster),
        "GIL_838" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.iter().all(|&x| g.e[x].f.cost % 2 == 1) {
                g.draw(i);
            }
            Ok(())
        }),
        "DAL_182" => Card::default().on(Window::SpellFinish, SplitEnemyMinions(1)),
        "NX2_002" => Card::default().on(Window::SpellFinish, EnemyDamage(1, false)),
        "BOT_601" | "WW_426" => Card::script(|g, Play { i, id, .. }| {
            if g.rule_name(id) == "WW_426" {
                g.excavate(i)?;
            }
            g.split_hits(i, id, g.p[i].hand.len() as i32)
        }),
        "LOOT_420" => Card::default().on(Window::Start, RecruitHandDemon),
        "LOOT_017" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.heal_spell(i, g.p[i].hero, 8);
            g.deaths()
        })
        .target(Target::FriendlySpellMinion),
        "BRM_007" => Card::script(|g, Play { i, t, .. }| {
            let c = g.e[t].name();
            g.shuffle_generated(i, i, std::iter::repeat_n((c, Option::None), 3))
        })
        .target(Target::SpellMinion),
        "LOOT_054" => Card::script(|g, Play { id, .. }| {
            g.names(
                Choice::BranchingPaths(true),
                id,
                vec!["LOOT_054d", "LOOT_054b", "LOOT_054c"],
            );
            Ok(())
        }),
        "LOOT_054b" => Card::play(BuffOtherAttack),
        "LOOT_054c" => Card::play(Armor(6)),
        "LOOT_054d" => Card::play(Draw(1)),
        "BT_198" => Card::script(|g, Play { i, .. }| {
            let mut pairs = Vec::new();
            for x in g.minions(1 - i) {
                let y = g.copy_current(i, x, usize::MAX)?;
                if y != 0 {
                    pairs.push(Reaction::Effect(
                        1 - i,
                        x,
                        MirrorStrike(y, g.e[x].residence, g.e[y].residence),
                    ));
                }
            }
            g.reactions.extend(pairs);
            Ok(())
        }),
        "RLK_970" => Card {
            aura: Aura::Rancher,
            ..Card::default()
        },
        "EX1_084" => Card::default().on(Window::OtherSummoned, None),
        "RLK_018t" | "RLK_970t" | "YOP_011" | "YOP_011t" => Card::default(),
        "RLK_730" => Card::script(|g, Play { i, id, .. }| {
            g.order += 1;
            for x in g.minions(1 - i) {
                g.e[x].extra_mut().infections.push((i, id, g.order));
            }
            Ok(())
        }),
        "RLK_051" => Card::script(|g, Play { i, .. }| {
            let paid = g.spend_corpses(i, 3);
            g.buff(g.p[i].hero, 0, if paid { 10 } else { 5 });
            if paid {
                g.draw(i);
            }
            Ok(())
        }),
        "RLK_125" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.ability_damage(i, id, g.p[i].hero, 3);
            g.deaths()
        })
        .target(Target::SpellMinion),
        "RLK_512" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 4));
            g.add_price(i, Price::NextSpell(2));
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "RLK_713" => Card::default().on(Window::Death, CopyFrostSpells),
        "RLK_015" => Card::script(|g, Play { i, id, t, .. }| {
            let other = g.spell(i, 1);
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.freeze_target(t);
            for x in g.characters(1 - i) {
                if x != t {
                    g.ability_damage(i, id, x, other);
                }
            }
            g.deaths()
        })
        .target(Target::EnemySpellCharacter),
        "RLK_042" => Card::play(RefreshMana(2)),
        "RLK_018" => Card::script(|g, Play { i, id, t, .. }| {
            let dealt = g.deal_from(i, id, t, g.spell(i, 3));
            g.lifesteal(i, id, dealt);
            let killed = dealt > 0 && g.e[t].hp <= 0;
            g.deaths()?;
            if killed && g.p.iter().any(|p| p.grave.contains(&t)) {
                g.spawn_by_card(i, i, "RLK_018t", usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "FP1_021" => Card::default().on(Window::Death, OtherMinionsEffect(1)),
        "LOOT_392" => Card::default().on(Window::Death, RefreshMana(i32::MAX)),
        "EX1_400" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, AllDamage(g.spell(i, 1)), 0)?;
            g.deaths()
        }),
        "EX1_607" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 1));
            g.buff(t, 2, 0);
            g.deaths()
        })
        .target(Target::SpellMinion),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn iconic_play_buff_does_not_trigger_on_summon_but_warsong_does() {
        let mut g = fixture(&["RLK_970", "CS2_172"]);
        g.spawn(0, "EX1_084", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let x = g.p[0].board[2];
        assert_eq!((g.e[x].atk, g.e[x].hp), (4, 3));
        assert!(!g.e[x].has(CHARGE));
        g.destroy_by(x, x);
        g.deaths().unwrap();
        g.flush().unwrap();
        let y = g.p[0].board[2];
        assert_eq!(
            (g.e[y].name(), g.e[y].hp, g.e[y].has(CHARGE)),
            ("RLK_970t", 1, true)
        );
    }
    #[test]
    fn iconic_infections_follow_the_caster_and_silence_removes_one() {
        let mut g = fixture(&["RLK_730"]);
        let hero = g.p[0].hero;
        g.e[hero].hp = 15;
        let a = g.spawn(1, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        g.silence_minion(b);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!((g.e[hero].hp, g.e[a].hp, g.e[b].hp), (17, 3, 5));
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[a].hp, 3);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[a].hp, 1);
    }
    #[test]
    fn iconic_vampiric_blood_and_obliterate() {
        for n in [2, 3] {
            let mut g = fixture(&["RLK_051", "RLK_125"]);
            g.p[0].corpses = n;
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), if n == 2 { 1 } else { 2 });
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, 20);
            assert!(g.p[1].grave.contains(&x));
            assert_eq!(g.e[g.p[0].hero].hp, if n == 2 { 32 } else { 37 });
        }
    }
    #[test]
    fn iconic_frost_and_unholy_spells() {
        let mut g = fixture(&["RLK_713", "RLK_512", "RLK_015", "RLK_042", "RLK_018"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 7);
        let a = g.spawn(1, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_182", 1).unwrap();
        g.p[0].max = 10;
        play(&mut g, 1, 2);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        play(&mut g, 1, 20);
        assert_eq!((g.e[a].hp, g.e[a].freeze, g.e[b].hp), (2, true, 4));
        let mana = g.p[0].mana;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, mana + 2);
        play(&mut g, 1, 20);
        assert_eq!(g.e[g.p[0].board[0]].name(), "RLK_018t");
    }
    #[test]
    fn iconic_warrior_and_weapon_deaths() {
        let mut g = fixture(&["EX1_607", "EX1_400", "FP1_021", "LOOT_392"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 10);
        play(&mut g, 1, 0);
        assert_eq!((g.e[x].atk, g.e[x].hp), (6, 3));
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 2);
        g.p[0].max = 10;
        g.break_weapon(0);
        g.flush().unwrap();
        assert_eq!(g.p[0].mana, 10);
    }
    #[test]
    fn iconic_libram_corrupt_uses_upgraded_weapon() {
        let mut g = fixture(&["YOP_011", "ICC_831"]);
        play(&mut g, 2, 0);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert!(g.e[g.p[0].weapon].has(DRAIN));
        assert!(g.e[g.p[0].weapon].f.libram());
    }
}

#[cfg(test)]
mod more {
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn iconic_defile_rechecks_spell_power_and_stops_at_fourteen() {
        let mut g = fixture(&["ICC_041"]);
        let x = g.spawn(0, "GIL_838", 0).unwrap();
        g.e[x].hp = 2;
        let t = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[t].hp, 2);
        assert_eq!(g.p[0].spells_finished, 1);
        let mut g = fixture(&["ICC_041"]);
        g.spawn(1, "VAC_464t22", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].deaths.len(), 14);
        assert_eq!(g.p[1].board.len(), 1);
    }
    #[test]
    fn iconic_mirror_and_contract_resolve_on_both_sides() {
        let mut g = fixture(&["BT_198", "LOOT_017"]);
        g.spawn(1, "CS2_182", 0).unwrap();
        g.spawn(1, "CS2_171", 1).unwrap();
        play(&mut g, 1, 0);
        for i in 0..2 {
            assert_eq!(g.p[i].board.len(), 1);
            assert_eq!(g.e[g.p[i].board[0]].hp, 1);
        }
        g.e[g.p[0].hero].hp = 10;
        play(&mut g, 1, 10);
        assert_eq!(g.e[g.p[0].hero].hp, 18);
    }
    #[test]
    fn iconic_branching_paths_selects_twice_and_gang_up_shuffles_three() {
        let mut g = fixture(&["LOOT_054", "BRM_007"]);
        let x = g.spawn(0, "CS2_171", 0).unwrap();
        play(&mut g, 1, 0);
        for _ in 0..2 {
            g.apply([5, 0, 0, 2]).unwrap();
        }
        assert_eq!(g.e[x].atk, 3);
        let n = g.p[0].deck.len();
        play(&mut g, 1, 10);
        assert_eq!(g.p[0].deck.len(), n + 3);
    }
    #[test]
    fn iconic_taunt_cry_and_cast_listeners_trigger_once() {
        let mut g = fixture(&["CS2_065", "GIL_838", "GAME_005"]);
        g.spawn(0, "AV_321", 0).unwrap();
        g.spawn(0, "BAR_317", 0).unwrap();
        g.spawn(0, "NX2_002", 0).unwrap();
        g.spawn(0, "DAL_182", 0).unwrap();
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 3);
        g.p[0].deck.clear();
        let y = g.alloc("CS2_182").unwrap();
        g.p[0].deck.push(y);
        play(&mut g, 1, 0);
        assert!(g.p[0].hand.contains(&y));
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 3);
    }
    #[test]
    fn iconic_weapon_and_imp_master_trigger_on_owner_turn() {
        let mut g = fixture(&["LOOT_420", "CS2_065"]);
        play(&mut g, 1, 0);
        let x = g.spawn(0, "EX1_597", 0).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[x].hp, 4);
        assert!(g.controlled(0, "EX1_598"));
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.controlled(0, "CS2_065"));
    }
    #[test]
    fn iconic_hand_size_counted_after_excavation() {
        for (c, n) in [("BOT_601", 1), ("WW_426", 2)] {
            let mut g = fixture(&[c, "CS2_171"]);
            play(&mut g, 1, 0);
            assert_eq!(g.e[g.p[1].hero].hp, 30 - n);
        }
    }
}
