//! Direct summons and later hand plays of historical minions.
use super::wave::Ability;
use super::*;

fn foreign_spell(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let cap = if g.rule_name(id) == "TTN_925" {
        3
    } else {
        i32::MAX
    };
    let candidates = book().pools["sands"]
        .iter()
        .copied()
        .filter(|c| book().faces[c].cost <= cap && book().card_roles[c] & (1 << g.role(i)) == 0)
        .collect();
    let offers = g.pick_from(candidates, 3);
    g.names(Choice::Gain(0, false), id, offers);
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |effect| passive.on(Death, effect);
    Some(match name {
        "BOT_218t" | "AV_211t" | "BT_703t" | "BT_761t" | "DMF_223t" | "OG_249a" | "REV_012t"
        | "TRL_531t" | "CFM_315t" | "KAR_710m" | "OG_156a" | "REV_936t" | "LOOT_078" => passive,
        "AV_211" => death(SummonAtSource("AV_211t")),
        "BT_703" => death(SummonAtSource("BT_703t")),
        "BT_761" => death(SummonAtSource("BT_761t")),
        "DMF_223" => death(SummonPair("DMF_223t")),
        "OG_249" => death(SummonAtSource("OG_249a")),
        "REV_012" => death(SummonAtSource("REV_012t")),
        "TRL_531" => death(SummonAtSource("TRL_531t")),
        "TTN_861" => death(SummonPair("TTN_862t4")),
        "TTN_900" => death(SummonAtSource("TTN_900t")),
        "YOG_403" => Card::play(Summon("TTN_950t2")).on(Death, SummonAtSource("TTN_950t2")),
        "DRG_312" => Card::play(Summon("DRG_311t")),
        "CFM_315" => Card::play(Summon("CFM_315t")),
        "KAR_710" => Card::play(Summon("KAR_710m")),
        "OG_156" => Card::play(Summon("OG_156a")),
        "REV_936" => Card::play(Summon("REV_936t")),
        "BOT_218" => passive.on(Damaged, Summon("BOT_218t")),
        "ICC_031" => passive.on(Damaged, BuffSelf(2, 0)),
        "ICC_808" => passive.on(OtherSummoned, BuffSelf(0, 1)),
        "DAL_771" => passive.on(Declared, Historical(Ability::OpponentCoin)),
        "TRL_504" => Card::play(Historical(Ability::OpponentCoin)),
        "AT_076" => passive.on(ManualPower, FromPool("megafin")),
        "EX1_188" => Card::play(FromPool("old_beasts")),
        "BOT_401" => death(GainRandom("legend")),
        "BOT_533" => Card::play(GainRandom("old_elemental")),
        "FP1_003" | "REV_247" => Card::play(EndCopy),
        "OG_058" => passive,
        "OG_312" => Card::play(Equip("OG_058")),
        "LOOT_347" => Card::play(SplitEnemy(3)),
        "OG_207" => Card::play(SummonTier(3, 1)),
        "BAR_915" => Card::play(BuffRandomAlly).on(Death, BuffRandomAlly),
        "GDB_878" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].tribe("murloc") {
                    g.e[x].extra_mut().granted_rattles.push(Draw(1));
                }
            }
            Ok(())
        }),
        "SW_081" => Card::script(|g, Play { i, id, .. }| {
            for flag in [RUSH, TAUNT, SHIELD] {
                if g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(flag))
                    .is_some()
                    && g.living(i, id)
                {
                    g.e[id].flags |= flag;
                }
            }
            Ok(())
        }),
        "RLK_825" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 1 + g.p[i].completed_hero_attacks);
            }
            Ok(())
        })
        .target(Target::Character),
        "TSC_630" => Card::script(|g, Play { i, id, .. }| {
            for school in ["fire", "frost", "nature"] {
                let spells: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell" && g.e[x].f.school == school)
                    .collect();
                if let [first, ..] = spells.as_slice() {
                    let x = if spells.len() == 1 {
                        *first
                    } else {
                        spells[g.rng.below(spells.len())]
                    };
                    g.reactions
                        .push_back(Reaction::Effect(i, id, CastAbsorbed(x)));
                }
            }
            Ok(())
        }),
        "ULD_186" | "GDB_723" => Card::script(|g, Play { i, id, .. }| {
            let cat = g.rule_name(id) == "ULD_186";
            let candidates: Vec<_> = book().pools["toki_minions"]
                .iter()
                .copied()
                .filter(|c| {
                    let f = &book().faces[c];
                    if cat {
                        f.flags & REBORN != 0
                    } else {
                        f.tribes.split(',').any(|t| matches!(t, "draenei" | "all"))
                    }
                })
                .collect();
            if !candidates.is_empty() {
                if cat {
                    let c = candidates[g.rng.below(candidates.len())];
                    g.gain(i, c)?;
                } else {
                    for _ in 0..3 {
                        let c = candidates[g.rng.below(candidates.len())];
                        g.gain_temporary(i, c, 0)?;
                    }
                }
            }
            Ok(())
        }),
        "SW_060" => passive.on(End, Historical(Ability::DiscountNature)),
        "VAC_424" => passive.on(SpellFinish, Historical(Ability::ShieldedTwoDrop)),
        "LOOT_414" => passive.on(End, TowerCast),
        "RLK_813" => death(Historical(Ability::RaiseUndead)),
        "RLK_830" => death(Historical(Ability::DrawUndeadCopy)),
        "AV_102" => death(Historical(Ability::FreezeTwo)),
        "WW_397" => death(Historical(Ability::ElementalBlast)),
        "DAL_060" => Card::play(ShuffleCopies("BOT_511t", 1, true)),
        "KAR_009" => Card::play(GainRandom("mage_spells")),
        "RLK_548" => Card::play(Gain("RLK_843")),
        "LOOT_154" => cards::definition("BRM_026"),
        "CORE_EDR_004" => cards::definition("CORE_EDR_004_2026"),
        "WON_145" => cards::definition("CORE_WON_145"),
        "RLK_814" => Card::play(BuffSelf(1, 1)).when(Condition::Shadow),
        "KAR_057" | "WON_045" => Card::script(|g, Play { i, id, .. }| {
            let offers = g.pick(g.class_pool(i, "ivory")?, 3, false)?;
            g.names(Choice::IvoryKnight, id, offers);
            Ok(())
        }),
        "LOE_023" => Card::play(ClassDiscover("black_market")),
        "ULD_195" => Card::play(ClassDiscover("stone")),
        "BAR_065" => Card::play(ClassDiscover("elise")),
        "BT_115" => Card::play(ClassDiscover("elise")).when(Condition::SpellLastTurn),
        "BOT_419" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| book().treant_family.contains(g.e[x].name()))
            {
                g.discover(i, id, g.class_pool(i, "elise")?)?;
            }
            Ok(())
        }),
        "BOT_539" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.class_picks(i, "elise", |f| f.cost >= 5)?;
            g.names(Choice::Gain(0, false), id, cards);
            Ok(())
        }),
        "DMF_122" => Card::script(|g, Play { i, id, .. }| {
            let mask = 1 << g.role(i);
            let pool = book().pools["secret_pair"]
                .iter()
                .copied()
                .filter(|c| {
                    book()
                        .card_roles
                        .get(c)
                        .is_some_and(|roles| roles & mask != 0)
                })
                .collect();
            let cards = g.pick_from(pool, 3);
            g.names(Choice::Gain(0, false), id, cards);
            Ok(())
        }),
        "AT_118" | "REV_947" => Card::script(|g, Play { i, id, .. }| {
            let paladin = book()
                .classes
                .iter()
                .position(|c| c.name == "paladin")
                .ok_or(5)?;
            let pool = format!("opponent_class{}", paladin + 1);
            if g.rule_name(id) == "REV_947" {
                g.discover(i, id, &pool)?;
            } else {
                let c = g.pick(&pool, 1, true)?[0];
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "DRG_102" | "DRG_229" | "DRG_313" => Card::play(ClassDiscover("gift_dragon")),
        "ETC_326" => Card::play(ClassDiscover("gift_legend")),
        "VAC_430" => Card::play(ClassDiscover("pirate")),
        "TTN_714" => Card::play(Discover("announcer")),
        "DAL_416" | "TTN_925" => Card::script(foreign_spell),
        "VAC_438" => Card::script(|g, Play { id, .. }| {
            let pool = book()
                .roots
                .iter()
                .copied()
                .filter(|c| book().faces[c].kind == "location" && !book().faces[c].neutral)
                .collect();
            let offers = g.pick_from(pool, 3);
            g.names(Choice::Gain(0, false), id, offers);
            Ok(())
        }),
        "WON_056" => Card::script(|g, Play { i, id, .. }| {
            let offers = g.class_picks(i, "ungoro_path", |f| f.printed_death)?;
            g.names(Choice::Gain(1, false), id, offers);
            Ok(())
        }),
        "AT_046" | "WON_081" => Card::script(|g, Play { i, .. }| {
            let c = TOTEMS[g.rng.below(TOTEMS.len())];
            g.spawn_by_card(i, i, c, usize::MAX)
        }),
        "LOOT_062" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::ChooseTotem,
                id,
                TOTEMS.iter().map(|&c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "AV_112" => Card::script(|g, Play { i, .. }| {
            if g.p[i].hand.iter().any(|&x| g.e[x].f.school == "frost") {
                g.gain_armor(i, 5);
            }
            Ok(())
        }),
        "BOT_413" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.kind == "spell")
                .count();
            if g.living(i, id) {
                g.buff(id, 0, n as i64);
            }
            Ok(())
        }),
        "GIL_583" => Card::script(|g, Play { i, id, .. }| {
            let mut bonus = 0;
            for x in g.minions(i) {
                if x != id && g.e[x].hp > 0 && g.e[x].tribe("totem") {
                    g.destroy_by(id, x);
                    bonus += 2;
                }
            }
            if bonus > 0 && g.living(i, id) {
                g.buff(id, bonus, bonus);
            }
            g.deaths()
        }),
        "BT_140" | "DAL_714" => Card::script(|g, Play { i, id, .. }| {
            let active = if g.rule_name(id) == "BT_140" {
                g.all()
                    .iter()
                    .any(|&x| g.e[x].hp > 0 && g.e[x].hp < g.e[x].max)
            } else {
                let role = 1 << g.role(i);
                g.p[i].hand.iter().any(|&x| {
                    book()
                        .card_roles
                        .get(g.e[x].name())
                        .is_some_and(|mask| mask & role == 0)
                })
            };
            if active && g.living(i, id) {
                g.buff(id, 1, 1);
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "DRG_074" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].tribe("mech") && !g.e[x].has(STEALTH) {
                    g.e[x].flags |= STEALTH;
                    g.e[x].hide_until_start = true;
                }
            }
            Ok(())
        }),
        "TRL_260" => Card::script(|g, Play { i, .. }| {
            for _ in 0..g.p[i].hand_space() {
                if g.p[i].hand_space() == 0
                    || g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.local_cost() == 1)
                        .is_none()
                {
                    break;
                }
            }
            Ok(())
        }),
        "DAL_581" => Card::script(|g, Play { i, id, .. }| {
            for seat in [i, 1 - i] {
                let h = g.p[seat].hero;
                g.heal_from(i, id, h, g.e[h].max);
            }
            Ok(())
        }),
        "TRL_253" => Card::script(|g, Play { i, id, .. }| {
            for _ in g.p[i].board.len()..7 {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "BT_214" => Card::script(|g, Play { i, .. }| {
            let beasts: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                .collect();
            for x in g.sample(&beasts, 3) {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                if let Some(slot) = g.p[i].hand.iter().position(|&y| y == x) {
                    g.p[i].hand.remove(slot);
                    g.retire_hand_entry(i, x);
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "OG_220" => Card::script(|g, Play { i, id, .. }| {
            let c = g.pick("announcer", 1, true)?[0];
            g.perform(i, id, Equip(c), usize::MAX)
        }),
        "CFM_655" | "NEW1_025" => Card::script(|g, Play { i, .. }| {
            let w = g.p[1 - i].weapon;
            if w != 0 {
                g.spend_durability(1 - i, w);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
#[test]
fn amber_minions_enter_return_and_play() {
    crate::standard::history_tests::verify_history_plays(definition, [88, 13]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn amber_varian_draws_for_each_keyword_in_order() {
        let mut g = fixture(&["SW_081"]);
        let ids = ["AV_132", "CS2_121", "EX1_008"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = ids.into_iter().rev().collect();
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!(g.p[0].hand, ids);
        assert_eq!(
            g.e[x].flags & (RUSH | TAUNT | SHIELD),
            RUSH | TAUNT | SHIELD
        );
        assert!(g.p[0].deck.is_empty());
    }

    #[test]
    fn amber_school_copies_do_not_pay_or_consume_the_originals() {
        let mut g = fixture(&[
            "TSC_630",
            "CORE_CS2_029",
            "CORE_CS2_024",
            "CS2_009",
            "CS2_009",
            "CORE_CS2_023",
        ]);
        let hand = g.p[0].hand[1..].to_vec();
        g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, hand);
        assert_eq!(g.p[0].mana, 3);
        assert_eq!(g.p[0].spells_finished, 3);
        assert_eq!(g.p[0].hand_cast_count, 0);
    }

    #[test]
    fn amber_gear_and_weapon_durability() {
        let mut g = fixture(&["OG_312"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        assert_eq!((g.e[w].name(), g.e[w].atk, g.e[w].dur), ("OG_058", 1, 3));
        let mut g = fixture(&["NEW1_025", "CFM_655"]);
        let w = g.alloc("OG_058").unwrap();
        g.install_weapon(1, w);
        g.e[w].dur = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.e[w].dur, 1);
        play(&mut g, 1, 0);
        assert!(g.p[1].grave.contains(&w));
        assert_eq!(g.p[1].weapon, 0);
    }

    #[test]
    fn amber_physical_draw_and_spell_from_deck() {
        let mut g = fixture(&["TRL_260"]);
        let one = g.alloc("CS2_065").unwrap();
        let other = g.alloc("CS2_182").unwrap();
        let spell = g.alloc("CORE_CS2_023").unwrap();
        g.p[0].deck = vec![other, one, spell];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, [one]);
        assert_eq!(g.p[0].deck, [other, spell]);
        g.spawn(0, "LOOT_414", 1).unwrap();
        g.end().unwrap();
        assert!(g.p[0].grave.contains(&spell));
        assert!(g.p[0].hand.contains(&other));
        assert!(g.p[0].spell_last_turn);
    }

    #[test]
    fn amber_hand_conditions_and_enemy_coin() {
        let mut g = fixture(&["AV_112", "BOT_413", "DAL_714", "CORE_CS2_024", "CS2_009"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 5);
        assert_eq!(g.e[g.p[0].board[1]].hp, 3);
        let x = g.p[0].board[2];
        assert!(g.e[x].has(RUSH));
        assert_eq!((g.e[x].atk, g.e[x].hp), (3, 4));
        let mut g = fixture(&["AV_112", "DAL_714", "CS2_231"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].armor, 0);
        assert!(!g.e[g.p[0].board[1]].has(RUSH));
        let x = g.spawn(0, "DAL_771", 2).unwrap();
        g.e[x].entered = 0;
        let hand = g.p[1].hand.len();
        g.apply([4, 12, 2, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hand[hand]].name(), "GAME_005");
    }

    #[test]
    fn amber_rattle_position_and_tribe_filter() {
        let mut g = fixture(&[]);
        let friendly = g.spawn(0, "DAL_771", 0).unwrap();
        let other = g.spawn(0, "CS2_182", 1).unwrap();
        let enemy = g.spawn(1, "DAL_771", 0).unwrap();
        let x = g.spawn(0, "WW_397", 1).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!((g.e[friendly].hp, g.e[other].hp, g.e[enemy].hp), (6, 3, 4));
        for n in 1..=2 {
            let x = g.spawn(0, "TTN_900", 1).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            let summoned = &g.e[g.p[0].board[1]];
            assert_eq!(
                (summoned.name(), summoned.atk, summoned.hp),
                ("TTN_900t", 2 * n, 2 * n)
            );
        }
    }

    #[test]
    fn amber_undead_draw_is_independent_of_summon_and_resurrection() {
        let mut g = fixture(&[]);
        let first = g.alloc("CORE_EX1_012").unwrap();
        g.p[0].deck = vec![first];
        g.buff(first, 2, 2);
        let x = g.spawn(0, "RLK_830", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].hand, [first]);
        let y = g.p[0].board[0];
        assert_ne!(first, y);
        assert_eq!((g.e[y].name(), g.e[y].atk), ("CORE_EX1_012", 3));
        let z = g.spawn(0, "RLK_813", 1).unwrap();
        g.e[z].hp = 0;
        g.deaths().unwrap();
        let revived = g.p[0].board[1];
        assert_eq!(g.e[revived].name(), "RLK_830");
        assert_ne!(x, revived);
    }

    #[test]
    fn amber_discover_uses_actual_class_cost_and_discount() {
        for name in ["TTN_925", "DAL_416", "VAC_438", "WON_056", "TTN_714"] {
            let mut g = fixture(&[name]);
            play(&mut g, 1, 0);
            let picks = &g.wait.as_ref().unwrap().options;
            assert_eq!(picks.len(), 3);
            for &(c, _) in picks {
                let f = &book().faces[c];
                match name {
                    "WON_056" => assert!(f.printed_death),
                    "VAC_438" => assert_eq!(f.kind, "location"),
                    "TTN_714" => assert_eq!(f.kind, "weapon"),
                    _ => {
                        assert_eq!(f.kind, "spell");
                        assert_eq!(book().card_roles[c] & (1 << g.role(0)), 0);
                        assert!(name != "TTN_925" || f.cost <= 3);
                    }
                }
            }
            let expected = picks[0].0;
            g.apply([5, 0, 0, 1]).unwrap();
            let held = &g.e[g.p[0].hand[0]];
            assert_eq!(held.name(), expected);
            assert_eq!(held.discount, i32::from(name == "WON_056"));
        }
    }

    #[test]
    fn amber_spell_listener_and_end_discount_respect_silence() {
        let mut g = fixture(&["GAME_005", "GAME_005", "CS2_009", "CORE_CS2_024"]);
        let x = g.spawn(0, "VAC_424", 0).unwrap();
        g.spawn(0, "SW_060", 1).unwrap();
        play(&mut g, 1, 0);
        let y = g.p[0].board[2];
        assert_eq!(g.e[y].f.cost, 2);
        assert!(g.e[y].has(SHIELD));
        g.silence_minion(x);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        g.end().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].discount, 1);
        assert_eq!(g.e[g.p[0].hand[1]].discount, 0);
    }
}
