//! Dreamplanner uses three closed pools, with replacement and no board scoring.
use super::*;
const TOURS: [Name; 3] = ["WORK_027t1", "WORK_027t2", "WORK_027t3"];
const POOLS: [&[Name]; 3] = [
    &[
        "EX1_259", "CS2_026", "CS2_032", "EX1_312", "CS2_093", "NEW1_007", "NEW1_004", "EX1_309",
        "EX1_303", "EX1_407", "EX1_334", "EX1_626", "EX1_197", "EX1_619", "CS2_028", "CS2_012",
        "CS1_112", "EX1_246", "CS2_022",
    ],
    &[
        "EX1_323", "EX1_383", "CS1_113", "EX1_016", "EX1_573", "EX1_559", "EX1_354", "EX1_572",
        "NEW1_008", "EX1_298", "EX1_295", "EX1_144", "EX1_105",
    ],
    &[
        "CS2_029", "CS2_024", "EX1_384", "CS2_011", "EX1_124", "EX1_238", "EX1_241", "CS2_039",
        "EX1_308", "EX1_408", "EX1_414", "EX1_116", "NEW1_010", "DS1_233",
    ],
];
pub(in crate::standard) fn deliver(g: &mut Duel, i: Seat, tour: Name) -> Checked {
    let pool = POOLS[TOURS.iter().position(|&x| x == tour).ok_or(5)?];
    for _ in 0..2 {
        let c = pool[g.rng.below(pool.len())];
        g.gain(i, c)?;
    }
    Ok(())
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "WORK_027" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::TravelTour,
                id,
                TOURS.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "NEW1_004" | "AV_203" => Card::script(|g, Play { i, id, .. }| {
            let mut all = g.all();
            all.sort_by_key(|&x| g.e[x].order);
            for x in all {
                let owner = g.side(x);
                if g.living(owner, x) {
                    g.return_minion(owner, x, owner, 0)?;
                }
            }
            if g.rule_name(id) == "AV_203" {
                g.perform(i, id, Effect::SummonMany("AV_203t", 2), usize::MAX)?;
            }
            Ok(())
        }),
        "EX1_303" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                let n = g.spell(i, g.attack(i, t).clamp(0, i64::from(i32::MAX)) as i32);
                g.destroy_by(id, t);
                g.perform(i, id, EnemyDamage(n, false), usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "EX1_407" => Card::script(|g, Play { id, .. }| {
            let group = g.all();
            if group.len() > 1 {
                let survivor = group[g.rng.below(group.len())];
                for x in group {
                    if x != survivor {
                        g.destroy_by(id, x);
                    }
                }
            }
            Ok(())
        }),
        "EX1_626" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(1 - i) {
                g.silence_minion(x);
            }
            g.deaths()?;
            g.perform(i, id, Draw(1), usize::MAX)
        }),
        "CS2_012" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 4);
            let splash = g.spell(i, 1);
            for x in g.characters(1 - i) {
                g.ability_damage(i, id, x, if x == t { n } else { splash });
            }
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "CS1_113" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.take_control(i, t);
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "EX1_354" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.heal_spell(i, t, 8);
            }
            g.draw_sequence(i, 3)
        })
        .target(Target::SpellCharacter),
        "EX1_144" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.return_minion(i, t, i, 2)?;
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "EX1_384" => Card::script(|g, Play { i, id, .. }| g.split_hits(i, id, g.spell(i, 8))),
        "CS2_011" => Card::script(|g, Play { i, .. }| {
            for x in g.characters(i) {
                g.e[x].turn_bonus += 2;
            }
            Ok(())
        }),
        "EX1_124" | "EX1_241" | "EX1_308" | "EX1_408" => {
            Card::script(|g, Play { i, id, t, .. }| {
                let c = g.e[id].name();
                let n = match c {
                    "EX1_124" if !g.e[id].combo_active => 2,
                    "EX1_241" => 5,
                    "EX1_408" if g.e[g.p[i].hero].hp <= 12 => 6,
                    _ => 4,
                };
                if t != 0 {
                    g.ability_damage(i, id, t, g.spell(i, n));
                }
                if c == "EX1_241" {
                    g.overload(i, 2);
                }
                if c == "EX1_308" {
                    g.discard_one(i, DiscardRandom);
                }
                Ok(())
            })
            .target(Target::SpellCharacter)
        }
        "DS1_233" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[1 - i].hero, g.spell(i, 5));
            Ok(())
        }),
        "GVG_004" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| x != id && g.e[x].tribe("mech"))
            {
                g.split_hits(i, id, 6)?;
            }
            Ok(())
        }),
        "AV_262" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id)
                && g.p[i]
                    .hand
                    .iter()
                    .any(|&x| g.e[x].tribe("demon") && g.cost(i, x) >= 5)
            {
                g.buff(id, 1, 2);
            }
            Ok(())
        }),
        "BOT_565" => Card::default().on(Window::Death, SummonAtSource("BOT_565t")),
        "BOT_565t" => Card::default(),
        "ULD_289" => Card::script(|g, Play { i, .. }| {
            for j in [i, 1 - i] {
                let c = g.pick("megafin", 1, true)?[0];
                g.gain(j, c)?;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn tours_return_play_and_offer_two_from_selected_menu() {
        for (j, &pool) in POOLS.iter().enumerate() {
            assert_eq!(pool.len(), [19, 13, 14][j]);
            let mut g = fixture(&[]);
            let x = g.spawn(0, "WORK_027", 0).unwrap();
            g.flush().unwrap();
            assert!(g.wait.is_none());
            g.return_minion(0, x, 0, 0).unwrap();
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1 << j]).unwrap();
            assert_eq!(g.p[0].hand.len(), 2);
            assert!(g.p[0].hand.iter().all(|&x| pool.contains(&g.e[x].name())));
            for &c in pool {
                let mut g = fixture(&[c]);
                g.p[0].mana = 20;
                g.spawn(0, "CS2_182", 0).unwrap();
                g.spawn(1, "CS2_231", 0).unwrap();
                g.spawn(1, "CS2_182", 1).unwrap();
                let action = g
                    .legal(0)
                    .into_iter()
                    .find(|a| a[0] == 2 && a[1] == 1)
                    .unwrap_or_else(|| panic!("missing {c}"));
                g.apply(action).unwrap_or_else(|e| panic!("{c} failed {e}"));
            }
        }
    }
    #[test]
    fn tours_madness_three_attack_returns_and_brawl_requires_two() {
        let mut g = fixture(&["EX1_334", "EX1_407"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[x].atk = 3;
        assert!(!g.legal(0).contains(&[2, 2, 0, -1]));
        play(&mut g, 1, 20);
        assert!(g.p[0].board.contains(&x));
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[1].board.contains(&x));
    }
    #[test]
    fn tours_damage_combo_and_hero_replacement() {
        let mut g = fixture(&["GAME_005", "EX1_124", "EX1_241"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        play(&mut g, 1, 2);
        assert_eq!((g.e[g.p[1].hero].hp, g.p[0].owed), (21, 2));
        let mut g = fixture(&["EX1_323"]);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].weapon].name(), "EX1_323w");
        assert_eq!(g.role(0), 7);
    }
}
