//! Historical printings that use existing effects. Keep the original face and ID.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |body| passive.on(Death, body);
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "AT_067" | "AT_092" | "AT_093" | "AT_102" | "BOT_309" | "BOT_414" | "BOT_534"
        | "CFM_300" | "CFM_636" | "CFM_653" | "CFM_665" | "CFM_815" | "CFM_854" | "CS2_118"
        | "CS2_124" | "CS2_131" | "CS2_142" | "CS2_155" | "CS2_161" | "CS2_162" | "CS2_173"
        | "CS2_182" | "CS2_186" | "CS2_197" | "CS2_213" | "CS2_232" | "CS3_030" | "DAL_047"
        | "DAL_090" | "DAL_092" | "DAL_096" | "DAL_748" | "DAL_760" | "DMF_044" | "DMF_059"
        | "ETC_357" | "EX1_020" | "EX1_033" | "EX1_067" | "EX1_396" | "EX1_543" | "EX1_582"
        | "GDB_343" | "GDB_452" | "GIL_113" | "GIL_120" | "GIL_121" | "GIL_809" | "GVG_037"
        | "GVG_064" | "GVG_081" | "GVG_084" | "GVG_091" | "GVG_093" | "GVG_098" | "GVG_109"
        | "ICC_212" | "ICC_856" | "KAR_011" | "LOEA10_3" | "LOE_022" | "NEW1_011" | "OG_082"
        | "OG_142" | "OG_152" | "OG_153" | "OG_247" | "OG_248" | "OG_327" | "RLK_602"
        | "SCH_143" | "SCH_712" | "TRL_513" | "TRL_550" | "TSC_053" | "TTN_710" | "ULD_194"
        | "ULD_206" | "ULD_207" | "WON_312" | "WON_366" | "WW_376" | "YOD_003" | "YOP_031" => {
            Card::default()
        }
        "EX1_045" | "TTN_931" => Card {
            cannot_attack: true,
            ..passive
        },

        "CFM_647" | "CS2_141" | "TRL_512" => {
            Card::script(combat::strike::<1>).target(Target::Character)
        }
        "BOT_308" => Card::script(combat::strike::<2>).target(Target::Character),
        "AT_103" | "CS2_042" => Card::script(combat::strike::<4>).target(Target::Character),
        "ULD_190" => Card::script(combat::strike::<5>).target(Target::Character),
        "ULD_271" => Card::play(SelfHit(3)),
        "CS2_181" => Card::play(SelfHit(4)),
        "BAR_745" => Card::play(OwnHeroDamage(3)),
        "TTN_832" => Card::play(OwnHeroDamage(4)),
        "TRL_546" => Card::play(OwnHeroDamage(5)),
        "DMF_066" => Card::play(BothHeroesDamage(4)),
        "BAR_750" | "OG_083" => Card::play(EnemyDamage(1, false)),
        "OG_149" => Card::play(OthersDamage(1)),
        "RLK_104" => Card::play(OthersDamage(2)),
        "AT_111" => Card::play(HealHeroes(4)),
        "EX1_583" => Card::play(HealHero(4)),
        "CS2_088" => Card::play(HealHero(6)),
        "OG_026" => Card::play(UnlockOverload),
        "EX1_066" => Card::play(BreakWeapon),
        "SW_072" => Card::play(BreakWeapon).hand(HandAction::Trade),
        "SW_055" | "SW_061" => Card::default().hand(HandAction::Trade),
        "CFM_753" | "TRL_517" => Card::play(BuffHand(1, 1)),
        "WW_329" => Card::play(BuffTaunts),
        "BT_416" => Card::play(NextDemon),
        "DMF_067" => Card::play(DrawBoth).on(Death, DrawBoth),
        "RLK_657" => Card::play(Armor(6)).on(Death, Armor(6)),
        "TRL_509" => Card::play(GivePair("EX1_014t", false)),
        "BOT_538" => Card::play(Gain("BOT_102t")),
        "EX1_506" => Card::play(Summon("EX1_506a")),
        "ICC_466" => Card::play(Summon("ICC_466")),
        "ICC_407" => Card::play(RemoveEnemyTop),
        "SCH_713" => Card::play(TaxSpell),
        "CFM_790" => Card::play(PullOpponent),
        "RLK_062" => Card::play(TankCopies),
        "DRG_026" => Card::play(AttackAllOthers),
        "REV_308" => Card::play(PoolEnd("maze_original")),
        "GIL_531" => Card::play(GainRandom("witch")),
        "AV_201" => Card::play(BuffSelf(3, 0)).when(Condition::Combo),
        "BT_321" => Card::play(ClassDiscover("nether")),
        "ONY_022" => Card::play(ClassDiscover("vicar")),
        "WON_096" => Card::play(ClassDiscover("black_market")),
        "KAR_062" => Card::play(ClassDiscover("historian")).when(Condition::Dragon),

        "EX1_012" | "EX1_096" | "OG_323" | "TSC_938" | "YOD_016" => death(Draw(1)),
        "TRL_525" => death(Draw(2)),
        "FP1_029" => death(OpponentDraw(1)),
        "TSC_935" => death(OpponentDraw(2)),
        "BAR_027" => death(OwnHeroDamage(5)),
        "LEG_CS3_013" | "ULD_184" => death(DamageHero(3)),
        "TSC_001" => death(DamageHero(4)),
        "FP1_024" => death(AllDamage(1)),
        "DAL_775" => death(AllDamage(3)),
        "OG_120" => death(AllDamage(8)),
        "TOY_646" => death(EnemyDamage(1, true)),
        "ULD_208" => death(HealHero(3)),
        "BAR_026" => death(HealHero(4)),
        "DAL_040" => death(HealOpponent(5)),
        "BAR_310" => death(HealAllies(8)),
        "LOOT_413" => death(Armor(3)),
        "BAR_535" => death(Armor(5)),
        "LOE_012" | "WON_340" => death(Gain("GAME_005")),
        "BOT_102" => death(GivePair("BOT_102t", false)),
        "AV_130" => death(BuffHand(2, 2)),
        "ULD_183" => death(BuffHand(3, 3)),
        "BT_123" => death(ShuffleCopies("BT_123t", 1, false)),
        "BT_713" => death(ShuffleCopies("BT_713t", 1, false)),
        "REV_375" => death(SummonAtSource("REV_375t")),
        "ICC_214" => death(RandomDestroy),
        "ULD_280" => death(ReturnEnemy),
        "OG_335" => death(CopyEnemyDeckCard),
        "GVG_114" => death(FromPool("sneed_original")),

        "EX1_007" | "WON_357" => passive.on(Damaged, Draw(1)),
        "AT_011" => passive.on(Overheal, BuffSelf(2, 0)),
        "EX1_604" => passive.on(MinionHit, BuffSelf(1, 0)),
        "NEW1_020" => passive.on(SpellPlayed, AllDamage(1)),
        "RLK_083" => passive.on(SpellPlayed, RandomDamageBatch(2, 1)),
        "BAR_878" => passive.on(HolySpellPlayed, Summon("BAR_878t")),
        "AT_089" => passive.on(ManualPower, BuffSelf(0, 1)),
        "AT_110" => passive.on(ManualPower, ReturnCaster),
        "GIL_534" => passive.on(HeroAttacked, BuffSelf(1, 1)),
        "NX2_028" => passive.on(HeroAttacked, ArmorDraw(4)),
        "TRL_010" => passive.on(Overkill, Armor(3)),
        "TRL_015" => passive.on(Overkill, Draw(2)),
        "TRL_528" => passive.on(Overkill, DoubleAttack),
        "RLK_121" => passive.on(FriendlyUndeadDeath, Draw(1)),
        "SW_047" => passive.on(FriendlyShieldLost, BuffRandomHand(5, 5)),
        "CFM_781" => passive.on(Declared, GainOtherClass),
        "NEW1_021" => passive.on(Start, DestroyAll),
        "BAR_033" => passive.on(Start, BuffHand(1, 1)),
        "GVG_103" => passive.on(EitherStart, BuffSelf(1, 0)),
        "CFM_639" | "WON_046" => passive.on(End, BuffHand(1, 1)),
        "ICC_210" => passive.on(End, BuffRandomAlly),
        "EX1_575" | "WW_391" => passive.on(End, Draw(1)),
        "DEEP_008" => passive.on(End, ArmorDraw(2)),
        "SW_030" => passive.on(End, Armor(3)),
        "TRL_057" => passive.on(End, DamageHero(2)),
        "RLK_926" => passive.on(End, OwnHeroDamage(2)),
        "CFM_654" => passive.on(End, HealHero(1)),
        "LOOT_398" => passive.on(End, HealHero(3)),
        "DEEP_023" => passive.on(End, HealAllies(2)),

        "AT_063t" | "WON_025" => passive.on(End, EnemyDamage(1, true)),
        "ULD_276" => passive.on(End, GainRandom("lackey")),
        "ULD_133" => passive.on(End, DrawIfManaLeft),
        "RLK_745" => passive.on(End, CorpseCopy),
        "ETC_111" => passive.on(End, TopSpellForOpponent),

        "GDB_322" | "SCH_532" => Card {
            spellburst: Grant(SHIELD),
            ..passive
        },
        "SCH_242" => Card {
            spellburst: Summon("SCH_242"),
            ..passive
        },
        "CS2_122" => Card {
            friendly_attack: 1,
            ..passive
        },
        "EX1_507" => Card {
            murloc_aura: true,
            ..passive
        },
        "CFM_670" => Card {
            random_targets: true,
            ..passive
        },
        "EX1_393" | "GIL_155" | "OG_218" => Card {
            attack_bonus: cards::AttackBonus::Damaged(3),
            ..passive
        },
        "OG_150" => Card {
            attack_bonus: cards::AttackBonus::Damaged(2),
            ..passive
        },
        "TRL_406" => Card {
            attack_bonus: cards::AttackBonus::Damaged(4),
            ..passive
        },
        "EX1_162" => aura(Aura::AdjacentAttack),
        "CS2_222" => aura(Aura::TeamStats),
        "NEW1_027" => aura(Aura::PirateStats),
        "LOOT_382" => aura(Aura::HeroElusive),
        "KAR_712" => aura(Aura::HeroImmuneOwnTurn),
        "SCH_717" => aura(Aura::CopyOpponentDraw),
        "EX1_100" => aura(Aura::ShareHandSpell),

        "CFM_659" => Card::script(heal::<2>).target(Target::Character),
        "CS2_117" | "DAL_078" => Card::script(heal::<3>).target(Target::Character),
        "LOOT_291" => Card::script(heal::<4>).target(Target::Character),
        "BT_714" | "ICC_058" => Card::script(freeze).target(Target::EnemyCharacter),
        "EX1_283" => Card::script(freeze).target(Target::Character),
        "EX1_049" | "EX1_057" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.return_minion(i, t, i, 0)?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "DMF_704" | "ETC_418" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "weapon");
            Ok(())
        }),
        "AV_101" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "frost");
            Ok(())
        }),
        "TOY_517" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(RUSH));
            Ok(())
        }),
        "NEW1_016" | "SW_029" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Some("pirate"), false);
            Ok(())
        }),
        "BAR_061" | "BOT_083" | "CFM_651" => Card::script(|g, Play { i, .. }| {
            let w = g.p[i].weapon;
            if w != 0 {
                g.e[w].atk += 1;
            }
            Ok(())
        }),
        "AV_337" => death(SummonMany("AV_337t", 2)),
        "BOT_256" => Card::play(SummonForHand),
        "AT_084" => Card::script(enhance::<2, 0, 0>).target(Target::FriendlyIfAny),
        "EX1_019" => Card::script(enhance::<1, 1, 0>).target(Target::FriendlyIfAny),
        "EX1_195" => Card::script(enhance::<0, 2, 0>).target(Target::FriendlyIfAny),
        "CFM_626" => Card::script(enhance::<0, 3, 0>).target(Target::FriendlyIfAny),
        "EX1_191" => Card::script(enhance::<0, 0, POISON>).target(Target::FriendlyIfAny),
        "EX1_587" => Card::script(enhance::<0, 0, WIND>).target(Target::FriendlyIfAny),
        "EX1_362" => Card::script(enhance::<0, 0, SHIELD>).target(Target::FriendlyIfAny),
        "CFM_816" | "WON_300" => {
            Card::script(enhance::<3, 3, 0>).target(Target::FriendlyTribeIfAny("beast"))
        }
        "AT_040" => Card::script(enhance::<0, 3, 0>).target(Target::FriendlyTribeIfAny("beast")),
        "VAC_937" => {
            Card::script(enhance::<0, 0, WIND>).target(Target::FriendlyTribeIfAny("pirate"))
        }
        "RLK_119" => {
            Card::script(enhance::<0, 0, REBORN>).target(Target::FriendlyTribeIfAny("undead"))
        }
        "AT_069" => Card::script(enhance::<0, 0, TAUNT>).target(Target::AnyMinionIfAvailable),

        "CFM_063" | "EX1_059" => cards::definition("CORE_EX1_059"),
        "EX1_046" => cards::definition("CORE_CS2_188"),
        "EX1_048" => cards::definition("CS2_203"),
        "DEEP_034" => cards::definition("GIL_645"),
        "SW_066" => cards::definition("CORE_SW_066"),
        "EX1_005" => cards::definition("CORE_EX1_005"),
        "EX1_002" => cards::definition("CORE_EX1_002"),
        "EX1_103" => cards::definition("CORE_EX1_103"),
        "EX1_058" => cards::definition("CORE_EX1_058"),
        "EX1_082" => cards::definition("CORE_EX1_082"),
        "GIL_622" => cards::definition("CORE_GIL_622"),
        "NEW1_018" => cards::definition("CORE_NEW1_018"),
        "TRL_240" => cards::definition("CORE_TRL_240"),
        "WON_141" => cards::definition("CORE_WON_141"),
        "BT_120" => cards::definition("CORE_BT_120"),
        "DRG_403" => cards::definition("CORE_DRG_403"),
        "DMF_511" => cards::definition("CORE_DMF_511"),
        "ULD_178" => cards::definition("CORE_ULD_178"),
        "EX1_198" => cards::definition("CORE_EX1_198"),
        "EX1_131" => cards::definition("CORE_EX1_131"),
        "RLK_066" => cards::definition("CORE_RLK_066"),
        "RLK_116" => cards::definition("CORE_RLK_116"),
        "RLK_505" => cards::definition("CORE_RLK_505"),
        "LOE_039" => cards::definition("CORE_LOE_039"),
        "SCH_181" => cards::definition("CORE_SCH_181"),
        "AT_052" | "SW_033" => cards::definition("CORE_AT_052"),
        "OG_024" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 2);
            Ok(())
        }),
        "ICC_081" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 3);
            Ok(())
        }),
        "RLK_506" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].corpses.min(6).min(7 - g.p[i].board.len() as i32);
            g.spend_corpses(i, n);
            g.perform(i, id, SummonMany("RLK_061t", n as usize), usize::MAX)
        }),
        "AT_030" => Card::script(combat::strike::<1>)
            .target(Target::ComboCharacter)
            .when(Condition::Combo),
        "DAL_735" => Card::script(|g, Play { i, pos, .. }| {
            for x in g.neighbors(i, pos) {
                if x != 0 && g.e[x].f.kind == "minion" && g.silence_minion(x) {
                    g.observe(i, |w, _| w == FriendlyShieldLost);
                }
            }
            Ok(())
        }),
        "ETC_325" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana == 0 {
                g.e[id].flags |= DRAIN;
            }
            Ok(())
        }),
        "RLK_900" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.destroy_by(id, id);
            }
            Ok(())
        }),
        "TSC_909" => Card::play(Dredge),
        "WW_001" => Card::play(Excavate),
        "TSC_013" => Card {
            dormant_turns: 1,
            ..passive
        },
        "YOD_024" => passive.on(Damaged, Summon("GVG_110t")),
        "WON_330" => Card::script(|g, Play { i, .. }| {
            let n = g.minions(1 - i).len() as i32;
            if n > 0 {
                g.heal(i, g.p[i].hero, n * 2);
            }
            Ok(())
        }),
        "ICC_021" => death(EnemyDamage(2, false)),
        "ICC_093" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].spell_bonus += 1;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "TOY_516" => Card::play(CopySelf).when(Condition::Combo),
        "EX1_595" => passive.on(FriendlyDeath, Draw(1)),
        "EX1_095" => passive.on(SpellStart, Draw(1)),
        "GVG_076" => death(AllDamage(2)),

        _ => return Option::None,
    })
}

fn heal<const N: i32>(g: &mut Duel, Play { i, t, .. }: Play) -> Checked {
    if t != 0 {
        g.heal(i, t, N);
    }
    Ok(())
}

fn freeze(g: &mut Duel, Play { t, .. }: Play) -> Checked {
    if t != 0 {
        g.apply_freeze(t);
    }
    Ok(())
}

fn enhance<const ATK: i32, const HP: i32, const FLAGS: i32>(
    g: &mut Duel,
    Play { t, .. }: Play,
) -> Checked {
    if t != 0 {
        if ATK != 0 || HP != 0 {
            g.buff(t, ATK, HP);
        }
        g.e[t].flags |= FLAGS;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn historical_printings_summon_return_and_play() {
        let b = book();
        let mut count = 0;
        for &name in &b.pools["past_minion"] {
            if definition(name).is_none() {
                continue;
            }
            count += 1;
            let f = b.faces[name];
            assert!(b.minion_sets.contains_key(name), "{name}");
            assert!(!b.roots.contains(&name) && f.card.playable(), "{name}");
            let mut g = fixture(&[]);
            let id = g.spawn(0, name, 0).unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].board, [id], "{name}");
            assert!(g.p[0].hand.is_empty() && g.wait.is_none(), "{name}");
            if name == "TSC_013" {
                assert_eq!(g.e[id].dormant, 1);
                g.end().unwrap();
                g.end().unwrap();
                assert_eq!(g.e[id].dormant, 0);
                g.p[0].mana = 10;
                g.p[0].hand.clear();
            }
            g.return_minion(0, id, 0, 0).unwrap();
            assert_eq!(g.e[g.p[0].hand[0]].name(), name);
            g.p[0].corpses = 6;
            g.spawn(0, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("{name}"));
            g.apply(a).unwrap_or_else(|e| panic!("{name} play {e}"));
            for _ in 0..3 {
                if g.wait.is_none() {
                    break;
                }
                let choice = g
                    .legal(g.actor())
                    .into_iter()
                    .find(|a| a[0] == 5)
                    .unwrap_or_else(|| panic!("{name}"));
                g.apply(choice)
                    .unwrap_or_else(|e| panic!("{name} choice {e}"));
            }
            assert!(g.wait.is_none(), "{name}");
            match name {
                "RLK_506" => assert_eq!(g.p[0].corpses, 1),
                "OG_024" => assert_eq!(g.p[0].owed, 2),
                "RLK_900" => assert!(g.p[0]
                    .board
                    .iter()
                    .any(|&x| x != id && g.e[x].name() == name && g.e[x].hp == 1)),
                _ => {}
            }
            if f.printed_death {
                assert!(g.p[0].board.contains(&id), "{name}");
                g.e[id].hp = 0;
                g.deaths().unwrap_or_else(|e| panic!("{name} death {e}"));
                g.flush().unwrap();
                assert!(!g.p[0].board.contains(&id), "{name}");
            }
        }
        assert_eq!(count, 302);
    }

    #[test]
    fn original_battlecries_follow_their_targets() {
        let mut g = fixture(&[]);
        let enemy = g.p[1].hero;
        let id = g.spawn(0, "CS2_042", 0).unwrap();
        assert_eq!(g.e[enemy].hp, 30);
        g.return_minion(0, id, 0, 0).unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.e[enemy].hp, 26);
        let mut g = fixture(&["CFM_816"]);
        let beast = g.spawn(0, "OG_152", 0).unwrap();
        g.spawn(0, "CS2_182", 1).unwrap();
        assert!(!g.legal(0).iter().any(|a| a[0] == 2 && a[2] == 11));
        play(&mut g, 1, 10);
        assert_eq!((g.e[beast].atk, g.e[beast].hp), (8, 8));
    }

    #[test]
    fn combo_and_damage_listeners_use_the_original_printing() {
        let mut g = fixture(&["TOY_516", "TOY_516"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 1);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        let id = g.spawn(0, "YOD_024", 3).unwrap();
        g.damage(id, 1);
        g.flush().unwrap();
        assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), "GVG_110t");
    }

    #[test]
    fn historical_draw_and_auras_stop_on_silence() {
        for muted in [false, true] {
            let mut g = fixture(&[]);
            let id = g.spawn(0, "EX1_012", 0).unwrap();
            let ally = g.spawn(0, "CS2_122", 1).unwrap();
            if muted {
                g.silence_minion(ally);
                g.silence_minion(id);
            }
            assert_eq!(g.attack(0, id), if muted { 1 } else { 2 });
            assert_eq!(g.board_spell_damage(0), i32::from(!muted));
            g.e[id].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].hand.len(), usize::from(!muted));
        }
    }
}
