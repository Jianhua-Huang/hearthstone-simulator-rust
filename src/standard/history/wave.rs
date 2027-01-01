//! Historical bodies reached by direct transformations. Keep their active
//! abilities here even when a separate hand battlecry is not yet supported.
use super::*;
pub(in crate::standard) const CREW: [Name; 8] = [
    "GDB_471t",
    "GDB_471t2",
    "GDB_471t3",
    "GDB_471t4",
    "GDB_471t5",
    "GDB_471t6",
    "GDB_471t7",
    "GDB_471t8",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Ability {
    Flint,
    Shark,
    Bovine,
    Invention,
    Wisdomball,
    Infestor,
    SeaReaver,
    Panther,
    Keepsake(super::keepsakes::Reward),
    RushTwin,
    Banjosaur,
    InspireGuard,
    Kologarn,
    CopyDeck(bool),
    FrozenGift,
    Ancient,
    Zombies,
    Ymirjar,
    Lightwell,
    Nest,
    Rally(super::rally::Reward),
    Upkeep(super::upkeep::Reward),
    Drink(super::drinks::Reward),
    Remains(super::remains::Reward),
    Listener(super::listeners::Reward),
    Response(super::responses::Reward),
    CaseWeapon,
    Artifact(super::artifacts::Reward),
    Awakening(super::awakening::Reward),
    Chronicle(super::chronicle::Reward),
    Mystery(super::mysteries::Reward),
    Majordomo,
    Bonelord,
    FrostwhisperDeath,
    Steward(usize),
    Plagues,
    Brew,
    SludgeCart,
    OldLibrams,
    DrawLibram,
    DiscountLibrams,
    ArmorRevive,
    Goreblade,
    ArmorTier,
    WarRiders,
    RiderCheck,
    ResummonIfTargeted,
    ShadowPriestReward,
    RushTutor,
    SwapDeckMinion,
    HolyDiscount,
    Chenvaala,
    UpgradeEruptions,
    DarkStar,
    Botface,
    Gorefiend,
    GorefiendVictim(Name, usize),
    AttackWave,
    Poison,
    DragonLegacy,
    RecruitTaunt,
    ResurrectUndead,
    RaiseUndead,
    HatchStormDragon,
    Celestia,
    Relic(super::relics::Reward),
    RaiseTaunts,
    RecruitKeywords,
    DoubleElementals,
    Invincible,
    Fishing,
    OpponentFishing,
    FreezeTwo,
    OpponentCoin,
    DiscountNature,
    ShieldedTwoDrop,
    ElementalBlast,
    DrawUndeadCopy,
    DormantBeast,
    Unhonored,
    Shrink,
    Outside,
    RecruitBeast(i32),
    NonMechs,
    Volley,
    EquipBlade,
    ReturnBlade,
    CrewDraw,
    Captive,
    Scrolls,
    Grubs,
    Rats,
    ScarabEgg,
    Ursatron,
    Redscale,
    DeadRinger,
    CursedCastaway,
    Squidface,
    Fangbound,
    Showstopper,
    RefreshPower,
    WeaponAttack,
    ShieldOthers,
    DrawWeapon,
    DrawMurlocs(u8),
    DrawDraenei,
    DrawPirate,
    DrawFel,
    DrawHoly,
    RecruitDragon,
    RecruitMinion,
    Missiles,
    TeamAttack,
    TeamGrowth,
    EmptyCrystal,
    Supply(super::supply::Reward),
    Kin(super::kin::Reward),
    LowestDamage(i32),
    PullOne,
    PullSmaller,
    PullTrader,
    PullTier(i32),
    DoubleShot,
    AfterAttackDeath,
    CopyLastEnemy,
    Velen,
    CrewReward,
    Galaxy,
    LegendaryBeast,
    BeastTutor,
    BeastResurrection,
    NextBeastPrice,
    Alarm,
    Junk,
    OpponentTier(i32),
    Instrument,
    Hydra,
    AlienEgg,
    ProtossFleet,
    ProtossSupply,
    ProtossDiscount,
    Archon,
    FirstEdition,
    DarkCultist,
    Upgrade(super::upgrades::Reward),
}
impl Ability {
    pub(in crate::standard) fn run(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use Ability::*;
        match self {
            LowestDamage(n) => {
                if let Some(t) = g.lowest_enemy(i) {
                    g.ability_damage(i, id, t, n);
                }
            }
            PullOne => g.pull_from_deck(i, |e| e.local_cost() == 1, 0)?,
            PullTrader => g.pull_from_deck(i, |e| e.name() == "SW_042", 0)?,
            PullSmaller => {
                let a = g.source_attack(i, id);
                g.pull_from_deck(i, |e| e.atk < a, 0)?;
            }
            PullTier(tier) => g.pull_from_deck(i, |e| e.local_cost() == tier, 0)?,
            DoubleShot => {
                for _ in 0..2 {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::RandomEnemy(2)));
                }
            }
            AfterAttackDeath => {
                if g.living(i, id) {
                    g.destroy_by(id, id);
                }
            }
            CopyLastEnemy => {
                if let Some(&record) = g.p[1 - i].extra().plays.last() {
                    let x = record.create(g)?;
                    g.e[x].copied = true;
                    g.give(i, x);
                }
            }
            Velen => super::exiles::recount(g, i, id, k),
            CrewReward => {
                let c = CREW[g.rng.below(CREW.len())];
                g.gain(i, c)?;
            }
            Galaxy => {
                for c in g.pick("holy", 2, true)? {
                    let x = g.gain(i, c)?;
                    g.e[x].discount += 3;
                }
            }
            LegendaryBeast => {
                let c = g.pick("past_legendary_beasts", 1, true)?[0];
                let x = g.gain(i, c)?;
                g.e[x].discount += 2;
            }
            BeastTutor => {
                g.tutor(i, Some("beast"), false);
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::BuffHand(1, 1)));
            }
            BeastResurrection => {
                let v: Vec<_> = g.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.tribes.split(',').any(|t| matches!(t, "beast" | "all")))
                    .map(|f| f.name)
                    .collect();
                if !v.is_empty() && g.p[i].board.len() < 7 {
                    let c = v[g.rng.below(v.len())];
                    g.spawn_by_card(i, i, c, k)?;
                }
            }
            NextBeastPrice => g.add_price(i, prices::Price::NextTribe("beast", 2)),
            Alarm => {
                if g.living(i, id) {
                    if let Some(x) = g.random_hand_minion(i) {
                        g.swap_dancer(i, id, k, Some(x))?;
                    }
                }
            }
            Junk => {
                let c = ["GAME_005", "WW_001t", "EX1_014t", "CS2_082"][g.rng.below(4)];
                g.gain(i, c)?;
            }
            OpponentTier(n) => {
                if let Some(pool) = book().spell_tier(n.into()) {
                    let c = pool[g.rng.below(pool.len())];
                    g.gain(i, c)?;
                }
            }
            Instrument => {
                // A replacement is already equipped. Don't destroy that weapon recursively.
                if g.p[i].weapon == 0 {
                    let c = g.pick("instruments", 1, true)?[0];
                    let w = g.alloc(c)?;
                    g.install_weapon(i, w);
                }
            }
            Hydra => {
                let doubled = |n: i64| n.clamp(0, i64::from(i32::MAX) / 2) * 2;
                let stats = (doubled(g.source_attack(i, id)), doubled(g.e[id].max));
                let x = g.alloc(g.e[id].name())?;
                g.e[x].imprint_growth(Some(stats));
                g.e[x].copied = true;
                g.insert_shuffled(i, i, x, false);
            }
            AlienEgg => g.spawn_group(i, i, "GDB_840t", k, |g, x| {
                g.reactions
                    .push_back(Reaction::Effect(i, x, Effect::AttackLowest));
                Ok(())
            })?,
            ProtossFleet => g.summon_then(i, "SC_756t", 4, reactions::GroupReward::RandomAttack),
            ProtossSupply => {
                for _ in 0..2 {
                    let c = protoss::SUPPLY[g.rng.below(protoss::SUPPLY.len())];
                    g.gain(i, c)?;
                }
            }
            ProtossDiscount => g.add_price(i, prices::Price::ProtossMinions),
            Archon => {
                g.ability_damage(i, id, g.p[1 - i].hero, 8);
                g.perform(i, id, Effect::EnemyDamage(2, false), k)?;
            }
            FirstEdition => {
                let pool = super::editions::FIRST;
                let c = pool[g.rng.below(pool.len())];
                g.gain(i, c)?;
            }
            FrozenGift => {
                let c = super::frozen::GIFTS[g.rng.below(8)];
                g.gain(i, c)?;
            }
            Ancient => super::frozen::fuse(g, i, id)?,
            Kologarn => g.release_stolen(i, id)?,
            CopyDeck(spells) => {
                let cards: Vec<_> = g.p[1 - i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| !spells || g.e[x].f.kind == "spell")
                    .collect();
                if !cards.is_empty() {
                    let x = cards[g.rng.below(cards.len())];
                    g.copy_to_hand(i, x)?;
                }
            }
            InspireGuard => g.e[id].extra_mut().inspired_turn = Some(g.turn),
            RushTwin => {
                if g.living(i, id) {
                    g.copy_group(i, id, usize::MAX, |g, x| g.e[x].hp = 1)?;
                }
            }
            Banjosaur => {
                if let Some(x) =
                    g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.tribe("beast"))
                {
                    if g.living(i, id) {
                        g.buff(id, g.e[x].atk, g.e[x].hp);
                    }
                }
            }
            Keepsake(r) => r.resolve(g, i, id)?,
            Panther => g.p[i].extra_mut().power_attack += 1,
            SeaReaver => {
                for x in g.minions(i) {
                    g.ability_damage(i, id, x, 1);
                }
            }
            Wisdomball => g.wisdomball(i, id)?,
            Infestor => g.p[i].extra_mut().zerg_attack += 1,
            Lightwell => {
                let targets: Vec<_> = g
                    .characters(i)
                    .into_iter()
                    .filter(|&x| g.e[x].hp > 0 && g.e[x].hp < g.e[x].max)
                    .collect();
                if !targets.is_empty() {
                    let x = targets[g.rng.below(targets.len())];
                    g.heal_from(i, id, x, 3);
                }
            }
            Zombies => {
                let mana = g.p[i].mana;
                g.consume_mana(i, mana);
                for _ in 0..mana.min(7) {
                    g.spawn_by_card(i, i, "NX2_032t", k)?;
                }
            }
            Ymirjar => {
                if g.p[i].board.len() < 7 && g.spend_corpses(i, 3) {
                    g.spawn_by_card(i, i, "RLK_226t", k)?;
                }
            }
            Invention => super::carnival::invention(g, i, id)?,
            Bovine => {
                if g.source_attack(i, id) >= 4 {
                    g.spawn_by_card(i, i, "WW_809", k)?;
                }
            }
            Shark => {
                let pirates: Vec<_> = g
                    .minions(i)
                    .into_iter()
                    .filter(|&x| g.e[x].tribe("pirate") && g.e[x].hp > 0)
                    .collect();
                if !pirates.is_empty() {
                    let x = pirates[g.rng.below(pirates.len())];
                    g.buff(x, 2, 2);
                }
            }
            Flint => super::quickdraw::flint(g, i)?,
            Nest => {
                let options = g.class_picks(i, "amalgam", |f| {
                    f.name != "WW_824" && f.tribes.split(',').any(|t| matches!(t, "dragon" | "all"))
                })?;
                g.names(Choice::Gain(4, false), id, options);
            }
            Celestia => return Err(5), // opponent_played binds the target and residence
            Relic(r) => r.resolve(g, i, id, k)?,
            Rally(r) => r.resolve(g, i, id, k)?,
            Upkeep(r) => r.resolve(g, i, id)?,
            Drink(r) => r.resolve(g, i, id, k)?,
            Remains(r) => r.resolve(g, i, id, k)?,
            Listener(r) => r.resolve(g, i, id, k)?,
            Response(r) => r.resolve(g, i, id)?,
            CaseWeapon => g.case_weapon(1 - i)?,
            Artifact(r) => r.resolve(g, i, id)?,
            Awakening(r) => r.resolve(g, i, id, k)?,
            Chronicle(r) => r.resolve(g, i, id)?,
            Mystery(r) => r.resolve(g, i, id)?,
            Majordomo => g.install_ragnaros(i)?,
            Bonelord => {
                if g.p[i].extra().bonelord.is_none() {
                    g.order += 1;
                    g.p[i].extra_mut().bonelord = Some((g.order, g.p[i].turns_started + 3));
                }
            }
            FrostwhisperDeath => g.e[g.p[i].hero].hp = 0,
            Steward(n) => g.p[i].extra_mut().steward_grants += n,
            Plagues => {
                let cards = [g.roll_plague(), g.roll_plague()];
                g.shuffle_generated(i, 1 - i, cards.into_iter().map(|c| (c, None)))?;
            }
            Brew => g.gain_concoction(i)?,
            SludgeCart => {
                g.gain(i, "WW_044t")?;
                super::upgrades::Reward::Sludge.resolve(g, i)?;
            }
            OldLibrams => {
                for c in ["BT_025", "BT_011", "BT_024"] {
                    g.gain(i, c)?;
                }
            }
            DrawLibram => {
                g.tutor_matching(i, false, |e| e.f.libram());
            }
            DiscountLibrams => g.add_price(i, Price::Librams(1)),
            ArmorRevive => {
                if g.p[i].armor >= 4 {
                    g.p[i].lose_armor(4, g.turn);
                    g.spawn_by_card(i, i, "YOG_500", k)?;
                }
            }
            Goreblade => {
                g.p[i].extra_mut().permanent_attack += 1;
                g.refresh_team(i);
            }
            ArmorTier => g.summon_from_tier(i, g.p[i].armor.min(10), 1)?,
            WarRiders => g.shuffle_generated(
                i,
                i,
                ["NX2_034t", "NX2_034t1", "NX2_034t2"]
                    .into_iter()
                    .map(|c| (c, Option::None)),
            )?,
            RiderCheck => {
                if ["NX2_034", "NX2_034t", "NX2_034t1", "NX2_034t2"]
                    .iter()
                    .all(|&name| g.p[i].deaths.iter().any(|f| f.name == name))
                {
                    g.e[g.p[1 - i].hero].hp = 0;
                }
            }
            ResummonIfTargeted => {
                if g.e[id].progress > 0 {
                    g.spawn_by_card(i, i, "BOT_258", k)?;
                }
            }
            ShadowPriestReward => {
                g.ability_damage(i, id, g.p[1 - i].hero, 2);
                let pool: Vec<_> = book().pools["sands1"]
                    .iter()
                    .copied()
                    .filter(|c| book().faces[c].school == "shadow")
                    .collect();
                if !pool.is_empty() {
                    let c = pool[g.rng.below(pool.len())];
                    g.gain(i, c)?;
                }
            }
            RushTutor => {
                if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(RUSH))
                {
                    if g.p[i].hand.contains(&x) {
                        g.buff(x, 5, 5);
                    }
                }
            }
            SwapDeckMinion => {
                if let Some(x) = g.select_tutor(i, Option::None, |e| e.f.kind == "minion") {
                    if g.p[i].board.len() < 7 || g.p[i].board.contains(&id) {
                        g.p[i].deck.retain(|&v| v != x);
                        if g.p[i].board.contains(&id) {
                            g.shuffle_minion_into(i, id, i);
                        } else {
                            g.shuffle_generated(i, i, std::iter::once(("BOT_433", Option::None)))?;
                        }
                        g.recruit(i, i, x, k)?;
                    }
                }
            }
            Gorefiend => {
                for (n, c) in g.e[id].extra().returns.clone().into_iter().enumerate() {
                    GorefiendVictim(c, n).run(g, i, id, k)?;
                }
            }
            GorefiendVictim(c, n) => g.spawn_group(i, i, c, k.saturating_add(n), |g, x| {
                g.buff(x, 1, 1);
                Ok(())
            })?,
            Botface => {
                for _ in 0..2 {
                    let c = super::flashback::MINIS[g.rng.below(super::flashback::MINIS.len())];
                    g.gain(i, c)?;
                }
            }
            AttackWave => {
                let n = g.source_attack(i, id);
                for x in g.minions(1 - i) {
                    g.ability_damage(i, id, x, n);
                }
            }
            Poison => {
                let pool = [
                    "BAR_318", "BAR_321", "CS2_074", "ICC_221", "UNG_823", "YOP_015",
                ];
                let pick = pool[g.rng.below(pool.len())];
                g.gain(i, pick)?;
            }
            DragonLegacy => {
                let choices: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
                    .collect();
                if !choices.is_empty() {
                    let x = choices[g.rng.below(choices.len())];
                    g.buff(x, 3, 3);
                    g.e[x]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::Historical(self));
                }
            }
            RecruitTaunt => g.pull_from_deck(i, |e| e.has(TAUNT), 0)?,
            RecruitBeast(cost) => {
                g.pull_from_deck(i, |e| e.tribe("beast") && e.local_cost() == cost, 0)?
            }
            Fishing | OpponentFishing => {
                if (self == Fishing || i != g.active) && g.rng.below(2) == 0 {
                    g.draw(g.active);
                }
            }
            DoubleElementals => {
                for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                    let e = &mut g.e[x];
                    if e.f.kind == "minion" && e.tribe("elemental") {
                        e.gain_stats(e.atk, e.hp);
                    }
                }
            }
            RaiseTaunts => {
                let mut names: Vec<_> = g.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.flags & TAUNT != 0)
                    .map(|f| f.name)
                    .collect();
                while !names.is_empty() && g.p[i].board.len() < 7 {
                    let c = names.remove(g.rng.below(names.len()));
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            RecruitKeywords => {
                for flag in [SHIELD, RUSH, TAUNT] {
                    g.pull_from_deck(i, |e| e.has(flag), 0)?;
                }
            }
            Invincible => {
                let mut targets = g.minions(i);
                targets.retain(|&x| x != id && g.e[x].hp > 0 && g.e[x].tribe("undead"));
                if !targets.is_empty() {
                    let x = targets[g.rng.below(targets.len())];
                    g.buff(x, 5, 5);
                    g.e[x].flags |= TAUNT;
                }
            }
            HatchStormDragon => {
                if g.living(i, id) {
                    g.transform_into(id, "DRG_224t2")?;
                }
            }
            OpponentCoin => {
                g.gain(1 - i, "GAME_005")?;
            }
            DiscountNature => {
                let held: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell" && g.e[x].f.school == "nature")
                    .collect();
                if !held.is_empty() {
                    let x = held[g.rng.below(held.len())];
                    g.e[x].discount += 1;
                }
            }
            FreezeTwo => {
                let enemies = g.minions(1 - i);
                for x in g.sample(&enemies, 2) {
                    g.freeze_target(x);
                }
            }
            ShieldedTwoDrop => {
                if g.p[i].board.len() < 7 {
                    let c = g.pick("cycle2", 1, true)?[0];
                    g.spawn_group(i, i, c, usize::MAX, |g, x| {
                        g.e[x].flags |= SHIELD;
                        Ok(())
                    })?;
                }
            }
            ElementalBlast => {
                for x in g.all() {
                    if g.side(x) != i || !g.e[x].tribe("elemental") {
                        g.ability_damage(i, id, x, 2);
                    }
                }
            }
            DrawUndeadCopy => {
                if let Some(x) =
                    g.select_tutor(i, None, |e| e.f.kind == "minion" && e.tribe("undead"))
                {
                    let material = g.e[x].physical_copy();
                    g.draw_id(i, x);
                    if g.p[i].board.len() < 7 {
                        let copy = g.alloc(material.name())?;
                        g.e[copy] = material;
                        g.e[copy].copied = true;
                        g.recruit(i, i, copy, k)?;
                    }
                }
            }
            ResurrectUndead | RaiseUndead => {
                let pool: Vec<_> = g.p[i]
                    .deaths
                    .iter()
                    .filter(|f| {
                        (self == RaiseUndead || f.name != "DAL_721")
                            && f.tribes.split(',').any(|t| matches!(t, "undead" | "all"))
                    })
                    .map(|f| f.name)
                    .collect();
                if !pool.is_empty() && g.p[i].board.len() < 7 {
                    let c = pool[g.rng.below(pool.len())];
                    g.spawn_by_card(i, i, c, if self == RaiseUndead { k } else { usize::MAX })?;
                }
            }
            DormantBeast => {
                if g.living(i, id) {
                    g.e[id].dormant = INDEFINITE_DORMANCY;
                    g.e[id].extra_mut().sleep_progress = 0;
                    g.refresh_team(i);
                } else {
                    g.summon_dormant_group(i, "GVG_035", k, INDEFINITE_DORMANCY)?;
                }
            }
            Unhonored => {
                if !g.e[id].extra().honorable_death {
                    g.spawn_by_card(i, i, "AV_143", k)?;
                }
            }
            Shrink => {
                let delta = g.e[id].progress + 1;
                if delta < book().faces["SCH_621"].hp as i32 {
                    g.spawn_group(i, i, "SCH_621", k, |g, x| {
                        g.e[x].progress = delta;
                        g.buff(x, -delta, -delta);
                        Ok(())
                    })?;
                }
            }
            Outside => {
                for n in 0..g.p[i].extra().outside_minions.len() {
                    if g.p[i].board.len() >= 7 {
                        break;
                    }
                    let c = g.p[i].extra().outside_minions[n];
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            NonMechs => {
                for j in [i, 1 - i] {
                    for x in g.characters(j) {
                        if !g.e[x].tribe("mech") {
                            g.ability_damage(i, id, x, 2);
                        }
                    }
                }
            }
            Volley => g.split_damage(i, id, 4, HitTargets::Enemies)?,
            EquipBlade => {
                if g.living(i, id) {
                    let w = g.alloc("REV_316t")?;
                    g.e[w].atk = g.e[id].atk;
                    g.e[w].dur = g.e[id].hp.min(i64::from(i32::MAX)) as i32;
                    g.p[i].board.retain(|&x| x != id);
                    g.refresh_team(i);
                    let old = g.install_weapon(i, w);
                    g.retire_weapon(i, old);
                }
            }
            ReturnBlade => {
                if g.p[i].weapon == id && g.e[id].dur > 0 && g.p[i].board.len() < 7 {
                    g.p[i].weapon = 0;
                    let x = g.alloc("REV_316")?;
                    g.e[x].atk = g.e[id].atk;
                    g.e[x].hp = i64::from(g.e[id].dur);
                    g.e[x].max = g.e[x].max.max(g.e[x].hp);
                    g.summon(i, x, usize::MAX)?;
                }
            }
            CrewDraw => {
                for _ in 0..2 {
                    g.tutor_matching(i, false, |e| CREW.contains(&e.name()));
                }
            }
            Scrolls | Grubs | Rats | ScarabEgg => {
                let (token, count) = match self {
                    Scrolls => ("DAL_566t", 4),
                    Grubs => ("LOOT_153t1", 7),
                    Rats => ("SW_455t", 5),
                    _ => ("TRL_503t", 3),
                };
                // Keep the dead minion's slot, including when another minion is to its right.
                for _ in 0..count {
                    if g.p[i].board.len() == 7 {
                        break;
                    }
                    g.spawn_by_card(i, i, token, k)?;
                }
            }
            Ursatron | Redscale => {
                let tribe = if self == Ursatron { "mech" } else { "dragon" };
                g.tutor(i, Some(tribe), false);
            }
            DeadRinger => {
                g.tutor_matching(i, false, |e| {
                    e.f.kind == "minion"
                        && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                });
            }
            CursedCastaway => {
                g.tutor_matching(i, false, |e| e.f.combo);
            }
            Squidface => {
                let w = g.p[i].weapon;
                if w != 0 {
                    g.e[w].atk += 2;
                }
            }
            Fangbound => {
                let beasts: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("beast"))
                    .collect();
                if !beasts.is_empty() {
                    let x = beasts[g.rng.below(beasts.len())];
                    g.e[x].discount += 2;
                }
            }
            Showstopper => {
                for side in [i, 1 - i] {
                    super::brood::silence_side(g, side, 0);
                }
            }
            RefreshPower => g.e[g.p[i].power].used = 0,
            WeaponAttack => {
                let w = g.p[i].weapon;
                if w != 0 {
                    g.e[w].atk += 1;
                }
            }
            ShieldOthers => {
                for x in g.minions(i) {
                    if x != id {
                        g.e[x].flags |= SHIELD;
                    }
                }
            }
            DrawWeapon => {
                g.tutor_matching(i, false, |e| e.f.kind == "weapon");
            }
            DrawMurlocs(n) => {
                for _ in 0..n {
                    g.tutor(i, Some("murloc"), false);
                }
            }
            DrawDraenei => {
                g.tutor(i, Some("draenei"), false);
            }
            DrawPirate => {
                g.tutor(i, Some("pirate"), false);
            }
            DrawFel | DrawHoly => {
                let school = if self == DrawFel { "fel" } else { "holy" };
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == school);
            }
            RecruitDragon => g.pull_from_deck(i, |e| e.tribe("dragon"), 0)?,
            RecruitMinion => {
                if g.p[i].board.len() < 7 {
                    if let Some(x) = g.select_tutor(i, None, |e| e.f.kind == "minion") {
                        g.recruit(i, i, x, k)?;
                    }
                }
            }
            Missiles => {
                for _ in 0..3 {
                    g.gain(i, "EX1_277")?;
                }
            }
            HolyDiscount => {
                for &x in &g.p[i].hand {
                    if g.e[x].f.kind == "spell" && g.e[x].f.school == "holy" {
                        g.e[x].discount += 1;
                    }
                }
            }
            Chenvaala => {
                let e = &mut g.e[id];
                if e.quest_turn != g.turn {
                    e.quest_turn = g.turn;
                    e.progress = 0;
                }
                e.progress += 1;
                if e.progress == 3 {
                    e.progress = 0;
                    g.spawn_by_card(i, i, "DRG_104t2", usize::MAX)?;
                }
            }
            UpgradeEruptions => g.p[i].extra_mut().eruption_upgrades += 1,
            DarkStar => {
                let enemies = g.characters(1 - i);
                if !enemies.is_empty() {
                    let t = enemies[g.rng.below(enemies.len())];
                    let n = g.e[t].max.clamp(0, 2);
                    g.buff(t, 0, -n);
                    g.buff(id, 0, n);
                }
            }
            TeamAttack | TeamGrowth => {
                for x in g.minions(i) {
                    g.buff(x, 1, i32::from(self == TeamGrowth));
                }
            }
            EmptyCrystal => g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap),
            Supply(r) => r.resolve(g, i, id, k)?,
            Kin(r) => r.resolve(g, i, id, k)?,
            DarkCultist => {
                if let Some(x) = g.random_minion(i, id) {
                    g.buff(x, 0, 3);
                }
            }
            Upgrade(r) => r.resolve(g, i)?,
            Captive => {
                if let Some(c) = g.e[id].extra().stored {
                    g.spawn_by_card(i, i, c, k)?;
                }
            }
        }
        Ok(())
    }
}

impl Duel {
    pub(in crate::standard) fn wave_attack_listeners(&mut self, i: Seat, id: Id) {
        for (k, &x) in self.p[i].board.iter().enumerate() {
            let e = &self.e[x];
            if e.hp <= 0 || e.silent || e.dormant != 0 {
                continue;
            }
            let body = match e.name() {
                "BAR_038" if self.e[id].tribe("beast") && self.e[id].f.cost > 0 => {
                    Effect::Historical(Ability::RecruitBeast(self.e[id].f.cost - 1))
                }
                "ETC_399" if self.board_flags(i, id) & RUSH != 0 => {
                    Effect::Historical(Ability::TeamAttack)
                }
                "VAC_532" if self.neighbors(i, k).contains(&id) => Effect::RandomEnemy(1),
                "DMF_529" if self.board_flags(i, id) & RUSH != 0 => Effect::DamageHero(2),
                _ => continue,
            };
            self.reactions.push_back(Reaction::Effect(i, x, body));
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |b| passive.on(Death, b);
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "TOY_943" | "ONY_036" | "WON_061" | "AT_014" => passive,
        "MIS_706" => Card::play(Historical(Ability::Junk)).on(Death, Historical(Ability::Junk)),
        "SW_073" => Card::default().on(OpponentSpellStart, Historical(Ability::OpponentTier(0))),
        "AT_122" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.minions(i).into_iter().filter(|&x| x != id).count() >= 4 {
                g.ability_damage(i, id, t, 4);
            }
            Ok(())
        })
        .target(Target::Character),
        "AV_257" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i]
                .cast_history
                .iter()
                .filter(|&&(_, c, done)| done && book().face(c).is_ok_and(|f| f.school == "frost"))
                .count();
            for _ in 0..n.min(7) {
                g.spawn_by_card(i, i, "AV_257t", usize::MAX)?;
            }
            Ok(())
        }),
        "EX1_190" => Card::play(ReviveTurnDeaths),
        "LOOT_358" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.perform(i, x, BounceForOne, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "OG_122" => Card::play(GivePair("EX1_014t", false)),
        "TTN_835" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].locked + g.p[i].owed;
            g.perform(i, id, UnlockOverload, usize::MAX)?;
            g.draw_sequence(i, i64::from(n))
        }),
        "EX1_613" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = 2 * (g.p[i].played - 1).max(0);
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "AV_143" => death(Historical(Ability::Unhonored)),
        "BAR_324" => Card::play(Historical(Ability::Poison)).on(Death, Historical(Ability::Poison)),
        "BT_136" => death(ShuffleCopies("BT_136t", 1, false)),
        "CFM_341" => death(Historical(Ability::AttackWave)),
        "DRG_235" => death(Historical(Ability::DragonLegacy)),
        "DRG_308" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                let c = g.e[t].name();
                g.e[id].extra_mut().stored = Some(c);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny)
        .on(Death, Historical(Ability::Captive)),
        "EX1_577" => death(OpponentToken("EX1_finkle")),
        "GDB_117" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, i, CREW.into_iter().map(|c| (c, Option::None)))
        })
        .on(Death, Historical(Ability::CrewDraw)),
        c if CREW.contains(&c) => Card::script(
            |g,
             Play {
                 i, hand_neighbors, ..
             }| {
                if hand_neighbors.is_some() {
                    for (x, entry, c) in g.adjoining.drain(..) {
                        g.reactions.push_back(Reaction::Adjoining(i, x, entry, c));
                    }
                }
                Ok(())
            },
        ),
        "GVG_035" => death(Historical(Ability::DormantBeast)),
        "GVG_056" | "WON_114" => Card::play(ShuffleCopies("GVG_056t", 1, true))
            .on(Death, ShuffleCopies("GVG_056t", 1, true)),
        "GVG_056t" => Card::play(OwnHeroDamage(10)),
        "REV_510" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                g.discard_hand_card(i, x);
            }
            Ok(())
        })
        .on(Death, Draw(3)),
        "SCH_621" => death(Historical(Ability::Shrink)),
        "TTN_481" => death(Historical(Ability::Outside)),
        "ULD_177" => death(Draw(8)),
        "WC_026" => death(Equip("WC_026t")),
        "WON_136" | "CFM_902" => Card::play(JadeGolem).on(Death, JadeGolem),
        "WON_345" => death(Historical(Ability::RecruitTaunt)),
        "DAL_721" => passive.on(End, Historical(Ability::ResurrectUndead)),
        "EX1_249" => passive.on(End, OtherCharactersDamage(2)),
        "GIL_152" => Card {
            cannot_attack: true,
            ..passive.on(Damaged, RandomEnemy(3))
        },
        "KAR_044" => passive.on(End, Summon("KAR_044a")),
        "NEW1_038" => passive.on(EitherEnd, BuffSelf(1, 1)),
        "OG_318" => passive.on(Damaged, Summon("OG_318t")),
        "ONY_007" => passive.on(SpellFinish, Historical(Ability::Volley)),
        "REV_316" => passive.on(AfterAttack, Historical(Ability::EquipBlade)),
        "REV_316t" => passive.on(AfterAttack, Historical(Ability::ReturnBlade)),
        "RLK_539" => passive.on(End, DamageHero(6)),
        "SCH_614" => Card {
            spellburst: RefreshMana(100),
            ..passive
        },
        "TSC_218" => passive.on(SpellFinish, AttackLowest),
        "ULD_258" => passive.on(End, BuffTaunts),
        "VAC_450" => passive.on(FriendlyDeath, SummonTier(1, 1)),
        "DMF_230" => aura(Aura::DrainDamage),
        "GIL_650" => aura(Aura::OtherRush),
        "OG_044" => aura(Aura::ChooseBoth),
        "SCH_539" => aura(Aura::SpellPoison),
        "SW_045" => aura(Aura::TradeDiscover),
        "TOY_807" => aura(Aura::DoubleSpellBonus),
        "VAC_503" => aura(Aura::RepeatMinionDeath),
        // Costs, attack limits, hand transformations and live listeners.
        "AT_125" | "AV_345" | "BAR_038" | "BOT_103" | "BOT_434" | "CS3_019" | "DMF_529"
        | "REV_925" | "SW_115" | "TRL_252" | "TTN_071" | "WC_006" | "WON_038" => passive,
        // Starting-deck replacements and plain tokens.
        "BOT_914" | "TOY_700" | "AV_257t" | "EX1_finkle" | "KAR_044a" | "OG_318t" | "WC_026t" => {
            passive
        }
        _ => return Option::None,
    })
}
