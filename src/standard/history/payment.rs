//! Printed and temporary alternate resources plus corpse and health receipts.
use super::wave::Ability;
use super::*;
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "GDB_470" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().corpse_turn = Some(g.turn);
            Ok(())
        }),
        "RLK_659" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 5);
            g.p[i].extra_mut().armor_minions = (g.turn, 3);
            Ok(())
        }),
        "CFM_699" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().murloc_turn = Some(g.turn);
            Ok(())
        }),
        "RLK_927" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().crusader_turn = Some(g.turn);
            Ok(())
        }),
        "TSC_753" => Card::play(Dredge),
        "ETC_523" | "SCH_140" | "LEG_RLK_744" | "NX2_032t" | "RLK_226t" => passive,
        "TOY_882" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(SHIELD));
            g.tutor_matching(i, false, |e| {
                e.f.kind == "spell" && matches!(e.f.card.play, InstallAura(..))
            });
            Ok(())
        }),
        "NX2_032" => passive.on(Death, Historical(Ability::Zombies)),
        "LEG_RLK_226" => passive.on(Death, Historical(Ability::Ymirjar)),
        "RLK_120" => Card::script(|g, Play { i, .. }| {
            let minions: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            if !minions.is_empty() {
                let target = minions[g.rng.below(minions.len())];
                g.destroy_stored_matching(i, false, |x, _| x == target);
                for _ in 0..4 {
                    g.gain_corpse(i);
                }
            }
            Ok(())
        }),
        "RLK_741" => Card::script(|g, Play { i, id, .. }| {
            for x in g.all() {
                if x != id {
                    let alive = g.living(1 - i, x);
                    g.destroy_by(id, x);
                    if alive && g.e[x].hp <= 0 {
                        g.gain_corpse(i);
                    }
                }
            }
            Ok(())
        }),
        "TTN_457" => Card {
            corpse_price: 3,
            ..Card::script(super::combat::strike::<3>)
                .target(Target::Character)
                .hand(HandAction::Forge("TTN_457t"))
        },
        "TTN_457t" => Card::script(|g, play| {
            for _ in 0..3 {
                g.gain_corpse(play.i);
            }
            super::combat::strike::<3>(g, play)
        })
        .target(Target::Character),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn payment_reentry_and_tokens() {
        crate::standard::history_tests::verify_history_plays(definition, [14, 3]);
    }
    #[test]
    fn payment_armor_and_corpses_gate_legal_moves_and_expire() {
        let mut g = fixture(&[
            "RLK_659", "CS2_182", "GAME_005", "CS2_172", "CS2_172", "CS2_172",
        ]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].armor, g.p[0].mana), (1, 2));
        play(&mut g, 1, 0);
        assert!(!g.legal(0).iter().any(|a| a[0] == 2));
        g.gain_armor(0, 5);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].armor, g.p[0].mana), (2, 1));
        let mut g = fixture(&["GDB_470", "CS2_182", "LEG_RLK_744"]);
        play(&mut g, 1, 0);
        g.p[0].corpses = 3;
        assert!(!g.legal(0).iter().any(|a| a[0] == 2));
        g.gain_corpse(0);
        play(&mut g, 1, 0);
        assert_eq!(
            (g.p[0].corpses, g.p[0].mana, g.cost(0, g.p[0].hand[0])),
            (0, 4, 5)
        );
        let mut g = fixture(&["GDB_470", "CS2_182"]);
        play(&mut g, 1, 0);
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert!(g.resource(0, g.p[0].hand[0], 4) == rules::Resource::Mana);
    }
    #[test]
    fn payment_health_changes_and_dredge_follow_entity() {
        let mut g = fixture(&["SCH_140", "TSC_753", "ETC_523"]);
        let h = g.p[0].hero;
        let giant = g.p[0].hand[0];
        g.gain_armor(0, 2);
        g.damage(h, 2);
        assert_eq!(g.cost(0, giant), 10);
        g.damage(h, 4);
        g.heal(0, h, 4);
        assert_eq!(g.cost(0, giant), 8);
        let x = g.alloc("TSC_753").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 2, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        g.draw(0);
        g.flush().unwrap();
        assert!(g.e[x].pay_health);
        play(&mut g, 2, 0);
        assert_eq!(g.e[h].hp, 27);
        assert_eq!(g.cost(0, giant), 7);
        g.apply([1, 0, 0, 0]).unwrap();
        g.damage(h, 2);
        assert_eq!(g.cost(0, giant), 7);
    }
    #[test]
    fn payment_death_spends_and_risen_no_corpse() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "LEG_RLK_226", 0).unwrap();
        g.p[0].corpses = 2;
        g.e[x].hp = 0;
        g.deaths().unwrap();
        let y = g.p[0].board[0];
        assert_eq!(g.e[y].name(), "RLK_226t");
        assert_eq!(g.p[0].corpses, 0);
        g.e[y].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].corpses, 0);
        let z = g.spawn(0, "NX2_032", 0).unwrap();
        g.p[0].mana = 3;
        g.e[z].hp = 0;
        g.deaths().unwrap();
        assert_eq!((g.p[0].mana, g.p[0].board.len()), (0, 3));
    }
}
