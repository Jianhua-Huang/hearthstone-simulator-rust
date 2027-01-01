//! Held-card conditions and board triggers for historical minions.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    HeroAttack,
    Mend,
    DragonInHand,
    Draenei,
    Murlocs,
    CostliestSpell,
    SummonBeast,
    SummonRattle,
    Wounded,
    NonMech,
    Mech,
    AllyAttack,
    AllyHit,
    Adjacent,
    FreezeEnemy,
}

impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use Reward::*;
        match self {
            HeroAttack => g.e[g.p[i].hero].turn_bonus += 2,
            Mend => {
                if g.living(i, id) {
                    g.heal(i, id, g.e[id].max);
                }
            }
            DragonInHand | SummonBeast | SummonRattle => {
                let options: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| {
                        let e = &g.e[x];
                        e.f.kind == "minion"
                            && match self {
                                DragonInHand => e.tribe("dragon"),
                                SummonBeast => e.tribe("beast"),
                                _ => e.f.printed_death || !e.extra().granted_rattles.is_empty(),
                            }
                    })
                    .collect();
                if !options.is_empty() && (self == DragonInHand || g.p[i].board.len() < 7) {
                    let x = options[g.rng.below(options.len())];
                    if self == DragonInHand {
                        g.buff(x, 2, 2);
                    } else {
                        g.p[i].hand.retain(|&y| y != x);
                        g.recruit(i, i, x, if self == SummonBeast { usize::MAX } else { k })?;
                    }
                }
            }
            Draenei | Murlocs => {
                let (tribe, atk) = if self == Draenei {
                    ("draenei", 2)
                } else {
                    ("murloc", 1)
                };
                for &x in &g.p[i].hand {
                    if g.e[x].f.kind == "minion" && g.e[x].tribe(tribe) {
                        g.e[x].gain_stats(atk, 1);
                    }
                }
            }
            CostliestSpell => {
                let mut options: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell")
                    .collect();
                if let Some(max) = options.iter().map(|&x| g.cost(i, x)).max() {
                    options.retain(|&x| g.cost(i, x) == max);
                    let x = options[g.rng.below(options.len())];
                    g.copy_to_hand(i, x)?;
                }
            }
            Wounded => {
                for x in g.all() {
                    if x != id && g.e[x].hp < g.e[x].max {
                        g.ability_damage(i, id, x, 2);
                    }
                }
            }
            NonMech | Mech | FreezeEnemy => {
                let mut options = match self {
                    NonMech => g.all(),
                    Mech => g.minions(i),
                    _ => g.characters(1 - i),
                };
                options.retain(|&x| match self {
                    NonMech => !g.e[x].tribe("mech"),
                    Mech => x != id && g.e[x].tribe("mech"),
                    _ => true,
                });
                if !options.is_empty() {
                    let x = options[g.rng.below(options.len())];
                    match self {
                        NonMech => g.ability_damage(i, id, x, 2),
                        Mech => g.buff(x, 2, 2),
                        _ => g.apply_freeze(x),
                    }
                }
            }
            AllyAttack | AllyHit => {
                if let Some(x) = g.random_minion(i, id) {
                    if self == AllyAttack {
                        g.buff(x, 1, 0);
                    } else {
                        g.ability_damage(i, id, x, 1);
                    }
                }
            }
            Adjacent => {
                if let Some(pos) = g.p[i].board.iter().position(|&x| x == id) {
                    for x in g.neighbors(i, pos) {
                        if x != 0 && g.e[x].f.kind == "minion" && g.living(i, x) {
                            g.buff(x, 1, 1);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let bonus = |r| Historical(Ability::Kin(r));
    let death = |b| passive.on(Death, b);
    let dragon = |b| Card::play(b).when(Condition::Dragon);
    Some(match name {
        "NEW1_040t" => passive,
        "AT_071" | "GIL_601" | "BT_262" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let flag = match g.rule_name(id) {
                    "AT_071" => CHARGE,
                    "GIL_601" => RUSH,
                    _ => DRAIN,
                };
                g.buff(id, 1, 0);
                g.e[id].flags |= flag;
            }
            Ok(())
        })
        .when(Condition::Dragon),
        "AT_116" | "GIL_526" => cards::definition("AT_017"),
        "BRM_033" | "RLK_916" => dragon(BuffSelf(1, 1)),
        "GIL_635" => dragon(Grant(TAUNT | SHIELD)),
        "DRG_081" => Card::script(super::combat::strike::<2>)
            .when(Condition::Dragon)
            .target(Target::DragonCharacter),
        "WW_819" => dragon(Historical(Ability::EmptyCrystal)),
        "WW_826" => dragon(RefreshMana(4)),
        "AT_039" => passive.on(ManualPower, bonus(Reward::HeroAttack)),
        "AT_047" | "DAL_560" | "OG_337" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let (atk, hp) = match g.rule_name(id) {
                    "AT_047" => {
                        let n = g
                            .minions(i)
                            .iter()
                            .filter(|&&x| g.e[x].tribe("totem"))
                            .count() as i32;
                        (n, n)
                    }
                    "DAL_560" => {
                        let n = g.minions(i).into_iter().filter(|&x| x != id).count() as i32 * 2;
                        (n, n)
                    }
                    _ => (0, g.minions(1 - i).len() as i32),
                };
                g.buff(id, atk, hp);
            }
            Ok(())
        }),
        "AT_057" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].immune_turn = g.turn;
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("beast")),
        "BT_814" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.e[id].immune_turn = g.turn;
            }
            Ok(())
        })
        .when(Condition::Outcast),
        "CFM_062" => Card::script(|g, Play { i, pos, .. }| {
            for x in g.neighbors(i, pos) {
                if x != 0 && g.e[x].f.kind == "minion" && g.living(i, x) {
                    g.e[x].flags |= SHIELD;
                }
            }
            Ok(())
        }),
        "OG_315" => Card::script(|g, Play { i, id, .. }| {
            let w = g.p[i].weapon;
            if w != 0
                && g.minions(i)
                    .iter()
                    .any(|&x| x != id && g.e[x].tribe("pirate"))
            {
                g.e[w].atk += 1;
                g.e[w].dur += 1;
            }
            Ok(())
        }),
        "OG_295" => cards::definition("WON_330"),
        "BOT_411" => Card::script(|g, Play { i, .. }| {
            g.p[i].repeat_any = true;
            Ok(())
        }),
        "SCH_530" => Card::script(|g, Play { i, id, .. }| {
            if g.board_spell_damage(i) > 0 && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "SCH_522" => Card::script(|g, Play { i, .. }| {
            if g.p[i].weapon != 0 {
                g.summon_from_tier(i, g.weapon_attack(i) as i32, 1)?;
            }
            Ok(())
        }),
        "SCH_428" => Card::script(|g, Play { i, .. }| {
            let pieces = &g.e;
            g.p[i]
                .deck
                .sort_by_key(|&x| std::cmp::Reverse(pieces[x].local_cost()));
            Ok(())
        }),
        "WW_394" => Card::script(|g, Play { i, .. }| {
            let cards: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.cost(i, x) == 1)
                .collect();
            for x in cards {
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),
        "WW_408" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| e.f.outcast) {
                if let Some(pos) = g.p[i].hand.iter().position(|&y| y == x) {
                    g.p[i].hand[..=pos].rotate_right(1);
                }
            }
            Ok(())
        }),
        "BOT_907" | "OG_292" => Card::script(|g, Play { i, id, .. }| {
            let mech = g.rule_name(id) == "BOT_907";
            for &x in &g.p[i].hand {
                let e = &mut g.e[x];
                if e.f.kind != "minion" {
                    continue;
                }
                if mech && e.tribe("mech") {
                    e.discount += 1;
                } else if !mech && (e.f.printed_death || !e.extra().granted_rattles.is_empty()) {
                    e.gain_stats(1, 1);
                }
            }
            Ok(())
        }),
        "CFM_338" => Card::play(BuffHeldBeast),
        "GDB_722" => Card::play(bonus(Reward::Draenei)).on(Death, bonus(Reward::Draenei)),
        "TSC_614" => death(bonus(Reward::Murlocs)),
        "DRG_049" => death(bonus(Reward::DragonInHand)),
        "ETC_536" => death(bonus(Reward::CostliestSpell)),
        "TRL_551" => Card::play(DiscardLowest),
        "ULD_151" => Card::script(|g, Play { i, .. }| {
            let choices: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                .collect();
            if !choices.is_empty() {
                let x = choices[g.rng.below(choices.len())];
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),

        "BAR_871" => passive.on(Start, SummonMany("CS2_101t", 2)),
        "CFM_609" => passive.on(Start, SelfHit(2)),
        "EX1_102" => passive.on(Start, RandomEnemy(2)),
        "FP1_005" => passive.on(Start, BuffSelf(1, 1)),
        "FP1_027" => passive.on(Start, bonus(Reward::Mend)),
        "GIL_693" => passive.on(Start, OwnHeroDamage(1)),
        "EX1_298" => Card {
            cannot_attack: true,
            ..passive.on(End, RandomEnemy(8))
        },
        "GIL_117" => passive.on(End, bonus(Reward::Wounded)),
        "GIL_833" => passive.on(End, DrawBoth),
        "GVG_020" => passive.on(End, bonus(Reward::NonMech)),
        "GVG_027" => passive.on(End, bonus(Reward::Mech)),
        "GVG_039" => passive.on(End, HealHero(4)),
        "NEW1_037" => passive.on(End, bonus(Reward::AllyAttack)),
        "NEW1_040" => passive.on(End, Summon("NEW1_040t")),
        "SCH_142" => passive.on(End, DrawToThree),
        "ULD_182" => passive.on(End, bonus(Reward::AllyHit)),
        "WORK_011" => passive.on(End, bonus(Reward::Adjacent)),
        "YOG_517" => passive.on(End, Gain("YOG_514")),

        "EX1_187" => passive.on(SpellStart, BuffSelf(2, 2)),
        "SCH_313" => Card {
            spellburst: OthersDamage(2),
            ..passive
        },
        "OG_085" => passive.on(SpellPlayed, bonus(Reward::FreezeEnemy)),
        "GVG_072" => passive.on(MinionHealed, RandomEnemy(1)),
        "GIL_817" => passive.on(OwnHeal, Grant(SHIELD)),
        "GVG_049" => passive.on(Damaged, DoubleAttack),
        "NEW1_019" => passive.on(OtherSummoned, RandomEnemy(1)),
        "TRL_542" => passive.on(Overkill, bonus(Reward::SummonBeast)),
        "GIL_805" => death(bonus(Reward::SummonRattle)),
        "ETC_349" => death(FromPool("past_five")),
        "SW_006" => death(SummonTier(3, 1)),
        "AT_094" => Card::play(RandomEnemy(1)),
        "LOE_046" => death(RandomEnemy(1)),
        "RLK_029" => death(RandomEnemy(4)),
        "RLK_551" => death(RandomEnemy(3)),
        "TOY_356" => death(RandomEnemy(7)),
        "TOY_370" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, RandomEnemy(2)));
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::{
        history_tests::verify_history_plays,
        reaction_tests::{fixture, play},
    };

    #[test]
    fn all_kin_and_their_tokens_play() {
        verify_history_plays(definition, [70, 1]);
    }

    #[test]
    fn holding_another_dragon_checks_the_actual_hand() {
        for (name, flags) in [
            ("AT_071", CHARGE),
            ("AT_116", TAUNT),
            ("GIL_526", TAUNT),
            ("GIL_601", RUSH),
            ("BT_262", DRAIN),
        ] {
            for held in ["CS2_182", "BRM_004"] {
                let mut g = fixture(&[name, held]);
                let x = g.p[0].hand[0];
                let atk = g.e[x].atk;
                play(&mut g, 1, 0);
                assert_eq!(g.e[x].has(flags), held == "BRM_004", "{name}");
                assert_eq!(g.e[x].atk, atk + i64::from(held == "BRM_004"), "{name}");
            }
        }
        for held in ["CS2_182", "BRM_004"] {
            let mut g = fixture(&["DRG_081", held]);
            let dragon = held == "BRM_004";
            play(&mut g, 1, if dragon { 2 } else { 0 });
            assert_eq!(g.e[g.p[1].hero].hp, if dragon { 28 } else { 30 });
        }
    }

    #[test]
    fn start_of_turn_caravan_does_not_fire_for_opponent() {
        for muted in [false, true] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, "BAR_871", 0).unwrap();
            if muted {
                g.silence_minion(x);
            }
            g.end().unwrap();
            assert_eq!(g.p[0].board, [x]);
            g.end().unwrap();
            assert_eq!(g.p[0].board.len(), if muted { 1 } else { 3 });
            assert!(g.p[0].board[1..]
                .iter()
                .all(|&y| g.e[y].name() == "CS2_101t"));
        }
    }

    #[test]
    fn deck_order_outcast_and_drawn_copies_are_physical() {
        let mut g = fixture(&["SCH_428"]);
        let cards = ["CS2_231", "CS2_032", "CS2_182"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = cards.to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [cards[1], cards[2], cards[0]]);
        assert_eq!(g.draw(0), Some(cards[1]));
        let mut g = fixture(&["WW_408", "CS2_182"]);
        let x = g.alloc("BT_814").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand[0], x);
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].immune_turn, g.turn);
        let mut g = fixture(&["WW_394", "BRM_004", "CS2_231"]);
        let old = g.p[0].hand[1];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 3);
        let copy = g.p[0].hand[2];
        assert_ne!(old, copy);
        assert_eq!(g.e[copy].name(), "BRM_004");
    }

    #[test]
    fn damage_and_healing_rewards_stop_when_silenced() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "GVG_049", 0).unwrap();
        let y = g.spawn(0, "GIL_817", 1).unwrap();
        g.damage(y, 1);
        assert!(!g.e[y].has(SHIELD));
        for atk in [12, 24] {
            g.damage(x, 1);
            g.flush().unwrap();
            assert_eq!(g.attack(0, x), atk);
        }
        g.heal(0, x, 1);
        g.flush().unwrap();
        assert!(g.e[y].has(SHIELD));
        g.silence_minion(x);
        g.damage(x, 1);
        g.flush().unwrap();
        assert_eq!(g.attack(0, x), 6);
    }

    #[test]
    fn end_turn_uses_the_surviving_neighbors_only() {
        let mut g = fixture(&[]);
        let a = g.spawn(0, "CS2_182", 0).unwrap();
        let x = g.spawn(0, "WORK_011", 1).unwrap();
        let b = g.spawn(0, "CS2_182", 2).unwrap();
        let c = g.spawn(0, "CS2_182", 3).unwrap();
        g.end().unwrap();
        assert_eq!((g.e[a].atk, g.e[b].atk, g.e[c].atk), (5, 5, 4));
        assert_eq!(g.e[x].atk, g.e[x].f.atk);
    }
}
