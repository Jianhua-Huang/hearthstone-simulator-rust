//! Stat changes, draw conditions and printed triggers of historical minions.
use super::wave::Ability;
use super::*;

fn set_attack_one(g: &mut Duel, x: Id) {
    set_attack(g, x, 1);
}
fn set_attack(g: &mut Duel, x: Id, atk: i64) {
    let e = &mut g.e[x];
    let gain = atk - e.atk;
    e.atk = atk;
    e.turn_bonus = 0;
    e.penalty = 0;
    if gain > 0 {
        e.champion_gain(gain, 0);
        g.stat_gain(x, gain, 0);
    }
}

fn adjacent(g: &mut Duel, Play { i, id, pos, .. }: Play) -> Checked {
    for x in g.neighbors(i, pos) {
        if x == 0 || !g.living(i, x) || g.e[x].f.kind != "minion" || g.e[x].dormant != 0 {
            continue;
        }
        match g.rule_name(id) {
            "EX1_584" => g.e[x].spell_bonus += 1,
            "ULD_196" => g.heal(i, x, g.e[x].max),
            "ETC_543" => {
                if g.p[i].mana == 0 {
                    g.e[x].flags |= SHIELD;
                }
            }
            "DMF_091" => g.buff(x, 1, 1),
            "EX1_093" => {
                g.buff(x, 1, 1);
                g.e[x].flags |= TAUNT;
            }
            _ => unreachable!(),
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |b| passive.on(Death, b);
    let burst = |spellburst| Card {
        spellburst,
        ..passive
    };
    Some(match name {
        "DMF_523" => death(GivePair("DMF_523t", false)),
        "LEG_CS3_015" => Card::script(|g, Play { i, id, .. }| {
            let beasts: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].tribe("beast"))
                .collect();
            let picks = g.distinct_copies(&beasts, true);
            g.offer(Choice::Copy(i), id, picks);
            Ok(())
        }),
        "LOOT_528" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(g.side(t), t) {
                let (own, other) = (g.attack(i, id), g.attack(g.side(t), t));
                set_attack(g, id, other);
                set_attack(g, t, own);
            }
            Ok(())
        })
        .when(Condition::Dragon)
        .target(Target::DragonMinion),
        "AT_099t" | "CFM_606t" | "TRL_232t" => passive,
        "BAR_069" | "BOT_448" => Card::play(SelfHit(6)),
        "VAC_934" => Card::play(SelfHit(10)),
        "LEG_RLK_753" => Card {
            corpse_price: 1,
            ..Card::play(BuffSelf(1, 2))
        },
        "ULD_253" => Card::play(CopySelf),
        "LOOT_388" => Card::play(HealAllies(2)),
        "OG_109" => Card::play(DiscardRandom).on(Death, Draw(1)),
        "GIL_803" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.e[id].turn_bonus += 3;
            }
            Ok(())
        }),
        "AT_081" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                set_attack_one(g, x);
            }
            Ok(())
        }),
        "EX1_382" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                set_attack_one(g, t);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "LOE_017" | "WON_311" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.mask_stats(t, 3, 3);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "DMF_091" | "EX1_093" | "ETC_543" | "EX1_584" | "ULD_196" => Card::script(adjacent),
        "ICC_094" => cards::definition("EX1_019"),
        "GVG_055" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 2, 2);
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("mech")),
        "REV_351" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 2, 0);
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("beast")),
        "BT_010" | "CFM_610" | "GVG_048" | "ICC_807" | "LOOT_152" => {
            Card::script(|g, Play { i, id, .. }| {
                for x in g.minions(i) {
                    match g.rule_name(id) {
                        "BT_010" if x != id && g.e[x].tribe("murloc") => g.buff(x, 1, 1),
                        "CFM_610" if g.e[x].tribe("demon") => g.buff(x, 1, 1),
                        "GVG_048" if x != id && g.e[x].tribe("mech") => g.buff(x, 2, 0),
                        "ICC_807" if g.board_flags(i, x) & TAUNT != 0 => g.buff(x, 2, 2),
                        "LOOT_152" if x != id => g.buff(x, 0, 1),
                        _ => {}
                    }
                }
                Ok(())
            })
        }
        "GVG_101" | "OG_161" => Card::script(|g, Play { i, id, .. }| {
            let rattles = g.rule_name(id) == "GVG_101";
            for x in g.all() {
                let e = &g.e[x];
                let hit = if rattles {
                    (!e.silent && e.f.printed_death) || !e.extra().granted_rattles.is_empty()
                } else {
                    !e.tribe("murloc")
                };
                if hit {
                    g.ability_damage(i, id, x, 2);
                }
            }
            Ok(())
        }),
        "CFM_335" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.source_attack(i, id));
            }
            Ok(())
        })
        .target(Target::Character),
        "TID_716" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 5);
            }
            g.gain_armor(i, 8);
            Ok(())
        })
        .target(Target::Character),
        "VAC_701" => Card::script(|g, Play { i, .. }| {
            let w = g.p[i].weapon;
            if w != 0 {
                g.e[w].atk = 3;
                g.e[w].dur = 3;
            }
            Ok(())
        }),
        "ETC_836" => Card::script(|g, Play { i, .. }| {
            for _ in 0..g.p[1 - i].hand_space() {
                g.gain(1 - i, "EX1_014t")?;
            }
            Ok(())
        }),

        "BAR_876" => Card::script(|g, Play { i, .. }| {
            if !g.p[i].secrets.is_empty() {
                g.tutor(i, Option::None, false);
            }
            Ok(())
        }),
        "DAL_089" | "ICC_252" | "ULD_157" => Card::script(|g, Play { i, id, .. }| {
            let draw = match g.rule_name(id) {
                "DAL_089" => g.board_spell_damage(i) > 0,
                "ICC_252" => g.characters(1 - i).iter().any(|&x| g.e[x].freeze),
                "ULD_157" => !g.p[i].quests.is_empty(),
                _ => false,
            };
            if draw {
                g.draw(i);
            }
            Ok(())
        }),
        "DAL_415" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("lackey", 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        })
        .when(Condition::Combo),
        "LOOT_211" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.tutor(i, Option::None, false);
            }
            Ok(())
        })
        .when(Condition::Combo),
        "GIL_902" => cards::definition("BAR_061").when(Condition::Combo),
        "GIL_561" => Card::play(Historical(Ability::RefreshPower)),
        "CFM_807" => passive.on(SpellPlayed, Historical(Ability::RefreshPower)),
        "AT_006" | "WON_029" => passive.on(ManualPower, AddSpellPower(1)),
        "AT_066" => passive.on(ManualPower, Historical(Ability::WeaponAttack)),
        "AT_091" => passive.on(ManualPower, HealHero(2)),
        "AT_099" => passive.on(ManualPower, Summon("AT_099t")),
        "AT_100" => passive.on(ManualPower, Summon("CS2_101t")),
        "AT_018" | "WON_063" => Card::play(FromPool("legend")).on(ManualPower, FromPool("legend")),
        "AV_122" => passive.on(HonorableKill, Historical(Ability::ShieldOthers)),
        "AV_565" => passive.on(HonorableKill, Historical(Ability::DrawWeapon)),
        "BAR_043" => passive.on(Start, Historical(Ability::DrawMurlocs(1))),
        "CFM_606" => passive.on(Overheal, Summon("CFM_606t")),
        "GDB_310" => burst(DrawSpells(2)),
        "GDB_463" => burst(Historical(Ability::DrawDraenei)),
        "SCH_239" => burst(RandomDestroy),
        "SCH_243" => burst(SummonMany("NEW1_012", 2)),
        "LOOT_540" => passive.on(End, Historical(Ability::RecruitDragon)),
        "OG_113" => passive.on(OtherSummoned, BuffSelf(1, 0)),
        "TID_704" => passive.on(HeroAttacked, Historical(Ability::DrawFel)),
        "TRL_232" => passive.on(Overkill, Summon("TRL_232t")),
        "TSC_085" => passive.on(HeroAttacked, Historical(Ability::DrawPirate)),
        "TSC_928" => passive.on(MechSummoned, BuffSelf(1, 1)),
        "YOP_021" => Card {
            dormant_turns: 2,
            ..passive
        },

        "AT_009" => death(Historical(Ability::Missiles)),
        "AV_704" => death(RandomEnemy(8)),
        "BT_509" => death(RecruitHandDemon),
        "GIL_118" => death(HealHero(8)),
        "GIL_513" => death(Historical(Ability::TeamAttack)),
        "LOOT_351" => death(Historical(Ability::EmptyCrystal)),
        "OG_256" => death(Historical(Ability::TeamGrowth)),
        "RLK_542" => death(GivePair("RLK_843", false)),
        "SW_021" => death(Historical(Ability::RecruitMinion)),
        "TRL_520" => death(Historical(Ability::DrawMurlocs(2))),
        "WW_344" => death(Historical(Ability::DrawHoly)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn roster_conditional_swap_and_beast_copy() {
        let mut g = fixture(&["LOOT_528", "WW_824", "LEG_CS3_015"]);
        let other = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 20);
        assert_eq!((g.attack(0, g.p[0].board[0]), g.attack(1, other)), (4, 2));
        let x = g.alloc("CS2_172").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 2, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].deck, [x]);
        assert_ne!(g.p[0].hand[1], x);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "CS2_172");
    }
    #[test]
    fn summon_then_play_with_original_identity() {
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
            let x = g.spawn(0, name, 0).unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].board, [x], "{name}");
            assert_eq!(g.e[x].hp, f.hp, "{name}");
            assert!(g.p[0].hand.is_empty() && g.wait.is_none(), "{name}");
            if g.e[x].dormant > 0 {
                let roles = b
                    .classes
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| matches!(c.name, "mage" | "shaman"))
                    .fold(0, |bits, (index, _)| bits | (1 << index));
                assert_eq!(b.card_roles[name], roles);
                assert_eq!(g.board_spell_damage(0), 0);
                for _ in 0..4 {
                    g.end().unwrap();
                }
                assert_eq!(g.board_spell_damage(0), 2);
                g.p[0].hand.clear();
                g.p[0].mana = 10;
            }
            g.return_minion(0, x, 0, 0).unwrap();
            assert_eq!(g.p[0].hand, [x], "{name}");
            if name == "LEG_CS3_015" {
                g.p[0].deck.clear();
            }
            g.p[0].corpses = 1;
            g.spawn(0, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("{name}"));
            g.apply(a).unwrap_or_else(|e| panic!("{name} {e}"));
            assert!(g.wait.is_none(), "{name}");
            if f.printed_death {
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
                assert!(!g.p[0].board.contains(&x), "{name}");
            }
        }
        assert_eq!(counts, [77, 3]);
    }

    #[test]
    fn buffs_use_actual_position_and_payment() {
        for (name, mana, flags, stats) in [
            ("EX1_093", 10, TAUNT, (5, 6)),
            ("ETC_543", 4, SHIELD, (4, 5)),
            ("ETC_543", 5, 0, (4, 5)),
            ("DMF_091", 10, 0, (5, 6)),
        ] {
            let mut g = fixture(&[name]);
            let xs = [0, 1, 2].map(|k| g.spawn(0, "CS2_182", k).unwrap());
            g.p[0].mana = mana;
            g.apply([2, 1, 0, 1]).unwrap();
            for x in &xs[..2] {
                assert_eq!((g.e[*x].atk, g.e[*x].hp), stats, "{name}");
                assert_eq!(g.e[*x].flags & (SHIELD | TAUNT), flags, "{name}");
            }
            assert_eq!((g.e[xs[2]].atk, g.e[xs[2]].hp, g.e[xs[2]].flags), (4, 5, 0));
        }
        let mut g = fixture(&["AT_081"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[x].hp = 3;
        g.e[x].turn_bonus = 2;
        play(&mut g, 1, 0);
        assert_eq!((g.attack(1, x), g.e[x].hp, g.e[x].max), (1, 3, 5));
    }

    #[test]
    fn spellburst_is_once_and_inspire_uses_manual_power() {
        let mut g = fixture(&["GAME_005", "GAME_005"]);
        let mage = g.spawn(0, "AT_006", 0).unwrap();
        g.spawn(0, "GDB_310", 1).unwrap();
        g.spawn(0, "CFM_807", 2).unwrap();
        g.p[0].deck = (0..3).map(|_| g.alloc("CS2_029").unwrap()).collect();
        let a = g
            .legal(0)
            .into_iter()
            .find(|a| a[0] == 3 && a[1] == 0)
            .unwrap();
        g.apply(a).unwrap();
        assert_eq!(g.e[mage].spell_bonus, 1);
        assert!(!g.legal(0).iter().any(|a| a[0] == 3));
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 1);
        assert!(g.legal(0).iter().any(|a| a[0] == 3));
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 1);
        assert_eq!(g.e[mage].spell_bonus, 1);
    }

    #[test]
    fn tribe_and_combo_conditions_only_reward_matches() {
        let mut g = fixture(&["DAL_415", "DAL_415"]);
        let mech = g.spawn(0, "TSC_928", 0).unwrap();
        let any = g.spawn(0, "OG_113", 1).unwrap();
        let a = g.e[any].atk;
        g.spawn(0, "CS2_182", 2).unwrap();
        g.flush().unwrap();
        assert_eq!(g.attack(0, mech), 1);
        g.spawn(0, "OG_145", 3).unwrap();
        g.flush().unwrap();
        assert_eq!((g.attack(0, mech), g.attack(0, any)), (2, a + 2));
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 1);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0]
            .hand
            .iter()
            .all(|&x| book().pools["lackey"].contains(&g.e[x].name())));
    }

    #[test]
    fn recruitment_preserves_the_deck_entity_and_skips_its_battlecry() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "SW_021", 0).unwrap();
        let y = g.spawn(0, "CS2_182", 1).unwrap();
        let z = g.alloc("BAR_069").unwrap();
        g.p[0].deck = vec![z];
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].board, [z, y]);
        assert_eq!(g.e[z].hp, 10);
        assert!(g.p[0].deck.is_empty());
    }
}
