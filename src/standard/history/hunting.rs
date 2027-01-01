//! Printed beast generation, summoned beasts and cards played from hand.
use super::wave::Ability;
use super::*;
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "TOY_355" => passive.on(FriendlyBeastDeath, Historical(Ability::LegendaryBeast)),
        "EX1_531" => passive.on(FriendlyBeastDeath, BuffSelf(2, 1)),
        "CS2_237" => passive.on(BeastSummoned, Draw(1)),
        "OG_313" | "WON_009" => passive.on(OtherSummoned, Effect::None),
        "AV_334" => passive.on(Death, Historical(Ability::NextBeastPrice)),
        "ICC_825" => passive.on(Death, Historical(Ability::BeastResurrection)),
        "WW_807" => passive.on(Death, Historical(Ability::BeastTutor)),
        "WW_435" => Card {
            aura: Aura::BeastRush,
            ..passive
        },
        "GVG_046" | "WON_162" | "YOP_028" | "NEW1_026t" => passive,
        "NEW1_026" => passive.on(SpellStart, Summon("NEW1_026t")),
        "CS3_012" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, prices::Price::NextSpell(3));
            Ok(())
        }),
        "TRL_533" => Card::script(|g, Play { i, .. }| {
            if g.minions(i).iter().any(|&x| g.e[x].freeze) {
                g.gain_armor(i, 8);
            }
            Ok(())
        }),
        "KAR_095" => Card::script(|g, Play { i, id, .. }| {
            for t in ["beast", "dragon", "murloc"] {
                let v: Vec<_> = g
                    .minions(i)
                    .into_iter()
                    .filter(|&x| x != id && g.e[x].tribe(t))
                    .collect();
                if !v.is_empty() {
                    let x = v[g.rng.below(v.len())];
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        }),
        "TOY_350" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].tribe("beast") {
                    g.grant_bonus(i, x);
                }
            }
            Ok(())
        }),
        "ULD_410" => Card::script(|g, Play { i, .. }| {
            let v: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                .collect();
            if !v.is_empty() {
                let x = v[g.rng.below(v.len())];
                g.e[x].discount += 5;
            }
            Ok(())
        }),
        "SW_064" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                for _ in 0..3 {
                    if g.p[i].deck.len() >= 99 {
                        break;
                    }
                    let x = g.alloc(g.e[t].name())?;
                    g.e[x].copied = true;
                    g.mask_stats(x, 3, 3);
                    g.insert_shuffled(i, i, x, false);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("beast")),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn hunting_bounce_and_past_legendary_beasts() {
        crate::standard::history_tests::verify_history_plays(definition, [19, 1]);
        let pool = &book().pools["past_legendary_beasts"];
        assert_eq!(pool.len(), 59);
        assert!(pool.contains(&"RLK_604") && pool.contains(&"WW_337"));
        assert!(pool.contains(&"AV_257"));
        for &c in pool {
            let f = book().face(c).unwrap();
            assert!(
                f.card.playable() && f.legend && Piece::new(f).tribe("beast"),
                "{c}"
            );
        }
    }
    #[test]
    fn hunting_distinguishes_summon_death_and_play() {
        let mut g = fixture(&["CS2_237"]);
        for c in ["TOY_355", "YOP_028", "WON_009", "WW_435"] {
            g.spawn(0, c, 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 1);
        let x = g.spawn(0, "EX1_531", 0).unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 2);
        assert_eq!(g.e[x].atk, 3);
        assert!(g.board_flags(0, x) & RUSH != 0);
        let y = *g.p[0]
            .board
            .iter()
            .find(|&&x| g.e[x].name() == "CS2_237")
            .unwrap();
        g.e[y].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[x].atk, 5);
        assert_eq!(g.p[0].hand.len(), 3);
        let z = g.p[0].hand[2];
        assert!(book().pools["past_legendary_beasts"].contains(&g.e[z].name()));
        assert_eq!(g.e[z].discount, 2);
    }
    #[test]
    fn hunting_shuffle_keeps_three_separate_copies() {
        let mut g = fixture(&["SW_064"]);
        let x = g.spawn(0, "EX1_531", 0).unwrap();
        g.p[0].deck.clear();
        play(&mut g, 1, 10);
        assert_eq!(g.p[0].deck.len(), 3);
        for &y in &g.p[0].deck {
            assert_ne!(x, y);
            assert_eq!((g.e[y].name(), g.e[y].atk, g.e[y].hp), ("EX1_531", 3, 3));
        }
    }
}
