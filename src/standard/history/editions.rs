//! Ci'Cigi generates first-print versions, independent of balance changes to the originals.
use super::wave::Ability;
use super::*;
pub(super) const FIRST: [Name; 11] = [
    "TOY_400t3",
    "TOY_400t4",
    "TOY_400t5",
    "TOY_400t6",
    "TOY_400t7",
    "TOY_400t8",
    "TOY_401t",
    "TOY_401t2",
    "TOY_913t1",
    "TOY_913t2",
    "TOY_913t3",
];

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "TOY_913" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..1 + usize::from(g.e[id].outcast_active) {
                g.perform(i, id, Historical(Ability::FirstEdition), usize::MAX)?;
            }
            Ok(())
        })
        .on(Death, Historical(Ability::FirstEdition)),
        "TOY_400t3" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].turn_bonus += 1;
            g.gain(i, "TOY_400t3t")?;
            Ok(())
        }),
        "TOY_400t3t" => Card::play(HeroAttack(1)),
        "TOY_400t4" => Card {
            dormant_turns: 2,
            ..passive.on(Awaken, SplitEnemy(10))
        },
        "TOY_400t5" => passive.on(End, SplitEnemy(6)),
        "TOY_400t6" => Card::script(|g, Play { i, .. }| {
            let old = g.p[i].power;
            g.p[i].saved_powers.push(old);
            g.p[i].power = g.alloc("TOY_400t6p")?;
            Ok(())
        }),
        "TOY_400t6p" | "TOY_400t6p2" => {
            Card::script(super::combat::strike::<5>).target(Target::SpellCharacter)
        }
        "TOY_400t7" | "TOY_913t1" | "TOY_401t2" => passive,
        "TOY_400t8" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TOY_401t" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].outcast_active {
                draws::Group::start(g, i, id, 3, draws::Reward::DiscountThree)
            } else {
                g.perform(i, id, Draw(3), usize::MAX)
            }
        }),
        "TOY_913t2" => passive.on(HeroAttacked, BuffSelf(1, 0)),
        "TOY_913t3" => Card::script(super::combat::strike::<4>).target(Target::AfterHeroAttack),
        "WON_057" | "KAR_204" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].deaths.len();
            if n > 0 {
                let c = g.p[i].deaths[g.rng.below(n)].name;
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "DAL_744" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(i, t) {
                g.set_stats(id, g.e[id].atk, g.e[t].hp.max(1));
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn editions_bounce_plays_and_first_print_grants() {
        crate::standard::history_tests::verify_history_plays(
            |c| {
                if matches!(c, "TOY_400t6p" | "TOY_400t6p2") {
                    None
                } else {
                    definition(c)
                }
            },
            [4, 12],
        );
        let mut g = fixture(&["TOY_913"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        let x = g.p[0].board[0];
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 3);
        assert!(g.p[0].hand.iter().all(|&c| FIRST.contains(&g.e[c].name())));
    }
    #[test]
    fn editions_restore_power_after_two_blasts() {
        let mut g = fixture(&["TOY_400t6"]);
        let old = g.p[0].power;
        play(&mut g, 1, 0);
        g.apply([3, 0, 2, 0]).unwrap();
        assert_eq!(g.e[g.p[0].power].name(), "TOY_400t6p2");
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        g.apply([3, 0, 2, 0]).unwrap();
        assert_eq!(g.p[0].power, old);
        assert_eq!(g.e[g.p[1].hero].hp, 20);
    }
    #[test]
    fn editions_weapon_and_attack_trigger() {
        let mut g = fixture(&["TOY_400t7", "TOY_913t2", "TOY_400t8"]);
        g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        g.apply([4, 1, 20, 0]).unwrap();
        g.apply([4, 1, 2, 0]).unwrap();
        assert_eq!(g.e[g.p[0].board[0]].atk, 4);
        assert!(!g.legal(0).contains(&[4, 1, 2, 0]));
        assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
    }
    #[test]
    fn editions_copy_damaged_health_and_resurrect() {
        let mut g = fixture(&["DAL_744", "WON_057"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        g.e[x].hp = 3;
        play(&mut g, 1, 10);
        assert_eq!(g.e[g.p[0].board[1]].hp, 3);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[2]].name(), "CS2_182");
    }
}
