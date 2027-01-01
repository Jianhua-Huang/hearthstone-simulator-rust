//! A history of paid plays, separate from automatic casts and copied effects.
use super::wave::Ability;
use super::*;
use casting::Preference;
use replay::Record;
fn foreign(f: &Face, role: usize) -> bool {
    book()
        .card_roles
        .get(f.name)
        .is_some_and(|mask| mask & (1 << role) == 0)
}
fn repeat(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let name = g.rule_name(id);
    // Re-entry is scoped to the nested resolution, including paused choices.
    // Separate copies played later, and a second Battlecry, start a fresh chain.
    if g.repeating.contains(&name) {
        return Ok(());
    }
    let role = g.role(i);
    let history = g.p[i].extra().plays.clone();
    let mut records: Vec<_> = history
        .iter()
        .copied()
        .filter(|r| match name {
            "GIL_598" | "VAC_333" => foreign(r.face, role),
            "GIL_820" | "DED_509" => r.face.cry,
            "VAC_961" => r.face.cost == 1,
            _ => false,
        })
        .filter(|r| r.face.name != name && !g.repeating.contains(&r.face.name))
        .collect();
    if records.is_empty() {
        return Ok(());
    }
    if matches!(name, "GIL_598" | "GIL_820") {
        g.rng.shuffle(&mut records);
        records.truncate(30);
    } else {
        records.drain(..records.len() - 1);
    }
    g.repeating.push(name);
    for r in records {
        let task = if matches!(name, "DED_509" | "GIL_820") {
            Reaction::FirstCry(i, id, g.e[id].residence, r)
        } else {
            Reaction::Replay(i, r, Preference::Any)
        };
        g.reactions.push_back(task);
    }
    g.reactions.push_back(Reaction::EndReplay(name));
    Ok(())
}
fn parrot(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let h = g.p[i].extra();
    let (record, pref) = match g.rule_name(id) {
        "DED_501" => (
            h.last_friendly_spell,
            Preference::Bound(id, g.e[id].residence),
        ),
        "DED_515" => (h.last_big_spell, Preference::Any),
        "VAC_407" => (h.last_enemy_spell, Preference::Enemy),
        _ => return Err(5),
    };
    if let Some(r) = record {
        g.reactions.push_back(Reaction::Replay(i, r, pref));
    }
    Ok(())
}
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "GIL_598" | "GIL_820" | "DED_509" | "VAC_333" | "VAC_961" => Card::script(repeat),
        "DED_501" | "DED_515" | "VAC_407" => Card::script(parrot),
        "DED_008" => Card::script(|g, Play { i, .. }| {
            if let Some(&f) = g.p[i].deaths.iter().rev().find(|f| f.has_printed_rattle()) {
                let x = Record::printed(f).create(g)?;
                g.e[x].copied = true;
                g.give(i, x);
            }
            Ok(())
        }),
        "TTN_859" => Card::default().on(Death, Historical(Ability::CopyLastEnemy)),
        "RLK_117" => Card::default().on(AfterAttack, Historical(Ability::AfterAttackDeath)),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn encore_bounce_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [11, 0]);
    }
    #[test]
    fn encore_shudderwock_borrows_adjacent_rule_and_obeys_cap() {
        let mut g = fixture(&["GIL_820"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        let a = g.e[x].atk;
        g.record_turn_card(0, 0, &book().faces["EX1_093"]);
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].atk, a + 1);
        assert!(g.e[x].has(TAUNT));
        assert_eq!(g.e[g.p[0].board[1]].name(), "GIL_820");
        let mut g = fixture(&["GIL_820"]);
        for _ in 0..34 {
            g.record_turn_card(0, 0, &book().faces["GVG_053"]);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 150);
        assert!(g.repeating.is_empty());
    }
    #[test]
    fn encore_other_class_crosses_turn_and_excludes_current_and_neutral() {
        let mut g = fixture(&["TOY_913t2", "CS2_231", "GIL_598"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == "TOY_913t2")
                .count(),
            2
        );
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == "CS2_231")
                .count(),
            1
        );
        assert_eq!(g.p[0].extra().plays.len(), 3);
        assert!(g.repeating.is_empty());
    }
    #[test]
    fn encore_bound_spell_and_edge_replay() {
        let mut g = fixture(&["CORE_CS2_004", "DED_501"]);
        g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 10);
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        assert_eq!(g.e[x].hp, g.e[x].f.hp + 2);
        let mut g = fixture(&["GVG_053", "DED_509", "GIL_820"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 10);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 20);
        assert!(g.repeating.is_empty());
    }
    #[test]
    fn encore_bonelord_attack_and_last_card_copy() {
        let mut g = fixture(&["RLK_117"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.combat(0, x, g.p[1].hero).unwrap();
        g.flush().unwrap();
        assert!(g.p[0].grave.contains(&x));
        assert_eq!(g.e[g.p[1].hero].hp, 25);
        g.record_turn_card(1, 0, &book().faces["CS2_182"]);
        let x = g.spawn(0, "TTN_859", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_182");
    }
}
