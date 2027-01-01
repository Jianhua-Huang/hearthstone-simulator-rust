//! Historical summons, death-history selections and once-per-minion Frenzy.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    EnemyHero(i32),
    Peon,
    Octo,
    Kodo,
    Hyenas,
    SmallPilot,
    AudioBots,
}
fn reward(r: Reward) -> Effect {
    Effect::Historical(Ability::Rally(r))
}

pub(in crate::standard) fn frenzy(name: Name, damage: i64) -> Effect {
    use Effect::*;
    match name {
        "WON_143" => FromPool("amalgam_one"),
        "BAR_078" => Samuro,
        "BAR_020" => AttackRandom(false),
        "BAR_021" => Armor(damage as i32),
        "BAR_073" => Blacksmith,
        "WC_026" => Armor(8),
        "BAR_843" => WoundedAttack,
        "BAR_896" | "ONY_003" => Draw(1),
        "BAR_031" => GrowingCopy(false),
        "BAR_022" => reward(Reward::Peon),
        "BAR_024" => reward(Reward::EnemyHero(3)),
        "BAR_025" => Grant(SHIELD),
        "BAR_070" => Summon("BAR_070"),
        "BAR_071" => RandomDestroy,
        "BAR_320" => reward(Reward::Octo),
        "BAR_538" => reward(Reward::Kodo),
        "BAR_840" => OthersDamage(1),
        "WC_008" => reward(Reward::Hyenas),
        _ => None,
    }
}

impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        match self {
            Self::EnemyHero(n) => g.ability_damage(i, id, g.p[1 - i].hero, n),
            Self::Peon => {
                let pool = g.class_pool(i, "sands")?;
                for c in g.pick(pool, 1, true)? {
                    g.gain(i, c)?;
                }
            }
            Self::Octo => {
                for &x in &g.p[i].hand {
                    g.e[x].discount += 1;
                }
            }
            Self::Kodo => {
                if g.living(i, id) && g.e[id].name() == "BAR_538" {
                    g.transform_into(id, "BAR_538t")?;
                }
            }
            Self::Hyenas => {
                for _ in 0..4 {
                    g.spawn_by_card(i, i, "BAR_035t", usize::MAX)?;
                }
            }
            Self::SmallPilot => {
                if g.p[i].board.len() < 7 {
                    let pool: Vec<_> = g.p[i]
                        .hand
                        .iter()
                        .copied()
                        .filter(|&x| g.e[x].f.kind == "minion" && g.cost(i, x) <= 2)
                        .collect();
                    if !pool.is_empty() {
                        let x = pool[g.rng.below(pool.len())];
                        g.p[i].hand.retain(|&y| y != x);
                        g.retire_hand_entry(i, x);
                        g.recruit(i, i, x, k)?;
                    }
                }
            }
            Self::AudioBots => {
                let j = 1 - i;
                for x in g.e[id].extra().audio_bots.clone() {
                    if g.p[i].board.len() >= 7 {
                        break;
                    }
                    if g.e[x].name() != "ETC_425t" {
                        continue;
                    }
                    if let Some(pos) = g.p[j].hand.iter().position(|&y| y == x) {
                        g.p[j].hand.remove(pos);
                        g.retire_hand_entry(j, x);
                    } else if let Some(pos) = g.p[j].deck.iter().position(|&y| y == x) {
                        g.p[j].deck.remove(pos);
                    } else {
                        continue;
                    }
                    g.recruit(i, i, x, k)?;
                }
            }
        }
        Ok(())
    }
}

fn maxima(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    if g.p[i].board.len() >= 7 {
        return Ok(());
    }
    let pool: Vec<_> = g.p[i]
        .deck
        .iter()
        .copied()
        .filter(|&x| g.e[x].f.kind == "minion")
        .collect();
    if !pool.is_empty() {
        let x = pool[g.rng.below(pool.len())];
        g.p[i].deck.retain(|&y| y != x);
        g.recruit_with(i, i, x, usize::MAX, |g, y| {
            g.reactions
                .push_back(Reaction::VisageAttack(i, y, g.e[y].order));
            g.reactions
                .push_back(Reaction::DestroyPresent(i, y, g.e[y].residence));
        })?;
    }
    Ok(())
}

// Match each selected physical card to one different type. An amalgam may
// change slots when a later single-type candidate needs its current slot.
pub(super) fn tribes(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let party = g.rule_name(id) == "ETC_350";
    if party || g.rule_name(id) == "ETC_121" {
        let mut hand: Vec<_> = g.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].typed())
            .collect();
        g.rng.shuffle(&mut hand);
        let types: Vec<_> = hand
            .iter()
            .map(|&x| (g.e[x].f.tribes, g.e[x].added_tribe))
            .collect();
        let mut selected: Vec<_> = amalgam::distinct_indices(&types).map(|n| hand[n]).collect();
        selected.sort_by_key(|x| g.p[i].hand.iter().position(|y| y == x));
        for x in selected {
            if party {
                g.buff(x, 1, 1);
            } else {
                g.copy_to_hand(i, x)?;
            }
        }
    } else {
        let mut dead: Vec<_> = g.p[i]
            .deaths
            .iter()
            .copied()
            .filter(|f| f.tribes != "-")
            .collect();
        g.rng.shuffle(&mut dead);
        let types: Vec<_> = dead.iter().map(|f| (f.tribes, None)).collect();
        for n in amalgam::distinct_indices(&types).take(7 - g.p[i].board.len()) {
            g.spawn_by_card(i, i, dead[n].name, usize::MAX)?;
        }
    }
    Ok(())
}

fn recover(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let name = g.e[id].name();
    let mut dead: Vec<_> = g.p[i]
        .deaths
        .iter()
        .map(|f| f.name)
        .filter(|&c| match name {
            "BAR_334" => frenzy(c, 1) != Effect::None,
            "WW_421" => matches!(c, "WW_418" | "WW_419" | "WW_420"),
            _ => book().subtypes["IMP"].contains(c),
        })
        .collect();
    let count = match name {
        "BAR_334" => 2,
        "WW_421" => 7,
        _ => 4,
    };
    g.rng.shuffle(&mut dead);
    for c in dead.into_iter().take(count) {
        if g.p[i].board.len() >= 7 {
            break;
        }
        g.spawn_group(i, i, c, usize::MAX, |g, x| {
            if name == "WW_421" {
                g.e[x].flags |= WIND;
            }
            Ok(())
        })?;
    }
    if name == "BAR_334" {
        g.perform(i, id, Effect::OthersDamage(1), usize::MAX)?;
        g.deaths()?;
    } else if name == "REV_835t" {
        for x in g.minions(i) {
            if book().subtypes["IMP"].contains(g.e[x].name()) {
                g.buff(x, 2, 2);
            }
        }
    }
    Ok(())
}

fn skeletons(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let count = g.p[i].deaths.iter().filter(|f| f.name == "REV_845").count();
    for _ in 0..count {
        if g.p[i].board.len() < 7 {
            g.spawn_by_card(i, i, "REV_845", usize::MAX)?;
        } else {
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::RandomEnemy(2)));
        }
    }
    Ok(())
}

fn inherit(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let mut donors: Vec<_> = g.p[i]
        .deaths
        .iter()
        .copied()
        .filter(|f| f.has_printed_rattle())
        .collect();
    if g.rule_name(id) == "MAW_011" {
        donors.sort_by_key(|f| f.name);
        donors.dedup_by_key(|f| f.name);
        let options = g
            .sample(&donors, 3)
            .into_iter()
            .map(|f| (f.name, 0))
            .collect();
        g.offer_for(i, Choice::FireInherited(g.e[id].residence), id, options);
    } else {
        for f in g.sample(&donors, 3) {
            g.inherit_printed(i, id, f, false)?;
        }
    }
    Ok(())
}

fn pozzik(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    for _ in 0..2 {
        let x = g.gain(1 - i, "ETC_425t")?;
        if g.p[1 - i].hand.contains(&x) {
            g.e[id].extra_mut().audio_bots.push(x);
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "BAR_076t" | "BAR_077t" | "BAR_538t" | "REV_314t" | "ETC_425t" => passive,
        "BAR_022" | "BAR_024" | "BAR_025" | "BAR_070" | "BAR_071" | "BAR_320" | "BAR_538"
        | "ONY_003" | "WC_008" => passive, // frenzy()
        "BAR_840" => Card::play(OthersDamage(1)),
        "WW_418" | "WW_419" => passive, // attack redirect and replacement
        "BOT_035" | "BOT_237" => passive, // magnetic and printed keywords
        "BOT_251" => passive.on(Death, RandomDestroy),
        "DMF_089" => Card::script(maxima),
        "ETC_121" | "DMF_002" => Card::script(tribes),
        "WW_421" | "BAR_334" | "REV_835" | "REV_835t" => Card::script(recover),
        "TRL_537" | "MAW_011" => Card::script(inherit),
        "REV_514" => Card::script(skeletons),
        "ETC_425" => Card::script(pozzik).on(Death, reward(Reward::AudioBots)),
        "BOT_267" => passive.on(Death, reward(Reward::SmallPilot)),
        "DMF_071" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.return_minion(i, t, i, 0)?;
                if g.p[i].hand.contains(&t) {
                    g.e[t].extra_mut().one_cost_turn = Some(g.turn);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "BT_196" => Card::script(|g, Play { id, t, .. }| {
            if g.e[id].extra().drawn_turn == Some(g.turn) {
                for x in g.all() {
                    if x != id {
                        g.destroy_by(id, x);
                    }
                }
            } else if t != 0 {
                g.destroy_by(id, t);
            }
            g.deaths()
        })
        .target(Target::AnyMinionIfAvailable),
        "BT_481" => {
            Card::script(|g, Play { i, id, .. }| g.summon_from_tier(i, g.e[id].progress, 2))
        }
        "BAR_074" => Card {
            cannot_attack: true,
            ..passive
        },
        "BAR_075" => Card {
            cannot_attack: true,
            ..passive.on(OpponentSpellStart, BuffAllied(1))
        },
        "BAR_076" => Card {
            cannot_attack: true,
            ..passive.on(OpponentPlayed, Summon("BAR_076t"))
        },
        "BAR_077" => Card::script(|g, Play { i, .. }| {
            for _ in 0..g.p[i].extra().watch_posts.min(7) {
                g.spawn_by_card(i, i, "BAR_077t", usize::MAX)?;
            }
            Ok(())
        }),
        "BAR_547" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].extra().power_damage >= 10 {
                g.perform(i, id, EnemyDamage(10, true), usize::MAX)?;
                g.deaths()?;
            }
            Ok(())
        }),
        "TRL_316" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().power_damage >= 8 {
                g.spawn_by_card(i, i, "TRL_316t", usize::MAX)?;
            }
            Ok(())
        }),
        "TRL_316t" => Card {
            cannot_attack: true,
            ..passive.on(End, RandomEnemy(8))
        },
        "REV_314" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().nature_whelps += 1;
            Ok(())
        }),
        "TSC_633" => passive.on(End, Gain("TSC_638")),
        "TSC_054" => passive.on(MechSummoned, SplitEnemy(3)),
        "BAR_063" => passive.on(OtherSummoned, Effect::None),
        "TRL_257" => passive.on(FriendlyDeath, reward(Reward::EnemyHero(2))),
        "GDB_134" => Card {
            spellburst: Summon("GDB_134"),
            ..passive.on(End, RandomEnemy(3))
        },
        "CFM_851" => passive, // opponent draw
        "WW_346" => Card::play(Historical(Ability::AttackWave)),
        "AV_325" => passive.on(Death, Historical(Ability::AttackWave)),
        "TOY_827" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.spend_corpses(i, 5) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "GVG_042" => Card::script(|g, Play { i, repeat_cry, .. }| {
            for c in g.pick("megafin", 4, true)? {
                g.gain(i, c)?;
            }
            if !repeat_cry {
                g.overload(i, 3);
            }
            Ok(())
        }),
        "AT_117" => Card::script(|g, Play { i, id, .. }| {
            if g.board_spell_damage(i) > 0 {
                g.buff(id, 2, 2);
            }
            Ok(())
        }),
        "VAC_919" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_spell_drain = true;
            Ok(())
        }),
        "WW_383" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_spell_copies += 1;
            Ok(())
        }),
        "SW_418" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_draw_discount += 1;
            Ok(())
        }),
        "LOOT_383" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("cycle2", 1, true)?[0];
            g.spawn_by_card(i, 1 - i, c, usize::MAX)
        }),
        "VAC_301" => Card::script(|g, Play { i, .. }| {
            g.summon_from_tier(i, 5, 1 + g.p[i].cast_schools.count_ones() as usize)
        }),
        "LOOT_539" => Card::script(|g, Play { i, .. }| {
            let spells: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            if !spells.is_empty() {
                let x = spells[g.rng.below(spells.len())];
                g.e[x].known = true;
                g.summon_from_tier(i, g.e[x].local_cost(), 1)?;
            }
            Ok(())
        }),
        "MAW_008" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                g.draw_sequence(side, 5usize.saturating_sub(g.p[side].hand.len()) as i64)?;
            }
            Ok(())
        }),
        "TTN_475" => Card::script(|g, Play { i, .. }| {
            g.draw_sequence(i, 1 + i64::from(g.p[i].previous_elementals))
        }),
        _ => return Option::None,
    })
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
    fn bury(g: &mut Duel, c: Name) {
        let x = g.spawn(0, c, usize::MAX).unwrap();
        kill(g, x);
    }
    #[test]
    fn rally_history_play_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [55, 7]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            let other = g.p[1].hand.clone();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(
                g.wait.is_none()
                    && g.p[0].hand.is_empty()
                    && g.p[1].hand == other
                    && g.p[0].board == [x],
                "{c}"
            );
            n += 1;
        }
        assert_eq!(n, 18);
    }
    #[test]
    fn rally_maxima_recruits_attacks_then_dies_and_triggers() {
        let mut g = fixture(&["DMF_089"]);
        let x = g.alloc("EX1_096").unwrap();
        let spell = g.alloc("CORE_CS2_024").unwrap();
        g.p[0].deck = vec![x, spell];
        let h = g.p[1].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 0);
        assert_eq!(hp - g.e[h].hp, 2);
        assert!(g.p[0].grave.contains(&x));
        assert_eq!(g.p[0].hand, [spell]);
        let mut g = fixture(&["DMF_089"]);
        let x = g.alloc("CORE_EX1_319").unwrap();
        g.p[0].deck = vec![x];
        let h = g.p[0].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 0);
        assert_eq!(g.e[h].hp, hp);
        assert_eq!(g.p[0].attacks, 1);
    }
    #[test]
    fn rally_frenzy_revival_uses_surviving_minions_once() {
        let mut g = fixture(&["BAR_334"]);
        for c in ["BAR_024", "BAR_025", "CS2_231"] {
            bury(&mut g, c);
        }
        let h = g.p[1].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        assert_eq!(hp - g.e[h].hp, 3);
        for x in g.p[0].board.clone() {
            if g.e[x].name() == "BAR_334" {
                assert_eq!(g.e[x].hp, 4);
                continue;
            }
            assert!(g.e[x].frenzy_used);
            assert_eq!(g.e[x].has(SHIELD), g.e[x].name() == "BAR_025");
            g.damage(x, 1);
        }
        g.flush().unwrap();
        assert_eq!(hp - g.e[h].hp, 3);
        for (c, expected) in [
            ("BAR_022", 1),
            ("BAR_320", 0),
            ("ONY_003", 1),
            ("BAR_538", 0),
            ("BAR_070", 0),
            ("WC_008", 0),
            ("BAR_840", 0),
            ("BAR_071", 0),
        ] {
            let mut g = fixture(&["CS2_182"]);
            let x = g.spawn(0, c, 0).unwrap();
            let y = g.spawn(1, "CS2_182", 0).unwrap();
            g.damage(x, 1);
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].hand.len(), 1 + expected, "{c}");
            match c {
                "BAR_320" => assert_eq!(g.cost(0, g.p[0].hand[0]), 3),
                "BAR_538" => assert_eq!(g.e[x].name(), "BAR_538t"),
                "BAR_070" => assert_eq!(g.p[0].board.len(), 2),
                "WC_008" => assert_eq!(g.p[0].board.len(), 5),
                "BAR_840" => assert_eq!(g.e[y].hp, 4),
                "BAR_071" => assert!(!g.living(1, y)),
                _ => {}
            }
        }
    }
    #[test]
    fn rally_imps_ogres_and_skeleton_overflow() {
        let mut g = fixture(&["REV_835"]);
        for c in ["BRM_006t", "CS2_231", "CS2_231", "CS2_231", "CS2_231"] {
            bury(&mut g, c);
        }
        let imp = g.spawn(0, "BRM_006t", 0).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "REV_835t");
        play(&mut g, 1, 0);
        assert_eq!(g.e[imp].atk, 3);
        assert_eq!(g.e[g.p[0].board[2]].hp, 3);
        let mut g = fixture(&["WW_421"]);
        for c in ["WW_418", "WW_419", "WW_420", "CS2_182"] {
            bury(&mut g, c);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 4);
        assert!(g.p[0].board[1..]
            .iter()
            .all(|&x| g.e[x].has(WIND) && g.e[x].has(RUSH)));
        let mut g = fixture(&["REV_514"]);
        for _ in 0..3 {
            bury(&mut g, "REV_845");
        }
        for _ in 0..5 {
            g.spawn(0, "CS2_231", 0).unwrap();
        }
        let h = g.p[1].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 0);
        assert_eq!(hp - g.e[h].hp, 4);
        assert_eq!(g.e[g.p[0].board[6]].name(), "REV_845");
    }
    #[test]
    fn rally_tribes_assign_duals_once_and_keep_buffs_on_hand_copies() {
        let mut g = fixture(&[
            "ETC_121", "BOT_603", "BOT_563", "BOT_563", "DAL_087t", "CS2_182",
        ]);
        let dual = g.p[0].hand[1];
        g.e[dual].discount = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 8);
        assert_eq!(g.cost(0, g.p[0].hand[5]), 2);
        let mut g = fixture(&["DMF_002"]);
        for c in ["BOT_603", "BOT_563", "BOT_563", "DAL_087t", "CS2_182"] {
            bury(&mut g, c);
        }
        play(&mut g, 1, 0);
        let mut names: Vec<_> = g.p[0].board[1..].iter().map(|&x| g.e[x].name()).collect();
        names.sort_unstable();
        assert_eq!(names, ["BOT_563", "BOT_603", "DAL_087t"]);
    }
    #[test]
    fn rally_deathrattles_choose_inherit_and_fire() {
        for c in ["MAW_011", "TRL_537"] {
            let mut g = fixture(&[c]);
            bury(&mut g, "EX1_096");
            let before = g.p[0].hand.len() - 1;
            let x = g.p[0].hand[0];
            play(&mut g, 1, 0);
            let fires = usize::from(c == "MAW_011");
            if fires > 0 {
                g.apply([5, 0, 0, 1]).unwrap();
                assert!(g.p[0].hand.iter().any(|&x| g.e[x].name() == "EX1_096"));
            }
            assert_eq!(g.p[0].hand.len(), before + 2 * fires);
            kill(&mut g, x);
            assert_eq!(g.p[0].hand.len(), before + 2 * fires + 1);
        }
        let mut g = fixture(&["ETC_425"]);
        g.p[1].hand.clear();
        let unrelated = g.gain(1, "ETC_425t").unwrap();
        play(&mut g, 1, 0);
        let bots = g.p[1].hand[1..].to_vec();
        g.shuffle_hand_card(1, 1, bots[0], false);
        g.p[1].hand.retain(|&x| x != bots[1]);
        g.summon(1, bots[1], 0).unwrap();
        let x = g.p[0].board[0];
        kill(&mut g, x);
        assert_eq!(g.p[0].board, [bots[0]]);
        assert_eq!(g.p[1].hand, [unrelated]);
        assert_eq!(g.p[1].board, [bots[1]]);
    }
    #[test]
    fn rally_draw_not_gain_and_one_turn_return() {
        for drawn in [false, true] {
            let mut g = fixture(&[]);
            let friend = g.spawn(0, "CS2_182", 0).unwrap();
            let foe = g.spawn(1, "CS2_182", 0).unwrap();
            let x = g.alloc("BT_196").unwrap();
            if drawn {
                g.draw_id(0, x);
            } else {
                g.give(0, x);
            }
            play(&mut g, 1, if drawn { 0 } else { 20 });
            assert_eq!(g.living(0, friend), !drawn);
            assert!(!g.living(1, foe));
        }
        let mut g = fixture(&["DMF_071"]);
        let x = g.spawn(0, "CS2_200", 0).unwrap();
        play(&mut g, 1, 10);
        assert_eq!(g.cost(0, x), 1);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.cost(0, x), 6);
    }
    #[test]
    fn rally_post_counts_and_played_only() {
        let mut g = fixture(&["BAR_077"]);
        for c in ["BAR_074", "BAR_075", "BAR_076"] {
            bury(&mut g, c);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 4);
        let mut g = fixture(&["CORE_CS2_024", "CS2_231"]);
        let watch = g.spawn(1, "BAR_075", 0).unwrap();
        g.spawn(1, "BAR_076", 1).unwrap();
        g.spawn(1, "BAR_074", 2).unwrap();
        let reporter = g.spawn(1, "CFM_851", 3).unwrap();
        g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.p[1].board.len(), 4);
        assert_eq!(g.e[watch].atk, 5);
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].board.len(), 5);
        let x = g.alloc("CS2_182").unwrap();
        g.draw_id(0, x);
        g.flush().unwrap();
        assert_eq!(g.cost(0, x), 5);
        assert_eq!(g.e[reporter].atk, 5);
    }
    #[test]
    fn rally_power_damage_is_actual_and_nature_persists() {
        for (c, limit) in [("TRL_316", 8), ("BAR_547", 10)] {
            let mut g = fixture(&[c]);
            g.install(0, "HERO_08bp").unwrap();
            let power = g.p[0].power;
            let hero = g.p[1].hero;
            let shield = g.spawn(1, "CS2_182", 0).unwrap();
            g.e[shield].flags |= SHIELD;
            g.ability_damage(0, power, shield, 1);
            assert_eq!(g.p[0].extra().power_damage, 0);
            g.ability_damage(0, power, hero, limit);
            assert_eq!(g.p[0].extra().power_damage, limit);
            let hp = g.e[hero].hp;
            play(&mut g, 1, 0);
            if c == "TRL_316" {
                assert_eq!(g.e[g.p[0].board[1]].name(), "TRL_316t");
            } else {
                assert_eq!(hp - g.e[hero].hp, 10);
                assert!(!g.living(1, shield));
            }
        }
        let mut g = fixture(&["REV_314", "CORE_CS2_009"]);
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        kill(&mut g, x);
        g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 10);
        assert_eq!(g.e[g.p[0].board[1]].name(), "REV_314t");
    }
    #[test]
    fn rally_draw_and_spell_bonuses_are_consumed_once() {
        let mut g = fixture(&["SW_418", "WW_383", "VAC_919"]);
        let h = g.p[0].hero;
        g.e[h].hp -= 10;
        for _ in 0..3 {
            play(&mut g, 1, 0);
        }
        let x = g.alloc("CS2_182").unwrap();
        g.draw_id(0, x);
        let spell = g.alloc("CORE_CS2_024").unwrap();
        g.draw_id(0, spell);
        g.flush().unwrap();
        assert_eq!(g.cost(0, x), 3);
        assert_eq!(g.p[0].hand.len(), 3);
        assert_ne!(g.p[0].hand[2], spell);
        let hp = g.e[h].hp;
        g.p[0].mana = 10;
        for _ in 0..2 {
            play(&mut g, 2, 2);
        }
        assert_eq!(g.e[h].hp - hp, 3);
    }
    #[test]
    fn rally_summon_listeners_and_second_hand_minion() {
        let mut g = fixture(&["CS2_168"]);
        let x = g.spawn(0, "BOT_267", 0).unwrap();
        let y = g.p[0].hand[0];
        g.spawn(0, "BAR_063", 1).unwrap();
        kill(&mut g, x);
        assert!(g.p[0].hand.is_empty() && g.living(0, y));
        assert_eq!(g.e[y].atk, 3);
        assert!(g.e[y].has(RUSH));
        g.spawn(0, "TSC_054", 0).unwrap();
        let hero = g.p[1].hero;
        let hp = g.e[hero].hp;
        g.spawn(0, "BOT_603", 0).unwrap();
        g.flush().unwrap();
        assert_eq!(hp - g.e[hero].hp, 3);
        let tank = g.spawn(0, "AV_325", 0).unwrap();
        g.buff(tank, 1, 1);
        let foe = g.spawn(1, "CS2_182", 0).unwrap();
        kill(&mut g, tank);
        assert_eq!(g.e[foe].hp, 1);

        let mut g = fixture(&["AT_117", "GVG_042"]);
        g.spawn(0, "CS2_142", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[1]].atk, 6);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].hand.len(), g.p[0].owed), (4, 3));
        assert!(g.p[0].hand.iter().all(|&x| g.e[x].tribe("murloc")));
    }
    #[test]
    fn rally_ogre_rider_replaces_strike_but_uses_attack() {
        let mut both = [false; 2];
        for seed in 0..24 {
            let mut g = fixture(&[]);
            let rider = g.spawn(0, "WW_419", 0).unwrap();
            let enemy = g.spawn(1, "CS2_182", 0).unwrap();
            g.rng = Random::new(seed);
            g.apply([4, 10, 20, 0]).unwrap();
            let replaced = g.e[enemy].hp == 5;
            both[usize::from(replaced)] = true;
            assert_eq!(g.e[g.p[0].hero].turn_bonus, if replaced { 3 } else { 0 });
            assert_eq!(g.e[rider].hp, if replaced { 6 } else { 2 });
            assert!(!g.legal(0).contains(&[4, 10, 20, 0]));
        }
        assert_eq!(both, [true, true]);
    }
    #[test]
    fn rally_held_deaths_and_tier_summons() {
        let mut g = fixture(&[]);
        bury(&mut g, "CS2_231");
        let x = g.gain(0, "BT_481").unwrap();
        assert_eq!(g.e[x].progress, 0);
        bury(&mut g, "CS2_231");
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        assert!(g.p[0].board[1..].iter().all(|&x| g.e[x].f.cost == 1));
        let mut g = fixture(&["LOOT_539"]);
        let x = g.alloc("CORE_CS2_029").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [x]);
        assert_eq!(g.e[g.p[0].board[1]].f.cost, 4);
        let mut g = fixture(&["TOY_827"]);
        g.p[0].corpses = 5;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].corpses, 0);
        assert_eq!(g.p[0].board.len(), 2);
    }
}
