//! The Lich King's eight gifts and cards that use the same draw and summon paths.
use super::wave::Ability;
use super::*;
pub(super) const GIFTS: [Name; 8] = [
    "ICC_314t1",
    "ICC_314t2",
    "ICC_314t3",
    "ICC_314t4",
    "ICC_314t5",
    "ICC_314t6",
    "ICC_314t7",
    "ICC_314t8",
];

pub(super) fn fuse(g: &mut Duel, i: Seat, id: Id) -> Checked {
    if !g.living(i, id) || g.e[id].silent || g.e[id].dormant != 0 {
        return Ok(());
    }
    if let Some(other) = g
        .minions(i)
        .into_iter()
        .find(|&x| x != id && g.e[x].name() == "OG_173" && g.e[x].hp > 0)
    {
        let k = g.p[i]
            .board
            .iter()
            .position(|&x| x == id || x == other)
            .ok_or(5)?;
        g.p[i].board.retain(|&x| x != id && x != other);
        g.refresh_team(i);
        g.spawn_by_card(i, i, "OG_173a", k)?;
    }
    Ok(())
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match c {
        "ICC_314" => passive.on(End, Historical(Ability::FrozenGift)),
        "ICC_854" => passive.on(Death, Historical(Ability::FrozenGift)),
        "ICC_314t1" => passive.on(Death, ReviveVictims),
        "ICC_314t2" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].deck.len().min(5);
            let cards: Vec<_> = g.p[i].deck.drain(..n).collect();
            for x in cards {
                if g.e[x].f.kind == "minion" && g.p[i].board.len() < 7 {
                    g.recruit(i, i, x, usize::MAX)?;
                } else {
                    g.p[i].bury_destroyed(x);
                }
            }
            g.check_parity();
            Ok(())
        }),
        "ICC_314t3" => Card::script(|g, Play { i, id, .. }| {
            let mut count = 0;
            for x in g.all() {
                if g.e[x].hp > 0 {
                    g.destroy_by(id, x);
                    count += 1;
                }
            }
            g.mill(i, count, false);
            g.check_parity();
            Ok(())
        }),
        "ICC_314t4" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.select_tutor(1 - i, Option::None, |e| e.f.kind == "minion") {
                g.give(i, x);
                g.check_parity();
            }
            Ok(())
        }),
        "ICC_314t5" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                if g.side(t) == i {
                    g.heal_spell(i, t, 5);
                } else {
                    g.ability_damage(i, id, t, g.spell(i, 5));
                }
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "ICC_314t6" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                let hp = g.e[t].hp.max(0);
                g.destroy_by(id, t);
                g.ability_damage(i, id, g.p[i].hero, hp);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "ICC_314t7" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.buff(x, 2, 2);
                g.e[x].flags |= ELUSIVE;
            }
            Ok(())
        }),
        "ICC_314t8" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(g.spell(i, 3), true), usize::MAX)
        }),
        "WON_039" | "OG_173a" => passive,
        "OG_173" => passive.on(End, Historical(Ability::Ancient)),
        "LOE_029" => Card::script(|g, Play { i, id, .. }| {
            let choices = g.class_picks(i, "ungoro_path", |f| f.cost == 3)?;
            g.names(Choice::Gain(0, false), id, choices);
            Ok(())
        }),
        "BAR_042" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 1, draws::Reward::HighestSpellCost)
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn frozen_gifts_reentry() {
        crate::standard::history_tests::verify_history_plays(definition, [6, 9]);
        let mut g = fixture(&[]);
        g.spawn(0, "ICC_314", 0).unwrap();
        let x = g.spawn(0, "ICC_854", 1).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&x| GIFTS.contains(&g.e[x].name())));
    }
    #[test]
    fn frozen_weapon_captures_last_lethal_once() {
        let mut g = fixture(&["ICC_314t1"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        g.e[w].dur = 1;
        g.spawn(1, "CS2_182", 0).unwrap();
        g.apply([4, 1, 20, 0]).unwrap();
        assert_eq!(g.p[0].weapon, 0);
        assert_eq!(g.p[0].board.len(), 1);
        assert_eq!(g.e[g.p[0].board[0]].name(), "CS2_182");
    }
    #[test]
    fn frozen_deck_removal_and_shifted_spell_damage() {
        let mut g = fixture(&["ICC_314t2", "ICC_314t3"]);
        g.p[0].deck.clear();
        for c in [
            "CS2_182", "GAME_005", "CS2_172", "GAME_005", "CS2_182", "CS2_182", "CS2_182",
            "CS2_182", "CS2_182",
        ] {
            let x = g.alloc(c).unwrap();
            g.p[0].deck.push(x);
        }
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].board.len(), g.p[0].deck.len()), (3, 4));
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert!(g.p[0].board.is_empty());
        assert_eq!(g.p[0].deck.len(), 1);
        let mut g = fixture(&["WON_039"]);
        let x = g.p[0].hand[0];
        for _ in 0..2 {
            for _ in 0..2 {
                g.apply([1, 0, 0, 0]).unwrap();
            }
            assert_eq!((g.e[x].f.cost, g.e[x].spell_bonus), (2, 1));
        }
    }
    #[test]
    fn frozen_fusion_has_no_death_and_tutor_prefers_costliest() {
        let mut g = fixture(&[]);
        g.spawn(0, "OG_173", 0).unwrap();
        g.spawn(0, "OG_173", 1).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].deaths.is_empty());
        assert_eq!(g.p[0].board.len(), 1);
        assert_eq!(g.e[g.p[0].board[0]].name(), "OG_173a");
        let mut g = fixture(&["BAR_042"]);
        let a = g.alloc("CORE_CS2_023").unwrap();
        let b = g.alloc("GAME_005").unwrap();
        g.p[0].deck = vec![b, a];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, [a]);
        assert_eq!(g.e[g.p[0].board[1]].f.cost, 3);
    }
}
