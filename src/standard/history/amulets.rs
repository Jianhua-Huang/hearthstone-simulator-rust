//! Paired real and phony amulets, and Gadgetzan's three-class discoveries.
use super::*;
const PAIRS: [(Name, Name); 7] = [
    ("VAC_959t01t", "VAC_959t01"),
    ("VAC_959t05t", "VAC_959t05"),
    ("VAC_959t06t", "VAC_959t06"),
    ("VAC_959t07t", "VAC_959t07"),
    ("VAC_959t08t", "VAC_959t08"),
    ("VAC_959t09t", "VAC_959t09"),
    ("VAC_959t10t", "VAC_959t10"),
];
pub(in crate::standard) fn fake(c: Name) -> Checked<Name> {
    PAIRS.iter().find(|p| p.0 == c).map(|p| p.1).ok_or(5)
}
fn informant(g: &mut Duel, Play { id, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let mask = book().card_roles[&c];
    let mut options = vec![];
    for j in 0..book().classes.len() {
        if mask & (1 << j) == 0 {
            continue;
        }
        let pool = format!("opponent_class{}", j + 1);
        let eligible: Vec<_> = book().pools[pool.as_str()]
            .iter()
            .copied()
            .filter(|&x| x != c && !options.contains(&x))
            .collect();
        if !eligible.is_empty() {
            options.push(eligible[g.rng.below(eligible.len())]);
        }
    }
    g.rng.shuffle(&mut options);
    g.names(Choice::Gain(0, false), id, options);
    Ok(())
}
fn legends(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let b = book();
    let phony = g.e[id].name() == "VAC_959t05";
    let legendary: Vec<_> = b
        .roots
        .iter()
        .copied()
        .filter(|c| b.faces[c].legend)
        .collect();
    let commons: Vec<_> = if phony {
        b.roots
            .iter()
            .copied()
            .filter(|c| b.rarities.get(c) == Some(&"common"))
            .collect()
    } else {
        vec![]
    };
    let mut gained = vec![];
    for _ in 0..3 {
        let c = legendary[g.rng.below(legendary.len())];
        let x = g.gain(i, c)?;
        if phony && g.p[i].hand.contains(&x) {
            gained.push(x);
        }
    }
    for x in gained {
        let c = commons[g.rng.below(commons.len())];
        let e = &mut g.e[x];
        *e = Piece {
            hand_entry_turn: e.hand_entry_turn,
            residence: e.residence,
            cost_origin: e.cost_origin,
            face_replaced: true,
            ..Piece::new(&b.faces[c])
        };
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "CFM_321" | "CFM_649" | "CFM_852" | "WON_331" | "WON_130" | "WON_332" => {
            Card::script(informant)
        }
        "RLK_547" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("sands", 3, false)?;
            g.names(Choice::Gain(1, false), id, options);
            Ok(())
        }),
        "VAC_959" => Card::script(|g, Play { id, .. }| {
            let options = g.sample(&PAIRS, 3).into_iter().map(|pair| pair.0).collect();
            g.names(Choice::Amulet, id, options);
            Ok(())
        }),
        "VAC_959t01" | "VAC_959t01t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(1 - i, t) && g.p[i].board.len() < 7 {
                g.take_control(i, t);
                let phony = g.e[id].name() == "VAC_959t01";
                let e = &mut g.e[t];
                e.return_to = Some(1 - i);
                e.extra_mut().amulet = Some((g.turn, phony));
                e.entered = g.turn - 1;
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "VAC_959t05" | "VAC_959t05t" => Card::script(legends),
        "VAC_959t06" | "VAC_959t06t" => Card::script(|g, Play { i, id, .. }| {
            let phony = g.e[id].name() == "VAC_959t06";
            for c in g.pick(book().minion_tiers[&4], 1, true)? {
                g.spawn_group(i, i, c, usize::MAX, |g, x| {
                    g.e[x].flags |= TAUNT;
                    if phony {
                        g.e[x].extra_mut().stationary = true;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "VAC_959t07" | "VAC_959t07t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.spell(i, 6));
            }
            Ok(())
        })
        .target(if name == "VAC_959t07" {
            Target::SpellMinion
        } else {
            Target::SpellCharacter
        }),
        "VAC_959t08" | "VAC_959t08t" => Card::script(|g, Play { i, id, .. }| {
            let h = g.p[i].hero;
            g.heal_spell(i, h, 12);
            if g.e[id].name() == "VAC_959t08" {
                g.ability_damage(i, id, h, g.spell(i, 6));
            }
            Ok(())
        }),
        "VAC_959t09" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 3, draws::Reward::PhonyAmulet)
        }),
        "VAC_959t09t" => Card::play(Draw(3)),
        "VAC_959t10" | "VAC_959t10t" => Card::script(|g, Play { i, id, .. }| {
            let phony = g.e[id].name() == "VAC_959t10";
            for &x in &g.p[i].hand {
                if !phony || g.e[x].f.kind != "spell" {
                    g.e[x].discount += 1;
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
    fn amulets_reentry_and_paired_gifts() {
        crate::standard::history_tests::verify_history_plays(definition, [8, 14]);
        let mut g = fixture(&["VAC_959"]);
        g.p[1].hand.clear();
        play(&mut g, 1, 0);
        let offered = g.wait.as_ref().unwrap().options.clone();
        assert_eq!(offered.len(), 3);
        for (n, (c, _)) in offered.into_iter().enumerate() {
            let mut h = g.clone();
            h.apply([5, 0, 0, 1 << n]).unwrap();
            assert_eq!(h.e[h.p[0].hand[0]].name(), c);
            assert_eq!(h.e[h.p[1].hand[0]].name(), fake(c).unwrap());
        }
    }
    #[test]
    fn amulets_loan_returns_at_casters_end() {
        for (c, atk) in [PAIRS[0].0, PAIRS[0].1].into_iter().zip([4, 1]) {
            let mut g = fixture(&[c]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, 20);
            assert_eq!(g.attack(0, x), atk);
            assert!(g.legal(0).contains(&[4, 10, 2, 0]));
            g.apply([1, 0, 0, 0]).unwrap();
            assert!(g.p[1].board.contains(&x));
            assert_eq!(g.attack(1, x), 4);
        }
    }
    #[test]
    fn amulets_only_new_arrivals_are_transformed_or_discarded() {
        for (c, r) in [PAIRS[1].0, PAIRS[1].1]
            .into_iter()
            .zip(["legendary", "common"])
        {
            let mut g = fixture(&[c, "CS2_182"]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 4);
            for &x in &g.p[0].hand[1..] {
                assert_eq!(book().rarities[g.e[x].name()], r);
            }
        }
        let mut g = fixture(&["VAC_959t09", "CS2_182"]);
        let keep = g.p[0].hand[1];
        g.p[0].deck.clear();
        for _ in 0..3 {
            let x = g.alloc("CS2_172").unwrap();
            g.p[0].deck.push(x);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        assert_eq!(g.p[0].hand[0], keep);
    }
    #[test]
    fn amulets_informant_excludes_neutral_and_keeps_all_classes() {
        for c in [
            "CFM_321", "CFM_649", "CFM_852", "WON_130", "WON_331", "WON_332",
        ] {
            let mut g = fixture(&[c]);
            play(&mut g, 1, 0);
            let offered = &g.wait.as_ref().unwrap().options;
            assert_eq!(offered.len(), 3);
            let mut mask = 0;
            for (x, _) in offered {
                mask |= book().card_roles[x];
            }
            assert_eq!(mask & book().card_roles[c], book().card_roles[c]);
        }
    }
}
