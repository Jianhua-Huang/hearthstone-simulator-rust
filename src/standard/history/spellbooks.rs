use super::*;
use casting::Preference;
use replay::Record;

fn dawn(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let mut spells: [Vec<_>; 7] = std::array::from_fn(|_| vec![]);
    for &(x, c, finished) in &g.p[i].cast_history {
        if !finished {
            continue;
        }
        let f = book().face(c)?;
        let school = casting::school_bit(f.school);
        if school != 0 {
            spells[school.trailing_zeros() as usize].push(Record::capture(x, &g.e[x], f));
        }
    }
    let mut records = Vec::new();
    for group in spells {
        if !group.is_empty() {
            records.push(group[g.rng.below(group.len())]);
        }
    }
    g.rng.shuffle(&mut records);
    for r in records {
        g.reactions
            .push_back(Reaction::Replay(i, r, Preference::Any));
    }
    Ok(())
}
fn discount_schools(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    for slot in 0..7 {
        let options = g.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| {
                g.e[x].f.kind == "spell" && casting::school_bit(g.e[x].f.school) == 1 << slot
            })
            .collect();
        if let Some(x) = g.pick_from(options, 1).pop() {
            g.e[x].discount += 2;
        }
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "AV_200" => Card::script(dawn),
        "AV_200p2" | "TRL_065h" => Card::script(|g, Play { i, id, t, .. }| {
            let damage = 2 + g.e[id].progress;
            let alive = g.e[t].hp > 0;
            g.ability_damage(i, id, t, damage);
            if alive && g.e[t].hp == 0 && g.e[t].f.kind == "minion" && g.rule_name(id) == "AV_200p2"
            {
                g.e[id].progress += 2;
            }
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "GIL_504" => Card::play(AllDamage(3)),
        "GIL_504h" => Card {
            manual_locked: true,
            ..Card::default().on(Window::PlayedMinion, GainRandom("sands2"))
        },
        "YOD_009" => Card::script(|g, _| {
            let all: Vec<_> =
                g.p.iter()
                    .flat_map(|p| p.board.iter().copied())
                    .filter(|&x| g.e[x].f.kind == "minion")
                    .collect();
            g.exile_group(&all);
            g.deaths()
        }),
        "YOD_009h" => Card {
            manual_locked: true,
            ..Card::default().on(Window::Start, RandomStartSpell)
        },
        "BOT_098" | "RLK_543" => Card::default(),
        "TID_707" => Card::default().on(Window::Death, MageArcanePair),
        "REV_374" => Card::default().on(Window::Death, DiscountLargestShadow),
        "TOY_054" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.deck_copy_options(i, false);
            g.offer_for(i, Choice::TakeFromDeck, id, opts);
            Ok(())
        })
        .when(Condition::SpellsHeld(1)),
        "TSC_064" => Card::play(EnemyDamage(3, true)).when(Condition::SpellsHeld(3)),
        "VAC_304" => Card::script(|g, Play { id, .. }| {
            let picks = g.e[id].extra().returns.clone();
            if picks.len() == 3 {
                g.names(Choice::Gain(0, false), id, picks);
            }
            Ok(())
        }),
        "TSC_060" | "BAR_743" => Card::script(|g, Play { i, id, .. }| {
            let holy = g.rule_name(id) == "TSC_060";
            if g.living(i, id)
                && g.p[i].hand.iter().any(|&x| {
                    g.e[x].f.kind == "spell"
                        && g.e[x].f.school == if holy { "holy" } else { "nature" }
                })
            {
                if holy {
                    g.e[id].flags |= TAUNT | SHIELD;
                } else {
                    g.buff(id, 0, 2);
                }
            }
            Ok(())
        }),
        "DED_513" => Card::script(super::combat::strike::<2>)
            .target(Target::Character)
            .when(Condition::Shadow),
        "SCH_613" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.heal(i, t, 5);
            }
            Ok(())
        })
        .target(Target::ExpensiveSpellCharacter)
        .when(Condition::HoldingBigSpell),
        "VAC_521" => Card::play(CopySelf).when(Condition::HoldingBigSpell),
        "YOD_040" => Card::play(Armor(5)).when(Condition::HoldingBigSpell),
        "TRL_523" => Card::play(ClassDiscover("elise")).when(Condition::Dragon),
        "TSC_652" => Card::script(|g, Play { i, .. }| {
            if let Some(n) = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.kind == "spell")
                .map(|&x| g.cost(i, x))
                .max()
            {
                g.p[i].refresh_mana(n);
            }
            Ok(())
        }),
        "VAC_954" => Card::script(discount_schools),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn spellbooks_paid_spells_and_finished_casts_are_distinct() {
        for hero in ["AV_200", "TRL_065"] {
            let mut g = fixture(&["EX1_169", "EX1_169", "GAME_005", hero]);
            g.p[0].mana = 20;
            for _ in 0..3 {
                play(&mut g, 1, 0);
            }
            g.cast_stored(0, "RLK_042").unwrap();
            let before = g.p[0].spells_finished;
            play(&mut g, 1, 0);
            assert_eq!(
                g.p[0].spells_finished - before,
                if hero == "AV_200" { 2 } else { 3 }
            );
            let y = g.spawn(1, "CS2_172", 0).unwrap();
            g.apply([3, 0, 20, 0]).unwrap();
            assert_eq!(g.e[y].hp, 0);
            assert_eq!(
                g.e[g.p[0].power].progress,
                if hero == "AV_200" { 2 } else { 0 }
            );
        }
    }
    #[test]
    fn spellbooks_passive_hero_triggers_and_exile() {
        let mut g = fixture(&["GIL_504", "CS2_171"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 1);
        assert!(book().pools["sands2"].contains(&g.e[g.p[0].hand[0]].name()));
        g.p[0].mana = 10;
        g.gain(0, "YOD_009").unwrap();
        play(&mut g, 2, 0);
        assert!(g.p[0].board.is_empty() && g.p[0].deaths.is_empty());
        g.apply([1, 0, 0, 0]).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].spells_finished > 0);
    }
    #[test]
    fn spellbooks_three_held_and_one_held() {
        let mut g = fixture(&[
            "GAME_005", "EX1_169", "RLK_042", "TSC_064", "VAC_304", "TOY_054",
        ]);
        g.p[0].mana = 24;
        for _ in 0..4 {
            play(&mut g, 1, 0);
        }
        assert_eq!(g.e[g.p[1].hero].hp, 27);
        play(&mut g, 1, 0);
        assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
        g.apply([5, 0, 0, 1]).unwrap();
        let n = g.p[0].deck.len();
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].deck.len(), n - 1);
    }
    #[test]
    fn spellbooks_big_spells_and_known_schools() {
        for c in [
            "BAR_743", "TSC_060", "DED_513", "SCH_613", "VAC_521", "YOD_040", "TRL_523", "TSC_652",
            "VAC_954",
        ] {
            let mut g = fixture(&[c, "BT_024", "EX1_169", "ICC_041", "DRG_300"]);
            g.p[0].max = 10;
            g.e[g.p[0].hero].hp = 18;
            let x = g.p[0].hand[0];
            let hp = g.e[x].hp;
            play(
                &mut g,
                1,
                match c {
                    "SCH_613" => 1,
                    "DED_513" => 2,
                    _ => 0,
                },
            );
            match c {
                "BAR_743" => assert_eq!(g.e[x].hp, hp + 2),
                "TSC_060" => assert!(g.e[x].has(SHIELD)),
                "DED_513" => assert_eq!(g.e[g.p[1].hero].hp, 28),
                "SCH_613" => assert_eq!(g.e[g.p[0].hero].hp, 23),
                "VAC_521" => assert_eq!(g.p[0].board.len(), 2),
                "YOD_040" => assert_eq!(g.p[0].armor, 5),
                "TRL_523" => assert!(g.wait.is_some()),
                "TSC_652" => assert_eq!(g.p[0].mana, 10),
                _ => assert!(g.p[0].hand.iter().take(3).all(|&x| g.e[x].discount == 2)),
            }
        }
    }
    #[test]
    fn spellbooks_discounts_deaths_and_attack_gate() {
        let mut g = fixture(&["AT_005", "ICC_041", "RLK_730", "GAME_005"]);
        let x = g.spawn(0, "BOT_098", 0).unwrap();
        g.e[x].entered = g.turn - 1;
        let can = |g: &Duel| g.legal(0).iter().any(|a| a[0] == 4 && a[1] == 10);
        assert!(!can(&g));
        play(&mut g, 4, 0);
        assert!(can(&g));
        let y = g.p[0].hand[0];
        g.spawn(0, "RLK_543", 0).unwrap();
        assert_eq!(g.cost(0, y), g.e[y].f.cost - 1);
        for c in ["REV_374", "TID_707"] {
            let x = g.spawn(0, c, 0).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
        }
        assert_eq!(g.e[g.p[0].hand[2]].discount, 3);
        assert_eq!(g.p[0].hand.len(), 5);
    }
}
