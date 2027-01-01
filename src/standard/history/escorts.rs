//! Play and summon listeners, plus attacks with a fixed set of opponents.
use super::wave::Ability;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "GDB_229" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().draenei_attacks += 1;
            Ok(())
        }),
        "VAC_421" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            g.spawn_group(i, j, "VAC_421t", usize::MAX, |g, x| {
                let mut victims = g.minions(j);
                victims.retain(|&t| t != x);
                g.rng.shuffle(&mut victims);
                for t in victims {
                    g.reactions.push_back(Reaction::ForcedDuel(
                        j,
                        x,
                        g.e[x].order,
                        t,
                        g.e[t].order,
                        true,
                    ));
                }
                Ok(())
            })
        }),
        "VAC_421t" => passive,
        "TSC_659" => Card::script(|g, Play { i, id, .. }| {
            let mut v = g.characters(1 - i);
            v.retain(|&x| g.e[x].hp > 0);
            g.rng.shuffle(&mut v);
            for t in v.into_iter().take(3) {
                g.reactions.push_back(Reaction::HuntEnemy(
                    i,
                    id,
                    g.e[id].residence,
                    t,
                    g.e[t].residence,
                ));
            }
            Ok(())
        }),
        "TOY_509" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(1 + g.e[id].progress, false), usize::MAX)
        })
        .hand(HandAction::Trade),
        "RLK_527" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().protect_dragons = Some(g.p[i].turns_started + 1);
            Ok(())
        }),
        "ETC_742" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].progress == 1 && g.living(i, id) {
                g.buff(id, 1, 1);
            }
            Ok(())
        }),
        "VAC_436" => aura(Aura::RattleReborn),
        "SCH_317" => passive.on(PlayedRush, Historical(Ability::RushTwin)),
        "TTN_729" => aura(Aura::ForgeCopy),
        "ETC_840" => passive.on(Declared, Historical(Ability::Banjosaur)),
        "TRL_405" => aura(Aura::BeastTrainer),
        "ULD_170" => Card::script(super::combat::strike::<3>).target(Target::LackeyCharacter),
        "BT_702" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_bonus += 3;
                g.e[t].immune_turn = g.turn;
            }
            Ok(())
        })
        .target(Target::StealthIfAny),
        "BT_716" => passive.on(Damaged, BuffSelf(2, 0)),
        "BOT_407" => passive.on(PlayedOverload, SummonMany("BOT_102t", 2)),
        "OG_174" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) && g.living(i, id) {
                g.mask_stats(id, g.attack(i, t), g.e[t].hp);
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "TSC_823" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextSpell(1));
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
    fn escorts_return_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [17, 1]);
    }
    #[test]
    fn escorts_separate_played_from_summoned_and_forge_copies() {
        let mut g = fixture(&["TOY_821", "SCH_709", "TTN_457"]);
        for c in ["SCH_317", "VAC_436", "TTN_729"] {
            g.spawn(0, c, usize::MAX).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 5);
        let twin = g.p[0].board[4];
        assert_eq!((g.e[twin].hp, g.e[twin].max), (1, 2));
        play(&mut g, 1, 0);
        assert!(g.e[g.p[0].board[5]].has(REBORN));
        g.p[0].mana = 2;
        g.apply([6, 1, 0, 2]).unwrap();
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&x| g.e[x].name() == "TTN_457t"));
    }
    #[test]
    fn escorts_forced_attack_hits_each_enemy_once_and_stops_on_death() {
        let mut g = fixture(&["TSC_659"]);
        for _ in 0..2 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 22);
        assert!(g.p[1].board.is_empty());
        assert_eq!(g.p[0].attacks, 3);
        let mut g = fixture(&["VAC_421"]);
        for _ in 0..2 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert!(g.p[1].board.is_empty());
        let mut g = fixture(&["GDB_229", "TOY_882"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 28);
    }
    #[test]
    fn escorts_beast_draw_and_next_turn_protection() {
        let mut g = fixture(&["RLK_527"]);
        let x = g.spawn(0, "ETC_840", 0).unwrap();
        g.spawn(0, "TRL_405", 1).unwrap();
        let b = g.alloc("CS2_172").unwrap();
        g.p[0].deck = vec![b];
        g.spawn(1, "CS2_182", 0).unwrap();
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.e[b].atk, 5);
        assert_eq!(g.e[x].atk, 10);
        play(&mut g, 1, 0);
        for turn in 0..=4 {
            if turn > 0 {
                g.apply([1, 0, 0, 0]).unwrap();
            }
            if turn % 2 == 0 {
                let y = g.spawn(0, "EX1_043", usize::MAX).unwrap();
                assert_eq!(g.e[y].has(SHIELD), turn <= 2);
            }
        }
    }
}
