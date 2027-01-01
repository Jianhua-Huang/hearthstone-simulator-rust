use super::*;
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "SW_307" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = g.minions(i).iter().filter(|&&x| x != id).count() as i64;
                g.buff(id, n, n);
            }
            Ok(())
        })
        .hand(HandAction::Trade),
        "AT_083" => Card::default().on(Window::ManualPower, WindThisTurn),
        "BAR_045" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].previous_elementals > 0 && g.living(i, id) {
                g.e[id].flags |= RUSH | WIND;
            }
            Ok(())
        }),
        "DAL_742" => Card {
            aura: Aura::MegaWind,
            ..Card::default()
        },
        "SW_063" => Card {
            aura: Aura::AdjacentWind,
            ..Card::default()
        },
        "EX1_412" => Card {
            attack_bonus: cards::AttackBonus::Damaged(1),
            ..Card::default()
        },
        "GVG_107" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.e[x].flags |= [WIND, TAUNT, SHIELD][g.rng.below(3)];
                }
            }
            Ok(())
        }),
        "MAW_030" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = g.minions(1 - i).len();
                for flag in g.sample(&[RUSH, SHIELD, WIND], n.min(3)) {
                    g.e[id].flags |= flag;
                }
            }
            Ok(())
        }),
        "WW_382" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 2);
            Ok(())
        }),
        "AV_202" => Card::play(Equip("AV_202t2")),
        "AV_202t2" => Card::default(),
        "AV_202p" => Card::script(|g, Play { i, id, t, .. }| {
            let alive = g.e[t].f.kind == "minion" && g.e[t].hp > 0;
            g.ability_damage(i, id, t, 2);
            if alive && g.e[t].hp == 0 {
                g.gain_armor(i, 4);
            }
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "WON_092h" => Card::script(|g, Play { i, .. }| {
            for flag in [CHARGE, SHIELD, TAUNT, WIND] {
                g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(flag));
            }
            Ok(())
        }),
        "WON_092p" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].flags |= SHIELD;
            g.e[g.p[i].hero].atk += 2;
            g.p[i].extra_mut().wind_turn = Some(g.turn);
            Ok(())
        }),
        "TOY_829" => Card::script(|g, Play { i, id, .. }| {
            let mut targets = g.minions(1 - i);
            if let Some(max) = targets.iter().map(|&x| g.attack(1 - i, x)).max() {
                targets.retain(|&x| g.attack(1 - i, x) == max);
                let x = targets[g.rng.below(targets.len())];
                g.destroy_by(id, x);
            }
            g.shuffle_generated(i, i, std::iter::once(("TOY_829t", Option::None)))?;
            g.deaths()
        }),
        "TOY_829t" => Card::script(|g, Play { i, .. }| g.install(i, "TOY_829hp")),
        "TOY_829hp" | "TOY_829hp3" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, 3);
            if g.rule_name(id) == "TOY_829hp" {
                g.discover(i, id, "undead")?;
            }
            g.deaths()
        })
        .target(Target::SpellCharacter),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn winds_attack_allowance_changes_with_neighbors_and_silence() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "CS2_171", 0).unwrap();
        let a = g.spawn(0, "SW_063", 1).unwrap();
        let b = g.spawn(0, "DAL_742", 2).unwrap();
        let can = |g: &Duel| g.legal(0).contains(&[4, 10, 2, 0]);
        g.e[x].attacks = 3;
        assert!(can(&g));
        g.silence_minion(b);
        assert!(!can(&g));
        g.e[x].attacks = 1;
        assert!(can(&g));
        g.silence_minion(a);
        assert!(!can(&g));
    }
    #[test]
    fn winds_wounded_and_power_buffs_expire() {
        let mut g = fixture(&["AT_083", "EX1_412"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        let y = g.p[0].board[1];
        g.damage(y, 1);
        assert_ne!(g.board_flags(0, y) & WIND, 0);
        g.apply([3, 0, 11, 0]).unwrap();
        assert_eq!(g.board_flags(0, y) & WIND, 0);
        assert_ne!(g.board_flags(0, x) & WIND, 0);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.board_flags(0, x) & WIND, 0);
    }
    #[test]
    fn winds_sandart_and_four_attack_overload() {
        let mut g = fixture(&["TOY_513", "WW_382"]);
        g.p[0].mana = 20;
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "TOY_513t");
        assert_ne!(g.board_flags(0, g.p[0].hero) & WIND, 0);
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        g.spawn(1, "CS2_182", 0).unwrap();
        assert_eq!(g.p[0].owed, 2);
        for n in [3, 4] {
            g.e[x].attacks = n;
            assert_eq!(g.legal(0).contains(&[4, 11, 20, 0]), n == 3);
        }
    }
    #[test]
    fn winds_trader_counts_other_minions_and_grants_are_per_entry() {
        let mut g = fixture(&["SW_307", "BAR_045", "MAW_030", "GVG_107"]);
        g.p[0].mana = 30;
        g.p[0].previous_elementals = 1;
        for _ in 0..3 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        for _ in 0..4 {
            play(&mut g, 1, 0);
        }
        assert_eq!(g.e[g.p[0].board[1]].atk, 3);
        let y = g.p[0].board[2];
        assert!(g.e[y].has(RUSH) && g.e[y].has(WIND));
        assert_eq!((g.e[x].flags & (WIND | TAUNT | SHIELD)).count_ones(), 1);
        let z = g.p[0].board[3];
        assert_eq!(g.e[z].flags & (WIND | RUSH | SHIELD), WIND | RUSH | SHIELD);
    }
    #[test]
    fn winds_rokara_lethal_weapon_hit_and_exact_kill() {
        let mut g = fixture(&["AV_202"]);
        play(&mut g, 1, 0);
        g.spawn(1, "CS2_172", 0).unwrap();
        g.spawn(1, "CS2_182", 1).unwrap();
        g.apply([3, 0, 20, 0]).unwrap();
        assert_eq!(g.p[0].armor, 14);
        g.apply([4, 1, 20, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 26);
    }
    #[test]
    fn winds_horseman_head_upgrades_power_and_alakir_draws() {
        let mut g = fixture(&["TOY_829"]);
        g.p[0].deck.clear();
        g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[1].board.is_empty());
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].power].name(), "TOY_829hp");
        g.apply([3, 0, 2, 0]).unwrap();
        g.apply([5, 0, 0, 1]).unwrap();
        let mut g = fixture(&["WON_092h"]);
        g.p[0].deck.clear();
        for c in ["CS2_171", "CORE_GVG_085", "CS2_065", "WW_382"] {
            let x = g.alloc(c).unwrap();
            g.p[0].deck.push(x);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 4);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_ne!(g.board_flags(0, g.p[0].hero) & WIND, 0);
    }
}
