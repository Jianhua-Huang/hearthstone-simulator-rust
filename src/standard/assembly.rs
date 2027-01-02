//! Recipes carry identity and orientation only. Compile a face on first use,
//! sharing it between games just like a printed card.
use super::*;
use std::sync::OnceLock;

pub(super) struct Fragment {
    source: Name,
    corpse_provider: bool,
    timing: Name,
    flags: i32,
    spell: i32,
    hand: HandAction,
    scope: Name,
    limbs: &'static [(usize, Name)],
    condition: Name,
    before: Effect,
    extra: bool,
    fixed_cry: Effect,
    cry: bool,
    body: Effect,
    death: Effect,
}

fn body(id: Name) -> Effect {
    use Effect::*;
    match id {
        "cards.assemble_hero_attack_weapon.overdrive" => Gain("BE_553t"),
        "cards.assemble_hero_attack_weapon.ghoul" => SummonAtSource("HERO_11bpt"),
        "cards.assemble_hero_attack_weapon.axe" => AllDamage(1),
        "cards.assemble_sigil.BE_873" => SummonAtPosition("BE_873t", 3),
        "cards.assemble_sigil.CATA_528" => SummonAtSource("CATA_528t"),
        "cards.assemble_periodic_spell.FIR_902" => SplitEnemy(6),
        "cards.assemble_periodic_spell.TLC_232" => SummonAtPosition("TLC_237t", 3),
        "cards.simple_followup_p51.jaraxxus" => Equip("EX1_323w"),
        "cards.random_minion_keywords.coghammer" => Coghammer,
        "cards.utility.body.7471cfbfd8fbb0ea23c606be" => DamagedAllies,
        "cards.simple_followup_p13.shovel" => DrawAddedSpell,
        "cards.recruit_program.MEND_803" => RecruitBonus(1, 1),
        "cards.simple_followup_p89.TIME_444" => GainRandom("past_demon"),
        "cards.public_consumers.staff" => DestroyAll,
        "cards.assemble_entry_commit_target.reduce_hand_three" => DiscountHandThree,
        "cards.assemble_native_resource_reactions.grow" => BuffSelf(1, 1),
        "cards.adjacent_deathrattle_copy.rockfang" => CopyAdjacentRattles,
        "cards.assemble_minion_play.draw" => Draw(1),
        "cards.assemble_minion_play.hero_immune" => ImmunityUntilStart,
        "cards.black_empire_followups.devourer_death" => GainRandom("outcast"),
        "cards.kindred_components.DINO_138.active" => DamageEndpoints(6),
        "cards.kindred_components.DINO_404.active" => RushOthers,
        "cards.kindred_components.TLC_903.active" => HeroAttack(5),
        "cards.mechacycle.deathrattle" | "cards.assemble_taunt_death.mechs" => MechBudget,
        "cards.simple_followup_p68.get_soul" => Gain("JAIL_732"),
        "cards.assemble_remaining_split.dragon" => ClassDiscover("gift_dragon"),
        "cards.assemble_remaining_split.opponent_card" => GainOpponentClass,
        "cards.assemble_remaining_split.draw_two" => Draw(2),
        "cards.native_forced_attack.JAIL_435" => LureAttackers,
        "cards.assemble_conditional_state.broodlings" => Broodlings,
        "cards.assemble_conditional_state.hero_reward" => HeroReward,
        "cards.assemble_conditional_state.enemy_batch" => EnemyDamage(3, true),
        "cards.assemble_conditional_state.random_attacks" => AttackTwo,
        "cards.simple_followup_p40.get" => GainRattle,
        "cards.simple_followup_p13.speaker" => Companions(companions::Mode::Choose),
        "cards.assemble_turn_draw_spell.companion" => Companions(companions::Mode::Random),
        "cards.assemble_conditional_native.equip_sword" => Equip("EDR_457t"),
        "cards.assemble_conditional_native.shield_lifesteal" => Grant(SHIELD | DRAIN),
        "cards.black_empire_stats.bear" => GiveHeroSourceAttack,
        "cards.black_empire_stats.fox" => DrawAttack,
        "cards.native_end.flitterwing" => BuffOthers,
        "cards.native_end.redeemer" => SummonRedeemer,
        "cards.native_end.bulwark" => EnemyDamage(2, true),
        "cards.native_end.mosquito" => BuffOtherAttack,
        "cards.native_end.asphyxiodon" => RandomHit(5),
        "cards.native_end.terror" => LureAttackers,
        "cards.assemble_attack_finished.draw"
        | "cards.assemble_owner_hand.draw_one"
        | "cards.assemble_death_shield_inspire.draw" => Draw(1),
        "cards.assemble_attack_finished.armor_draw" => ArmorDraw(4),
        "cards.assemble_attack_finished.enemy_hero_damage" => DamageHero(2),
        "cards.assemble_attack_finished.all_enemies_damage" => EnemyDamage(1, true),
        "cards.assemble_attack_finished.self_attack_gain" => BuffSelf(1, 0),
        "cards.assemble_owner_hand.beast_discount" => DiscountBeast,
        "cards.assemble_death_shield_inspire.hand_buff_five" => BuffRandomHand(5, 5),
        "cards.assemble_death_shield_inspire.dragonbane_late" => RandomEnemy(5),
        "cards.assemble_spell_play.summon_medic" => Summon("BAR_878t"),
        "cards.assemble_turn_draw_spell.demon" => Summon("TTN_843t1"),
        "cards.assemble_damage_health.damage_three" => RandomHit(3),
        "cards.assemble_damage_health.stinger" => Gain("TLC_630t"),
        "cards.assemble_damage_health.two_ghouls" => SummonMany("HERO_11bpt", 2),
        "cards.assemble_damage_health.armor_attack" => ArmorAndAttack,
        "cards.parallel_trial_p01.stonecarver" => BuffOtherDamaged,
        "cards.zones.enemy_top_remove" => RemoveEnemyTop,
        "cards.zones.all_stored_minion_buff" => BuffStored(3),
        "cards.qualified_next.next_temporary" => NextTemporary,
        "cards.temporary_pool_minion.terror" => TemporaryTwos,
        "cards.native_dreadseed.summon" => Dreadseed,
        "cards.simple_followup_p82.kodo" => SpellCurve,
        "cards.persistent_economy.next_power_zero" => NextPowerFree,
        "cards.persistent_economy.minions_five" => MinionsFive,
        "cards.simple_followup_p36.discount" => DiscountFel,
        "cards.assemble_turn_draw_spell.destroy_burst" => FelBurst,
        "cards.death_followup.servant" => GiveAttack,
        "cards.assemble_attack_finished.split_attack" => SplitAttack,
        "cards.assemble_native_conditional_prefixes.paladin_reward" => {
            GainDiscounted("paladin_reward", 2)
        }
        "cards.assemble_native_health_prefixes.kill_reward" => Armor(5),

        "cards.simple_followup_p45.JAIL_878" | "cards.assemble_summon.nondeath.JAIL_878" => {
            FromPool("dog")
        }
        "cards.targeted_battlecry.incubator" => ProtectSmall,
        "cards.conditional_battlecry.skull" => HealthPerHand,
        "cards.conditional_battlecry.scion" => GrowPerWounded,
        "cards.targeted_battlecry.nurturer" => CopyCheapestBeast,
        "cards.physical_zones.doomguard" => DiscardTwice,
        "cards.six_cost_native.stalker" => CopySelf,
        "cards.entry_native.maw" => SummonRandom(&["TLC_446t2", "TLC_446t3", "TLC_446t4"]),
        "cards.native_pool_fill.TIME_872" => FillOpponent,
        "cards.recruits.draw_two" => Draw(2),
        "cards.qualified_next.next_demon_zero" => NextDemonFree,
        "cards.recruit_program.MEND_800" => RecruitBonus(1, 0),
        "cards.utility.body.9d251b16c07cc574003216db" => SummonAndBuff("DINO_130t"),
        "cards.utility.body.e50d4e73d4b9d6a8cd92a05a" => BuffTaunts,
        "cards.fixed_companions.fill_lynx" => FillLynxes,
        "cards.black_empire_followups.tank_death" => RandomEnemy(3),
        "cards.simple_followup_p25.CORE_DRG_024" => GainRandom("assembled_CORE_DRG_024"),
        "cards.simple_followup_p25.CORE_UNG_912" => GainRandom("assembled_CORE_UNG_912"),
        "cards.simple_followup_p26.CATA_474" => GainDiscounted("holy", 3),
        "cards.simple_followup_p27.DINO_434.dr" => GainRandom("DINO_434.dr"),
        "cards.assemble_attack_declared.other_class_card"
        | "cards.simple_followup_p27.CORE_KAR_069.bc" => GainForeign,
        "cards.simple_followup_p28.MEND_045" => GainDiscounted("dragon", 2),
        "cards.simple_followup_p28.TIME_613" => GainDiscounted("legend", 1),
        "cards.simple_followup_p29.CORE_BT_321" => ClassDiscover("nether"),
        "cards.simple_followup_p29.CORE_ONY_022" => ClassDiscover("vicar"),
        "cards.simple_followup_p29.CORE_WON_096" => ClassDiscover("black_market"),
        "cards.assemble_death_shield_inspire.refresh_two" => RefreshMana(2),
        "cards.assemble_attack_declared.refresh_attack_mana" => RefreshAttack,
        "cards.economy.6b7ef93d70b2c8b46e532430" => DrawToThree,
        "cards.next_costs.next_demon" => NextDemon,
        "cards.conditions.coin_gift" => Gain("GAME_005"),
        "cards.utility.body.2ae043bff8571053de9d92f5" => BuffHand(1, 1),
        "cards.utility.body.08d40db5bb8f534f610d388a" => SummonMany("AV_337t", 2),
        "cards.utility.body.49e67721d293e489150c5954" => SummonMany("CS2_065", 3),
        "cards.utility.body.37b7bd61c3b0fdc7b6ba3abd" => SummonMany("TLC_237t", 4),
        "cards.utility.body.1ee661192b244a6b26a71c43" => Summon("TLC_443t"),
        "cards.health.74cea91c4be91fb035f2403f" => OwnHeroDamage(3),
        "cards.health.3e9b252913db937e3ad52697" => OwnHeroDamage(2),
        "cards.economy.a2f6d127fbbf09f519c7e206" | "cards.economy.45dbcf8fe8f3e80fd6ef4ca6" => {
            Armor(6)
        }
        "cards.economy.e3fc222368f982dc28988a0e" | "cards.economy.a5e0442449e55ecc959284eb" => {
            Draw(1)
        }
        "cards.economy.4ad5e9b27608c899a5d041db" => TutorCard("minion", 7, "-"),
        "cards.economy.43370764275821a97318f339" => TutorCard("spell", 0, "frost"),
        "cards.death_followup.tirion" => Equip("EX1_383t"),
        "cards.death_followup.whelp" => DiscountRightmost(2),
        "cards.death_followup.rattler" => EnemyDamage(1, false),
        "cards.recruit_program.MEND_801" => RecruitBonus(0, 1),
        "cards.six_cost_native.gnome" => AttackLowest,
        "cards.native_random_damage.priestess" => SplitEnemy(6),
        "cards.native_random_damage.thassarian" => RandomEnemy(2),
        "cards.corpse_consumer.draw_spender" => DrawSpender,
        "cards.corpse_consumer.thalena" => GrantKiss,
        "cards.native_combat_consumers.beast_buff" => TeamAttack(3),
        "cards.assemble_native_corpse_prefixes.discover" => Discover("rune_blood_assembled"),
        "cards.assemble_death_shield_inspire.corpse_reborn" => CorpseReborn,
        "cards.corpse_trigger_choice.necromancer"
        | "cards.assemble_native_summon_costs.necromancer_death" => CorpseFootman,
        "cards.return_hand.hand_attack_buff" => HandAttack,
        "cards.assemble_source_stat.attack_spell" | "cards.undead_resource_native.experiment" => {
            DragonBreath
        }
        "cards.black_empire_followups.dancer" => Gain("BE_152t"),
        "cards.black_empire_primitives.armor" => Armor(3),
        "cards.assemble_spell_play.two_enemies_damage" => RandomDamageBatch(2, 1),
        "cards.assemble_card_play.random_enemy_damage" => RandomEnemy(3),
        "cards.utility.body.32e194951e581e1d1f815a40" => Summon("EX1_131t"),
        "cards.assemble_registered_split.defias_death" => SummonAtSource("EX1_131t"),
        "cards.six_cost_native.opu" => CastNamed("EX1_129"),
        "cards.assemble_draw_group_conditions.water" => Summon("CS2_033"),
        "cards.stored_spell_bonus.kalec" => EnhanceStoredSpells,
        "cards.simple_followup_p24.gain" => GainAttackTwo,
        "cards.black_empire_followups.negotiator" => CastThreeCost,
        "cards.assemble_conditional.self_copy" | "cards.assemble_dual_minion_play.copy_source" => {
            CopySelf
        }
        "cards.utility.body.f28d7287b36e043b4593078b" => Summon("TLC_249"),
        "cards.assemble_weapon_hero.twilight" => SummonAtSource("OG_031a"),
        "cards.native_end.keeper" => Summon("CATA_476t"),
        "cards.native_end.drake" => DamageHero(4),
        "cards.native_end.golem" => Reborn,
        "cards.native_end.caretaker" => HealHeroes(3),
        "cards.native_end.cumulus" => ShieldHero,
        "cards.basic_trigger.rat" => PullOpponent,
        "cards.simple_followup_p33.TIME_035" => GainRandom("machine"),
        "cards.utility.body.63aea00af36c6b2c9d07dd79" => BuffOthers,
        "cards.utility.body.cd21cdbe61ed42d96638eee1" => DestroyAll,
        "cards.health.9647679a7624bad63d022e14" => SplitDamage,
        "cards.assemble_prefix_healing.summon" | "cards.assemble_prefix_healing.death_summon" => {
            FromPool("seer6")
        }
        "cards.assemble_summon.nondeath.DINO_431" | "cards.simple_followup_p34.DINO_431" => {
            FromPool("atlas")
        }
        "cards.assemble_discovery_prefix.next_mana" => NextMana,
        "cards.assemble_damage_health.draw" | "cards.assemble_play_reaction.draw" => Draw(1),
        "cards.empire_cthun.choose" => Skill,
        "cards.assemble_card_play.next_spell_discount" => DiscountSpell,
        "cards.black_empire_primitives.prototype" => BuffHand(1, 0),
        "cards.assemble_play_reaction.self_health" => BuffSelf(0, 1),
        "cards.black_empire_primitives.golem" => HealHero(3),
        "cards.assemble_native_health_prefixes.survivor_reward" => Survivor,
        "cards.assemble_conditional.self_health_growth" => BuffSelf(0, 3),
        "cards.health.2c8d1adb718399d462aeb9e1" => HealAllies(8),
        "cards.assemble_conditional_native.buff_three" => BuffSelf(3, 3),
        "cards.basic_trigger.vendor" => DrawBoth,
        "cards.undead_native.ascendant" => BuffRandomAlly,
        "cards.economy.3401b7bc272b6ea457dd3023" => DrawTribes,
        "cards.economy.831c06b666d42f00e2a94f6a" => Armor(3),
        "cards.assemble_conditional_native.buff_one" => BuffSelf(1, 1),
        "cards.player_period.neophyte" => TaxSpell,
        "cards.utility.body.565c913cd1e3ecc797bd28be" => BreakWeapon,
        "cards.native_weapon_turn_draw.highest_deck_minion" => HighestMinion,
        "cards.assemble_attack_declared.hand_minion_stats" => BuffHand(1, 1),
        "cards.zones.top_three_minion_buff" => BuffDeckTop,
        "cards.assemble_death_shield_inspire.self_health_two" => BuffSelf(0, 2),
        "cards.recruits.empty_crystals" => EmptyCrystals,
        "cards.assemble_entry_commit_target.draw" => Draw(1),
        "cards.assemble_draw_group_conditions.charge" => Grant(CHARGE),
        "cards.assemble_turn_draw_spell.draw" => Draw(1),
        "cards.parallel_trial_p01.dove_hand" => BuffHand(0, 2),
        "cards.five_cost_native.soldier" => DoubleAttack,
        "cards.assemble_conditional_native.taunt_shield" => Grant(TAUNT | SHIELD),
        "cards.return_hand.end_hand_buff" => BuffHand(1, 1),
        "cards.assemble_native_conditional_prefixes.held_reward" => BuffDraw,
        "cards.kindred_murlocs.TIME_428" => TeamHealth,
        "cards.conditional_battlecry.soldier" => DoubleHealth,
        "cards.assemble_spell_play.self_shield" => Grant(SHIELD),
        "cards.parallel_trial_p01.krog" => SetEnemiesOne,
        "cards.hand_rank_death_neighbors.guard" => Neighbors,
        "cards.assemble_damage_health.destroy_random" => RandomDestroy,
        "cards.health.dbd2da11be35061480a8446a" => SelfHit(4),
        "cards.utility.body.11591a5f7176c725b185692b" => Summon("EX1_110t"),
        "cards.utility.body.88157dad2b0a7526385745e8" => RandomDestroy,
        "cards.assemble_spell_play.all_minions_damage" => AllDamage(1),
        "cards.health.e89aecdbbbdc51356caeabf3" => OtherMinionsEffect(2),
        "cards.native_random_damage.blackwing" => RandomHit(10),
        "cards.utility.body.ffc73aa53cccd1d4bfe35440" => SummonMany("EDR_492t", 3),
        "cards.health.b0ccf616e3e3c78baccb2e95" => EnemyEffect(9, false),
        "cards.health.33b2c8b51a4937a024400bb9" => EnemyEffect(2, true),
        "cards.utility.body.a8f2f75457cef39daf2c5e30" => SummonMany("TIME_059", 2),
        "cards.kindred_components.TLC_429.active" => SummonMany("TLC_429t", 2),
        "cards.kindred_murlocs.TLC_427" => Gain("WW_001t"),
        "cards.assemble_attack_finished.lightning_bolt" => Gain("CORE_EX1_238"),
        "cards.assemble_hero_attack_weapon.grub" => Summon("TLC_903t"),
        "cards.assemble_hero_attack_weapon.elementals" => SummonPair("BE_349t"),
        "cards.simple_followup_p25.CATA_556" => GainRandom("small_dragon"),
        "cards.simple_followup_p34.EDR_462" => GainRandom("dragon"),
        "cards.simple_followup_p26.EDR_530" => GainRandom("nature"),
        "cards.assemble_entry_commit_target.spells_for_both" => GiveSpells,
        "cards.assemble_summon.nondeath.CATA_723" | "cards.simple_followup_p30.CATA_723" => {
            PoolPair("cycle4")
        }
        "cards.assemble_summon.nondeath.CORE_GVG_114"
        | "cards.simple_followup_p30.CORE_GVG_114" => FromPool("legend"),
        "cards.simple_followup_p30.CORE_REV_308" => PoolEnd("cycle2"),
        "cards.simple_followup_p28.TLC_814" => DualSchool,
        "cards.assemble_conditional_native.discover_mech" => FindMech,
        "cards.native_dark_gift_generation.EDR_102" => FindGift("gift_legend"),
        "cards.native_dark_gift_generation.END_013" => FindGift("biome"),
        "cards.native_gift_copy.discover" => GiftPair,
        "cards.assemble_turn_draw_spell.transform_five" => TransformFive,
        "cards.simple_followup_p89.TIME_040" => GainRandom("past_five"),
        "cards.simple_followup_p89.CATA_EVENT_000" => GainRandom("past_colossal"),
        "cards.assemble_summon.nondeath.TIME_052" | "cards.simple_followup_p89.TIME_052" => {
            FromPool("past_minion")
        }
        "cards.assemble_turn_draw_spell.past_nature" => PastNature,
        "cards.hand_shuffle_turn_copy.ooze" => EndCopy,
        "cards.assemble_death_shield_inspire.ironborn_bonus" => Ironborn,
        "cards.hand_mirror.illusion" => Mirror,
        "cards.assemble_turn_draw_spell.force_attack" => AttackRandom(false),
        "cards.assemble_colossal.attack_enemy" => AttackRandom(true),
        "cards.simple_followup_p52.CATA_488" => OthersDamage(3),
        "cards.assemble_native_copy_reveal_programs.damage_reward" => SplitEnemyMinions(5),
        "cards.breakout_architect.constructed" => DiscoverRepeatSpell,
        "cards.simple_followup_p66.storyteller" => DistinctTribes,
        "cards.ohnahra_top_deck.play" => TopThree,
        "m5.tyrande" => RepeatThree,
        "cards.therazane.next_schools" => RepeatSchools,
        "cards.kindred_murlocs.draw_spell" => DrawSpell,
        "cards.simple_followup_p29.CATA_484" => Discover("one_spell"),
        "cards.simple_followup_p34.CORE_BOT_256" => SummonForHand,
        "cards.simple_followup_p27.CORE_EDR_001.bc" => MageSpells,
        "cards.simple_followup_p36.TLC_461" => DiscoverMana,
        "cards.native_consumer_followups.BE_150" => CoilSpell,
        "cards.assemble_turn_draw_spell.late_hit" => RandomEnemy(3),
        "cards.assemble_turn_draw_spell.elemental" => ElementalDiscount,
        "cards.assemble_turn_draw_spell.fireball" => Gain("CS2_029"),
        _ => Missing,
    }
}

impl Fragment {
    pub fn parse(v: &[Name]) -> Checked<Self> {
        let hand = match v[5] {
            "-" => HandAction::None,
            "prepare" => HandAction::Prepare,
            "trade" => HandAction::Trade,
            _ => return Err(1),
        };
        let before = match v[8] {
            "-" => Effect::None,
            "cards.native_combat_consumers.BE_749" => Effect::SummonOnes,
            "cards.assemble_stat_buff.draw_minion" => Effect::DrawMinion,
            "cards.assemble_discovery_prefix.whelp_discover" => Effect::ClassDiscover("whelp"),
            "cards.assemble_discovery_prefix.reaver_discover" => Effect::ClassDiscover("TLC_900."),
            "cards.assemble_prefix_healing.heal" => Effect::HealHero(6),
            "cards.draw_type_native.mage" => Effect::None,
            "cards.simple_followup_p76.hematurge" => Effect::None,
            "cards.targeted_battlecry.armorer" | "cards.simple_followup_p47.JAIL_328" => {
                Effect::None
            }
            "cards.spire_guard.reveal" => Effect::None,
            "cards.five_cost_native.hogdriver" | "cards.black_empire_stats.trogg" => Effect::None,
            _ => Effect::Missing,
        };
        let body_id = if v[13] == "0" { v[11] } else { "-" };
        Ok(Self {
            timing: v[2],
            source: v[1],
            corpse_provider: v[1] == "CORE_EDR_003",
            flags: flags(v[3]),
            spell: v[4].parse().map_err(|_| 1)?,
            hand,
            scope: v[6],
            before,
            condition: if v[8] != "-" && before == Effect::None {
                v[8]
            } else {
                v[7]
            },
            limbs: match v[1] {
                "CATA_300" => &[(0, "CATA_300t1"), (2, "CATA_300t2"), (3, "CATA_300t3")],
                "CATA_488" => &[(0, "CATA_488t"), (2, "CATA_488t2")],
                _ => &[],
            },
            fixed_cry: match (v[10], v[1]) {
                ("0", _) => Effect::None,
                ("1", "BE_550") => Effect::TankCopies,
                ("1", "DINO_434") => Effect::GainRandom("cycle1"),
                _ => Effect::Missing,
            },
            extra: (v[9] != "0"
                && v[10] == "0"
                && !matches!(v[1], "END_004" | "CORE_CATA_001")
                && v[7] != "cards.assemble_native_conditional_prefixes.held_ready")
                || v[3].split(',').any(|k| {
                    !matches!(k, "-" | "colossal" | "combo" | "outcast") && !FLAGS.contains(&k)
                }),
            cry: v[10] == "1"
                || matches!(
                    v[2],
                    "battlecry" | "battlecry_deathrattle" | "battlecry_combo_deathrattle"
                ),
            body: body(body_id),
            death: body(if v[12] == "-" || v[13] != "0" {
                body_id
            } else {
                v[12]
            }),
        })
    }

    fn compose(&self, suffix: &Self) -> Card {
        use Effect::Missing;
        let unsupported = Card::play(Missing);
        if self.extra || self.before == Missing {
            return unsupported;
        }
        let passive = Card::default();
        use Condition::*;
        use Window::*;
        let play = Card::play(suffix.body);
        let card = match (self.timing, self.condition) {
            ("battlecry", "-") => play,
            ("battlecry", "cards.assemble_conditional_state.held_gift") => play.when(HeldGift),
            ("battlecry", "cards.assemble_conditional_state.owned_aura") => play.when(HasAura),
            ("battlecry", "cards.assemble_conditional_state.accepted_cost") => {
                play.when(PaidAtMostThree)
            }
            ("on_play", "cards.assemble_minion_play.outcast") => play.when(Outcast),
            ("on_play_deathrattle", "cards.assemble_minion_play.outcast") => {
                play.when(Outcast).on(Death, suffix.death)
            }
            ("on_play_deathrattle", "cards.assemble_minion_play.kindred") => {
                play.when(Kindred).on(Death, suffix.death)
            }
            ("battlecry", "cards.simple_followup_p76.hematurge") => Card {
                corpse_price: 1,
                ..play
            },
            ("battlecry", "cards.assemble_conditional_native.held_big_spell") => {
                play.when(HoldingBigSpell)
            }
            ("end_turn", "assemble.native_end_condition:cards.assemble_owner_hand.unused_mana") => {
                passive.on(End, suffix.body).when(HasMana)
            }
            ("combo", "-") => play.when(Combo),
            ("battlecry", "cards.assemble_conditional_native.hero_damaged_turn") => {
                play.when(HeroDamaged)
            }
            ("battlecry", "cards.assemble_conditional_native.held_dragon") => play.when(Dragon),
            ("battlecry", "cards.assemble_conditional_native.held_shadow") => play.when(Shadow),
            ("battlecry", "cards.assemble_conditional_native.other_mech") => play.when(Mech),
            ("battlecry", "cards.assemble_conditional_native.healed_turn") => play.when(Healed),
            ("battlecry", "cards.assemble_conditional.own_spell_damage_turn") => {
                play.when(SpellHit)
            }
            ("battlecry", "cards.assemble_native_conditional_prefixes.held_ready") => {
                play.when(NatureHeld)
            }
            ("battlecry", "cards.five_cost_native.hogdriver") => play.when(DrawTwoMinions),
            ("battlecry", "cards.draw_type_native.mage") => play.when(PerNonMinionDraw),
            ("battlecry", "cards.spire_guard.reveal") => play.when(RevealSpellAtLeast(5)),
            ("battlecry", "cards.targeted_battlecry.armorer") => {
                play.when(KillWithTwo).target(Target::EnemyIfAny)
            }
            ("deathrattle", "cards.simple_followup_p47.JAIL_328") if suffix.death != Missing => {
                passive.on(Death, Effect::NoNeutralDeath(suffix.source))
            }
            ("battlecry", "cards.black_empire_stats.trogg") => {
                play.when(SurvivesSix).target(Target::AnyMinionIfAvailable)
            }
            ("on_play", "cards.assemble_minion_play.kindred") => play.when(Kindred),
            ("on_play_prefix_deathrattle", "cards.assemble_minion_play.kindred") => {
                // The librarian's independent Deathrattle remains on the prefix.
                play.when(Kindred).on(Death, Effect::DrawSpell)
            }
            ("deathrattle", "-") => Card::play(self.fixed_cry).on(Death, suffix.death),
            ("battlecry_deathrattle", "-") => play.on(Death, suffix.death),
            ("battlecry_combo_deathrattle", "-") => Card {
                combo_repeats_play: true,
                ..play.on(Death, suffix.death)
            },
            ("end_turn", "assemble.native_end_condition:astral_serpent_unattacked") => {
                passive.on(End, suffix.body).when(DidNotAttack)
            }
            ("end_turn", "cards.assemble_conditional.self_full_health") => {
                passive.on(End, suffix.body).when(FullHealth)
            }
            pair => passive.on(
                match pair {
                    ("mana_spent", "cards.assemble_native_resource_reactions.last_mana") => {
                        LastMana
                    }
                    ("health_resolved", "cards.assemble_colossal.own_heal") => OwnHeal,
                    ("health_resolved", "cards.assemble_damage_health.self_health_damage") => {
                        Damaged
                    }
                    ("attack_finished", "cards.assemble_attack_finished.self_attacks_minion") => {
                        AttackedMinion
                    }
                    (
                        "health_resolved",
                        "cards.assemble_damage_health.own_hero_damage_own_turn",
                    ) => OwnHeroHit,
                    ("health_resolved", "cards.simple_followup_p24.actual_spell_damage") => {
                        FirstSpellDamage
                    }
                    ("start_turn", "-")
                    | ("turn_started", "cards.assemble_turn_draw_spell.own_turn") => Start,
                    ("turn_started", "cards.assemble_turn_draw_spell.any_turn") => EitherStart,
                    ("end_turn", "-") if self.scope == "controller" => End,
                    ("end_turn", "-") if self.scope == "either" => EitherEnd,
                    ("card_played", "cards.assemble_card_play.combo_card_play") => ComboCardPlayed,
                    (
                        "card_committed",
                        "cards.assemble_entry_commit_target.repeated_committed_minion",
                    ) => RepeatMinionCommit,
                    (
                        "attack_finished",
                        "cards.assemble_attack_finished.self_attack"
                        | "cards.assemble_attack_finished.own_attacker",
                    ) => AfterAttack,
                    ("attack_finished", "cards.assemble_attack_finished.self_attacked") => {
                        AfterDefending
                    }
                    ("card_played", "cards.assemble_spell_play.holy_spell_play") => HolySpellPlayed,
                    ("card_drawn", "cards.assemble_turn_draw_spell.own_draw") => OwnDraw,
                    ("shield_lost", "cards.assemble_death_shield_inspire.self_shield_lost") => {
                        OwnShieldLost
                    }
                    (
                        "shield_lost",
                        "cards.assemble_death_shield_inspire.friendly_minion_shield_lost",
                    ) => FriendlyShieldLost,
                    (
                        "minion_died",
                        "cards.assemble_death_shield_inspire.friendly_undead_death",
                    ) => FriendlyUndeadDeath,
                    (
                        "spell_cast_finished",
                        "cards.assemble_turn_draw_spell.own_finished_fel_cast",
                    ) => FelFinished,
                    ("card_played", "cards.assemble_card_play.neutral_card_play") => Neutral,
                    ("card_played", "cards.assemble_play_reaction.other_minion_play") => {
                        OtherMinion
                    }
                    (
                        "card_played",
                        "cards.assemble_spell_play.spell_play"
                        | "cards.assemble_spell_play.living_spell_play",
                    ) => SpellPlayed,
                    (
                        "spell_cast_started",
                        "cards.assemble_turn_draw_spell.own_hand_cast_start",
                    ) => HandCast,
                    (
                        "spell_cast_finished",
                        "cards.assemble_turn_draw_spell.own_finished_fire_cast",
                    ) => FireFinished,
                    ("minion_summoned", "cards.assemble_turn_draw_spell.own_elemental_summon") => {
                        ElementalSummoned
                    }
                    ("spell_cast_started", "cards.assemble_turn_draw_spell.own_cast_start") => {
                        SpellStart
                    }
                    ("spell_cast_finished", "cards.assemble_turn_draw_spell.own_finished_cast") => {
                        SpellFinish
                    }
                    (
                        "spell_cast_finished",
                        "cards.assemble_entry_commit_target.own_minion_target_spell",
                    ) => SpellOnMinion,
                    ("hero_power_used", "cards.assemble_death_shield_inspire.own_manual_power") => {
                        ManualPower
                    }
                    (
                        "stealth_lost",
                        "cards.assemble_entry_commit_target.friendly_stealth_attack",
                    ) => StealthAttack,
                    ("attack_declared", "cards.assemble_attack_declared.own_declared_attack")
                    | (
                        "attack_declared",
                        "cards.assemble_attack_declared.personal_declared_attack",
                    ) => Declared,
                    ("attack_finished", "cards.assemble_attack_finished.own_hero_attack") => {
                        HeroAttacked
                    }
                    (
                        "attack_finished",
                        "cards.assemble_attack_finished.self_or_neighbor_attack",
                    ) => NearbyAttack,
                    ("damage_dealt", "cards.assemble_damage_health.self_damage") => Damaged,
                    ("minion_died", "cards.assemble_death_shield_inspire.other_friendly_death") => {
                        FriendlyDeath
                    }
                    ("minion_died", "cards.assemble_death_shield_inspire.enemy_death_own_turn") => {
                        EnemyDied
                    }
                    (
                        "hand_card_entered",
                        "cards.assemble_entry_commit_target.external_own_hand_entry",
                    ) => HandEntry,
                    _ => return unsupported,
                },
                suffix.body,
            ),
        };
        if matches!(card.trigger, Some((_, Missing))) {
            return unsupported;
        }
        Card {
            aura: if self.corpse_provider {
                Aura::DoubleCorpses
            } else if self.source == "CORE_CATA_001" {
                Aura::HeroImmune
            } else {
                card.aura
            },
            limbs: self.limbs,
            costs_less_per_death: self.source == "END_004",
            before: self.before,
            hand: self.hand,
            ..card
        }
    }
}

pub(super) struct Recipe {
    primary: Name,
    prefix: Name,
    suffix: Name,
    face: OnceLock<Face>,
}
impl Recipe {
    #[cfg(test)]
    pub(super) fn fragment_ids(&self) -> (Name, Name) {
        (self.prefix, self.suffix)
    }
    // A passive uses only the composed trigger. Neither minion stats nor
    // prefix keywords are installed on the hero or the power.
    pub(super) fn passive(&self, book: &Book, name: Name) -> Checked<Face> {
        let compiled = book.fragments[self.prefix].compose(&book.fragments[self.suffix]);
        let (window, body) = compiled.trigger.ok_or(1)?;
        Ok(Face {
            name,
            cost: 0,
            card: Card {
                manual_locked: true,
                ..Card::default().on(window, body)
            },
            ..book.faces["HERO_09bp"]
        })
    }
    pub fn new(book: &Book, primary: Name, other: Name, half: Name) -> Checked<Self> {
        let (prefix, suffix) = match half {
            "top" => (other, primary),
            "bottom" => (primary, other),
            _ => return Err(1),
        };
        if !book.faces.contains_key(primary)
            || !book.fragments.contains_key(prefix)
            || !book.fragments.contains_key(suffix)
        {
            return Err(1);
        }
        Ok(Self {
            primary,
            prefix,
            suffix,
            face: OnceLock::new(),
        })
    }
}

impl Book {
    pub(super) fn borrowed_death(&self, donor: Name) -> Effect {
        self.fragments[donor].death
    }
    pub(super) fn install_originals(&mut self) -> Checked {
        // Only the reviewed original minion domains can reuse their own two halves.
        // A new donor may have different native targets, conditions or generation pools.
        for &id in ["assemble1", "assemble2", "mage1", "mage2"]
            .iter()
            .flat_map(|key| &self.pools[key])
            .chain(["TIME_720", "TLC_220"].iter())
        {
            let f = self.fragments.get(id).ok_or(1)?;
            let face = self.faces.get_mut(id).ok_or(1)?;
            if face.kind == "minion" && face.card.play == Effect::Missing {
                face.card = f.compose(f);
            }
        }
        Ok(())
    }

    // A composed face inherits its printed class and runes from the
    // primary card. A reformed minion retains its parent printing.
    pub(super) fn printing(&self, name: Name) -> Name {
        self.assembled
            .get(name)
            .map(|r| r.primary)
            .or_else(|| self.deck_ids.get(name).copied().filter(|&c| c != "-"))
            .unwrap_or(name)
    }

    pub(super) fn rarity(&self, name: Name) -> Checked<Name> {
        if let Some(&rarity) = self.rarities.get(name) {
            return Ok(rarity);
        }
        if let Some(recipe) = self.assembled.get(name) {
            return self.rarities.get(recipe.primary).copied().ok_or(5);
        }
        // Locally created cards without a printed rarity use the same empty
        // discovery pool as other unranked tokens. Unknown IDs still fail.
        if self.crafted.contains_key(name)
            || self.elise.faces.contains_key(name)
            || self.potion_faces.contains_key(name)
            || self.trials.faces.contains_key(name)
        {
            return Ok("none");
        }
        Err(5)
    }

    pub(super) fn face(&self, name: Name) -> Checked<&Face> {
        #[cfg(test)]
        if name == tests::unsupported_minion() {
            static UNKNOWN: std::sync::OnceLock<Face> = std::sync::OnceLock::new();
            return Ok(UNKNOWN.get_or_init(|| Face {
                name,
                cost: 5,
                card: Card::play(Effect::Missing),
                ..self.faces["AT_101"]
            }));
        }
        if let Some(face) = self.faces.get(name) {
            return Ok(face);
        }
        if let Some(face) = self.passive_powers.get(name) {
            return Ok(face);
        }
        if let Some(face) = self.crafted.get(name) {
            return Ok(face);
        }
        if let Some(face) = self.elise.faces.get(name) {
            return Ok(face);
        }
        if let Some((face, _)) = self.potion_faces.get(name) {
            return Ok(face);
        }
        if let Some(face) = self.trials.faces.get(name) {
            return Ok(face);
        }
        let recipe = self.assembled.get(name).ok_or(5)?;
        Ok(recipe.face.get_or_init(|| {
            let prefix = &self.fragments[recipe.prefix];
            let card = prefix.compose(&self.fragments[recipe.suffix]);
            Face {
                name,
                card,
                printed_death: matches!(
                    prefix.timing,
                    "deathrattle"
                        | "battlecry_deathrattle"
                        | "battlecry_combo_deathrattle"
                        | "on_play_deathrattle"
                        | "on_play_prefix_deathrattle"
                ),
                combo: matches!(prefix.timing, "combo" | "battlecry_combo_deathrattle"),
                outcast: prefix.condition == "cards.assemble_minion_play.outcast",
                magnetic: false,
                flags: prefix.flags,
                spell: prefix.spell,
                cry: prefix.cry,
                ..self.faces[recipe.primary]
            }
        }))
    }
}
