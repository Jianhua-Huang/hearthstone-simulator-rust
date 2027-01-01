//! Original history cards and their own tokens. Reprints share effects only.
use super::wave::Ability;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::Death;
    let death = |body| Card::default().on(Death, body);
    Some(match name {
        "CFM_648t" | "DAL_566t" | "DAL_743t" | "EX1_025t" | "EX1_534t" | "FP1_002t"
        | "KAR_005a" | "LOOT_069t" | "LOOT_153t1" | "LOOT_233t" | "OG_216a" | "RLK_070t"
        | "SW_455t" | "TRL_503t" | "ULD_174t" | "WORK_018t" | "BOT_312t" | "CS2_boar"
        | "DAL_747t" | "skele21" | "GDB_331t3" | "GIL_616t2" | "OG_272t" | "SCH_340t"
        | "FP1_007t" => Card::default(),

        "ICC_026" => Card::play(SummonMany("ICC_026t", 2)),
        "CFM_648" => Card::play(Summon("CFM_648t")),
        "EX1_025" => Card::play(Summon("EX1_025t")),
        "LOOT_069" => Card::play(Summon("LOOT_069t")),
        "BOT_431" => Card::play(Summon("BOT_031")),
        "BOT_532" => Card::play(SummonMany("BOT_031", 2)),
        "BOT_034" => Card::play(SummonMany("BOT_031", 4)),
        "BOT_535" => Card::play(SummonMany("BOT_312t", 2)),
        "CS2_196" => Card::play(Summon("CS2_boar")),
        "DAL_747" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                g.spawn_by_card(i, side, "DAL_747t", usize::MAX)?;
            }
            Ok(())
        }),
        "TSC_640" => Card::play(Summon("TSC_638")).on(Death, SummonAtSource("TSC_638")),

        "DAL_743" => death(SummonAtSource("DAL_743t")),
        "KAR_005" => death(SummonAtSource("KAR_005a")),
        "LOOT_233" => death(SummonAtSource("LOOT_233t")),
        "RLK_070" => death(SummonAtSource("RLK_070t")),
        "ULD_174" => death(SummonAtSource("ULD_174t")),
        "EX1_556" => death(SummonAtSource("skele21")),
        "FP1_007" => death(SummonAtSource("FP1_007t")),
        "OG_272" => death(SummonAtSource("OG_272t")),
        "SCH_340" => death(SummonAtSource("SCH_340t")),
        "EX1_534" => death(SummonPair("EX1_534t")),
        "FP1_002" => death(SummonPair("FP1_002t")),
        "OG_216" => death(SummonPair("OG_216a")),
        "WORK_018" => death(SummonPair("WORK_018t")),
        "GDB_331" => death(SummonPair("GDB_331t1")),
        "GDB_331t1" => death(SummonPair("GDB_331t2")),
        "GDB_331t2" => death(SummonPair("GDB_331t3")),
        "GIL_616" => death(SummonPair("GIL_616t")),
        "GIL_616t" => death(SummonPair("GIL_616t2")),
        "DAL_566" => death(Historical(Ability::Scrolls)),
        "LOOT_153" => death(Historical(Ability::Grubs)),
        "SW_455" => death(Historical(Ability::Rats)),
        "TRL_503" => death(Historical(Ability::ScarabEgg)),

        "DAL_400" => Card::play(GainRandom("lackey")),
        "DAL_413" => death(GainRandom("lackey")),
        "LOOT_534" => death(Gain("GAME_005")),
        "DRG_010" => cards::definition("TOY_517"),
        "GVG_023" => cards::definition("BAR_061"),
        "LOOT_033" => cards::definition("DMF_704"),
        "GIL_581" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Some("elemental"), false);
            Ok(())
        }),
        "ICC_801" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(SHIELD));
            Ok(())
        }),
        "BOT_291" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.local_cost() >= 5);
            Ok(())
        }),
        "EX1_050" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                g.draw(side);
                g.draw(side);
            }
            Ok(())
        }),
        "DAL_604" => death(Historical(Ability::Ursatron)),
        "DMF_194" => death(Historical(Ability::Redscale)),
        "BOT_509" => death(Historical(Ability::DeadRinger)),
        "GIL_557" => death(Historical(Ability::CursedCastaway)),
        "WC_004" => death(Historical(Ability::Fangbound)),
        "OG_267" => death(Historical(Ability::Squidface)),

        "AV_255" | "ICC_855" => Card::script(|g, Play { i, id, .. }| {
            let targets = if g.rule_name(id) == "ICC_855" {
                g.minions(i)
            } else {
                g.all()
            };
            for x in targets {
                if x != id {
                    g.apply_freeze(x);
                }
            }
            Ok(())
        }),
        "CFM_067" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.heal(i, t, g.e[t].max);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "FP1_016" => Card::script(|g, Play { i, id, .. }| {
            silence_side(g, i, id);
            Ok(())
        }),
        "DMF_191" => death(Historical(Ability::Showstopper)),
        _ => return Option::None,
    })
}

pub(super) fn silence_side(g: &mut Duel, i: Seat, except: Id) {
    let mut lost = 0;
    for x in g.minions(i) {
        if x != except && g.silence_minion(x) {
            lost += 1;
        }
    }
    g.refresh_team(i);
    for _ in 0..lost {
        g.observe(i, |w, _| w == Window::FriendlyShieldLost);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }

    #[test]
    fn summon_return_and_play_including_tokens() {
        let b = book();
        let mut counts = [0; 2];
        for &name in b.faces.keys().filter(|&&c| definition(c).is_some()) {
            counts[usize::from(!b.pools["past_minion"].contains(&name))] += 1;
            let f = b.faces[name];
            assert!(
                f.card.playable() && !b.roots.contains(&name) && b.minion_sets.contains_key(name),
                "{name}"
            );
            let mut g = fixture(&[]);
            let id = g.spawn(0, name, 0).unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].board, [id], "{name}");
            assert!(g.p[0].hand.is_empty() && g.p[1].board.is_empty(), "{name}");
            g.return_minion(0, id, 0, 0).unwrap();
            assert_eq!(g.p[0].hand, [id]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].board[0], id, "{name}");
            assert_eq!(g.p[0].mana, 10 - f.cost, "{name}");
            if f.printed_death {
                kill(&mut g, id);
            }
        }
        assert_eq!(counts, [51, 28]);
    }

    #[test]
    fn death_tokens_keep_position_and_respect_capacity() {
        for (source, token, n) in [
            ("FP1_007", "FP1_007t", 1),
            ("EX1_534", "EX1_534t", 2),
            ("TRL_503", "TRL_503t", 3),
            ("DAL_566", "DAL_566t", 4),
            ("SW_455", "SW_455t", 5),
            ("LOOT_153", "LOOT_153t1", 7),
        ] {
            for fillers in [0, 2, 6] {
                let mut g = fixture(&[]);
                for _ in 0..fillers {
                    g.spawn(0, "CS2_182", 0).unwrap();
                }
                let expected = g.p[0].board.clone();
                let pos = fillers / 2;
                let x = g.spawn(0, source, pos).unwrap();
                kill(&mut g, x);
                let count = n.min(7 - fillers);
                let mut actual = g.p[0].board.clone();
                let results: Vec<_> = actual
                    .drain(pos..pos + count)
                    .map(|id| g.e[id].name())
                    .collect();
                assert_eq!(results, vec![token; count], "{source}");
                assert_eq!(actual, expected, "{source}");
            }
        }
        let mut g = fixture(&[]);
        g.spawn(0, "GDB_331", 0).unwrap();
        for c in ["GDB_331t1", "GDB_331t2", "GDB_331t3"] {
            let x = g.p[0].board[0];
            kill(&mut g, x);
            assert!(g.p[0].board[..2].iter().all(|&x| g.e[x].name() == c));
        }
    }

    #[test]
    fn printed_filters_draw_physical_cards_at_the_right_time() {
        for (source, match_id) in [
            ("DRG_010", "DRG_061"),
            ("ICC_801", "OG_145"),
            ("BOT_291", "CS2_032"),
            ("GIL_581", "CS2_042"),
            ("LOOT_033", "UNG_061"),
            ("DAL_604", "OG_145"),
            ("DMF_194", "BRM_004"),
            ("BOT_509", "FP1_007"),
            ("GIL_557", "AT_030"),
        ] {
            let mut g = fixture(&[source]);
            let id = g.p[0].hand[0];
            let other = g.alloc("CS2_182").unwrap();
            let target = g.alloc(match_id).unwrap();
            g.p[0].deck = vec![other, target];
            play(&mut g, 1, 0);
            if g.e[id].f.printed_death {
                assert!(g.p[0].hand.is_empty(), "{source}");
                kill(&mut g, id);
            }
            assert_eq!(g.p[0].hand, [target], "{source}");
            assert_eq!(g.p[0].deck, [other], "{source}");
        }
    }

    #[test]
    fn board_scope_and_lost_deathrattles() {
        for source in ["ICC_855", "AV_255", "FP1_016", "DMF_191"] {
            let mut g = fixture(&[source]);
            let x = g.spawn(0, "FP1_007", 0).unwrap();
            let y = g.spawn(1, "FP1_007", 0).unwrap();
            let id = g.p[0].hand[0];
            play(&mut g, 1, 0);
            assert!(!g.e[id].silent && !g.e[id].freeze);
            if source == "DMF_191" {
                kill(&mut g, id);
            }
            let silence = matches!(source, "FP1_016" | "DMF_191");
            assert_eq!((g.e[x].silent, g.e[x].freeze), (silence, !silence));
            assert_eq!(
                (g.e[y].silent, g.e[y].freeze),
                (source == "DMF_191", source == "AV_255")
            );
            kill(&mut g, x);
            assert_eq!(
                g.p[0].board.iter().any(|&z| g.e[z].name() == "FP1_007t"),
                !silence
            );
        }
    }

    #[test]
    fn rewards_weapons_and_summoned_bombs() {
        let mut g = fixture(&["DAL_400", "DAL_413", "LOOT_534"]);
        for _ in 0..3 {
            play(&mut g, 1, 0);
        }
        assert_eq!(g.p[0].hand.len(), 1);
        for _ in 0..2 {
            let id = g.p[0].board[1];
            kill(&mut g, id);
        }
        assert!(g.p[0].hand[..2]
            .iter()
            .all(|&x| book().pools["lackey"].contains(&g.e[x].name())));
        assert_eq!(g.e[g.p[0].hand[2]].name(), "GAME_005");
        let mut g = fixture(&["GVG_023", "OG_267"]);
        let w = g.alloc("UNG_061").unwrap();
        let atk = g.e[w].atk;
        g.install_weapon(0, w);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[w].atk, atk + 1);
        let id = g.p[0].board[1];
        kill(&mut g, id);
        assert_eq!(g.e[w].atk, atk + 3);
        let mut g = fixture(&["BOT_034"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 5);
        let x = g.p[0].board[1];
        kill(&mut g, x);
        assert_eq!(g.e[g.p[1].hero].hp, 28);
    }
}
