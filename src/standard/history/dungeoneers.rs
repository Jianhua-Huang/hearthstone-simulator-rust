use super::*;

fn draw_spell(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let name = g.rule_name(id);
    let drawn = g.tutor_matching(i, false, |e| e.f.kind == "spell");
    match name {
        "TTN_468" => {
            let fire = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell" && g.e[x].f.school == "fire")
                .collect();
            if let Some(x) = g.pick_from(fire, 1).pop() {
                g.e[x].discount += 1;
            }
        }
        "WC_005" if drawn.is_some_and(|x| g.e[x].f.school == "nature") => {
            g.tutor(i, Some("elemental"), false);
        }
        "WC_013" => {
            if let Some(x) = drawn.filter(|&x| g.e[x].f.school == "holy") {
                g.e[x].discount += 2;
            }
        }
        "DED_516" => {
            if let Some(x) = drawn {
                g.gain_armor(i, g.cost(i, x));
            }
        }
        _ => {}
    }
    Ok(())
}
fn undead_damage(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if g.p[i].undead_since_end && t != 0 {
        g.ability_damage(i, id, t, if g.rule_name(id) == "RLK_123" { 2 } else { 1 });
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "VAC_447" | "SW_076t" | "ETC_029t" | "ULD_137t" | "RLK_909t" | "RLK_956t" => {
            Card::default()
        }
        "WC_005" | "WC_013" | "DED_516" | "TTN_468" => Card::script(draw_spell),
        "SW_076" => Card::play(SummonMany("SW_076t", 2)),
        "TOY_670" => Card::default().on(Window::Death, SummonMany("CORE_GVG_085", 2)),
        "ETC_029" | "ULD_137" | "RLK_552" | "RLK_956" => Card::script(|g, Play { i, id, .. }| {
            let (c, n) = match g.rule_name(id) {
                "ETC_029" if !g.minions(i).iter().any(|&x| x != id) => ("ETC_029t", 2),
                "ULD_137"
                    if g.p[i]
                        .hand
                        .iter()
                        .any(|&x| g.e[x].f.kind == "spell" && g.cost(i, x) >= 5) =>
                {
                    ("ULD_137t", 2)
                }
                "RLK_552" if g.p[i].undead_since_end => ("RLK_909t", 2),
                "RLK_956" if g.p[i].undead_since_end => ("RLK_956t", 1),
                _ => return Ok(()),
            };
            g.perform(i, id, SummonMany(c, n), usize::MAX)
        }),
        "RLK_123" => Card::script(undead_damage).target(Target::Character),
        "RLK_529" => Card::script(undead_damage).target(Target::AnyMinionIfAvailable),
        "RLK_834" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(g.class_pool(i, "elise")?, 3, false)?;
            g.names(
                Choice::Gain(if g.p[i].undead_since_end { 2 } else { 0 }, false),
                id,
                options,
            );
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
    fn dungeoneers_tutors_use_the_actual_draw() {
        for (c, spell) in [
            ("WC_005", "EX1_169"),
            ("WC_013", "BT_024"),
            ("DED_516", "CS2_029"),
            ("TTN_468", "CS2_029"),
        ] {
            let mut g = fixture(&[c]);
            g.p[0].deck.clear();
            let x = g.alloc(spell).unwrap();
            let y = g.alloc("CS2_033").unwrap();
            g.p[0].deck.extend([x, y]);
            play(&mut g, 1, 0);
            assert!(g.p[0].hand.contains(&x));
            assert_eq!(g.p[0].hand.contains(&y), c == "WC_005");
            assert_eq!(
                g.e[x].discount,
                match c {
                    "WC_013" => 2,
                    "TTN_468" => 1,
                    _ => 0,
                }
            );
            assert_eq!(g.p[0].armor, if c == "DED_516" { 4 } else { 0 });
        }
    }
    #[test]
    fn dungeoneers_fugitive_rechecks_original_owner_and_silence() {
        let mut g = fixture(&["VAC_447"]);
        let x = g.spawn(0, "VAC_447", 0).unwrap();
        assert_ne!(g.board_flags(0, x) & CHARGE, 0);
        g.silence_minion(x);
        assert_eq!(g.board_flags(0, x) & CHARGE, 0);
        g.e[g.p[0].hand[0]].starting_owner = Some(0);
        play(&mut g, 1, 0);
        assert_eq!(g.board_flags(0, g.p[0].board[1]) & CHARGE, 0);
    }
    #[test]
    fn dungeoneers_real_undead_death_enables_damage_and_discount() {
        for c in ["RLK_123", "RLK_529"] {
            let mut g = fixture(&[c, "RLK_834"]);
            let x = g.spawn(0, "RLK_909t", 0).unwrap();
            let y = g.spawn(1, "CS2_182", 0).unwrap();
            assert!(g.legal(0).contains(&[2, 1, 0, 1]));
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            play(&mut g, 1, 20);
            assert_eq!(g.p[1].grave.contains(&y), c == "RLK_529");
            if c == "RLK_123" {
                assert_eq!(g.e[y].hp, 3);
            }
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1]).unwrap();
            assert_eq!(g.e[g.p[0].hand[0]].discount, 2);
        }
    }
    #[test]
    fn dungeoneers_summons_respect_real_conditions() {
        for (c, token, n) in [
            ("RLK_956", "RLK_956t", 1),
            ("RLK_552", "RLK_909t", 2),
            ("ETC_029", "ETC_029t", 2),
            ("ULD_137", "ULD_137t", 2),
            ("TOY_670", "CORE_GVG_085", 2),
            ("SW_076", "SW_076t", 2),
        ] {
            let mut g = fixture(&[c, "BT_024"]);
            g.p[0].undead_since_end = true;
            play(&mut g, 1, 0);
            if c == "TOY_670" {
                let x = g.p[0].board[0];
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
            }
            assert_eq!(
                g.p[0]
                    .board
                    .iter()
                    .filter(|&&x| g.e[x].name() == token)
                    .count(),
                n,
                "{c}"
            );
        }
    }
}
