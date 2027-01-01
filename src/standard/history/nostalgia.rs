//! Legendary results of Wave of Nostalgia. Entry via transform skips these battlecries.
use super::*;

fn deck_minions(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let elise = g.rule_name(id) == "WW_392";
    if g.p[i].board.len() >= 7 || (elise && !g.singleton_opening(i)) {
        return Ok(());
    }
    let pool = g.p[i]
        .deck
        .iter()
        .copied()
        .filter(|&x| g.e[x].f.kind == "minion")
        .collect();
    for source in g.pick_from(pool, if elise { 4 } else { 1 }) {
        if g.p[i].board.len() >= 7 {
            break;
        }
        let x = g.alloc(g.e[source].name())?;
        g.e[x] = Piece {
            copied: true,
            cost_origin: g.order,
            ..g.e[source].physical_copy()
        };
        if elise {
            g.set_stats(x, 5, 5);
        } else {
            g.e[x].flags |= RUSH;
        }
        g.recruit(i, i, x, usize::MAX)?;
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "EX1_tk28" | "EX1_tk29" | "DAL_554t" | "SCH_703t" | "ULD_156t3" => Card::default(),
        "ICC_838t" => Card::default().on(Window::Death, GainRandom("legend")),
        "GVG_110" => Card::play(SummonPair("GVG_110t")),
        "ICC_838" => Card::play(SummonPair("ICC_838t")),
        "DAL_609" => Card {
            aura: Aura::FreeFirstSpell,
            ..Card::play(ClassDiscover("elise"))
        },
        "DAL_554" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deck.is_empty() {
                g.perform(i, id, SummonMany("DAL_554t", 6), usize::MAX)?;
            }
            Ok(())
        }),
        "DAL_064" | "SCH_703" => Card::script(|g, Play { i, id, .. }| {
            let (owner, ingredient, token, n) = if g.rule_name(id) == "DAL_064" {
                (1 - i, "BOT_511t", "GVG_110t", 2)
            } else {
                (i, "SCH_307t", "SCH_703t", 1)
            };
            let count = g.p[owner]
                .deck
                .iter()
                .filter(|&&x| g.e[x].name() == ingredient)
                .count()
                * n;
            for _ in 0..count {
                if g.p[i].board.len() == 7 {
                    break;
                }
                g.spawn_by_card(i, i, token, usize::MAX)?;
            }
            Ok(())
        }),
        "EX1_083" => Card::script(|g, Play { id, .. }| {
            let mut targets = g.all();
            targets.retain(|&x| x != id && g.e[x].hp > 0);
            if !targets.is_empty() {
                let x = targets[g.rng.below(targets.len())];
                let c = ["EX1_tk28", "EX1_tk29"][g.rng.below(2)];
                g.transform_into(x, c)?;
            }
            Ok(())
        }),
        "DAL_070" | "WW_392" => Card::script(deck_minions),
        "BAR_329" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                g.pull_from_deck(
                    i,
                    |e| {
                        e.local_cost() <= 5
                            && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                    },
                    0,
                )?;
            }
            Ok(())
        }),
        "TRL_259" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                if g.e[x].f.kind == "minion"
                    && g.e[x].starting_owner != Some(i)
                    && g.p[i].hand.contains(&x)
                {
                    g.p[i].hand.retain(|&y| y != x);
                    g.retire_hand_entry(i, x);
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "GIL_578" => Card::script(|g, Play { i, .. }| {
            for flag in [RUSH, DRAIN] {
                g.tutor_matching(i, false, |e| e.has(flag));
            }
            g.tutor_matching(i, false, |e| {
                e.f.printed_death || !e.extra().granted_rattles.is_empty()
            });
            Ok(())
        }),
        "LEG_RLK_224" => Card::script(|g, Play { i, id, .. }| {
            let mut frost = 0;
            for _ in 0..2 {
                if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "spell") {
                    frost += i32::from(g.e[x].f.school == "frost");
                }
            }
            if frost == 2 {
                g.perform(i, id, EnemyDamage(2, true), usize::MAX)?;
            }
            Ok(())
        }),
        "AV_223" => Card::script(|g, Play { i, id, .. }| {
            let cost = g.e[id].local_cost();
            let minions: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            if minions.iter().all(|&x| g.e[x].local_cost() > cost) {
                for x in minions {
                    g.e[x].discount += 3;
                }
            }
            Ok(())
        }),
        "ICC_853" | "DMF_241" => Card::script(|g, Play { i, id, .. }| {
            let yrel = g.rule_name(id) == "DMF_241";
            if g.living(i, id)
                && g.p[i].deck.iter().all(|&x| {
                    if yrel {
                        !g.e[x].f.neutral
                    } else {
                        g.e[x].local_cost() != 4
                    }
                })
            {
                g.e[id].flags |= TAUNT | DRAIN;
                if yrel {
                    g.e[id].flags |= RUSH | SHIELD;
                }
            }
            Ok(())
        }),
        "GIL_840" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                let e = &mut g.e[x];
                if e.f.kind == "minion" {
                    let gain = e.hp - e.atk;
                    e.atk = e.hp;
                    e.champion_gain(gain, 0);
                }
            }
            Ok(())
        }),
        "WORK_013" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                let e = &g.e[x];
                if x != id && !e.silent && (e.f.cry || e.extra().held_cry.is_some()) {
                    g.buff(x, 1, 1);
                }
            }
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                if x != id && e.f.kind == "minion" && (e.f.cry || e.extra().held_cry.is_some()) {
                    e.gain_stats(1, 1);
                }
            }
            Ok(())
        }),
        "ICC_215" => Card::script(|g, Play { i, .. }| {
            for source in g.p[1 - i].deck.clone() {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let x = g.alloc(g.e[source].name())?;
                g.e[x] = Piece {
                    copied: true,
                    cost_origin: g.order,
                    ..g.e[source].physical_copy()
                };
                g.e[x].extra_mut().copied_from = Some(source);
                g.insert_shuffled(i, i, x, false);
            }
            Ok(())
        }),
        "DAL_729" => Card::script(|g, Play { i, id, .. }| {
            let options = g.distinct_copies(&g.p[1 - i].hand.clone(), false);
            g.offer_for(i, Choice::Copy(1 - i), id, options);
            Ok(())
        }),
        "TOY_357" => Card::script(|g, Play { i, id, .. }| {
            let power = g.attack(i, id);
            let mut targets = g.all();
            targets.retain(|&x| x != id && g.attack(g.side(x), x) < power);
            for x in targets {
                g.shuffle_board_minion(i, x);
            }
            g.deaths()
        }),
        "VAC_506" => Card::script(|g, Play { i, .. }| {
            let locations: Vec<_> = book()
                .roots
                .iter()
                .copied()
                .filter(|c| book().faces[c].kind == "location")
                .collect();
            for _ in 0..2 {
                if g.p[i].board.len() == 7 || locations.is_empty() {
                    break;
                }
                let c = locations[g.rng.below(locations.len())];
                let x = g.alloc(c)?;
                g.summon(i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "GDB_856" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.iter().any(|&x| g.e[x].building()) {
                let pool = book().pools["sands"]
                    .iter()
                    .copied()
                    .filter(|c| book().faces[c].school == "arcane")
                    .collect();
                for c in g.pick_from(pool, 3) {
                    let x = g.gain(i, c)?;
                    g.e[x].discount += 2;
                }
            }
            Ok(())
        }),
        "LOE_011" | "ULD_156" => Card::script(|g, Play { i, id, .. }| {
            if super::rewards::unique(g, i) {
                if g.rule_name(id) == "LOE_011" {
                    let h = g.p[i].hero;
                    g.heal_from(i, id, h, g.e[h].max);
                } else {
                    g.spawn_by_card(i, i, "ULD_156t3", usize::MAX)?;
                }
            }
            Ok(())
        }),
        "TSC_828" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].spells_finished;
            g.p[i].refresh_mana(n);
            Ok(())
        }),
        "AV_142t" => Card::script(|g, Play { i, id, .. }| {
            let mana = g.p[i].mana.max(0);
            g.consume_mana(i, mana);
            let mut options = vec![0, RUSH, SHIELD, TAUNT];
            for _ in 0..mana {
                if !g.living(i, id) {
                    break;
                }
                let k = g.rng.below(options.len());
                if k == 0 {
                    g.buff(id, 2, 2);
                } else {
                    g.e[id].flags |= options.remove(k);
                }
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
    fn nostalgia_all_entries_and_returns() {
        crate::standard::history_tests::verify_history_plays(definition, [27, 6]);
    }

    #[test]
    fn nostalgia_wave_does_not_play_boom_but_bounce_does() {
        let mut g = fixture(&["MIS_701"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        let pool = &book().pools["wave"];
        let seed = (0..30000)
            .find(|&s| pool[Random::new(s).below(pool.len())] == "GVG_110")
            .unwrap();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board, [x]);
        assert_eq!(g.e[x].name(), "GVG_110");
        g.return_minion(0, x, 0, 0).unwrap();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == "GVG_110t")
                .count(),
            2
        );
    }

    #[test]
    fn nostalgia_elise_checks_opening_and_reno_checks_remaining() {
        for duplicate in [false, true] {
            let mut g = fixture(&["WW_392"]);
            g.p[0].original_deck =
                vec!["CS2_182", if duplicate { "CS2_182" } else { "GVG_110" }].into();
            let ids = ["CS2_182", if duplicate { "GVG_110" } else { "CS2_182" }]
                .map(|c| g.alloc(c).unwrap());
            g.p[0].deck = ids.to_vec();
            let mut reno = g.clone();
            reno.p[0].hand.clear();
            reno.gain(0, "LOE_011").unwrap();
            let h = reno.p[0].hero;
            reno.e[h].hp = 9;
            play(&mut reno, 1, 0);
            assert_eq!(reno.e[h].hp, if duplicate { 30 } else { 9 });
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].deck, ids);
            assert_eq!(g.p[0].board.len(), if duplicate { 1 } else { 3 });
            for &x in &g.p[0].board[1..] {
                assert!(!ids.contains(&x));
                assert_eq!((g.e[x].atk, g.e[x].hp), (5, 5));
            }
        }
    }

    #[test]
    fn nostalgia_cost_and_rattle_recruit_filters() {
        let mut g = fixture(&["AV_223"]);
        let ids = ["ICC_838", "GVG_110", "CORE_CS2_024"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = ids.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(ids.map(|x| g.e[x].discount), [3, 3, 0]);
        let mut g = fixture(&["BAR_329"]);
        let ids = ["GVG_110t", "GVG_110", "ICC_838t", "DAL_554t"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = ids.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [ids[1], ids[3]]);
        assert!(g.p[0].board.contains(&ids[0]) && g.p[0].board.contains(&ids[2]));
    }

    #[test]
    fn nostalgia_frost_needs_two_draws() {
        for n in 1..=2 {
            let mut g = fixture(&["LEG_RLK_224"]);
            g.p[0].deck = (0..n).map(|_| g.alloc("CORE_CS2_024").unwrap()).collect();
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            let before = g.e[x].hp;
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), n);
            assert_eq!(g.e[x].hp, before - if n == 2 { 2 } else { 0 });
        }
    }
}
