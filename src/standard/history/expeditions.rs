use super::*;
use reactions::HitTargets;
fn joust_draw(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let kind = if g.rule_name(id) == "AT_058" {
        "minion"
    } else {
        "spell"
    };
    let a = g.joust_entry(i, kind);
    let b = g.joust_entry(1 - i, kind);
    if let Some(x) = a {
        if b.is_none_or(|y| g.e[x].local_cost() > g.e[y].local_cost()) {
            g.p[i].deck.retain(|&v| v != x);
            g.draw_id(i, x);
        }
    }
    Ok(())
}
fn recruit_from(g: &mut Duel, i: Seat, side: Seat, one: bool) -> Checked {
    if g.p[side].board.len() < 7 {
        if let Some(x) = g.select_tutor(side, None, |e| {
            e.f.kind == "minion" && (!one || e.local_cost() == 1)
        }) {
            g.recruit(i, side, x, usize::MAX)?;
        }
    }
    Ok(())
}
fn team(g: &Duel, i: Seat, id: Id, tribe: Name) -> bool {
    g.minions(i).iter().any(|&x| x != id && g.e[x].tribe(tribe))
}
fn conditional(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    use Effect::*;
    let p = &g.p[i];
    let c = g.rule_name(id);
    let effect = match c {
        "AT_108" | "AT_112" => {
            if g.joust_cost(i) > g.joust_cost(1 - i) {
                Grant(if c == "AT_108" {
                    CHARGE
                } else {
                    TAUNT | SHIELD
                })
            } else {
                return Ok(());
            }
        }
        "BAR_062" if team(g, i, id, "murloc") => BuffSelf(1, 1),
        "BOT_552" if g.minions(i).iter().filter(|&&x| g.e[x].hp == 7).count() >= 3 => {
            EnemyDamage(7, true)
        }
        "CFM_328" if g.minions(i).into_iter().any(|x| x != id && g.e[x].hp >= 6) => Draw(2),
        "LOOT_124" if g.minions(i).iter().all(|&x| x == id) => Grant(TAUNT | SHIELD),
        "NX2_007" if p.previous_elementals > 0 => SummonMany("NX2_007t", 3),
        "NX2_027" if p.armor >= 5 => CopySelf,
        "SW_089" => OthersDamage(p.hand.len() as i32),
        "SW_305" if g.attack(i, id) >= 4 => Grant(RUSH),
        "SW_400" if !p.quests.is_empty() => ClassDiscover("elise"),
        "TRL_311" if p.previous_elementals > 0 => OthersDamage(3),
        "TRL_514" if g.minions(1 - i).len() >= 2 => BuffSelf(1, 0),
        "TRL_545" if p.restored_health >= 10 => {
            g.perform(i, id, BuffSelf(4, 4), usize::MAX)?;
            Grant(TAUNT)
        }
        "TSC_610" if g.e[p.hero].last_declaration_turn == g.turn => EnemyDamage(2, true),
        "WW_433" if p.hand.iter().any(|&x| g.cost(i, x) == 3) => FromPool("cycle3"),
        "WW_901" if p.hand.iter().any(|&x| g.cost(i, x) == 2) => Gain("GAME_005"),
        "YOD_007" if p.previous_elementals > 0 => CopySelf,
        "YOD_030" if !p.quests.is_empty() => Gain("GAME_005"),
        "YOP_014" if p.armor > 0 => BuffSelf(2, 2),
        _ => return Ok(()),
    };
    g.perform(i, id, effect, usize::MAX)
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "BAR_060t" | "DRG_207t" | "GIL_508t" | "KAR_010a" | "NX2_007t" | "TSC_646t"
        | "ULD_439t" | "ULD_430t" => Card::default(),
        "AT_108" | "AT_112" | "BAR_062" | "BOT_552" | "CFM_328" | "LOOT_124" | "NX2_007"
        | "NX2_027" | "SW_089" | "SW_305" | "SW_400" | "TRL_311" | "TRL_514" | "TRL_545"
        | "TSC_610" | "WW_433" | "WW_901" | "YOD_007" | "YOD_030" | "YOP_014" => {
            Card::script(conditional)
        }
        "AT_007" | "WON_344" => Card::script(|g, Play { i, .. }| {
            let spells = g.pick("any_spell", 2, true)?;
            let x = g.gain(i, spells[0])?;
            g.e[x].discount += 2;
            g.gain(1 - i, spells[1])?;
            Ok(())
        }),
        "AT_058" | "LOOT_170" => Card::script(joust_draw),
        "BAR_060" => Card::play(Summon("BAR_060t")),
        "BRM_008" | "WON_073" => Card::script(|g, Play { i, id, .. }| {
            let targets: Vec<_> = g
                .minions(1 - i)
                .into_iter()
                .filter(|&x| g.e[x].hp == g.e[x].max)
                .collect();
            for t in targets {
                g.ability_damage(i, id, t, 2);
            }
            Ok(())
        }),
        "CFM_312" | "WON_084" => Card::script(|g, Play { i, .. }| g.summon_jade(i, false, true)),
        "CFM_715" | "WON_118" => Card::script(|g, Play { i, .. }| g.jade_golem(i, false)),
        "DAL_058" => Card::script(|g, Play { i, .. }| recruit_from(g, i, 1 - i, false)),
        "DAL_163" => Card::script(|g, Play { id, .. }| {
            let pool = book().pools["opponent_class9"]
                .iter()
                .copied()
                .filter(|c| book().faces[c].kind == "minion")
                .collect();
            let opts = g.pick_from(pool, 3);
            g.names(Choice::Gain(0, false), id, opts);
            Ok(())
        }),
        "DED_521" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 12, HitTargets::Others))
        }
        "DMF_062" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].previous_elementals > 0 {
                g.ability_damage(i, id, t, 3);
            }
            Ok(())
        })
        .target(Target::ElementalCharacter),
        "DMF_531" => Card::play(BuffRandomHand(1, 1)),
        "DRG_020" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, GainRandom("lackey"), usize::MAX)?;
            g.gain_armor(i, 3);
            Ok(())
        }),
        "DRG_063" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && team(g, 1 - i, id, "dragon") {
                g.buff(id, 4, 4);
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "DRG_064" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                if g.p[1 - i].board.len() == 7 {
                    break;
                }
                let c = g.pick("cycle1", 1, true)?[0];
                g.spawn_by_card(i, 1 - i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "DRG_070" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.copy_to_hand(i, t)?;
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("dragon")),
        "DRG_207" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].hand.len() as i64;
            if n > 0 {
                g.summon_sized(i, "DRG_207t", n, n)?;
            }
            Ok(())
        }),
        "GDB_303" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("lesson_fire", 5, true)? {
                let x = g.alloc(c)?;
                g.e[x].discount = 2;
                g.insert_shuffled(i, i, x, false);
            }
            Ok(())
        }),
        "GDB_440" => Card::script(|g, Play { i, .. }| {
            let x = g.p[i].hero;
            if g.e[x].hp + g.e[g.p[1 - i].hero].hp == 42 {
                g.e[x].max = g.e[x].max.max(42);
                g.e[x].hp = 42;
                g.note_hero_health_change(i);
                g.check_full_health(i);
            }
            Ok(())
        }),
        "GIL_125" => Card::script(|g, Play { id, .. }| {
            let mut targets = g.all();
            targets.retain(|&x| x != id);
            if !targets.is_empty() {
                for _ in 0..3 {
                    let x = targets[g.rng.below(targets.len())];
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        }),
        "GIL_212" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("cycle1", 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "GIL_213" => Card::script(|g, Play { i, .. }| {
            let pair = g.pick("cycle2", 2, true)?;
            g.gain(i, pair[0])?;
            g.gain(1 - i, pair[1])?;
            Ok(())
        }),
        "GIL_508" => Card::play(SummonMany("GIL_508t", 2)).when(Condition::HeroDamaged),
        "GVG_097" => Card::script(|g, Play { i, id, .. }| {
            let n = g
                .minions(1 - i)
                .into_iter()
                .filter(|&x| {
                    let mut effects = vec![];
                    g.e[x].capture_rattles(x, &mut effects);
                    !effects.is_empty()
                })
                .count() as i32;
            g.perform(i, id, BuffSelf(n, n), usize::MAX)
        }),
        "GVG_123" | "WON_033" => Card::play(GainRandom("lesson_fire")).when(Condition::Mech),
        "ICC_415" => Card::script(|g, Play { i, id, .. }| {
            let mut cards = vec![];
            for &x in &g.p[i].deck {
                let e = &g.e[x];
                if e.f.kind == "minion" && !cards.contains(&e.name()) {
                    cards.push(e.name());
                }
            }
            let opts = g.pick_from(cards, 3);
            g.names(Choice::Gain(0, false), id, opts);
            Ok(())
        }),
        "ICC_904" => Card::script(|g, Play { i, id, .. }| {
            let n =
                g.p.iter()
                    .map(|p| p.deaths.len() - p.deaths_at_start)
                    .sum::<usize>() as i32;
            g.perform(i, id, BuffSelf(n, n), usize::MAX)
        }),
        "KAR_010" => Card::play(SummonMany("KAR_010a", 2)).when(Condition::Dragon),
        "LOE_006" | "ULD_188" => Card::script(|g, Play { i, id, .. }| {
            let death = g.rule_name(id) == "LOE_006";
            let opts = g.class_picks(i, "ungoro_path", |f| {
                if death {
                    f.printed_death
                } else {
                    f.cost == 4
                }
            })?;
            g.names(Choice::Gain(i32::from(death), false), id, opts);
            Ok(())
        }),
        "LOE_020" => Card::script(|g, Play { i, .. }| {
            recruit_from(g, i, i, true)?;
            recruit_from(g, i, 1 - i, true)
        }),
        "REV_360" => Card::script(|g, Play { i, .. }| {
            let c = super::derivatives::SEEDS[g.rng.below(3)];
            g.spawn_by_card(i, i, c, usize::MAX)
        }),
        "RLK_216" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.printed_death {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "SCH_160" => Card::script(|g, Play { i, .. }| {
            let opts = book().pools[g.class_pool(i, "sands")?]
                .iter()
                .copied()
                .filter(|c| book().faces[c].cost == 1)
                .collect();
            if let Some(c) = g.pick_from(opts, 1).pop() {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "SW_032" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                if g.e[x].tribe("elemental") {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "SW_315" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Option::None, false);
            for x in g.p[i].hand.clone() {
                if g.e[x].f.kind == "minion" {
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        }),
        "TID_710" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].deck.clone() {
                if g.e[x].f.kind == "minion" && g.e[x].f.cry {
                    g.buff(x, 1, 1);
                }
            }
            Ok(())
        }),
        "TOY_503" => Card::play(CopySelf),
        "TSC_646" => Card::play(SummonMany("TSC_646t", 2)).when(Condition::Mech),
        "ULD_197" => Card::script(|g, Play { i, .. }| {
            for t in g.minions(1 - i) {
                g.e[t].turn_bonus -= 2;
            }
            Ok(())
        }),
        "ULD_439" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(i, "ULD_439t")?;
            }
            Ok(())
        }),
        "ULD_712" => Card::play(Summon("ULD_430t")),
        "WON_035" => Card::play(SplitEnemy(6)).when(Condition::Mech),
        "WON_139" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor(i, Some("mech"), false) {
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "WORK_032" => Card::play(CopySelf).when(Condition::HeroDamaged),
        "WW_424" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..g.p[i].elemental_streak.min(6) {
                if g.p[i].board.len() == 7 {
                    break;
                }
                g.copy_self(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "WW_820" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 5);
            }
            Ok(())
        })
        .when(Condition::Dragon)
        .target(Target::DragonEnemy),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn expeditions_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [72, 8]);
    }
    #[test]
    fn expeditions_joust_keeps_the_revealed_card() {
        for (a, b, success) in [("CS2_182", "CS2_065", true), ("CS2_182", "CS2_182", false)] {
            let mut g = fixture(&["AT_058"]);
            let x = g.alloc(a).unwrap();
            g.p[0].deck = vec![x];
            g.p[1].deck = vec![g.alloc(b).unwrap()];
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.contains(&x), success);
            assert_eq!(g.p[0].deck.contains(&x), !success);
            assert_eq!(g.p[1].deck.len(), 1);
        }
    }
    #[test]
    fn expeditions_jade_and_conditional_tokens() {
        let mut g = fixture(&["CFM_715", "CFM_312"]);
        play(&mut g, 1, 0);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        let a = g.p[0].board[1];
        let b = g.p[0].board[3];
        assert_eq!((g.e[a].atk, g.e[b].atk), (1, 2));
        assert!(!g.e[a].has(TAUNT) && g.e[b].has(TAUNT));
        let mut g = fixture(&["KAR_010", "KAR_010a"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        let mut g = fixture(&["WW_424"]);
        g.p[0].elemental_streak = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
    }
    #[test]
    fn expeditions_shuffle_split_and_recruit() {
        let mut g = fixture(&["GDB_303"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 5);
        assert!(g.p[0]
            .deck
            .iter()
            .all(|&x| g.e[x].f.school == "fire" && g.e[x].discount == 2));
        let mut g = fixture(&["DED_521"]);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hero].hp + g.e[g.p[1].hero].hp, 48);
        let mut g = fixture(&["LOE_020"]);
        for i in 0..2 {
            g.p[i].deck = vec![g.alloc("CS2_065").unwrap()];
        }
        play(&mut g, 1, 0);
        assert!(g
            .p
            .iter()
            .all(|p| p.deck.is_empty() && g.e[*p.board.last().unwrap()].name() == "CS2_065"));
    }
}
