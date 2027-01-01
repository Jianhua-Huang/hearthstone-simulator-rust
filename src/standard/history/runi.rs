//! Runi's seven locations and cards that care about locations.
use super::*;

const FUTURE: [Name; 7] = [
    "WON_053t",
    "WON_053t2",
    "WON_053t3",
    "WON_053t4",
    "WON_053t5",
    "WON_053t6",
    "WON_053t7",
];
// No Paladin Secrets in this Standard set. Keep the distinct historical
// printings local to The Nighthold, without widening Standard spell pools.
const SECRETS: [Name; 15] = [
    "AT_073", "BAR_550", "BOT_908", "CFM_800", "CS3_016", "DAL_570", "DMF_236", "EX1_130",
    "EX1_132", "EX1_136", "EX1_379", "FP1_020", "GIL_903", "LOE_027", "WC_033",
];

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "WON_053" => Card::script(|g, Play { id, .. }| {
            let choices = g.sample(&FUTURE, 3);
            g.names(Choice::Gain(0, false), id, choices);
            Ok(())
        }),
        "WON_053t" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                let threshold = g.attack(g.side(t), t);
                let victims: Vec<_> = g
                    .all()
                    .into_iter()
                    .filter(|&x| g.attack(g.side(x), x) < threshold)
                    .collect();
                for x in victims {
                    g.destroy_by(id, x);
                }
            }
            Ok(())
        }),
        "WON_053t2" => Card::script(|g, Play { i, .. }| {
            let pool = book().minion_tiers[&3];
            for c in g.pick(pool, 1, true)? {
                g.spawn_group(i, i, c, usize::MAX, |g, x| {
                    g.e[x].flags |= CHARGE;
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "WON_053t3" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().runi_cry = Some(g.turn);
            Ok(())
        }),
        "WON_053t4" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                let available: Vec<_> = SECRETS
                    .iter()
                    .copied()
                    .filter(|c| matches!(book().faces[c].card.play,Secret(s) if g.can_set(i,s)))
                    .collect();
                if available.is_empty() {
                    break;
                }
                let c = available[g.rng.below(available.len())];
                g.cast_stored(i, c)?;
            }
            Ok(())
        }),
        "WON_053t5" => Card::script(|g, Play { i, .. }| {
            let pool: Vec<_> = book().pools["toki_minions"]
                .iter()
                .copied()
                .filter(|c| {
                    book().faces[c]
                        .tribes
                        .split(',')
                        .any(|t| matches!(t, "dragon" | "all"))
                })
                .collect();
            for _ in 0..2 {
                let c = pool[g.rng.below(pool.len())];
                let x = g.alloc(c)?;
                g.e[x].gain_stats(2, 2);
                g.give(i, x);
            }
            Ok(())
        }),
        "WON_053t6" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 2, draws::Reward::SwapCosts)
        }),
        "WON_053t7" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.copy_group(i, t, usize::MAX, |g, x| {
                    g.buff(x, 0, 3);
                    g.e[x].flags |= TAUNT;
                    g.e[x].extra_mut().stationary = true;
                })?;
            }
            Ok(())
        }),
        "REV_901" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.iter().any(|&x| g.e[x].f.kind == "location") {
                g.copy_choice(id, i);
            }
            Ok(())
        }),
        "SC_023" => Card {
            cannot_attack: true,
            attack_bonus: cards::AttackBonus::WithLocation,
            ..Card::default()
        },
        "VAC_956" => Card::default(), // Completion::Location
        "WORK_041" => Card::default().on(Death, NextLocation),
        "TTN_927" => Card::script(|g, Play { t, .. }| {
            if t != 0 && book().treant_family.contains(g.e[t].name()) {
                g.transform_into(t, "EDR_209t5")?;
            }
            Ok(())
        })
        .target(Target::TreantIfAny),
        "KAR_041" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 && g.living(g.side(t), t) {
                let body = ReturnAcross(g.side(t), g.e[t].name());
                g.destroy_by(id, t);
                if g.e[t].hp <= 0 {
                    g.e[id].extra_mut().granted_rattles.push(body);
                }
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable)
        // The printed Deathrattle exists even when summoned. Only a successful
        // Battlecry attaches ReturnAcross to this particular board stay.
        .on(Death, None),
        "GDB_311" => Card {
            spellburst: Curator(0),
            ..Card::default()
        },
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn runi_reentry_and_seven_locations() {
        crate::standard::history_tests::verify_history_plays(definition, [8, 7]);
        for c in SECRETS {
            assert!(
                matches!(book().faces[c].card.play,Effect::Secret(s) if s.class()=="paladin"),
                "{c}"
            );
        }
        for c in FUTURE {
            let mut g = fixture(&[c]);
            let watcher = g.spawn(0, "VAC_956", 0).unwrap();
            let z = g.spawn(0, "SC_023", 1).unwrap();
            let x = g.alloc("CS2_182").unwrap();
            let y = g.alloc("CS2_172").unwrap();
            g.p[0].deck = vec![x, y];
            let loc = g.p[0].hand[0];
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap();
            g.apply(a).unwrap();
            assert_eq!(g.attack(0, z), 4);
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 7 && (a[2] == 0 || g.at(a[2]) == watcher))
                .unwrap();
            g.apply(a).unwrap_or_else(|e| panic!("{c} activation {e}"));
            assert_eq!(g.e[loc].dur, 1);
            // The temple also creates a second live housekeeper before completion.
            assert_eq!(g.p[0].armor, if c == "WON_053t7" { 6 } else { 3 }, "{c}");
            match c {
                "WON_053t2" => assert!(g.e[*g.p[0].board.last().unwrap()].has(CHARGE)),
                "WON_053t3" => {
                    g.gain(0, "BAR_316").unwrap();
                    play(&mut g, 1, 2);
                    assert_eq!(g.e[g.p[1].hero].hp, 22);
                }
                "WON_053t4" => assert_eq!(g.p[0].secrets.len(), 3),
                "WON_053t5" => assert_eq!(g.p[0].hand.len(), 2),
                "WON_053t6" => assert_eq!((g.cost(0, x), g.cost(0, y)), (2, 4)),
                "WON_053t7" => {
                    let copy = *g.p[0].board.last().unwrap();
                    assert!(g.e[copy].extra().stationary && g.e[copy].has(TAUNT));
                    assert_eq!(g.e[copy].hp, 6);
                }
                _ => {}
            }
        }
    }
    #[test]
    fn runi_location_discount_and_stolen_lurker() {
        let mut g = fixture(&["KAR_041", "WON_053t"]);
        let z = g.spawn(0, "WORK_041", 0).unwrap();
        g.e[z].hp = 0;
        g.deaths().unwrap();
        g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 20);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        let x = g.p[0].board[0];
        g.take_control(1, x);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[1].board[0]].name(), "CS2_182");
    }
    #[test]
    fn runi_treant_target_and_curator_paid_tier() {
        let mut g = fixture(&["TTN_927", "CORE_CS2_023"]);
        let x = g.spawn(0, "DRG_311t", 0).unwrap();
        g.spawn(0, "GDB_311", 1).unwrap();
        play(&mut g, 1, 10);
        assert_eq!(g.e[x].name(), "EDR_209t5");
        assert!(g.e[x].has(TAUNT));
        play(&mut g, 1, 0);
        assert!(g.p[0]
            .hand
            .iter()
            .any(|&y| g.e[y].f.cost == 3 && g.cost(0, y) == 0));
    }
}
