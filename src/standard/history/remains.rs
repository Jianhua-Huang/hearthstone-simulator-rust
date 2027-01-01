//! Historical deathrattles. Carry the reward itself when the rattle is copied.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    HandRattle(i32),
    Rats,
    Chimaera,
    BuffPair,
    LowPool(bool),
    Bonus,
    Claw,
    Missiles,
    Revive,
    Skull,
    EnemyTurn(EffectKind),
    SelfWave,
    GainPool(bool),
    RecruitPair,
    DeckCopy(bool),
    OtherCoin,
    Pair(Name),
    Turtles,
    OneHealth,
    Bait,
    Freeze,
    Sleep,
    TauntDraw,
    Highest,
    Team(i32),
    Taunts,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum EffectKind {
    Ghoul,
    Armor,
    Hero,
}
impl Duel {
    pub(in crate::standard) fn rush_neighbors(&mut self, i: Seat, near: [Id; 2]) {
        for x in near {
            if x != 0 && self.living(i, x) && self.e[x].f.kind == "minion" && self.e[x].dormant == 0
            {
                self.buff(x, 1, 1);
                self.e[x].flags |= RUSH;
            }
        }
    }
}
fn recruit_hand(g: &mut Duel, i: Seat, limit: Option<i32>, k: usize) -> Checked {
    if g.p[i].board.len() == 7 {
        return Ok(());
    }
    let mut choices: Vec<_> = g.p[i]
        .hand
        .iter()
        .copied()
        .filter(|&x| {
            let e = &g.e[x];
            e.f.kind == "minion"
                && limit.is_none_or(|n| e.f.has_printed_rattle() && g.cost(i, x) <= n)
        })
        .collect();
    if limit.is_none() {
        if let Some(min) = choices.iter().map(|&x| g.cost(i, x)).min() {
            choices.retain(|&x| g.cost(i, x) == min);
        }
    }
    if let Some(x) = g.pick_from(choices, 1).pop() {
        g.p[i].hand.retain(|&y| x != y);
        g.retire_hand_entry(i, x);
        g.recruit(i, i, x, k)?;
    }
    Ok(())
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use Reward::*;
        let j = 1 - i;
        match self {
            HandRattle(n) => recruit_hand(g, i, Some(n), k)?,
            Rats => {
                for step in 0..g.source_attack(i, id).clamp(0, 7) as usize {
                    if g.p[i].board.len() == 7 {
                        break;
                    }
                    g.spawn_by_card(i, i, "CFM_316t", k.saturating_add(step))?;
                }
            }
            Chimaera => {
                let n = g.source_attack(i, id);
                if n > 0 {
                    g.summon_sized(i, "YOG_506t", n, n)?;
                }
            }
            BuffPair => {
                for x in g.pick_from(g.minions(i), 2) {
                    g.buff(x, 2, 2);
                }
            }
            LowPool(mech) => {
                let pool: Vec<_> = book()
                    .roots
                    .iter()
                    .copied()
                    .filter(|c| {
                        let f = &book().faces[c];
                        f.kind == "minion"
                            && f.cost <= 3
                            && if mech {
                                f.tribes.split(',').any(|t| matches!(t, "mech" | "all"))
                            } else {
                                f.has_printed_rattle()
                            }
                    })
                    .collect();
                for offset in 0..2 {
                    if g.p[i].board.len() == 7 || pool.is_empty() {
                        break;
                    }
                    let c = pool[g.rng.below(pool.len())];
                    g.spawn_by_card(i, i, c, k.saturating_add(offset))?;
                }
            }
            Bonus => {
                for x in g.minions(i) {
                    g.grant_bonus(i, x);
                }
            }
            Claw => {
                if let Some(x) = g.tutor(i, None, false) {
                    g.buff(x, 3, 3);
                }
            }
            Missiles => {
                for _ in 0..4 {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::RandomEnemy(2)));
                }
            }
            Revive => {
                let rows = g.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.name != "GDB_468" && f.has_printed_rattle())
                    .map(|f| f.name)
                    .collect();
                if let Some(c) = g.pick_from(rows, 1).pop() {
                    g.spawn_by_card(i, i, c, k)?;
                }
            }
            Skull => g.spawn_by_card(i, j, "ICC_025t", usize::MAX)?,
            EnemyTurn(kind) => {
                if g.active != i {
                    match kind {
                        EffectKind::Ghoul => g.spawn_by_card(i, i, "ICC_900t", k)?,
                        EffectKind::Armor => g.gain_armor(i, 6),
                        EffectKind::Hero => g.ability_damage(i, id, g.p[j].hero, 3),
                    }
                }
            }
            SelfWave => {
                for x in g.minions(i) {
                    g.ability_damage(i, id, x, 5);
                }
                g.deaths()?;
            }
            GainPool(spell) => {
                let rows = book()
                    .roots
                    .iter()
                    .copied()
                    .filter(|c| {
                        let f = &book().faces[c];
                        if spell {
                            f.kind == "spell" && f.school == "shadow"
                        } else {
                            f.kind == "minion" && f.has_printed_rattle()
                        }
                    })
                    .collect();
                if let Some(c) = g.pick_from(rows, 1).pop() {
                    g.gain(i, c)?;
                }
            }
            RecruitPair => {
                for _ in 0..2 {
                    g.pull_from_deck(i, |e| e.f.kind == "minion" && e.local_cost() <= 4, 0)?;
                }
            }
            DeckCopy(hand) => {
                let pool = g.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| {
                        let e = &g.e[x];
                        e.f.kind == "minion"
                            && if hand {
                                e.name() != "RLK_217" && e.f.has_printed_rattle()
                            } else {
                                e.name() != "REV_015"
                            }
                    })
                    .collect();
                if let Some(x) = g.pick_from(pool, 1).pop() {
                    if hand {
                        let mut piece = g.e[x].physical_copy();
                        piece.atk = 4;
                        piece.hp = 4;
                        piece.max = 4;
                        piece.discount += 4;
                        g.deliver_copy(i, piece)?;
                    } else {
                        g.copy_group(i, x, k, |g, y| g.set_stats(y, 2, 2))?;
                    }
                }
            }
            OtherCoin => {
                g.gain(j, "GAME_005")?;
            }
            Pair(c) => {
                for _ in 0..2 {
                    g.gain(i, c)?;
                }
            }
            Turtles => {
                for _ in 0..2 {
                    let c = ["WON_013t", "WON_013t2", "WON_013t3", "WON_013t4"][g.rng.below(4)];
                    g.gain(i, c)?;
                }
            }
            OneHealth => {
                for _ in 0..2 {
                    g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.max == 1);
                }
            }
            Bait => {
                recruit_hand(g, i, None, k)?;
                recruit_hand(g, j, None, usize::MAX)?;
            }
            Freeze => {
                for t in g.pick_from(g.characters(j), 3) {
                    if g.e[t].freeze {
                        g.ability_damage(i, id, t, 5);
                    } else {
                        g.freeze_target(t);
                    }
                }
                g.deaths()?;
            }
            Sleep => {
                for x in g.all() {
                    if x != id {
                        g.e[x].entered = g.turn;
                    }
                }
            }
            TauntDraw => {
                if let Some(x) = g.tutor_matching(i, false, |e| {
                    e.f.kind == "minion" && e.name() != "VAC_518" && e.has(TAUNT)
                }) {
                    g.e[x].discount += 2;
                }
            }
            Highest => {
                g.tutor_matching(i, true, |_| true);
            }
            Team(n) => {
                for x in g.all() {
                    if x != id {
                        g.buff(x, n, n);
                    }
                }
                g.deaths()?;
            }
            Taunts => {
                let cards: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .chain(&g.p[i].hand)
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].has(TAUNT))
                    .collect();
                for x in cards {
                    g.buff(x, 1, 1);
                }
            }
        }
        Ok(())
    }
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    let effect = |r| Historical(Ability::Remains(r));
    let death = |e| Card::default().on(Window::Death, e);
    let reward = |r| death(effect(r));
    Some(match c {
        "BAR_325" => reward(Reward::HandRattle(3)),
        "BAR_326" => reward(Reward::HandRattle(4)),
        "BT_008" => death(SummonAtSource("BT_008t")),
        "BT_008t" | "CFM_316t" | "DAL_088t2" | "ICC_025t" | "VAC_514t" | "WON_013t"
        | "WON_013t2" | "WON_013t3" | "WON_013t4" | "YOG_506t" | "BT_160t" => Card::default(),
        "CFM_316" => reward(Reward::Rats),
        "CFM_336" | "WON_307" => death(BuffRandomHand(2, 2)),
        "DAL_088" => death(SummonAtSource("DAL_088t2")),
        "DAL_563" => reward(Reward::BuffPair),
        "DEEP_005" => reward(Reward::LowPool(false)),
        "TSC_645" => reward(Reward::LowPool(true)),
        "DEEP_035" => reward(Reward::Bonus),
        "DMF_069" => reward(Reward::Claw),
        "DMF_085" => reward(Reward::Missiles),
        "GDB_468" => reward(Reward::Revive),
        "GDB_877" => death(RushNeighbors),
        "GVG_096" => death(SummonTier(2, 1)),
        "GVG_105" => death(SummonTier(4, 1)),
        "ICC_025" => Card::play(Summon("ICC_025t")).on(Window::Death, effect(Reward::Skull)),
        "ICC_034" | "ICC_067" => reward(Reward::EnemyTurn(EffectKind::Ghoul)),
        "ICC_062" => reward(Reward::EnemyTurn(EffectKind::Armor)),
        "RLK_113" => reward(Reward::EnemyTurn(EffectKind::Hero)),
        "ICC_099" => reward(Reward::SelfWave),
        "ICC_702" => reward(Reward::GainPool(false)),
        "RLK_914" => reward(Reward::GainPool(true)),
        "LOE_050" => death(SummonTier(1, 1)),
        "WORK_010" => death(SummonTier(8, 1)),
        "LOOT_314" => reward(Reward::RecruitPair),
        "REV_015" => reward(Reward::DeckCopy(false)),
        "RLK_217" => reward(Reward::DeckCopy(true)),
        "SW_070" => Card::play(Gain("GAME_005")).on(Window::Death, effect(Reward::OtherCoin)),
        "SW_434" => Card::play(effect(Reward::OtherCoin))
            .on(Window::Death, effect(Reward::Pair("GAME_005"))),
        "TOY_382" => reward(Reward::Pair("TOY_382t")),
        "TOY_382t" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 3);
            Ok(())
        })
        .target(Target::SpellCharacter),
        "TOY_606" => death(SplitEnemyMinions(8)),
        "ULD_250" => reward(Reward::Pair("ULD_215t")),
        "ULD_266" => death(BuffRandomAlly),
        "ULD_438" => reward(Reward::OneHealth),
        "ULD_706" => reward(Reward::Bait),
        "VAC_402" => reward(Reward::Freeze),
        "VAC_406" => reward(Reward::Sleep),
        "VAC_514" => death(SummonAtSource("VAC_514t")),
        "VAC_518" => reward(Reward::TauntDraw),
        "VAC_917" => Card::script(|g, Play { i, .. }| {
            g.tutor_extreme(i, Some(false), |_| true);
            Ok(())
        })
        .on(Window::Death, effect(Reward::Highest)),
        "VAC_947" => {
            Card::play(effect(Reward::Team(-1))).on(Window::Death, effect(Reward::Team(1)))
        }
        "WON_013" => Card::play(effect(Reward::Turtles)).on(Window::Death, effect(Reward::Turtles)),
        "WW_367" => reward(Reward::Taunts),
        "YOG_506" => reward(Reward::Chimaera),
        "YOG_523" => reward(Reward::Pair("YOG_514")),
        "BT_160" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.e[x]
                        .extra_mut()
                        .granted_rattles
                        .push(SummonAtSource("BT_160t"));
                }
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::fixture;
    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }
    #[test]
    fn remains_all_hand_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [49, 12]);
    }
    #[test]
    fn remains_locks_attack_and_neighbor_identity() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "CFM_316", 0).unwrap();
        g.buff(x, 2, 0);
        kill(&mut g, x);
        assert_eq!(g.p[0].board.len(), 4);
        let x = g.spawn(0, "GDB_877", 1).unwrap();
        let [l, r] = g.neighbors(0, 1);
        kill(&mut g, x);
        for x in [l, r] {
            assert_eq!(g.e[x].atk, 2);
            assert!(g.e[x].has(RUSH));
        }
        let mut g = fixture(&[]);
        let x = g.spawn(0, "YOG_506", 0).unwrap();
        g.buff(x, 2, 0);
        let a = g.attack(0, x);
        kill(&mut g, x);
        let e = &g.e[g.p[0].board[0]];
        assert_eq!((e.atk, e.hp), (a, a));
    }
    #[test]
    fn remains_enemy_turn_and_missiles() {
        for active in 0..2 {
            let mut g = fixture(&[]);
            let x = g.spawn(0, "ICC_062", 0).unwrap();
            g.active = active;
            kill(&mut g, x);
            assert_eq!(g.p[0].armor, active as i32 * 6);
        }
        let mut g = fixture(&[]);
        let x = g.spawn(0, "DMF_085", 0).unwrap();
        kill(&mut g, x);
        assert_eq!(g.e[g.p[1].hero].hp, 22);
    }
    #[test]
    fn remains_recruits_or_copies_without_moving_original() {
        let mut g = fixture(&["BT_008", "TOY_606"]);
        let y = g.p[0].hand[0];
        let x = g.spawn(0, "BAR_325", 0).unwrap();
        kill(&mut g, x);
        assert!(g.p[0].board.contains(&y));
        let mut g = fixture(&[]);
        let x = g.spawn(0, "RLK_217", 0).unwrap();
        let y = g.alloc("TOY_606").unwrap();
        g.p[0].deck = vec![y];
        kill(&mut g, x);
        assert_eq!(g.p[0].deck, [y]);
        let z = g.p[0].hand[0];
        assert_ne!(z, y);
        assert_eq!((g.e[z].atk, g.e[z].hp, g.e[z].discount), (4, 4, 4));
    }
    #[test]
    fn remains_low_pools_and_taunt_draw() {
        for c in ["TSC_645", "DEEP_005"] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            kill(&mut g, x);
            assert_eq!(g.p[0].board.len(), 2);
            assert!(g.p[0].board.iter().all(|&x| g.e[x].f.cost <= 3));
        }
        let mut g = fixture(&[]);
        let x = g.spawn(0, "VAC_518", 0).unwrap();
        let y = g.alloc("CS2_065").unwrap();
        g.p[0].deck = vec![y];
        kill(&mut g, x);
        assert_eq!(g.e[y].discount, 2);
    }
}
