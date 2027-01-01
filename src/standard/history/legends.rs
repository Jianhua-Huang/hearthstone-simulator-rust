//! Historical legendary minions with triggered effects and zone changes.
use super::wave::Ability;
use super::*;

fn remove_hand_minion(g: &mut Duel, i: Seat) -> Option<Id> {
    let x = g.random_hand_minion(i)?;
    g.p[i].hand.retain(|&y| y != x);
    g.retire_hand_entry(i, x);
    g.p[i].bury_destroyed(x);
    Some(x)
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |body| passive.on(Death, body);
    Some(match name {
        "MAW_034" => cards::definition("CORE_MAW_034"),
        "AT_036" => death(SummonAtSource("AT_036t")),
        "AT_036t" => death(SummonAtSource("AT_036")),
        "WON_076" => death(SummonAtSource("WON_076t")),
        "WON_076t" => death(SummonAtSource("WON_076")),
        "DRG_209t" => passive,
        "DRG_209" => passive.on(OwnHeroHitEitherTurn, Summon("DRG_209t")),
        "GVG_116" => passive.on(EnemyDiedEitherTurn, Summon("EX1_029")),
        "GVG_118" => passive.on(OpponentSpellFinish, Summon("GVG_068")),
        "GVG_068" => passive.on(OpponentSpellFinish, BuffSelf(2, 0)),
        "DEEP_036" => death(Historical(Ability::DoubleElementals)),
        "ICC_835" => death(Historical(Ability::RaiseTaunts)),
        "TOY_812" => death(Historical(Ability::RecruitKeywords)),
        "RLK_592" => {
            Card::play(Historical(Ability::Invincible)).on(Death, Historical(Ability::Invincible))
        }
        "EX1_557" => passive.on(Start, Historical(Ability::Fishing)),
        "OG_338" => passive.on(EitherStart, Historical(Ability::OpponentFishing)),
        "ETC_334" => Card::play(SelfHit(4)).on(Overheal, RandomEnemy(5)),
        "DMF_056" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                if let Some(x) = g.draw(i) {
                    if g.p[i].hand.contains(&x) {
                        g.e[x].pay_health = true;
                    }
                }
            }
            Ok(())
        }),
        "CFM_806" => Card::script(|g, Play { i, .. }| {
            while let Some(x) = g.draw(i) {
                if g.e[x].f.kind != "minion" || !g.e[x].tribe("dragon") {
                    break;
                }
            }
            Ok(())
        }),
        "VAC_437" => Card::script(|g, Play { i, .. }| {
            for school in ["arcane", "fel", "fire", "frost", "holy", "nature", "shadow"] {
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == school);
            }
            Ok(())
        }),
        "DAL_752" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                if let Some(x) = g.tutor(i, Option::None, false) {
                    g.set_stats(x, 1, 1);
                    g.e[x].set_cost(1);
                }
            }
            Ok(())
        }),
        "DRG_257" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.kind == "minion" && g.e[x].tribe("dragon") {
                    g.e[x].discount += 2;
                }
            }
            Ok(())
        }),
        "CFM_643" | "WON_117" => Card::script(|g, Play { i, .. }| {
            if g.p[i].weapon != 0 {
                g.buff_stored_minions(i, 2, 2);
            }
            Ok(())
        }),
        "TRL_308" => Card::script(|g, Play { i, .. }| {
            let h = g.p[i].hero;
            if g.e[h].hp > 1 {
                let n = (g.e[h].hp - 1).min(i64::from(i32::MAX)) as i32;
                g.e[h].hp = 1;
                g.gain_armor(i, n);
            }
            Ok(())
        }),
        "TRL_318" => Card::script(|g, Play { i, .. }| {
            let opening = g.p[i].starting_hand.clone().ok_or(5)?;
            for &c in opening.iter() {
                if c != "TRL_318" {
                    let x = g.gain(i, c)?;
                    g.e[x].copied = true;
                }
            }
            Ok(())
        }),
        "TRL_126" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                g.pull_from_deck(i, |e| e.tribe("pirate"), RUSH)?;
            }
            Ok(())
        }),
        "WC_030" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = remove_hand_minion(g, 1 - i) {
                if g.living(i, id) {
                    g.buff(id, g.e[x].atk, g.e[x].hp);
                }
            }
            Ok(())
        }),
        "LEG_RLK_071" => Card::script(|g, Play { i, id, .. }| {
            let j = 1 - i;
            remove_hand_minion(g, j);
            if let Some(x) = g.select_tutor(j, Option::None, |e| e.f.kind == "minion") {
                g.p[j].bury_destroyed(x);
            }
            if let Some(x) = g.random_minion(j, 0) {
                g.destroy_by(id, x);
            }
            g.deaths()
        }),
        "AV_267" => Card::script(|g, Play { i, id, .. }| {
            if !g.living(i, id) {
                return Ok(());
            }
            let pool: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("demon"))
                .collect();
            if !pool.is_empty() {
                let x = pool[g.rng.below(pool.len())];
                g.transform_material(id, g.e[x].name(), Some(x))?;
                g.mask_stats(id, 6, 6);
            }
            Ok(())
        }),
        "TOY_703" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = g.tutor(i, Option::None, false) {
                for t in g.minions(i) {
                    if t != id && g.living(i, t) {
                        g.transform_material(t, g.e[x].name(), Some(x))?;
                    }
                }
            }
            Ok(())
        }),
        "OG_316" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.living(i, x) {
                    g.copy_group(i, x, usize::MAX, |g, y| g.mask_stats(y, 1, 1))?;
                }
            }
            Ok(())
        }),
        "LOOT_516" | "GIL_658" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                let x = g.copy_to_hand(i, t)?;
                if g.rule_name(id) == "GIL_658" {
                    g.set_stats(x, 10, 10);
                    g.e[x].set_cost(10);
                }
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
    fn legends_summon_bounce_and_replay() {
        crate::standard::history_tests::verify_history_plays(definition, [31, 3]);
    }

    #[test]
    fn legends_either_turn_triggers_do_not_widen_own_turn_effects() {
        for active in [0, 1] {
            let mut g = fixture(&[]);
            let observer = g.spawn(0, "GVG_100", 0).unwrap();
            g.spawn(0, "DRG_209", 1).unwrap();
            g.spawn(0, "GVG_116", 2).unwrap();
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            g.active = active;
            let atk = g.e[observer].atk;
            g.deal(g.p[0].hero, 1);
            g.flush().unwrap();
            assert_eq!(g.e[observer].atk, atk + if active == 0 { 2 } else { 0 });
            assert_eq!(g.e[g.p[0].board[3]].name(), "DRG_209t");
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[g.p[0].board[4]].name(), "EX1_029");
        }
    }

    #[test]
    fn legends_jailer_needs_battlecry_for_immunity() {
        for name in ["MAW_034", "CORE_MAW_034"] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_182", 0).unwrap();
            g.transform_into(x, name).unwrap();
            assert!(!g.board_immune(0, x));
            assert!(!g.p[0].deck.is_empty());
            g.return_minion(0, x, 0, 0).unwrap();
            play(&mut g, 1, 0);
            assert!(g.p[0].deck.is_empty() && g.board_immune(0, x));
        }
    }

    #[test]
    fn legends_anubarak_chain_preserves_printing() {
        for (c, token) in [("AT_036", "AT_036t"), ("WON_076", "WON_076t")] {
            let mut g = fixture(&[]);
            g.spawn(0, c, 0).unwrap();
            for expected in [token, c] {
                let x = g.p[0].board[0];
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
                assert_eq!(g.p[0].board.len(), 1);
                let y = g.p[0].board[0];
                assert_ne!(x, y);
                assert_eq!(g.e[y].name(), expected);
            }
        }
    }

    #[test]
    fn legends_death_and_battlecry_buff_another_undead() {
        let mut g = fixture(&["RLK_592"]);
        let x = g.spawn(0, "AT_036", 0).unwrap();
        play(&mut g, 1, 0);
        let y = g.p[0].board[1];
        assert_eq!((g.e[x].atk, g.e[x].hp), (13, 9));
        assert!(g.e[x].has(TAUNT));
        g.e[y].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!((g.e[x].atk, g.e[x].hp), (18, 14));
    }

    #[test]
    fn legends_patchwerk_only_triggers_board_death() {
        let mut g = fixture(&["LEG_RLK_071"]);
        g.p[1].hand.clear();
        let hand = g.gain(1, "AT_036").unwrap();
        let deck = g.alloc("AT_036").unwrap();
        g.p[1].deck = vec![deck];
        let board = g.spawn(1, "AT_036", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[1].hand.is_empty() && g.p[1].deck.is_empty());
        assert!([hand, deck, board].iter().all(|x| g.p[1].grave.contains(x)));
        assert_eq!(g.p[1].deaths.len(), 1);
        assert_eq!(g.p[1].board.len(), 1);
        assert_eq!(g.e[g.p[1].board[0]].name(), "AT_036t");
    }

    #[test]
    fn legends_draw_stops_on_first_non_dragon_and_keeps_physical_cards() {
        let mut g = fixture(&["CFM_806"]);
        let deck = ["DRG_209", "DAL_609", "CS2_182", "DRG_209"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = deck.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, deck[..3]);
        assert_eq!(g.p[0].deck, [deck[3]]);
    }
}
