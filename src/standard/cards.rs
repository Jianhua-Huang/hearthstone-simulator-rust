//! Static card rules. Only an explicit registration grants play or summon support.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Window {
    WeaponDestroyed,
    HeroDeclared,
    LastMana,
    Start,
    End,
    EitherEnd,
    EitherStart,
    EitherStartAndEnd,
    OpponentSpellStart,
    SpellStart,
    StealthAttack,
    SpellFinish,
    OpponentSpellFinish,
    OpponentPlayed,
    OpponentSummoned,
    NatureFinished,
    FelFinished,
    HolyFinished,
    ShadowFinished,
    OutcastPlayed,
    OneAttackPlayed,
    BattlecryCardPlayed,
    DemonSummoned,
    SpellOnMinion,
    SpellPlayed,
    ArmorGained,
    HonorableKill,
    Overkill,
    Shattered,
    OtherMinion,
    OtherSummoned,
    PiranhaSummoned,
    SummonBonus,
    PlayedSecret,
    OwnSecretPlayed,
    OwnSecretRevealed,
    Discarded,
    PirateAttack,
    OtherPlayed,
    PlayedMinion,
    CoinPlayed,
    ElementalPlay,
    MurlocPlay,
    OneCostCast,
    SurvivedDamage,
    FrostFinished,
    MurlocSummoned,
    RattleSummoned,

    PlayedRattle,
    PlayedOverload,
    PlayedRush,
    PlayedBattlecry,
    ComboCardPlayed,
    HolySpellPlayed,
    FriendlyUndeadDeath,
    FriendlyMechDeath,
    FriendlyBeastDeath,
    BeastSummoned,
    AllyAttack,
    FriendlyDeath,
    FriendlyMurlocDeath,
    AnyMinionDeath,
    RepeatMinionCommit,
    PlayedBonus,
    PlayedOneCost,
    Neutral,
    ManualPower,
    Declared,
    HeroAttacked,
    NearbyAttack,
    Damaged,
    MinionHit,
    FriendlyMinionHit,
    PirateSummoned,
    OwnHeroHit, // During the owner’s turn only.
    OwnHeroHitEitherTurn,
    AllySurvived,
    FriendlyShieldLost,
    OwnShieldLost,
    Awaken,
    EnemyDied, // During the owner’s turn only.
    EnemyDiedEitherTurn,
    HandEntry,
    ReturnedToHand,
    OwnHeal,
    BigHeroHeal,
    MinionHealed,
    AllyMinionHealed,
    TargetedByOwnSpell,
    CharacterHealed,
    Overheal,
    Death,
    AfterAttack,
    AttackedMinion,
    AfterDefending,
    MechAttack,
    ElementalSummoned,
    MechSummoned,
    FireFinished,
    OwnDraw,
    FirstSpellDamage,
    HandCast,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Condition {
    #[default]
    Always,
    FullHealth,
    DidNotAttack,
    HeldGift,
    HasAura,
    Outcast,
    PaidAtMostThree,
    Healed,
    HeroDamaged,
    HoldingBigSpell,
    HasMana,
    Combo,
    Dragon,
    Shadow,
    Mech,
    NatureHeld,
    SpellsHeld(i32),
    FiveSpells,
    Kindred,
    DrawTwoMinions,
    SpellHit,
    SpellLastTurn,
    PerNonMinionDraw,
    RevealSpellAtLeast(i32),
    SurvivesSix,
    KillWithTwo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum HandAction {
    #[default]
    None,
    Trade,
    Forge(Name),
    Prepare,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Target {
    #[default]
    None,
    SpellMinion,
    SpellLocation,
    Wisp,
    SpellCharacter,
    Character,
    ComboCharacter,
    WeaponCharacter,
    ExpensiveSpellCharacter,
    SecretCharacter,
    TwoSpellsCharacter,
    ImbuedMinion,
    AnyMinionIfAvailable,
    FriendlyIfAny,
    WoundedAllyIfAny,
    ComboFriendly,
    ComboMinion,
    DragonCharacter,
    DragonEnemy,
    DragonMinion,
    ExcavatedEnemy,
    FinaleEnemy,
    DragonSmallEnemy,
    SmallEnemy,
    AfterHeroAttack,
    WhileOverloaded,
    QuickdrawCharacter,
    FriendlyTyped,
    EnemyLegend,
    AnyTribeIfAny(Name),
    FriendlyRattleIfAny,
    AnyRattleIfAny,
    WeakIfAny,
    WoundedIfAny,
    WoundedEnemyIfAny,
    EnemyAttackBound,
    FriendlyLackey,
    TreantIfAny,
    StealthIfAny,
    LackeyCharacter,
    Hero,
    EnemyLocation,
    FourEnemies,
    FriendlyAfterPower,
    UndamagedMinion,
    EnemyTauntIfAny,
    EnemyCharacter,
    EnemySpellCharacter,
    EnemySpellMinion,
    SmallEnemySpell(i64),
    SmallSpellMinion,
    LargeSpellMinion,
    DamagedEnemy,
    DamagedMinion,
    FrozenMinion,
    LegendaryMinion,
    NonLegendaryMinion {
        friendly: bool,
    },
    FriendlyTribe(Name),
    FriendlyTribeIfAny(Name),
    EnemyTypedIfAny,
    EnemyIfAny,
    EnemyShip,
    FriendlyImp,
    HeldCharacter,
    ElementalEnemy,
    ElementalCharacter,
    OutcastMinion,
    ComboEnemyMinion,
    EnemyAfterHealthChange,
    KindredEnemy,
    QuestEnemy,
    EnemyHealthBound,
    FriendlySpellCharacter,
    LargeIfAny,
    FriendlyMech,
    CheapSpell,
    OtherHand,
    HandMinion,
    HandFel,
    HandSpell,
    FriendlyHandOrBoard,
    AfterFire,
    SmallOrSummon,
    CharacterOrSummon,
    Choose,
    ChooseUpper,
    ChooseSummon,
    ChooseBeast,
    ChooseMinion,
    FourForms,
    ChooseFriendly,
    HitOrSilence,
    ChooseSpellMinion,
    HitOrHeal,
    BuffOrSummon,
    HitOrWave,
    WaveOrSleep,
    SummonOrHeal,
    SummonOrDestroy,
    SummonOrBuff,
    DamageOrBuff,
    HealOrCharacter,
    Swarm,
    FriendlySpellMinion,
    FriendlyProtoss,
    TwoEnemies,
    TwoMinions,
    FriendlyMinion,
    Totem,
    PowerChoice,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Passing {
    Mech,
    Spirit,
    Vine,
    Crowd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Effect {
    #[default]
    None,
    Missing,
    BoardOnly,
    Historical(history::wave::Ability),
    Tower,
    Neighbors,
    RushNeighbors,
    RandomDestroy,
    TakeRandomEnemy,
    RecruitTopOrDraw,
    OpenSack,
    PortalWave(Name),
    SelfHit(i32),
    OwnHeroDamage(i32),
    AllDamage(i32),
    AllCharacterDamage(i32),
    FriendlyFirstOtherCharactersDamage(i32),
    AttackAsArmor,
    NextLocation,
    ReturnAcross(Seat, Name),
    Curator(i32),
    ShipBurst,
    Thrusters,
    Figurehead,
    Silo,
    Spire,
    SpiritEcho,
    RefundCrystal,
    ShuffleIgnite(i32),
    Fatespinner(bool, bool),
    FreezeSelf,
    SentinelBuff,
    DestroyWeaker,
    ShuffleHeld,
    CopyPlayed,
    GrowTreants,
    BuffOtherAllies(i32),
    LoseCrystal,
    GuideSpells,
    FillWithSpells,
    Hullbreaker,
    EnemyMinionWave(i32),

    DecreasingShot(i32),
    ResummonBase,
    ReturnVillain,
    Thaddius(Name),
    AllBasicTotems,
    RiseFromAshes,
    SkeletalFlayer,
    BoomBot,
    AdditionalAttackOthers,
    Slitherspear,
    DragonWave,
    ClassSpellPair(bool),
    CopyHandPair,
    SpellPowerWave,
    Obelisk,
    OtherMinionsEffect(i32),
    EnemyEffect(i32, bool),
    AllSpellDamage(i32),
    DecliningWave(i32),
    EnemySpellWave(i32),
    ControlWave,
    Pass(Passing, usize),
    PassSummon(Name),
    ShieldAlly,
    CopyEnemyDeckCard,
    DiscountHeldBeast,
    ExtraArmor,
    ShuffleDeadForOne,
    RememberFallen,
    GainSmallCopy(Name),
    ShuffleOneCostCopy(Name),
    HitPlayedMinion,
    Dreadseed,
    OthersDamage(i32),
    FriendlyFirstOthersDamage(i32),
    RandomHit(i32),
    RandomEnemy(i32),
    Dagger,
    SwapStats,
    BuffRandomHand(i32, i32),
    SummonRandom(&'static [Name]),
    Companions(companions::Mode),
    Karov,
    TutorCard(Name, i32, Name),
    ArmorDraw(i32),
    ArmorAssault,
    GainSpellAttack,
    ReleaseCost(Id, i32),
    TransformKiller,
    BuffHeldBeasts,
    Trial([Name; 2]),
    ShadowAssault,
    DiscountBeast,
    FireHand,
    TriggerRattles,
    CastDeckSpell(Option<i32>),
    EquipOrBuff,
    DamagedAllies,
    AttackLowest,
    CopyAndAttackOriginal,
    SummonGroup(&'static [Name]),
    SummonAndBuff(Name),
    EnemyDamage(i32, bool),
    SummonMany(Name, usize),
    Gain(Name),
    CopySpell(Id),
    CastAbsorbed(Id),
    HealSpellHero(i32),
    GiveSpells,
    PoolPair(Name),
    SummonDiscoveries,
    AttackAllOthers,
    ReviveVictims,
    SetMaxAttack,
    PoolEnd(Name),
    MechBudget,
    SwapEnemyHand,
    CorpsePool(i32, Name),
    DualSchool,
    FindMech,
    FindGift(Name),
    GiftPair,
    PastNature,
    TransformFive,
    EndCopy,
    Ironborn,
    Mirror,
    AttackRandom(bool),
    DistinctTribes,
    HealWounded(i32),
    DiscountAllHand,
    AddSpellPower(i32),
    DrawSecret,
    SetAttackSeven,
    BuffIdle,
    SacrificeArmor,
    TwoDreams,
    RandomAttackThree,
    DiscardOpponentSpell,
    SilenceSelf,
    HitFrozen,
    DrawIfTwoAttack,
    Blacksmith,
    WoundedAttack,
    RepeatThree,
    RepeatSchools,
    TopThree,
    Draw(u8),
    DrawMinion,
    HighestMinion,
    DrawTribes,
    DrawBoth,
    BuffHand(i32, i32),
    BuffTaunts,
    DiscountFel,
    FillLynxes,
    HandAttack,
    GiveHeroSourceAttack,
    SummonRedeemer,
    NextTemporary,
    TemporaryTwos,
    TemporaryCard(Name),
    Biome,
    SpellCurve,
    DrawSpellAtCost(i32),
    NextDemon,
    NextWeapon,
    ImproveWeapon,
    BuffBeasts,
    RecruitDemon,
    RecruitHandDemon,
    DestroyBottom(usize),
    DestroyOneEach,
    SummonIfAlive(Name),
    GivePair(Name, bool),
    OpponentToken(Name),
    ReturnCaster,
    DiscountDragons,
    BuffHeldBeast,
    DrawPerTreant,
    Priestess,
    Banshee,
    ThawMammoth,
    DiscardCaptured,
    DiscardSelected(Seat, Id, i32),
    ReleaseCaptive(Id, i32),
    DiscardEnemyHand,
    StartQuest(i32),
    LivingSpores,
    InstallDusk,
    RiftBeast,
    DrawAddedCard,
    SchoolQuest,
    MurlocCave,
    PlaceGrave,
    DevolveMissile,
    Nebula,
    RemoveEnemyTop,
    DragonBreath,
    SleepPlayed,
    BuffSelf(i32, i32),
    BuffRandomAlly,
    BuffAnother(i32),
    DamageOtherAllies,
    SuffusionGift(bool),
    BuffDraw,
    BuffDeckTop,
    Armor(i32),
    ArmorAndAttack,
    DiscardLinked,
    ReleasePrison,
    PlayPrisonDiscard,
    CopyAdjacentRattles,
    DiscountHandThree,
    BuffStealthAttacker,
    RecoverDiscards,
    RecoverBase(Id),
    SummonAcolytes,
    DiscardFrom(Id, i32),
    DrawCheaper,
    CoilSpell,
    DiscoverMana,
    SummonForHand,
    MageSpells,
    ElementalDiscount,
    HitMinions(usize, i32),
    Dredge,
    MummyAttack,
    AnnoyTrio,
    ReturnMagnets,
    Security,
    CopyHeldRattle,
    ArchmageFireball,
    HatchThief,
    Secret(super::Secret),
    DiscountOpposingCopies,
    HistoricalRattles(usize),
    SplitEnemy(i32),
    SoldierGift,
    SacrificeRight,
    DiscountShadow,
    DrawIfManaLeft,
    BuffOtherDamaged,
    HealAllies(i32),
    TeamHealth,
    TeamAttack(i64),
    RepeatFlurry(u8, u8),
    ShuffleToOpponent,
    TinyFromHand,
    ReturnSpells,
    RecoverSpells,
    Orchestra,
    CombineMechs,
    CopyDualSpell,
    CopyFrostSpells,
    MageArcanePair,
    DiscountLargestShadow,
    RandomStartSpell,
    WindThisTurn,
    ManaAddict,
    UnspentBuff,
    NagaSwitch(bool),
    ImpMaster,
    MirrorStrike(Id, i32, i32),
    BloodBoil(Id, i32),
    Aegwynn,
    RatSleep,
    Seed,
    ReviveFlower,
    EvolveAttacker(i32),
    StarCollision,
    TreasureFire,
    ShufflePrimes,
    PrimeDraw,
    PrimeMurloc,
    TideBlade,
    StitchSummon(Name, Option<Name>, Option<Name>),
    FirePortal,
    OpenLens,
    AbsorbSpell(Id),
    IntoSand,
    RaiseSpellKills(Id),
    GrowingFrog,
    WishLegend,
    BeastByAttack,
    LureEnemy,
    GrowStalks,
    StalkShot,
    FeedOnDeath,
    RegrowHeads,
    SpitOut(Name),
    DigestParent,
    CrewMember(Name),
    MillOne,
    SwapDancer,
    SwapHeld(Id),
    RecallDiscard,
    RestoreWeapon(Id),
    SummonDiscard(Id),
    PowerArmor,
    Sludge,
    Excavate,
    DiscountAndRepeat,
    AdvanceWildseeds,
    BoarSword,
    ShatterCrystals,
    SunkenSentry,
    UndeadHandBuff,
    CopyEqualAttack,
    FanSpirit(i64),
    Reflexes(bool),
    HoundTheft,
    Cactus,
    DrawOriginal(Id, i32),
    SilenceAndDestroy,
    TinyOpponent,
    RebornOpponent,
    AttackPlayed(i32),
    StoneSummon,
    FillSpellTier,
    ArmorFromSpellCost,
    StatsFromSpellCost,
    HitHeroFromSpellCost,
    FrogTutor,
    TutorSpellCost(i32),
    OgreGrant,
    JadeDisplay,
    GrowingCopy(bool),
    SummonOnes,
    Grant(i32),
    DoubleHealth,
    DoubleStats,
    FelForHealth,
    DoubleAttack,
    Survivor,
    SetEnemiesOne,
    BreakWeapon,
    EmptyCrystals,
    TaxSpell,
    DiscountSpell,
    Summon(Name),
    SummonAtSource(Name),
    SummonAtPosition(Name, usize),
    Coghammer,
    Frontier(frontier::Action),
    FromPool(Name),
    GainRandom(Name),
    GainLeyline,
    ExcessDamage(i32),
    SummonTier(i32, usize),
    SummonCarrierTier,
    SummonEnemyOne,

    ReturnDiscounted,
    ReturnEnemy,
    SparkReward,
    DrawAddedSpell,
    ShadowFatigue,
    RandomEnd,
    RecruitBonus(i64, i64),
    DiscountHandMinion(i32),
    DemonHandBuff,
    GainOtherClass,
    GainForeign,
    GainOpponentClass,
    ImmunityUntilStart,
    EnhanceStoredSpells,
    GainAttackTwo,
    CastThreeCost,
    GrowOrWake,
    CorpseCopy,
    Dinolocs,
    RecruitMurlocs,
    OtherCharactersDamage(i32),
    Imbue,
    WispArmor,
    Tentacles,
    SplitEnemyMinions(i32),
    DiscountedFire,
    DiscoverRepeatSpell,
    Beetles,
    Reform,
    Discover(Name),
    ClassDiscover(Name),
    DragonsForDeaths,
    AttackWithBeasts,
    CannonShots,
    TopSpellForOpponent,
    GainDiscounted(Name, i32),
    NoNeutralSentry,
    NoNeutralBruiser,
    NoNeutralDeath(Name),
    HealthPerHand,
    GrowPerWounded,
    ProtectSmall,
    CopyCheapestBeast,
    DiscardTwice,
    NextDemonFree,
    FillOpponent,

    CoinForActive,
    ExcessAttack,
    UnlockOverload,
    DamageGrowth,
    DeathDamage(i32),
    CoinsForOpponent,
    TakeNewHandCards,
    CastMageSecret,
    DrawPlayed,
    DrawSpell,
    CopySelf,
    TankCopies,
    HeroAttack(i64),
    DamageEndpoints(i32),
    RushOthers,
    Kodo(bool),
    FelBurst,
    NagaAtOne,
    RefreshAttack,
    NextPowerFree,
    MinionsFive,
    DrawToThree,
    RefreshMana(i32),
    TransformSeven,
    AbsorbDemon,
    RandomDamageBatch(usize, i32),
    FollowGhost,
    FollowFuse,
    FollowEvidence,
    FollowFootsteps,
    HealHero(i32),
    HealTeam,
    HealHeroes(i32),
    HealOpponent(i32),
    BothHeroesDamage(i32),
    TotemAttack,
    EmptyHandShot,
    JadeGolem,
    CommunionMana,
    ShieldHero,
    ShieldOrBuffAllies(i32),
    DamageHero(i32),
    Escape,
    DiscardHighest,
    DiscardRandom,
    Lakkari,
    FillBoard(Name),
    DiscardLowest,
    DrawAttack,
    DrawSpender,
    CorpseReborn,
    GrantKiss,
    CorpseFootman,
    GiveAttack,
    SplitAttack,
    DiscardTop(usize),
    DiscountRightmost(i32),
    BuffStoredBoth(i32),
    DiscountOpposingMinion(i32),
    DrawDragons,
    RestoreAndSpill(i32),
    Larvae(usize, bool),
    HeraldDeath,
    SummonOwnTurn(Name),
    ShuffleCopies(Name, usize, bool),
    RandomHealth(i32),
    LureAttackers,
    AttackTwo,
    RecastHoly,
    PhoenixReturn,
    DelayedHorse,
    RestoreSecret(Name),
    PackAttack,
    ReturnForHealth,
    GainRattle,
    FindOldGod,
    RandomBonus,
    Tindral,
    HatchWhelp,
    HatchGrown(i32),
    SummonStoredCopy(usize),
    HatchStored(usize),
    Flutterwing,
    BuffOtherAttack,
    GrantRush,
    Wake,
    OpponentDraw(u8),
    ShuffleSelf,
    HideAndGrow,
    DestroyEnemyTop(usize),
    RecruitHand,
    RecruitStrong,
    RecruitBeast,
    RecruitDemonReturn,
    DiscountIfNoMinions,

    BottomCopies(Name, usize),
    HealthToArmor,
    BuffRandomAttack,
    LimbBuff,
    BuffPaladins,
    FireCannons,
    Lash,
    Ammunition,
    SplitDamage,
    DestroyAll,
    RecruitBottomDemons,
    Reborn,
    BuffOthers,
    PullOpponent,
    CastStored,
    CastNamed(Name),
    ShuffleAtTwo(Name),
    BarrageAgain,
    CastOtherSpell,
    StealHealth,
    SpellBuff,
    SummonPair(Name),
    NextMana,
    DrawDiscount(i32),
    Countdown(i32),
    CastAuraSpell,
    TowerCast,
    PyroLoop,
    ConvertArmor,
    GnomishHeal,
    MekkatorqueBuff,
    NextPortal(Name),
    ReturnBroxigar,
    OfferBoon,
    BoonSummon,
    DrawPortal,
    DrawRafaam,
    DrawSpells(u8),
    Fighter(Name),
    DrawLegendaries,
    ShuffleHammer,
    ReturnHammer(Id),
    BuffDeckSister,
    Famine(u8),
    Dominance,
    GainAtOne(Name),
    ReturnConsumed(Seat, Id),
    StormSummon(i32),
    ReleaseJar,
    InstallAura(Ongoing, i32),
    HolySoldier(i32),
    HeroReward,
    Broodlings,
    TemporaryMana,
    RecruitCheap,
    BuffAllied(i32),
    BuffAnotherDragon,
    LoseHead(i32),
    Equip(Name),
    BottomCopy,
    BuffStored(i32),
    RevivePair(bool),
    ReviveTier(i32),
    HighestUndead,
    ConsumeDeckMinion,
    ReviveWithoutTaunt,
    SummonWithoutTaunt(Name),
    RecruitMechRattle,
    DrawDiscountMinion(i32),
    BounceForOne,
    Samuro,
    CopyFreeSpell(Id),
    FailedStudent,
    FreeMinionCopy,
    MawAndPawCorpses,
    MawAndPawHealth,
    EatEnemyDeckMinion,
    ReviveTurnDeaths,
    DragonBlast,
    Skill,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) enum AttackBonus {
    #[default]
    None,
    Damaged(i32),
    EnemyTurn(i32),
    Armed(i32),
    LargeDeck(i32),
    FriendlyMech,
    OtherMurlocs,
    DrawsThisTurn,
    WithLocation,
    EnemySixCards,
    Uninjured(i32),
    FriendlyImps,
    HeroAttack,
    Overloaded,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) enum Aura {
    FreeFirstSpell,
    ProtectWeapon,
    PiercingSight,
    ImmuneWeapon,
    CheapWeapons,
    PowerTwice,
    PowerUnlimited,
    PowerOff,
    PowerDiscount,
    PowerFreeze,
    PowerNeighbors,
    PowerKill,
    PowerDamage(i32),
    ForgeCopy,
    BeastTrainer,
    RattleReborn,
    Rancher,
    MegaWind,
    AdjacentWind,
    PowerOne,
    SummoningPortal,
    GuardAdjacent,
    Enchanter,
    Bounty,
    AdjacentSpells,
    DoubleSecret,
    BlockSecrets,
    FirstSecretOne,
    FreeSecrets,
    RetainRewind,
    #[default]
    None,
    BoardEdges,
    Poisonous,
    IgnoreTaunt,
    ExtraShieldHits,
    ElementalDamage,
    BeastDamage,
    HeroAttack,
    HeroLifesteal,
    AdjacentAttack,
    TribalAttack(Name),
    TeamStats,
    PirateStats,
    HeroImmune,
    HeroElusive,
    HeroImmuneOwnTurn,
    SuppressDraw,
    EnemySpellTax,
    RepeatOneCost,
    RepeatCheap,
    SpellTax,
    DoubleUndamagedEnemy,
    CheapPower,
    FreePower,
    RecruitTraining,
    Flametongue,
    FirstDragon,
    CopyOpponentDraw,
    GainDeathAttack,
    DiscountDiscovery,
    RepeatEffects,
    ChooseBoth,
    RepeatBattlecry,
    RepeatMinionDeath,
    StopRattles,
    RepeatPower,
    AimedShot,
    RepeatEnd,
    MinimumTwo,
    BattlecryTax,
    MinionTax(i32),
    GlobalMinionTax,
    RushImmunity,
    DamageArmor,
    LimitHeroHit,
    FragileOnOne,
    CopyIntoDeck,
    TemporaryDraw,
    DrawLegend,
    CopyForeign,
    MurlocRefill,
    HeroWindAttack,
    TeamSpirit,
    TauntAttack,
    BeastCharge,
    BeastRush,
    PirateCharge,
    ProtectOtherAttackers,
    OverloadedAttack,
    DoubleHealing,
    InvertHealing,
    PreventHealing,
    HeroShieldAfterDamage,
    NatureSpellDamage,
    EchoMinions,
    Harvest,
    ThirdMinionFree,
    FireAndNature,
    MisguidedMinions,
    RepeatAllDeath,
    PowerDrawFree,
    SpellDrain,
    FelDiscountDrain,
    CopyReborn,
    CopyDiscovery,
    RepeatArcane,
    FirstFree,
    MurlocsOne,
    CheaperRattles,
    Experimenter,
    CurseDrain,
    MinionsOne,
    Murmur,
    Acidmaw,
    CopyShuffled,
    Wyverns,
    DrawMinionCopy,
    ThirdSpellOne,
    OutsideDiscount,
    DrawMiniBoard,
    DrawMiniHand,
    FirstDrawHealth,
    ShareHandSpell,
    FreezeProtection,
    DemonStats,
    DoubleMinionSpellDamage,
    DoubleSpellBonus,
    SpellPoison,
    OtherRush,
    HideOthers,
    DemonDiscount,
    InfuseDeck,
    ForeignDiscount,
    Pelagos,
    DrainDamage,
    TradeDiscover,
    DoubleCorpses,
    CorpseFlower,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) enum Contact {
    #[default]
    None,
    Others,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Card {
    pub aura: Aura,
    pub corpse_price: i32,
    pub spellburst: Effect,
    pub keep_spellburst_on: Option<Name>,
    pub copy_drawn_minions: bool,

    pub combo_repeats_play: bool,
    pub costs_less_per_death: bool,
    pub enemy_taunt: bool,
    pub double_summons: bool,
    pub repeat_foreign_spells: bool,
    pub random_targets: bool,
    pub turn_limit_ms: i32,
    pub disguised: bool,
    pub family: Option<&'static shatter::Family>,
    pub play: Effect,
    pub condition: Condition,
    pub script: Option<fn(&mut Duel, Play) -> Checked>,
    pub rewind_retries: u8,
    pub murloc_aura: bool,
    pub friendly_attack: i32,
    pub limbs: &'static [(usize, Name)],
    pub attack_healed_enemy: bool,
    pub follow_hero: bool,
    pub share_health: bool,
    pub cannot_attack: bool,
    pub grow_on_fire: bool,
    pub dormant_turns: i32,
    pub held_mana: i32,
    pub hero_wind: bool,
    pub attack_bonus: AttackBonus,
    pub declaration_damage: i32,
    pub inherits_deaths: bool,
    pub devourer: bool,
    pub on_minion_attack: Contact,
    pub target: Target,
    pub hand: HandAction,
    pub needs_area: bool,
    pub manual_locked: bool,
    pub mirror_to_hero: bool,
    pub before: Effect,
    pub trigger: Option<(Window, Effect)>,
}
#[derive(Clone, Copy)]
pub(super) struct Play {
    pub i: Seat,
    pub id: Id,
    pub t: Id,
    pub arg: i32,
    pub pos: usize,
    pub first: bool,
    pub both: bool,
    pub hand_neighbors: Option<[Id; 2]>,
    pub repeat_cry: bool,
    pub submitted_temporary: bool,
    pub rewind_attempt: bool,
    pub retained_retries: u8,
}
impl Card {
    pub fn script(script: fn(&mut Duel, Play) -> Checked) -> Self {
        Self {
            script: Some(script),
            ..Self::default()
        }
    }
    pub fn rewind(self) -> Self {
        Self {
            rewind_retries: 1,
            ..self
        }
    }
    pub fn play(effect: Effect) -> Self {
        Self {
            play: effect,
            ..Self::default()
        }
    }
    pub fn when(self, condition: Condition) -> Self {
        Self { condition, ..self }
    }
    pub fn target(self, target: Target) -> Self {
        Self { target, ..self }
    }
    pub fn hand(self, hand: HandAction) -> Self {
        Self { hand, ..self }
    }
    pub fn on(self, when: Window, effect: Effect) -> Self {
        Self {
            trigger: Some((when, effect)),
            ..self
        }
    }
    pub fn playable(self) -> bool {
        !matches!(self.play, Effect::Missing | Effect::BoardOnly)
    }
}

pub(super) fn definition(name: Name) -> Card {
    use Effect::*;
    use Window::*;
    if let Some(card) = fabled::definition(name)
        .or_else(|| split_choice::definition(name))
        .or_else(|| aya::definition(name))
        .or_else(|| golems::definition(name))
        .or_else(|| ignis::definition(name))
        .or_else(|| powers::definition(name))
        .or_else(|| mechs::definition(name))
        .or_else(|| past_mage::definition(name))
        .or_else(|| mage_chains::definition(name))
        .or_else(|| mage_offers::definition(name))
        .or_else(|| champions::definition(name))
        .or_else(|| frontier::definition(name))
        .or_else(|| excavation::definition(name))
        .or_else(|| titans::definition(name))
        .or_else(|| protoss::definition(name))
    {
        return card;
    }
    if let Some(card) = quests::definition(name).or_else(|| carved::historic(name)) {
        return card;
    }
    let passive = Card::default();
    let aura = |aura| Card { aura, ..passive };
    match name {
        "TIME_861" => Card::script(carved::issue_spells),
        "GDB_100t2" | "GDB_100t4" | "GDB_100t5" | "GDB_100t6" | "GDB_100t7" | "GDB_100t8"
        | "GDB_100t9" | "SC_999t" => Card::default(),
        "JAIL_500" => Card::script(replay::slice),
        "BE_017" => Card::default(),
        "BE_009" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].yogg_used {
                g.p[i].yogg_used = true;
                g.request_control = Some((i, id, g.turn));
            }
            Ok(())
        }),
        "BE_784" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].minion_mana >= 30 && g.living(i, id) {
                g.e[id].extra_mut().immune_until_owner = Some((i, g.p[i].turns_started + 1));
            }
            Ok(())
        }),

        "CATA_553" | "CATA_553t" => Card::script(|g, Play { i, .. }| {
            g.p[i].dragon_rush = true;
            Ok(())
        }),
        "JAIL_313" => Card::script(|g, Play { i, id, .. }| {
            // Freeze both the payable quote and the stored price. External
            // modifiers determine the tier but must not be applied twice.
            let mut numbers = Vec::new();
            let options = g.p[i]
                .hand
                .iter()
                .map(|&x| {
                    let e = &g.e[x];
                    numbers.push((e.residence, g.cost(i, x), e.local_cost()));
                    (e.name(), x)
                })
                .collect();
            g.offer_for(i, Choice::Alchemist(numbers), id, options);
            Ok(())
        }),
        "CATA_481" => Card::script(|g, Play { i, id, .. }| {
            if !g.living(i, id) {
                return Ok(());
            }
            let owner = 1 - i;
            for _ in 0..2 {
                let n = g.p[owner].hand.len();
                if n == 0 {
                    break;
                }
                let x = g.p[owner].hand.remove(g.rng.below(n));
                g.retire_hand_entry(owner, x);
                g.e[x].known = false;
                g.consumed.push((id, owner, x));
                g.e[id]
                    .extra_mut()
                    .granted_rattles
                    .push(ReturnConsumed(owner, x));
            }
            g.e[id].dormant = 2;
            g.refresh_team(i);
            Ok(())
        })
        .on(Death, None),
        "MEND_804" | "GVG_060" => Card::script(|g, Play { i, id, .. }| {
            let recruits: Vec<_> = g
                .minions(i)
                .into_iter()
                .filter(|&x| g.e[x].recruit_body())
                .map(|x| (x, g.attack(i, x), g.e[x].hp))
                .collect();
            for (x, attack, health) in recruits {
                if g.rule_name(id) == "GVG_060" {
                    g.buff(x, 2, 2);
                } else {
                    g.buff(x, attack, health);
                    g.e[x].flags |= TAUNT;
                }
            }
            Ok(())
        }),
        "JAIL_122" => Card::script(|g, Play { i, id, .. }| {
            g.order += 1;
            g.p[i].extra_mut().manastorm.push((g.order, id));
            Ok(())
        }),
        "BE_557" => Card::script(|g, Play { i, id, .. }| {
            g.gain_armor(i, 20);
            g.order += 1;
            let p = &mut g.p[i];
            let due = p.turns_started + 2;
            p.extra_mut().armor_deadlines.push((due, g.order, id));
            Ok(())
        }),
        "FIR_928" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                if g.e[x].f.kind == "minion" {
                    let p = &mut g.p[i];
                    let due = p.turns_started + 2;
                    p.extra_mut()
                        .hand_deadlines
                        .push((due, x, g.e[x].residence, g.e[x].name()));
                    g.buff(x, 3, 3);
                }
            }
            Ok(())
        }),
        "TIME_EVENT_998" => Card::script(|g, Play { i, id, .. }| {
            let mut held = Vec::new();
            for x in std::mem::take(&mut g.p[i].hand) {
                if g.e[x].f.kind == "minion" {
                    g.retire_hand_entry(i, x);
                    g.e[x].known = false;
                    held.push(x);
                } else {
                    g.p[i].hand.push(x);
                }
            }
            g.future_hands.push((g.turn + 2, i, id, held));
            Ok(())
        }),
        "TIME_704" => Card::script(carved::teach),
        "TIME_704t" | "MEND_046t" => Card::script(carved::cast),
        "MEND_046" => Card::script(carved::trees),
        "JAIL_719" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            if p.deck.len() > 1 {
                let keep = p.deck.remove(g.rng.below(p.deck.len()));
                for x in std::mem::take(&mut p.deck) {
                    g.e[x].known = false;
                    p.extra_mut().void_cards.push(x);
                }
                p.deck.push(keep);
            }
            g.order += 1;
            p.extra_mut().void_orders.push(g.order);
            Ok(())
        }),
        "MEND_302" => Card::script(|g, Play { i, id, .. }| {
            g.split_damage(i, id, 3, reactions::HitTargets::Elephant(false))
        }),
        "TIME_442" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(1 - i, t) && g.e[t].dormant == 0 {
                g.order += 1;
                let captive = g.order;
                g.e[t].captivity = captive;
                g.e[t].dormant = 10_000;
                if g.living(i, id) && !g.e[id].silent {
                    g.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(ReleaseCaptive(t, captive));
                }
                g.refresh_team(1 - i);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny)
        .on(Death, None),
        "JAIL_397" | "TIME_852" | "TIME_852t1" => passive,
        "TIME_852t3" => Card::script(|g, Play { i, id, .. }| {
            for &c in &g.p[i].dragon_deaths {
                g.reactions.push_back(Reaction::Effect(i, id, Summon(c)));
            }
            Ok(())
        }),
        "END_036" => Card {
            aura: Aura::RetainRewind,
            ..Card::script(|g, Play { i, id, .. }| g.discover(i, id, "morchie"))
        },
        "TIME_034" => Card::script(weapons::announce).rewind(),
        "CATA_EVENT_110" | "CATA_EVENT_110t6t" => passive,
        "CATA_EVENT_110t2" => Card::script(essences::cast).target(Target::EnemySpellCharacter),
        c if essences::NAMES.contains(&c) => Card::script(essences::cast),
        "UNG_829t3" | "BE_873t" | "DRG_225t" | "BOT_537t" => passive,
        "EDR_271" => passive.on(NatureFinished, Summon("EDR_271t")),
        "EDR_271t" => passive.on(Death, GainRandom("nature")),
        "EDR_845" | "EDR_847pt2" => passive,
        "CORE_RLK_706" => Card::script(|g, Play { i, .. }| {
            g.order += 1;
            g.p[i].mograine.push(g.order);
            Ok(())
        }),
        "BE_873" => Card::play(Countdown(1)).on(Start, SummonMany("BE_873t", 3)),
        "TLC_622t" => passive.on(Damaged, BuffSelf(1, 0)),
        "CORE_EX1_323" | "EX1_323" => Card::play(Equip("EX1_323w")),
        "EX1_323w" | "EX1_tk34" => passive,
        "EX1_tk33" => Card {
            needs_area: true,
            // Hero powers are not card summons for summon multipliers.
            ..Card::script(|g, Play { i, .. }| {
                g.spawn(i, "EX1_tk34", usize::MAX)?;
                Ok(())
            })
        },
        "CATA_470" => Card::script(craft::begin),

        "AT_037t" | "EX1_160t" | "TLC_519t" => passive,
        "TLC_467" => passive.on(Death, FelForHealth),
        "TLC_465" => passive.on(Death, Pass(Passing::Vine, 1)),
        "TLC_836" => aura(Aura::RepeatOneCost).on(PlayedOneCost, DoubleStats),
        "CATA_786" => passive.on(SpellPlayed, CastOtherSpell),
        "BE_600" => passive.on(ArmorGained, Draw(1)),
        "DINO_400" => passive.on(ArmorGained, ArmorAssault),
        "EDR_254" => passive.on(SpellPlayed, GainSpellAttack),
        "TIME_101" => passive.on(Shattered, EnemyDamage(2, false)),
        "TIME_434" => passive.on(Death, ShadowAssault),
        "TIME_434t" => passive,
        "JAIL_470" => Card::script(|g, Play { i, id, .. }| {
            g.split_hits(i, id, 1 + i32::from(g.e[id].completions))
        }),
        "TIME_008" => Card::script(|g, Play { i, id, .. }| {
            for owner in [i, 1 - i] {
                g.reactions
                    .push_back(Reaction::Effect(owner, id, DiscardRandom));
            }
            Ok(())
        })
        .rewind(),
        "LOOT_118" => Card::script(|g, Play { i, .. }| {
            let weapons: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "weapon")
                .collect();
            if !weapons.is_empty() {
                let x = weapons[g.rng.below(weapons.len())];
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "CORE_ULD_280" => passive.on(Death, ReturnEnemy),
        "CATA_550" => passive,
        "CATA_550t" | "CATA_550t2" | "CATA_550t3" | "CATA_550t4" | "CATA_550t5" | "CATA_550t6" => {
            passive.on(Death, LimbBuff)
        }
        "FIR_919" => passive.on(Death, PhoenixReturn),
        "BE_703" => passive.on(Death, FindOldGod),
        "FIR_924" => Card::play(GiftPair),
        "JAIL_EVENT_100" => Card::script(watfin::discover),
        "EDR_856" => Card::script(|g, Play { i, id, .. }| g.deck_gift(i, id)),
        "CATA_699" => Card::script(|g, Play { i, id, .. }| {
            g.theft_offer(i, id, g.e[id].order, 3);
            Ok(())
        }),
        "DINO_409" | "BE_850" => passive,
        "END_015" => Card::play(GainRattle)
            .when(Condition::Kindred)
            .on(Death, GainRattle),
        "TLC_430" => passive.on(End, RecastHoly),
        "BRM_025" | "ICC_700" | "ICC_820" | "ICC_913" | "ULD_275" | "JAM_007" | "DEEP_006"
        | "BOT_066t" => passive,
        "BOT_066" => passive.on(Death, SummonAtSource("BOT_066t")),
        "TRL_526" => Card::play(OthersDamage(1)),
        "DRG_211" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 2);
            Ok(())
        }),
        "SCH_711" => passive.on(Death, FromPool("cycle7")),
        "TTN_924" => aura(Aura::MinimumTwo),
        "ULD_185" => Card {
            attack_bonus: AttackBonus::Damaged(2),
            ..passive
        },
        "JAM_021" => Card::play(Grant(POISON)).when(Condition::Combo),
        "RLK_538" => Card {
            inherits_deaths: true,
            ..passive
        },
        "BE_731" => Card::play(CopyAdjacentRattles),
        "CATA_897" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                if g.p[i].board.contains(&id) && g.e[id].f.name == "CATA_897" && !g.e[id].silent {
                    g.e[id].extra_mut().discarded_cards.push(t);
                }
                g.discard_hand_card(i, t);
            }
            Ok(())
        })
        .target(Target::OtherHand)
        .on(Death, RecoverDiscards),
        "EDR_491" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.e[id]
                    .extra_mut()
                    .granted_rattles
                    .extend_from_slice(&g.p[i].deathrattles_this_turn);
            }
            Ok(())
        }),
        "CORE_ETC_523" => passive,
        "BE_855" => Card::play(GiveHeroSourceAttack),
        "CORE_BAR_878" => passive.on(HolySpellPlayed, Summon("BAR_878t")),
        "BAR_878t" | "CATA_478t" => passive,
        "DRG_256" | "CORE_DRG_256" => passive.on(ManualPower, RandomEnemy(5)),
        "CORE_RLK_121" => passive.on(FriendlyUndeadDeath, Draw(1)),
        "CATA_133" => passive.on(End, BuffOthers),
        "CATA_478" => passive.on(End, SummonRedeemer),
        "END_021" => Card::play(HandAttack),
        "JAIL_850" => passive.on(PlayedBonus, SleepPlayed),
        "CATA_464" => passive.on(Death, DragonBreath),
        "CATA_464t" => Card::script(|g, Play { i, id, t, .. }| {
            let base = g.e[id].spell_base_value.ok_or(5)?;
            g.ability_damage(i, id, t, g.spell(i, base));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "BE_723" => passive.on(ComboCardPlayed, RandomEnemy(3)),
        "CORE_DMF_511" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::Combo);
            Ok(())
        }),
        "TIME_021" => Card::play(ImmunityUntilStart).when(Condition::Outcast),
        "BE_264" => Card::play(GainRandom("outcast_original"))
            .when(Condition::Outcast)
            .on(Death, GainRandom("outcast_original")),
        "TLC_450" => Card::play(NextTemporary),
        "TLC_241" | "CS2_091" => passive,
        "FIR_952" => Card {
            before: ClassDiscover("TLC_900."),
            ..Card::play(DiscountFel)
        },
        "TLC_428" => Card::script(|g, Play { i, id, .. }| {
            let shield = g.qualifies_kindred(i, id);
            g.add_price(i, Price::NextMurloc { shield });
            Ok(())
        }),
        "END_013" => Card::play(FindGift("biome")),
        "TLC_469" => passive.on(Death, TemporaryTwos),
        "EDR_841" => Card::play(Dreadseed).on(Death, Dreadseed),

        "BAR_551" => Card::play(SpellCurve),
        "TLC_250" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].hero_healing_blocked = true;
            Ok(())
        }),
        "CORE_BOT_576" | "BOT_576" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 4, 0);
            }
            Ok(())
        })
        .when(Condition::Combo)
        .target(Target::ComboFriendly),
        "EDR_457" => Card::play(Equip("EDR_457t")).when(Condition::Dragon),
        "EDR_457t" => passive,
        "JAIL_035" => Card::play(NoNeutralSentry),
        "JAIL_328" => passive.on(Death, NoNeutralBruiser),
        "EDR_540" => passive.on(RepeatMinionCommit, Draw(1)),
        "CATA_721" | "BE_566" => Card::script(|g, Play { i, id, t, .. }| {
            let draw = g.rule_name(id) == "CATA_721";
            if t != 0 && g.p[i].hand.contains(&t) {
                let moved = g.shuffle_hand_card(i, i, t, !draw);
                if moved && !draw {
                    g.e[t].discount += 1;
                }
            }
            if draw {
                g.draw(i);
            }
            Ok(())
        })
        .target(Target::OtherHand),
        "CORE_CS2_188" | "CS2_188" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_bonus += 2;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "CORE_DRG_024" => Card::play(GainRandom("tribal_CORE_DRG_024")),
        "DRG_024" => Card::play(GainRandom("tribal_DRG_024")),
        "CORE_UNG_912" => Card::script(|g, Play { i, id, .. }| {
            let pool = if g.e[id].f.parts.is_some() {
                "assembled_CORE_UNG_912"
            } else {
                "tribal_CORE_UNG_912"
            };
            g.perform(i, id, GainRandom(pool), usize::MAX)
        }),
        "UNG_912" => Card::play(GainRandom("tribal_UNG_912")),
        "CORE_KAR_069" | "KAR_069" => Card::script(|g, Play { i, id, .. }| {
            let c = g.pick(
                &format!("foreign_{}{}", g.rule_name(id), g.role(i) + 1),
                1,
                true,
            )?[0];
            g.gain(i, c)?;
            Ok(())
        }),
        "DINO_412" => passive.on(End, GainRandom("dual_tribe")),
        "DINO_434" => Card::play(GainRandom("DINO_434.bc")).on(Death, GainRandom("DINO_434.dr")),
        "EDR_456" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
            {
                g.discover_gift(i, id, &format!("gift_dragon{}", g.role(i) + 1))?;
            }
            Ok(())
        }),
        "JAIL_460" => passive.on(Death, GainRandom("JAIL_460.dr")),
        // This deathrattle only unlocks a social emote in the client.
        "JAIL_703" => passive.on(Death, Effect::None),
        "CATA_210" => passive.on(Death, HatchWhelp),
        "CATA_210t" | "TIME_876" => passive,
        "MEND_040" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..passive
        },
        "TIME_058" => passive.on(Death, Flutterwing),
        "TLC_514" => Card::script(|g, Play { i, id, .. }| {
            let offers = g.pick(&format!("vendor{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::Vendor, id, offers);
            Ok(())
        }),
        "TIME_048" => Card::script(|g, Play { i, id, .. }| {
            g.buff(id, 0, g.p[i].turns_started);
            Ok(())
        }),
        "TIME_047" | "END_031" | "JAIL_453" => passive,
        "TLC_107" => Card {
            declaration_damage: 3,
            ..Card::play(Grant(RUSH)).when(Condition::Kindred)
        },
        "TIME_614" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].hero_changed_turn == g.turn {
                g.ability_damage(i, id, t, 6);
            }
            Ok(())
        })
        .target(Target::EnemyAfterHealthChange),
        "CORE_OG_149" => Card::play(OthersDamage(1)),
        "CORE_RLK_083" => passive.on(SpellPlayed, RandomDamageBatch(2, 1)),
        "CORE_EX1_100" => aura(Aura::ShareHandSpell),
        "JAIL_802" => passive.on(PlayedBattlecry, BuffSelf(1, 1)),
        "BE_541" => passive.on(Death, CopyHeldRattle),
        "JAIL_974" => passive.on(Death, ArchmageFireball),
        "TLC_521" => Card::script(|g, Play { i, id, .. }| {
            let deck = g.p[1 - i].deck.clone();
            if !deck.is_empty() {
                let picks = g.sample(&deck, 3);
                let options = picks.into_iter().map(|x| (g.e[x].name(), x)).collect();
                g.offer_for(i, Choice::DeckTop(1 - i), id, options);
            }
            Ok(())
        }),
        "BE_572" => Card::play(Armor(3)).on(Death, Armor(3)),
        "BE_152" => passive.on(End, Gain("BE_152t")),
        "BE_993" => passive.on(Death, DiscountShadow),
        "TLC_623" => passive.on(End, BuffOtherDamaged),
        "CORE_ULD_133" => passive.on(End, DrawIfManaLeft),
        "CATA_780" => Card::script(|g, Play { i, id, .. }| g.herald(i, id)),
        "CATA_725" => Card::script(|g, Play { i, id, .. }| g.herald(i, id)).on(Death, HealHero(3)),
        "CATA_725t" | "CATA_726t" | "CATA_726t1" => passive.on(End, SacrificeRight),
        "CATA_726" | "JAIL_330" | "JAIL_384" | "TIME_022" => passive,
        "EDR_851t" | "CORE_CS2_231" => passive,
        "TLC_480" => passive.on(End, SetEnemiesOne),
        "FIR_958" => passive.on(Death, Tindral),
        // Original cards exclude themselves. Assembled cards keep the donor pools in assembly.rs.
        "CATA_556" => Card::play(GainRandom("whelp_original")),
        "EDR_462" => passive.on(End, GainRandom("drake_original")),
        "CORE_GVG_114" => passive.on(Death, FromPool("sneed_original")),
        "EDR_781" => passive.on(ReturnedToHand, SummonTier(2, 2)),
        "CATA_473" => passive.on(End, ShieldOrBuffAllies(3)),
        "CORE_REV_308" => Card::play(PoolEnd("maze_original")),
        "CORE_LOE_039" => Card::script(|g, Play { i, id, .. }| {
            let pool = if g.e[id].f.parts.is_some() {
                "discover_mech"
            } else {
                "gorilla_original"
            };
            g.perform(i, id, ClassDiscover(pool), usize::MAX)
        })
        .when(Condition::Mech),
        "CORE_KAR_062" => Card::play(ClassDiscover("historian")).when(Condition::Dragon),
        "DRG_254" => Card::play(ClassDiscover("gift_dragon")),
        "WON_317" | "OG_330" => passive.on(Death, GainOpponentClass),
        "TTN_907" => passive.on(End, Draw(2)).when(Condition::DidNotAttack),
        "CORE_EX1_509" | "EX1_509" => passive.on(MurlocSummoned, BuffSelf(1, 0)),
        "CORE_WC_042" | "WC_042" => passive.on(ElementalPlay, BuffSelf(1, 0)),
        "CATA_130" => passive.on(LastMana, BuffSelf(1, 1)),
        "BE_720" => Card::play(Larvae(1, false)),
        "EDR_469" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..passive.on(ManualPower, Wake)
        },
        "EDR_816" => passive.on(End, BuffOtherAttack),
        "JAIL_880" => passive.on(PlayedRattle, GrantRush),
        "EDR_849" => passive.on(PlayedBonus, RandomBonus),
        "TIME_606" => aura(Aura::CheapPower),
        "END_022" => passive,
        "FIR_908" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].used > 0 {
                g.buff(t, 1, 2);
                g.e[t].flags |= RUSH;
            }
            Ok(())
        })
        .target(Target::FriendlyAfterPower),
        "JAIL_452" => Card {
            disguised: true,
            ..Card::script(|g, Play { id, .. }| {
                g.overload(g.side(id), 2);
                Ok(())
            })
        },
        "CAP_004" => Card {
            disguised: true,
            ..passive.on(Death, OpponentDraw(2))
        },
        "JAIL_501" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.e[id].mana_number);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "CORE_EX1_604" => passive.on(MinionHit, BuffSelf(1, 0)),
        "GVG_100" => passive.on(OwnHeroHit, BuffSelf(2, 2)),
        "FIR_955" => passive.on(OwnHeroHit, RandomHit(3)),
        "JAIL_029" => passive.on(AllySurvived, BuffSelf(1, 0)),
        "JAIL_440" => passive.on(Damaged, SummonMany("HERO_11bpt", 2)),
        "TLC_630" => passive.on(Damaged, Gain("TLC_630t")),
        "ICC_075" => passive.on(End, EnemyDamage(1, false)),
        "RLK_223" => Card::play(RandomEnemy(2)).on(Death, RandomEnemy(2)),
        "BT_407" => passive.on(Death, Gain("BT_407t")),
        "BT_733" => aura(Aura::DoubleMinionSpellDamage),
        "GDB_472" => Card {
            aura: Aura::DoubleUndamagedEnemy,
            ..Card::script(|g, Play { i, id, .. }| {
                if g.e[id].combo_active {
                    g.gain(i, "CORE_CS2_072")?;
                }
                Ok(())
            })
        },
        "CORE_CS2_072" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            Ok(())
        })
        .target(Target::UndamagedMinion),
        "GVG_021" => aura(Aura::DemonStats),
        "BT_407t" | "GIL_681" | "DMF_532" | "CFM_039" | "CS2_106" | "CFM_637" | "DMF_247" => {
            passive
        }
        // The Prince's start-of-game hook cannot fire on a generated copy.
        "KAR_096" => passive,
        "DMF_118" => Card::play(DiscardTop(5)),
        "DMF_118t" => Card::play(DestroyEnemyTop(5)),
        "GDB_226" => Card {
            spellburst: FriendlyFirstOthersDamage(2),
            ..Card::play(FriendlyFirstOthersDamage(2)).on(Death, FriendlyFirstOthersDamage(2))
        },
        "GDB_330" => Card {
            spellburst: AttackRandom(true),
            ..passive
        },
        "GDB_870" => Card {
            spellburst: HideAndGrow,
            ..Card::script(|g, Play { i, id, .. }| {
                if g.e[id].combo_active {
                    g.perform(i, id, HideAndGrow, usize::MAX)?;
                }
                Ok(())
            })
        },
        "BT_307" => Card::play(RefreshMana(3)).when(Condition::HeroDamaged),
        "BOT_226" | "VAC_942" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].hero_hit_turn == g.turn {
                let n = g.p[i].hero_damage;
                g.buff(id, n, if g.rule_name(id) == "VAC_942" { n } else { 0 });
            }
            Ok(())
        }),
        "BE_283" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].corpses.min(4);
            g.spend_corpses(i, n);
            for _ in 0..n {
                g.reactions
                    .push_back(Reaction::Effect(i, id, OthersDamage(1)));
            }
            Ok(())
        }),
        "BE_193" | "BE_285" | "AT_020" | "DMF_114" | "GIL_527" | "GVG_018" | "SCH_145"
        | "ULD_450" | "WON_365" | "NX2_050" | "GDB_320" | "BT_734" | "AV_265" => passive,
        "EX1_185" => aura(Aura::TribalAttack("demon")),
        "WC_040" => aura(Aura::EnemySpellTax),
        "BE_729" => aura(Aura::SpellTax),
        "CATA_551" | "CATA_551t" => passive,
        "CATA_EVENT_401" => passive.hand(HandAction::Prepare),
        "CS2_059" => passive.on(End, RandomHealth(1)),
        "GIL_608" => passive.on(Death, RandomHealth(2)),
        "CORE_TTN_866" | "TTN_866" => passive.on(End, LureAttackers),
        "EDR_819" => Card::play(AttackAllOthers).on(Death, ReviveVictims),
        "CORE_RLK_086" => passive.on(Death, ReviveVictims),
        "BE_230" => aura(Aura::BoardEdges),
        "JAIL_459" => aura(Aura::Poisonous),
        "BT_187" | "CORE_BT_187" => aura(Aura::IgnoreTaunt),
        "EDR_258" => aura(Aura::ExtraShieldHits),
        "TLC_228" => aura(Aura::ElementalDamage),
        "EDR_480" => aura(Aura::BeastDamage),
        "JAIL_202" => aura(Aura::HeroAttack),
        "CORE_EX1_162" => aura(Aura::AdjacentAttack),
        "CORE_CS2_122" | "LOOT_136" => Card {
            friendly_attack: 1,
            ..passive
        },
        "CORE_BT_351" | "BT_351" => passive.on(HeroAttacked, BuffSelf(1, 0)),
        "CORE_GIL_534" => passive.on(HeroAttacked, BuffSelf(1, 1)),
        "TLC_101" => Card {
            attack_bonus: AttackBonus::Damaged(3),
            ..passive
        },
        "CORE_WON_351" | "CFM_325" | "WON_351" => Card {
            attack_bonus: AttackBonus::Armed(2),
            ..passive
        },
        "JAIL_311" => Card {
            attack_bonus: AttackBonus::LargeDeck(5),
            ..passive
        },
        "DRG_216" => Card {
            attack_bonus: AttackBonus::Overloaded,
            ..passive
        },
        "EX1_009" => Card {
            attack_bonus: AttackBonus::Damaged(5),
            ..passive
        },
        "GVG_051" => Card {
            attack_bonus: AttackBonus::Damaged(1),
            ..passive
        },
        "TOY_000" => Card {
            attack_bonus: AttackBonus::EnemyTurn(2),
            ..passive
        },
        "GVG_013" => Card {
            attack_bonus: AttackBonus::FriendlyMech,
            ..passive
        },
        "MIS_710" => Card {
            attack_bonus: AttackBonus::HeroAttack,
            ..passive
        },
        "DS1_175" => aura(Aura::TribalAttack("beast")),
        "EX1_508" => aura(Aura::TribalAttack("murloc")),
        "CORE_CS2_222" => aura(Aura::TeamStats),
        "CORE_NEW1_027" => aura(Aura::PirateStats),
        "CORE_CATA_001" => Card {
            aura: Aura::HeroImmune,
            ..Card::play(NextDemonFree)
        },
        "ETC_081" => aura(Aura::HeroImmuneOwnTurn),
        "EDR_846t3" => aura(Aura::HeroElusive),
        "TIME_617" => aura(Aura::SuppressDraw),
        "END_004" => Card {
            costs_less_per_death: true,
            ..Card::play(Draw(2))
        },
        "JAIL_204" | "CATA_616" | "TIME_856" | "CS2_146" => passive,
        "CATA_493" | "CATA_613" | "TIME_214" | "TIME_217" | "CORE_LOOT_044" | "CORE_BT_781"
        | "DINO_407" => passive,
        "BE_085t" | "CATA_528t" | "CATA_479t3" => passive,
        "JAIL_398" => passive.on(Death, OtherCharactersDamage(3)),
        "CORE_BT_510" | "BT_510" => passive.on(AfterDefending, EnemyDamage(1, true)),
        "CORE_GVG_103" => passive.on(EitherStart, BuffSelf(1, 0)),
        "EDR_451" => Card::play(Imbue).on(Death, Imbue),
        "EDR_940" => passive.on(End, WispArmor),
        "BOT_050" | "ULD_205" | "TIME_060" | "TIME_006t1" | "TSC_937t2" => passive,
        "TRL_323" => Card::play(Armor(5)).when(Condition::Dragon),
        "TID_711" => Card {
            limbs: &[
                (1, "TID_711t"),
                (2, "TID_711t2"),
                (3, "TID_711t3"),
                (4, "TID_711t4"),
                (5, "TID_711t5"),
                (6, "TID_711t6"),
            ],
            ..passive.on(Death, Tentacles)
        },
        "TID_711t" | "TID_711t2" | "TID_711t3" | "TID_711t4" | "TID_711t5" | "TID_711t6" => passive,
        "TSC_937" => Card {
            limbs: &[(0, "TSC_937t"), (2, "TSC_937t3")],
            ..passive
        },
        "TSC_937t" | "TSC_937t3" => passive.on(Death, Equip("TSC_937t2")),
        "CATA_154" => Card {
            repeat_foreign_spells: true,
            ..passive
        },
        "CATA_154t" | "CATA_154t1" => passive,
        "DAL_575" | "CORE_DAL_575" => Card {
            double_summons: true,
            ..passive
        },
        "EDR_818"
        | "nythendra.reformed.1"
        | "nythendra.reformed.2"
        | "nythendra.reformed.3"
        | "nythendra.reformed.4"
        | "nythendra.reformed.5"
        | "nythendra.reformed.6" => passive.on(Death, Beetles),
        "EDR_818t" => passive.on(Start, Reform),
        "RLK_720" => passive.on(End, AttackLowest),
        "CORE_RLK_745" => passive.on(End, CorpseCopy),
        "CORE_CFM_781" => passive.on(Declared, GainOtherClass),
        "BE_146" => Card::play(InstallAura(Ongoing::Oathbinder, 3)),
        "BE_142" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, HolySoldier(g.e[id].mana_number), usize::MAX)
        }),
        "END_011" => Card::play(InstallAura(Ongoing::Acceleration, 3)),
        "TIME_700" => Card::play(InstallAura(Ongoing::Chronological, 3)),
        "JAIL_327" => Card::play(InstallAura(Ongoing::Reinforcement, 3)),
        "CATA_480" => Card::play(InstallAura(Ongoing::Sandfury, 3)),
        "TTN_851" => Card::play(InstallAura(Ongoing::Resistance, 2)),
        "TIME_019" => Card::play(EnemyDamage(3, true)).when(Condition::HasAura),
        "FIR_901" => Card::play(Broodlings).when(Condition::HeldGift),
        "FIR_956" => Card::play(HeroReward).when(Condition::HeldGift),
        "TIME_700t" | "FIR_901t" | "BE_142t" => passive,
        "CATA_528" => Card::play(Countdown(1)).on(Start, Summon("CATA_528t")),
        "FIR_902" => Card::play(Countdown(1)).on(Start, SplitEnemy(6)),
        "DINO_405" => Card::play(Countdown(2)).on(End, BuffAllied(2)),
        "EDR_889" => passive.on(End, BuffAnotherDragon),
        "TLC_224" => Card {
            grow_on_fire: true,
            ..passive
        },
        "JAIL_831" => Card::script(|g, Play { i, id, .. }| {
            g.names(Choice::Contraband, id, g.p[i].extra().contraband.clone());
            Ok(())
        }),
        "BE_090" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].completed_ritual {
                g.names(
                    Choice::SinfulRitual,
                    id,
                    vec!["BE_090t1", "BE_090t2", "BE_090t3"],
                );
            }
            Ok(())
        }),
        "BE_005" => Card::play(Countdown(2)).on(Start, DrawDiscount(2)),
        "BE_726" => Card::play(Countdown(2)).on(Start, Skill),
        "BE_085" => Card::play(Countdown(2)).on(Start, SummonMany("BE_085t", 2)),
        "TLC_232" => Card::play(Countdown(1)).on(Start, SummonMany("TLC_237t", 3)),
        "TIME_050" => passive.on(Damaged, SwapStats),
        "CORE_SW_047" => passive.on(FriendlyShieldLost, BuffRandomHand(5, 5)),
        "TLC_479" => passive.on(
            Death,
            SummonRandom(&["TLC_446t2", "TLC_446t3", "TLC_446t4"]),
        ),
        "TLC_446t2" | "TLC_446t3" | "TLC_446t4" => passive,
        "JAIL_448" => passive.on(Death, Karov),
        "JAIL_852" => Card::script(|g, Play { i, .. }| {
            g.mix_hands(i);
            Ok(())
        }),
        "EDR_430" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deaths.len() >= 20 {
                g.split_hits(i, id, 20)?;
            }
            Ok(())
        }),
        "BE_012" => Card::script(|g, Play { id, .. }| {
            if g.e[id].progress >= 1 {
                g.names(Choice::Skill(1, SKILLS.to_vec()), id, SKILLS.to_vec());
            }
            Ok(())
        }),
        "TSC_026" | "TLC_240t" | "CORE_CFM_344" | "CFM_344" => passive,
        // The training host supplies no elapsed-time actions.
        "EX1_560" => Card {
            turn_limit_ms: 15000,
            ..passive
        },
        "TSC_026t" => passive.on(Death, Armor(8)),
        "TLC_240" => passive.on(Death, Dinolocs),
        "CATA_898" => Card {
            enemy_taunt: true,
            ..passive
        },
        "TLC_436" | "CAP_104" => passive,
        "JAIL_861" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("bribe", 3, false)?;
            g.names(Choice::Bribe, id, options);
            Ok(())
        }),
        "CORE_CFM_670" => Card {
            random_targets: true,
            ..passive
        },
        "JAIL_890" => passive.hand(HandAction::Prepare),
        "EDR_529" | "CATA_135t" | "DINO_410t" => passive,
        "DINO_410" => passive.on(Death, Summon("DINO_410t2")),
        "DINO_410t2" => passive.on(Death, Summon("DINO_410t3")),
        "DINO_410t3" => passive.on(Death, Summon("DINO_410t4")),
        "DINO_410t4" => passive.on(Death, Summon("DINO_410t5")),
        "DINO_410t5" => passive.on(Death, Summon("DINO_410t")),
        "TIME_003" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor(i, Option::None, false) {
                g.buff(x, 2, 2);
            }
            Ok(())
        })
        .rewind(),
        "BE_196" => passive.on(End, CopyAndAttackOriginal),
        "EDR_813at" => passive,
        "CORE_EX1_012" => passive.on(Death, Draw(1)),
        "TIME_EVENT_300" => passive.on(Death, Summon("CORE_NEW1_021")),
        "CORE_OG_031" => passive.on(Death, Summon("OG_031a")),
        "BE_349" => passive.on(AfterAttack, SummonPair("BE_349t")),
        "EX1_110t" | "EDR_492t" | "TLC_429t" => passive,
        "BE_013" | "TIME_890t" | "CATA_561t" | "BE_349t" | "UNG_809t1" | "CORE_SCH_605"
        | "SCH_605" | "DREAM_01" | "DREAM_03" => passive,
        "CORE_EX1_507" => Card {
            murloc_aura: true,
            ..passive
        },

        "TLC_816" | "CATA_568" => Card::play(Draw(2)),
        "CORE_GIL_531" => Card::play(GainRandom("witch")),
        "EDR_999" => Card::play(GainRandom("greenfin")),
        "CATA_300t1" | "CATA_300t2" | "CATA_300t3" => passive.on(End, HealWounded(3)),
        "CATA_488t" | "CATA_488t2" => passive.on(Damaged, DiscountedFire),
        "CAP_405" => Card::script(trials::craft),
        // These summons and transforms skip battlecry. Hand play is still unsupported.
        "EDR_259" => Card::script(timers::ursol),
        "EDR_259e1" => Card {
            needs_area: true,
            ..Card::script(timers::install_ursol)
        },
        "TLC_452" => Card::script(osk::use_form),
        "TTN_737t2" | "TTN_862t4" | "TTN_960t5" => Card::default(),
        "YOG_514" => Card::script(osk::tentacle),
        "EDR_487" => passive,
        "EDR_844" => aura(Aura::FirstDragon),
        "CORE_SCH_717" => aura(Aura::CopyOpponentDraw),
        "CORE_WON_145" => Card::script(|g, Play { id, .. }| {
            // All five rolls precede any target, Discover, or summon randomness.
            for name in g.pick("standard_pack", 5, true)? {
                g.reactions.push_back(Reaction::PackSlot(id, name));
            }
            Ok(())
        }),
        "EDR_484" => aura(Aura::GainDeathAttack),
        "CORE_OG_044" => aura(Aura::ChooseBoth),
        "OG_044b" | "GIL_188t3" => passive,
        "TLC_483" => aura(Aura::DiscountDiscovery),
        "CATA_185" => passive.on(Death, TransformKiller),
        "TIME_064" => aura(Aura::RepeatEffects),
        "LOE_077" => aura(Aura::RepeatBattlecry),
        "FP1_031" => aura(Aura::RepeatMinionDeath),
        "TOY_528" => aura(Aura::RepeatPower),
        "ICC_901" => aura(Aura::RepeatEnd),
        "JAIL_407" => passive
            .hand(HandAction::Prepare)
            .on(OtherPlayed, GainDiscounted("vanessa", 2)),
        "BE_781" => Card {
            devourer: true,
            ..passive
        },
        "NEW1_009" => passive.on(End, HealTeam),
        "EDR_810t" => passive.on(End, StealHealth),
        "JAIL_454t" | "TIME_610t2" => passive,
        // These Battlecries have no ongoing effects on a summoned or evolved body.
        "JAIL_986" => Card::script(generation::forger),
        "TIME_706" => Card::script(|g, Play { i, id, .. }| g.replace_with_starting_hand(i, id)),
        "CATA_139" => Card {
            limbs: &[
                (0, "CATA_139t"),
                (1, "CATA_139t2"),
                (3, "CATA_139t3"),
                (4, "CATA_139t4"),
            ],
            ..passive
        },
        "CATA_139t" | "CATA_139t2" | "CATA_139t3" | "CATA_139t4" => passive.on(End, BuffSelf(1, 1)),
        "CATA_529" | "CATA_525t" => passive,
        "CATA_209" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.e[t].spell_bonus += 1;
            }
            Ok(())
        })
        .target(Target::HandSpell),
        "EX1_134" | "CORE_EX1_134" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.e[id].combo_active {
                g.source_damage(i, id, t, 3, battle::DamageKind::Effect);
            }
            Ok(())
        })
        .target(Target::ComboCharacter),
        "EDR_001" => Card::script(|g, Play { i, .. }| {
            let c = spells::DREAMS[g.rng.below(spells::DREAMS.len())];
            g.gain(i, c)?;
            Ok(())
        }),
        "CATA_697" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.copy_to_hand(i, t)?;
            }
            Ok(())
        })
        .target(Target::HandFel),
        // Herald soldiers and hands scale at entry, including when replayed from hand.
        "CATA_780t" | "CATA_565t" | "CATA_153t" | "CATA_153t1" | "hexfrog" | "CATA_134t3"
        | "CS2_050" | "CS2_051" | "CS2_052" => passive,
        "CATA_158t" | "BE_013t5" | "BRM_010t" | "BRM_010t2" | "CATA_190t14" | "CATA_476t"
        | "GIL_188t" | "GIL_188t2" | "ICC_832t4" | "ICC_832t3" | "SW_422t" | "OG_031a"
        | "HERO_11bpt" | "OG_195c" => passive,
        "CS2_231" => passive,
        _ => history::definition(name)
            .or_else(|| attacks::definition(name))
            .or_else(|| locations::definition(name))
            .or_else(|| corpses::definition(name))
            .or_else(|| leyline::definition(name))
            .or_else(|| companions::definition(name))
            .or_else(|| mimiron::definition(name))
            .or_else(|| amalgam::definition(name))
            .or_else(|| recruit::definition(name))
            .or_else(|| weapons::definition(name))
            .or_else(|| secrets::definition(name))
            .unwrap_or_else(|| presets::definition(name)),
    }
}

impl Duel {
    pub(super) fn intrinsic_cost(&self, i: Seat, f: &Face) -> i32 {
        let p = &self.p[i];
        match f.name {
            "SW_417" => (f.cost - p.si7_count()).max(0),
            "SCH_140" => (f.cost - p.own_health_changes).max(0),
            "GDB_142" => (f.cost
                - self
                    .p
                    .iter()
                    .map(|s| s.total_draws + s.total_plays + s.destroyed_cards)
                    .sum::<i32>())
            .max(0),
            "TOY_530" => (f.cost - p.total_draws).max(0),
            "RLK_651" => (f.cost - p.armor).max(0),
            "REV_838" | "OG_028" => (f.cost - p.totems_summoned).max(0),
            "WW_387" => (f.cost - p.one_mana_plays).max(0),
            "SCH_139" => (f.cost - p.friendly_spell_casts).max(0),
            "TTN_462" => (i64::from(f.cost) - p.extra().own_turn_damage).max(0) as i32,
            "WW_025" => (f.cost - p.elemental_streak - i32::from(p.elementals_played > 0)).max(0),
            "EX1_620" => {
                let hero = &self.e[p.hero];
                (i64::from(f.cost) - (hero.max - hero.hp).max(0)).max(0) as i32
            }
            "BOT_523" => (f.cost
                - p.deaths
                    .iter()
                    .filter(|d| book().treant_family.contains(d.name))
                    .count() as i32)
                .max(0),
            "KAR_711" | "DMF_060" | "TRL_408" => (f.cost - p.cast_history.len() as i32).max(0),
            "BT_138" => (f.cost
                - self
                    .p
                    .iter()
                    .flat_map(|s| &s.board)
                    .filter(|&&x| {
                        let e = &self.e[x];
                        e.f.kind == "minion" && e.dormant == 0 && e.hp < e.max
                    })
                    .count() as i32)
                .max(0),
            "LEG_RLK_744" => (f.cost - p.corpses_spent).max(0),
            "CFM_760" | "WON_308" => (f.cost - 2 * p.extra().secrets_played).max(0),
            "MAW_101" => (f.cost - 3 * p.secrets.len() as i32).max(0),
            "JAM_030" => p.deck.len() as i32,
            "WW_825" => (f.cost - p.dragons_summoned).max(0),
            "AV_291" | "AT_041" | "WON_003" => (f.cost - p.beasts_summoned).max(0),
            "LOOT_313" => (f.cost
                - p.board
                    .iter()
                    .filter(|&&x| self.e[x].recruit_body() && self.e[x].dormant == 0)
                    .count() as i32)
                .max(0),
            "TID_077" => (f.cost - p.extra().paladin_plays).max(0),
            "TTN_459" => (f.cost - p.extra().plagues_shuffled).max(0),
            "TRL_300" | "TSC_829" => (f.cost - p.spell_mana_spent).max(0),
            "WC_806" => (f.cost
                - 2 * self
                    .characters(1 - i)
                    .into_iter()
                    .filter(|&x| self.e[x].freeze)
                    .count() as i32)
                .max(0),
            "AT_070" => (f.cost
                - self
                    .minions(i)
                    .into_iter()
                    .filter(|&x| self.e[x].tribe("pirate"))
                    .count() as i32)
                .max(0),
            "WW_373" => (f.cost - (self.p[0].deaths.len() + self.p[1].deaths.len()) as i32).max(0),
            "UNG_061" | "AV_298" => (f.cost - p.non_rogue_cards).max(0),
            "LOOT_130" | "ULD_138" if p.extra().expensive_spell_turn == Some(self.turn) => 0,
            "BAR_917" if p.deck.len() <= 10 => 1,
            "VAC_429"
                if self.p.iter().any(|p| {
                    self.e[p.hero].freeze || p.board.iter().any(|&x| self.e[x].freeze)
                }) =>
            {
                1
            }
            "VAC_950" if p.max >= 10 => 1,
            "VAC_418" => (f.cost - p.extra().own_turn_hits).max(0),
            "BT_110" if p.spell_last_turn => (f.cost - 3).max(0),
            "BT_132" if p.max >= 7 => 0,
            "CFM_652" if self.minions(1 - i).len() >= 3 => (f.cost - 2).max(0),
            "RLK_213" => (f.cost - p.extra().outcast_plays).max(0),
            "DMF_528" => {
                let tribes: Vec<_> = self
                    .minions(i)
                    .into_iter()
                    .map(|x| (self.e[x].f.tribes, self.e[x].added_tribe))
                    .collect();
                (f.cost - amalgam::distinct_types(&tribes) as i32).max(0)
            }
            "DRG_314" => (f.cost
                - 2 * self
                    .minions(i)
                    .iter()
                    .filter(|&&x| book().treant_family.contains(self.e[x].name()))
                    .count() as i32)
                .max(0),
            "DEEP_010" if p.spell_last_turn => (f.cost - 2).max(0),
            "ETC_356" if p.owed > 0 || p.locked > 0 => (f.cost - 3).max(0),
            "TTN_831" => (f.cost - p.nature_this_turn).max(0),
            "TIME_022"
                if self.p.iter().any(|p| {
                    p.board
                        .iter()
                        .any(|&x| self.e[x].f.kind == "minion" && self.e[x].dormant != 0)
                }) =>
            {
                (f.cost - 4).max(0)
            }
            "CATA_529" => (f.cost - p.hand_fel_casts).max(0),
            "CATA_452" => (i64::from(f.cost) - p.spell_damage_this_turn).max(0) as i32,
            "BE_877" if p.friendly_death_turn == self.turn => 0,
            "TLC_365" if p.discovered_turn == self.turn => 0,
            "BE_013" => (f.cost - p.god_discount).max(0),
            "TIME_005t7" => (f.cost - p.rafaams_played).max(0),
            "MIS_918" | "MIS_918t" => (f.cost - p.holy_total).max(0),
            "TTN_085" => (f.cost - p.cast_schools.count_ones() as i32).max(0),
            "GDB_305" => (f.cost
                - self
                    .minions(i)
                    .iter()
                    .filter(|&&x| self.e[x].tribe("elemental"))
                    .count() as i32)
                .max(0),
            "TRL_313" if p.previous_elementals > 0 => 1,
            "BE_017" => (f.cost - p.rattle_summons).max(0),
            "JAIL_501" | "BE_142" => p.mana.max(1),
            "TIME_047" if self.p[1 - i].hero_hit_turn == self.turn => {
                (f.cost - self.p[1 - i].hero_hits).max(0)
            }
            "AV_135" if p.previous_enemy_damage >= 5 => 1,
            "DMF_226" if self.attack(i, p.hero) >= 6 => 1,
            "SW_092" if p.hand_space() == 0 => 1,
            "SW_037" => (f.cost - p.successful_draws as i32).max(0),
            "YOD_032" if self.p[1 - i].hero_hit_turn == self.turn => {
                (i64::from(f.cost) - self.p[1 - i].hero_damage).max(0) as i32
            }
            "JAIL_204"
                if self
                    .p
                    .iter()
                    .all(|p| p.board.iter().all(|&x| self.e[x].f.kind != "minion")) =>
            {
                2
            }
            "CATA_616" => (f.cost - p.last_play_cost).max(0),
            "FIR_919" | "AV_134" | "MAW_020" => (f.cost - p.played).max(0),
            "DINO_409" | "DRG_109" => (f.cost - p.outside_plays).max(0),
            "JAIL_503" => (f.cost
                - p.hand
                    .iter()
                    .filter(|&&x| book().coins.contains(self.e[x].name()))
                    .count() as i32)
                .max(0),
            _ if f.has_rule("ICC_700") && p.hero_healed_turn == self.turn => 0,
            _ if f.card.costs_less_per_death || f.has_rule("BRM_025") => {
                (f.cost - self.turn_deaths).max(0)
            }
            "AV_265" => (f.cost - p.deaths.len() as i32).max(0),
            "ONY_005tc2" | "VAC_464t24" => {
                (f.cost - (p.deaths.len() + self.p[1 - i].deaths.len()) as i32).max(0)
            }
            "GDB_320" | "TRL_515" => (f.cost - self.minions(1 - i).len() as i32).max(0),
            "TLC_520" => (f.cost - p.shuffles).max(0),
            "JAIL_307" if p.deck.len() >= 25 => 3,
            "TIME_890" if self.controlled(i, "TIME_890t2") => 0,
            "TIME_890t" if self.controlled(i, "TIME_890") => 0,
            "TIME_890t2" if self.controlled(i, "TIME_890t") => 0,
            "CATA_308"
                if p.board
                    .iter()
                    .chain([&p.hero, &p.weapon])
                    .any(|&j| self.e[j].f.legend) =>
            {
                1
            }
            "TLC_816" if p.played_school_last_turn("holy") => {
                if p.next_kindred {
                    0
                } else {
                    2
                }
            }
            "TLC_600"
                if p.previous_tribes
                    .iter()
                    .any(|&t| matches!(t, "dragon" | "all")) =>
            {
                f.cost - if p.next_kindred { 4 } else { 2 }
            }
            "TLC_366"
                if p.previous_tribes
                    .iter()
                    .any(|&t| matches!(t, "beast" | "all")) =>
            {
                f.cost - if p.next_kindred { 4 } else { 2 }
            }
            "BE_733" | "TIME_715" => f.cost - self.minions(1 - i).len() as i32,
            "JAIL_514" => f.cost - p.hand.len() as i32,
            "GVG_121" => (f.cost - self.p[1 - i].hand.len() as i32).max(0),
            "END_030" | "ICC_090" => (f.cost - p.overloaded_total).max(0),
            "TLC_819" if self.active == i && p.holy_shadow == 3 => 1,
            "EDR_477" | "AT_120" => (f.cost - p.power_uses).max(0),
            "AV_141t" if self.e[p.hero].hp <= 15 => f.cost - 5,
            "VAC_439" => f.cost - 2 * p.location_uses,
            "JAM_016" => (f.cost - 2 * p.weapons_equipped).max(0),
            "CORE_EX1_586" | "EX1_586" | "ULD_169" => {
                f.cost - (self.minions(i).len() + self.minions(1 - i).len()) as i32
            }
            "CORE_NEW1_022" | "NEW1_022" if p.weapon != 0 => {
                (f.cost - self.weapon_attack(i).clamp(0, f.cost as i64) as i32).max(0)
            }
            "BE_721" => f.cost - 2 * p.combo_cards,
            "CATA_568" => 9 - p.attacks,
            "CATA_190h" => 10 - p.dragon_discount,
            _ => f.cost,
        }
    }

    // Installation also applies to a generated hero. Only a hand play
    // separately commits the card and resolves its battlecry.
    pub(super) fn replace_hero(&mut self, i: Seat, id: Id) -> Checked {
        let (armor, power) = match self.e[id].name() {
            "CATA_190h" => (12, "CATA_190p"),
            "TLC_513t" => (8, "TLC_513hp"),
            "DRG_660" | "DRG_660t2" | "DRG_660t3" => (5, "DRG_238p5"),
            "BOT_238" => (7, self.initial_rotation(history::rotating::BOOM)),
            "AV_258" => (5, self.initial_rotation(history::rotating::ELEMENTS)),
            "WW_0700" => (5, self.initial_rotation(history::rotating::BULLETS)),
            "AV_207" => (5, "AV_207p"),
            "ICC_827" => (5, "ICC_827p"),
            "AV_200" => (5, "AV_200p2"),
            "TRL_065" => (5, "TRL_065h"),
            "GIL_504" => (5, "GIL_504h"),
            "YOD_009" => (5, "YOD_009h"),
            "WON_092h" => (8, "WON_092p"),
            "AV_202" => (10, "AV_202p"),
            "TOY_829" => (5, "TOY_829hp3"),
            "SC_004" => (5, "SC_004hp"),
            "SC_400" => (5, "SC_400p"),
            "SC_754" => (5, "SC_754p"),
            "AV_113" => (5, "AV_113p"),
            "AV_203" => (5, "AV_203p"),
            "AV_204" => (5, "AV_204p"),
            "AV_205" => (5, "AV_205p"),
            "AV_206" => (5, "AV_206p"),
            "AV_316" => (5, "AV_316hp"),
            "ICC_832" => (5, "ICC_832p"),
            "ICC_481" => (5, "ICC_481p"),
            "ICC_828" => (5, "ICC_828p"),
            "ICC_829" => (5, "ICC_829p"),
            "ICC_830" => (5, "ICC_830p"),
            "ICC_831" => (5, "ICC_831p"),
            "ICC_833" => (5, "ICC_833h"),
            "ICC_834" => (5, "ICC_834h"),
            "CORE_EX1_323" | "EX1_323" => (5, "EX1_tk33"),
            _ => return Err(5),
        };
        let old = self.p[i].hero;
        self.p[i].grave.push(old);
        self.p[i].hero = id;
        if let Some(&role) = book().replacements.get(self.e[id].name()) {
            self.p[i].role = role;
        }
        self.order += 1;
        let [prev, next] = self.e.get_disjoint_mut([old, id]).unwrap();
        next.order = self.order;
        next.hp = prev.hp;
        next.max = prev.max;
        next.atk += prev.atk;
        next.turn_bonus += prev.turn_bonus;
        next.flags |= prev.flags & (SHIELD | DRAIN | WIND);
        next.attacks = prev.attacks;
        next.freeze = prev.freeze;
        next.freeze_through = prev.freeze_through;
        next.immune_until_start = prev.immune_until_start;
        self.gain_armor(i, armor);
        self.install(i, power)?;
        self.event(19, i, 0);
        Ok(())
    }
    pub(super) fn progress_hand(&mut self, i: Seat, id: Id) {
        let f = self.e[id].f;
        if f.kind == "minion" {
            let dragon = self.e[id].tribe("dragon");
            let naga = self.e[id].tribe("naga");
            let elemental = self.e[id].tribe("elemental");
            for &x in &self.p[i].hand {
                let e = &mut self.e[x];
                match e.name() {
                    "TIME_702" => e.progress = 1,
                    "TSC_948" | "TSC_651" if naga => e.progress = 1,
                    "LOOT_103" | "LOOT_103t1" if elemental => {
                        e.progress += 1;
                        if e.progress == 2 {
                            let last = e.name() == "LOOT_103t1";
                            e.upgrade_hand(
                                if last { "LOOT_103t2" } else { "LOOT_103t1" },
                                if last { 2 } else { 0 },
                            );
                            e.fixed = None;
                            e.discount = 0;
                            e.cost_lock = None;
                        }
                    }
                    "CATA_551" if dragon => e.upgrade_hand("CATA_551t", 1),
                    "CATA_552" if dragon => e.upgrade_hand("CATA_552t", 1),
                    "CATA_553" if dragon => e.upgrade_hand("CATA_553t", 1),
                    _ => {}
                }
            }
        }
        if book()
            .card_roles
            .get(f.name)
            .is_some_and(|mask| mask & (1 << self.role(i)) == 0)
        {
            for &x in &self.p[i].hand {
                if self.e[x].name() == "WW_364" {
                    self.e[x].upgrade_hand("WW_364t", 1);
                }
            }
        }
        if self.e[id].copied {
            for &j in &self.p[i].hand {
                if matches!(self.e[j].name(), "JAIL_432" | "JAIL_433") {
                    self.e[j].progress = 1
                }
            }
        }
        if f.kind == "spell" {
            let bit = casting::school_bit(f.school);
            self.p[i].played_schools |= bit;
            for &j in &self.p[i].hand {
                if f.school == "nature" && self.e[j].f.card.condition == Condition::NatureHeld {
                    self.e[j].progress = 1;
                }
                if self.e[j].name() == "VAC_449" && bit != 0 {
                    self.e[j].learn_school(bit);
                }
                if matches!(self.e[j].name(), "BE_303" | "BE_171") {
                    self.e[j].schools |= bit;
                    self.e[j].progress = self.e[j].schools.count_ones().min(2) as i32
                }
            }
        }
    }
    pub(super) fn hand_start(&mut self, i: Seat) {
        for index in 0..self.p[i].hand.len() {
            let id = self.p[i].hand[index];
            if self.e[id].name() == "WORK_006" {
                let digits = std::array::from_fn(|_| self.rng.below(10) as i32);
                self.e[id].extra_mut().digits = Some(digits);
            }
            if self.e[id].name() == "GDB_854" {
                self.roll_uluu(id);
            }
            if self.e[id].name() == "OG_138" || self.e[id].extra().watercolor {
                self.e[id].discount += 1;
            }
            if self.e[id].name() == "WORK_024t" {
                self.e[id].gain_stats(1, 1);
            }
            if matches!(self.e[id].name(), "VAC_955t" | "DAL_009") {
                self.e[id].extra_mut().held_upgrades += 1;
            }
            if self.e[id].shifter.is_none() {
                self.remix_hand(id, false);
            }
            if let Some(kind) = self.e[id].shifter {
                self.shift_held(i, id, kind);
            }
            if self.e[id].name() == "CATA_614" {
                let previous = self.informant_class(i, id);
                let classes = &book().discovery_classes;
                let pick = self.rng.below(classes.len() - 1);
                self.e[id].extra_mut().stored = Some(classes[pick + usize::from(pick >= previous)]);
            }
            self.e[id].discount += self.e[id].turn_discount;
            if self.e[id].name() == "CATA_206" {
                let mut pool = vec![TAUNT, SHIELD, ELUSIVE, DRAIN, POISON, REBORN, RUSH, WIND];
                let a = pool.remove(self.rng.below(pool.len()));
                self.e[id].flags = a | pool[self.rng.below(pool.len())];
            }
            if self.e[id].name() == "BE_327" {
                self.e[id].progress += 1;
                if self.e[id].progress == 2 {
                    let face = ["BE_327t1", "BE_327t", "BE_327t3", "BE_327t2"][self.rng.below(4)];
                    self.e[id].f = &book().faces[face];
                    self.e[id].progress = 0;
                }
            }
        }
    }
    pub(super) fn appendages(&mut self, i: Seat, id: Id, pos: usize) -> Checked {
        match self.e[id].name() {
            "CATA_550" => self.open_reserve(i, id)?,
            "TID_712" => {
                self.spawn(i, "TID_712t", pos)?;
                self.spawn(i, "TID_712t2", pos + 2)?;
            }
            "TSC_026" => {
                self.spawn(i, "TSC_026t", pos + 1)?;
            }
            "CATA_154" | "CATA_155" => {
                let (left, right) = if self.e[id].name() == "CATA_154" {
                    ("CATA_154t", "CATA_154t1")
                } else {
                    ("CATA_155t", "CATA_155t1")
                };
                self.spawn(i, left, pos)?;
                self.spawn(i, right, pos + 2)?;
            }
            "TSC_029" => {
                self.spawn(i, "TSC_029t", pos)?;
                self.spawn(i, "TSC_029t2", pos + 2)?;
            }
            "TSC_030" => {
                self.spawn(i, "TSC_030t2", pos + 1)?;
            }
            "CATA_726" => {
                self.spawn(i, "CATA_726t", pos)?;
                self.spawn(i, "CATA_726t1", pos + 2)?;
            }
            "CATA_151" => {
                self.spawn(i, "CATA_151t", pos)?;
                self.spawn(i, "CATA_151t1", pos + 2)?;
            }
            "CATA_432" => {
                for (k, c) in [
                    (0, "CATA_432t4"),
                    (1, "CATA_432t3"),
                    (3, "CATA_432t2"),
                    (4, "CATA_432t1"),
                ] {
                    self.spawn(i, c, pos + k)?;
                }
            }
            "CATA_150" => {
                self.spawn(i, "CATA_150t", pos)?;
                self.spawn(i, "CATA_150t1", pos + 2)?;
            }
            "CATA_153" => {
                self.spawn(i, "CATA_153t", pos)?;
                self.spawn(i, "CATA_153t1", pos + 2)?;
            }
            _ => {
                for &(offset, name) in self.e[id].f.card.limbs {
                    let x = self.spawn(i, name, pos + offset)?;
                    if x != 0 && matches!(name, "TSC_660t" | "TSC_962t") {
                        self.e[x].limb_of = self.e[id].order;
                    }
                }
            }
        }
        Ok(())
    }
    pub(super) fn summoned(&mut self, i: Seat, id: Id, pos: usize) -> Checked {
        self.appendages(i, id, pos)?;
        if matches!(self.e[id].name(), "HERO_11bpt" | "HERO_11bp2t") {
            self.e[id].end_die = true;
        }
        if matches!(
            self.e[id].name(),
            "TRL_060" | "TRL_223" | "TRL_327" | "TRL_502" | "TRL_901"
        ) {
            self.e[id].hide_until_start = true;
        }
        if self.e[id].name() == "BE_254" {
            self.e[id].freeze = true;
            self.e[id].spell_mana_lock = 15;
        }
        let m = i64::from(self.mul(i));
        let e = &mut self.e[id];
        if matches!(e.name(), "CATA_565t" | "CATA_153t" | "CATA_153t1") {
            e.atk *= m;
            e.hp *= m;
            e.max *= m;
            e.aura = m as i32;
        }
        if matches!(
            e.name(),
            "CATA_158t" | "CATA_154t" | "CATA_154t1" | "CATA_780t" | "CATA_155t" | "CATA_155t1"
        ) {
            e.atk += e.f.atk * (m - 1);
            e.hp += e.f.hp * (m - 1);
            e.max += e.f.hp * (m - 1);
            e.herald_scale = m as i32;
            if !e.silent && matches!(e.name(), "CATA_158t" | "CATA_780t") {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::SoldierGift));
            }
        }
        if matches!(
            e.name(),
            "CATA_150t" | "CATA_150t1" | "CATA_580t" | "CATA_725t" | "CATA_726t" | "CATA_726t1"
        ) {
            e.herald_scale = m as i32;
            e.atk *= m;
            e.hp *= m;
            e.max *= m;
        }
        if matches!(e.name(), "CATA_151t" | "CATA_151t1" | "CATA_525t") {
            e.atk *= m;
            e.hp *= m;
            e.max *= m;
            let hero = self.p[i].hero;
            self.e[hero].atk += m;
        }
        if matches!(
            self.e[id].name(),
            "CATA_154t" | "CATA_154t1" | "CATA_155t" | "CATA_155t1"
        ) && !self.e[id].silent
        {
            // Each appendage allocates its gift before the next limb enters,
            // even when its parent was summoned by another reaction.
            self.perform(i, id, Effect::SoldierGift, usize::MAX)?;
        }
        Ok(())
    }
}
