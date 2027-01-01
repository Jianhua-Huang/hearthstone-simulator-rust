use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let trigger = |window, body| Card::default().on(window, body);
    let death = |body| trigger(Death, body);
    let token = |c| death(SummonAtSource(c));
    let sleeper = |body| Card {
        dormant_turns: 2,
        ..trigger(Awaken, body)
    };
    Some(match name {
        "UNG_914t1" | "VAC_511t" | "FP1_014t" | "ICC_019t" | "ICC_026t" | "RLK_077t"
        | "RLK_554t" | "SW_463t" | "WW_024t" | "UNG_208t" | "RLK_506t" | "DMF_523t"
        | "DAL_582t2" | "NEW1_010" => Card::default(),
        "BT_197t" => Card::default(), // board_flags grants Elusive on opponent turns only
        "UNG_914" => death(ShuffleCopies("UNG_914t1", 1, false)),
        "BT_197" => death(ShuffleCopies("BT_197t", 1, false)),
        "BT_735" => token("BT_735t"),
        "BT_735t" => trigger(Start, RiseFromAshes),
        "DRG_036" => death(ShuffleCopies("DRG_036t", 1, false)),
        "DRG_036t" => Card::play(Summon("DRG_036")),
        "BOT_511" => Card::play(ShuffleCopies("BOT_511t", 1, true)),
        "BOT_511t" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[i].hero, g.spell(i, 5));
            Ok(())
        }),
        "DAL_565" | "DAL_582" => Card::play(ShuffleCopies("DAL_582t", 3, false)),
        "DAL_582t" => Card::play(Summon("DAL_582t2")),
        "FP1_014" => death(Thaddius("FP1_015")),
        "FP1_015" => death(Thaddius("FP1_014")),
        "VAC_511" => Card {
            dormant_turns: 2,
            ..trigger(End, Summon("VAC_511t"))
        },
        "TSC_007" => Card {
            dormant_turns: 1,
            ..Card::default()
        }, // protected_attacker
        "ICC_019" => death(SkeletalFlayer),
        "ICC_065" => death(GivePair("ICC_026t", false)),
        "RLK_554" => token("RLK_554t"),
        "SW_463" => death(SummonPair("SW_463t")).hand(HandAction::Trade),
        "TOY_908" => death(SummonPair("GVG_110t")),
        "GVG_110t" => death(BoomBot),
        "LEG_RLK_077" => Card::play(SummonMany("RLK_077t", 2)),
        "LEG_RLK_752" => Card::play(SummonMany("RLK_907t", 2)),
        "RLK_907t" => death(RandomEnemy(2)),
        "RLK_220" => trigger(Declared, DamageHero(2)),
        "DMF_202" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.kind == "minion")
                .count();
            g.perform(i, id, SummonMany("DMF_523t", n), usize::MAX)
        }),
        "WW_024" | "UNG_208" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].previous_elementals > 0 {
                let c = if g.rule_name(id) == "WW_024" {
                    "WW_024t"
                } else {
                    "UNG_208t"
                };
                g.perform(i, id, SummonMany(c, 2), usize::MAX)?;
            }
            Ok(())
        }),
        "RLK_504" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].corpses.min(10);
            if n > 0 && g.spend_corpses(i, n) && g.p[i].board.len() < 7 {
                let x = g.alloc("RLK_506t")?;
                g.set_stats(x, i64::from(n), i64::from(n));
                g.recruit(i, i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "SCH_615" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 1);
            Ok(())
        })
        .on(Death, AllBasicTotems),
        "LOOT_518" => Card::script(|g, Play { i, .. }| {
            if TOTEMS
                .iter()
                .all(|&c| g.minions(i).iter().any(|&x| g.e[x].name() == c))
            {
                g.spawn_by_card(i, i, "NEW1_010", usize::MAX)?;
            }
            Ok(())
        }),
        "BAR_072t" | "BAR_751t" | "BOT_270t" | "BOT_445t" | "BRM_022t" | "BT_009t" | "BT_726t"
        | "DAL_354t" | "REV_350t" | "RLK_650t2" | "TRL_363t" | "MIS_301t" | "ds1_whelptoken"
        | "OG_241a" | "RLK_833t" | "FP1_012t" | "CFM_324t" | "UNG_957t1" | "BRM_006t"
        | "LOOT_131t1" | "TRL_151t" | "TSC_648t" | "SCH_710t" | "WON_128t" | "YOD_029t"
        | "TRL_020t" => Card::default(),
        "BAR_072" => death(Summon("BAR_072t")),
        "BAR_751" => token("BAR_751t"),
        "BOT_445" => token("BOT_445t"),
        "BT_726" => token("BT_726t"),
        "REV_356" => token("REV_350t"),
        "RLK_650" => token("RLK_650t"),
        "RLK_650t" => token("RLK_650t2"),
        "OG_241" => token("OG_241a"),
        "RLK_833" => token("RLK_833t"),
        "FP1_012" => token("FP1_012t"),
        "WON_128" => token("WON_128t"),
        "TRL_363" => death(OpponentToken("TRL_363t")),
        "CFM_324" => death(ShuffleCopies("CFM_324t", 1, false)),
        "UNG_957" => death(ShuffleCopies("UNG_957t1", 1, false)),
        "DAL_354" => death(GivePair("DAL_354t", false)),
        "LOOT_144" => death(GivePair("GAME_005", true)),
        "BT_202" => death(BuffHeldBeast),
        "WW_331" => death(Gain("WW_331t")),
        "WW_331t" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 0));
            Ok(())
        })
        .hand(HandAction::Trade)
        .target(Target::SpellCharacter),
        "BRM_022" => trigger(Damaged, Summon("BRM_022t")),
        "BRM_006" => trigger(Damaged, Summon("BRM_006t")),
        "BT_352" => trigger(HeroAttacked, Summon("BT_352t")),
        "LOOT_131" => trigger(End, Summon("LOOT_131t1")),
        "BT_009" => sleeper(SummonMany("BT_009t", 2)),
        "WON_146" => sleeper(DiscountDragons),
        "EX1_562" => Card::play(FillBoard("ds1_whelptoken")),
        "LEG_CS3_032" => trigger(EitherEnd, FillBoard("ds1_whelptoken")),
        "BOT_270" => Card::play(SummonMany("BOT_270t", 2)),
        "TRL_151" => Card::play(Summon("TRL_151t")),
        "YOD_029" => Card::play(SummonMany("YOD_029t", 2)),
        "TSC_648" => Card::script(|g, Play { i, id, .. }| {
            let count = g.p[i].cast_schools.count_ones();
            g.perform(i, id, SummonMany("TSC_648t", count as usize), usize::MAX)
        }),
        "MIS_301" => Card::script(|g, Play { i, id, .. }| {
            g.summon_then(i, "MIS_301t", 1, reactions::GroupReward::None);
            g.reactions
                .push_back(Reaction::Effect(i, id, DrawPerTreant));
            Ok(())
        }),
        "BOT_536" | "BAR_846" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.rule_name(id) == "BOT_536" {
                2 * usize::from(g.p[i].max >= 10)
            } else {
                usize::from(g.p[i].hero_attack_turn == g.turn)
            };
            for _ in 0..n {
                if g.living(i, id) {
                    g.copy_current(i, id, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "OG_070" => Card::play(BuffSelf(1, 1)).when(Condition::Combo),
        "EX1_080" => trigger(PlayedSecret, BuffSelf(1, 1)),
        "ICC_238" => trigger(PlayedBonus, HitPlayedMinion),
        "YOD_022" => trigger(OtherMinion, AllDamage(1)),
        "TRL_020" => trigger(Overkill, SummonMany("TRL_020t", 2)),
        "SCH_710" => trigger(OpponentSpellStart, Summon("SCH_710t")),
        "LOE_018" | "TID_713" => Card::default(), // overload and damage
        "WON_065" => trigger(SummonBonus, BuffSelf(0, 1)),
        "TOY_518" | "RLK_824" => trigger(SummonBonus, BuffSelf(1, 0)),
        "TSC_638" => trigger(PiranhaSummoned, BuffSelf(1, 0)),
        "ULD_145" => trigger(OtherSummoned, BuffSelf(1, 0)),
        "SCH_248" => Card {
            spellburst: ReturnCaster,
            ..Card::script(|g, Play { i, id, t, .. }| {
                if t != 0 {
                    g.ability_damage(i, id, t, 1);
                }
                Ok(())
            })
            .target(Target::AnyMinionIfAvailable)
        },
        _ => return Option::None,
    })
}
