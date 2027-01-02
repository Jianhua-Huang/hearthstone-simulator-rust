//! Standard matches share immutable card definitions and generation menus.
use crate::{
    random::Random,
    state::{owner, slot, Action, Id, Seat},
};
use std::collections::HashMap;
mod adapt;
mod amalgam;
mod assembly;
mod attacks;
mod aya;
mod basic;
mod battle;
mod cards;
mod carved;
mod casting;
mod champions;
mod choices;
mod choose_one;
mod companions;
mod corpses;
mod craft;
mod decks;
mod disco;
mod split_choice;
mod uluu;
pub use decks::Lineup;
mod draws;
mod economy;
mod effects;
mod elise;
mod essences;
mod excavation;
mod frontier;
mod leyline;
mod locations;
mod mechs;
mod mimiron;
#[cfg(test)]
mod reaction_tests;
mod reactions;
mod recruit;
mod reserve;
#[cfg(test)]
mod round5_tests;
#[cfg(test)]
mod round6_tests;
#[cfg(test)]
mod round7_tests;
mod watfin;
mod weapons;
use reactions::{Completion, HitTargets, Reaction};
mod controlled;
mod copies;
mod fabled;
mod fire;
mod generated;
mod generation;
mod gifts;
mod gods;
mod golems;
mod history;
#[cfg(test)]
mod history_tests;
mod ignis;
mod mage_chains;
mod mage_offers;
mod osk;
mod past_mage;
mod powers;
mod presets;
mod prices;
mod prison;
mod protoss;
mod quests;
mod replay;
use prices::Price;
mod rules;
mod secrets;
mod shatter;
use secrets::{Secret, SecretEvent};
mod past_arcane;
#[cfg(test)]
mod spell_tests;
mod spells;
mod summons;
mod supply;
mod timers;
mod trials;
use timers::{Ongoing, Timer};
mod titans;
pub(crate) mod training;
mod triggers;
pub(crate) mod turn;
mod view;
#[cfg(feature = "web")]
pub mod web;
use assembly::{Fragment, Recipe};
use cards::{Aura, Card, Condition, Effect, HandAction, Passing, Play, Target, Window};
#[cfg(test)]
mod diagnostics;
#[cfg(test)]
mod migration_tests;
#[cfg(test)]
mod patch3722_tests;
#[cfg(test)]
mod reference_tests;
#[cfg(test)]
mod tests;
type Name = &'static str;
type Checked<T = ()> = Result<T, i32>;
const TAUNT: i32 = 1;
const RUSH: i32 = 2;
const WIND: i32 = 4;
const SHIELD: i32 = 8;
const REBORN: i32 = 16;
const CHARGE: i32 = 32;
const DRAIN: i32 = 64;
const POISON: i32 = 128;
const STEALTH: i32 = 256;
const GOD: i32 = 512;
const INDEFINITE_DORMANCY: i32 = i32::MAX;
const ELUSIVE: i32 = 1024;
const FLAGS: [Name; 11] = [
    "taunt",
    "rush",
    "windfury",
    "divine_shield",
    "reborn",
    "charge",
    "lifesteal",
    "poisonous",
    "stealth",
    "old_god",
    "elusive",
];
const SKILLS: [Name; 4] = ["BE_013t1", "BE_013t2", "BE_013t3", "BE_013t4"];
const TOTEMS: [Name; 4] = ["CS2_050", "CS2_051", "CS2_052", "NEW1_009"];
const CATACLYSMS: [Name; 4] = ["CATA_190t10", "CATA_190t11", "CATA_190t12", "CATA_190t13"];
fn flags(raw: &str) -> i32 {
    raw.split(',')
        .filter_map(|k| FLAGS.iter().position(|&x| x == k))
        .fold(0, |a, j| a | (1 << j))
}
fn code(s: &str) -> i32 {
    if s.is_empty() {
        return 0;
    }
    // Preserve the published v5/v6 TIME_059 + TLC_479 bottom identity.
    // Only this later addition needs a disambiguated input.
    let s = if s == "YOP_030" { "YOP_030#1" } else { s };
    (s.bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
        & 0x7fffffff) as i32
}
fn branch(s: &str, pos: i32) -> i32 {
    -10 - (code(s) & 0x07ffffff) * 8 - pos.max(0)
}
#[derive(Debug, Clone, Copy)]
struct Face {
    parts: Option<[Name; 2]>,
    card: Card,
    name: Name,
    kind: Name,
    cost: i32,
    atk: i64,
    hp: i64,
    dur: i32,
    flags: i32,
    school: Name,
    legend: bool,
    spell: i32,
    tribes: Name,
    cry: bool,
    cleave: bool,
    neutral: bool,
    grants_corpse: bool,
    echo: bool,
    combo: bool,
    outcast: bool,
    magnetic: bool,
    casts_when_drawn: bool,
    printed_death: bool,
    quest: bool,
}
#[derive(Default)]
struct Book {
    roots: Vec<Name>,
    required_runes: HashMap<Name, [u8; 3]>,
    elise: elise::Locations,
    runed: HashMap<(Name, Name, Name), Name>,
    golems: HashMap<(Name, Name, Name), Name>,
    trials: trials::Trials,
    osk: Vec<Name>,
    ingredients: Vec<Name>,
    potions: HashMap<(Name, Name, Name), Name>,
    kazakus: HashMap<Name, (Name, Vec<Name>)>,
    potion_faces: HashMap<Name, (Face, [Name; 2])>,
    ship_bodies: HashMap<Name, Name>,
    watfin_names: Vec<Name>,
    treant_family: std::collections::HashSet<Name>,
    subtypes: HashMap<Name, std::collections::HashSet<Name>>,
    overload_ids: std::collections::HashSet<Name>,
    minion_sets: std::collections::HashMap<Name, i32>,

    watfin_labels: HashMap<Name, Name>,
    classes: Vec<decks::Class>,
    replacements: HashMap<Name, usize>,
    herald_sources: HashMap<Name, usize>,
    card_roles: HashMap<Name, i32>,
    other_spells: [std::collections::HashSet<Name>; 11],
    unknown_spells: std::collections::HashSet<Name>,
    paladin: std::collections::HashSet<Name>,
    blood: std::collections::HashSet<Name>,
    corpse_spenders: std::collections::HashSet<Name>,
    native_kindred: std::collections::HashSet<Name>,
    devourer: HashMap<Name, (Name, [u8; 3])>,
    unholy: std::collections::HashSet<Name>,
    frost: std::collections::HashSet<Name>,
    coins: std::collections::HashSet<Name>,
    same_name: HashMap<Name, Name>,
    deck_ids: HashMap<Name, Name>,
    tier_aliases: HashMap<Name, Vec<Name>>,
    discovery_classes: Vec<Name>,
    faces: HashMap<Name, Face>,
    latest: std::collections::HashSet<Name>,
    unclassified: std::collections::HashSet<Name>,
    rarities: HashMap<Name, Name>,
    pools: HashMap<Name, Vec<Name>>,
    playable_history: HashMap<Name, Vec<Name>>,
    // Nonempty constructed minion pools by printed cost, frozen with the catalogue.
    minion_tiers: std::collections::BTreeMap<i32, Name>,
    creations: HashMap<(Name, Name, Name), Name>,
    crafted: HashMap<Name, Face>,
    recipes: HashMap<(Name, Name), Vec<Name>>,
    power_recipes: HashMap<(Name, Name), Vec<Name>>,
    passive_powers: HashMap<Name, Face>,
    decks: [Vec<Name>; 2],
    fragments: HashMap<Name, Fragment>,
    assembled: HashMap<Name, Recipe>,
}
const CATALOG: &str = include_str!(concat!(env!("OUT_DIR"), "/catalog.tsv"));
static BOOK: std::sync::OnceLock<Book> = std::sync::OnceLock::new();
fn book() -> &'static Book {
    BOOK.get_or_init(|| Book::parse(CATALOG).expect("invalid built-in catalogue"))
}
impl Book {
    fn parse(data: Name) -> Checked<Self> {
        let mut b = Self::default();
        let mut entries = Vec::new();
        let mut crafts = Vec::new();
        let mut ids = HashMap::new();
        let mut lines = data.lines();
        if lines.next() != Some("version\t1") {
            return Err(1);
        }
        for line in lines {
            let v: Vec<_> = line.split('\t').collect();
            let number = |i: usize| v[i].parse::<i32>().map_err(|_| 1);
            match v[0] {
                "roots" => b.roots = v[1..].to_vec(),
                "requires" if v.len() == 5 => {
                    b.required_runes.insert(
                        v[1],
                        [
                            v[2].parse().map_err(|_| 1)?,
                            v[3].parse().map_err(|_| 1)?,
                            v[4].parse().map_err(|_| 1)?,
                        ],
                    );
                }
                "class" if v.len() == 6 => b.classes.push(decks::Class {
                    name: v[1],
                    hero: v[2],
                    power: v[3],
                    soldier: (v[4] != "-").then_some(v[4]),
                    imbue: (v[5] != "-").then_some(v[5]),
                }),
                "hero_class" | "source_class" if v.len() == 3 => {
                    let role = usize::try_from(number(2)?).map_err(|_| 1)?;
                    if role >= b.classes.len() {
                        return Err(1);
                    }
                    if v[0] == "hero_class" {
                        b.replacements.insert(v[1], role);
                    } else {
                        b.herald_sources.insert(v[1], role);
                    }
                }
                "elise_tier" if matches!(v.len(), 8 | 9) => {
                    b.elise.tiers.push(v[1]);
                    b.elise.options.insert(v[1], v[2..].to_vec());
                }
                "elise" if v.len() == 7 => {
                    if ids.insert(code(v[4]), v[4]).is_some() {
                        return Err(1);
                    }
                    b.elise
                        .add(v[1], v[2], v[3], v[4], number(5)?, number(6)?)?;
                }
                "ship_body" if v.len() >= 3 => {
                    for &role in &v[2..] {
                        b.ship_bodies.insert(role, v[1]);
                    }
                }
                "osk_order" if v.len() == 32 => b.osk = v[1..].to_vec(),
                "potion_order" if v.len() == 10 => b.ingredients = v[1..].to_vec(),
                "kazakus" if matches!(v.len(), 12 | 13) => {
                    b.kazakus.insert(v[1], (v[2], v[3..].to_vec()));
                }
                "potion" if matches!(v.len(), 4 | 5) => {
                    if ids.insert(code(v[3]), v[3]).is_some() {
                        return Err(1);
                    }
                    let template = v.get(4).copied().unwrap_or("JAIL_504t3p");
                    b.potions.insert((template, v[1], v[2]), v[3]);
                }
                "trial_order" if v.len() == 10 => b.trials.order = v[1..].to_vec(),
                "trial" if v.len() == 7 => {
                    let name = v[6];
                    if ids.insert(code(name), name).is_some() {
                        return Err(1);
                    }
                    b.trials
                        .add(v[1], number(2)?, number(3)?, [v[4], v[5]], name);
                    for foreign in &mut b.other_spells {
                        foreign.insert(name);
                    }
                }
                "treant_family" if v.len() > 1 => b.treant_family.extend(v[1..].iter().copied()),
                "subtype" if v.len() >= 2 => b
                    .subtypes
                    .entry(v[1])
                    .or_default()
                    .extend(v[2..].iter().copied()),
                "overload_ids" => b.overload_ids.extend(v[1..].iter().copied()),
                "minion_sets" => {
                    for item in &v[1..] {
                        let (cid, set) = item.rsplit_once(':').ok_or(5)?;
                        b.minion_sets.insert(cid, set.parse().map_err(|_| 5)?);
                    }
                }
                "spell_entry" if v.len() == 3 => entries.push((v[1], v[2])),
                "watfin_names" if v.len() > 1 => b.watfin_names = v[1..].to_vec(),
                "watfin_label" if v.len() == 3 => {
                    b.watfin_labels.insert(v[1], v[2]);
                }
                "watfin_tribes" if v[1..] == amalgam::TYPES => {}
                "runed" if v.len() == 5 => {
                    if ids.insert(code(v[4]), v[4]).is_some() {
                        return Err(1);
                    }
                    b.add_runed(v[1], v[2], v[3], v[4])?;
                }
                "golem" if v.len() == 5 => {
                    if ids.insert(code(v[4]), v[4]).is_some() {
                        return Err(1);
                    }
                    b.add_golem(v[1], v[2], v[3], v[4])?;
                }
                "craft" if v.len() == 8 => {
                    crafts.push(craft::Recipe {
                        template: v[1],
                        first: v[2],
                        second: v[3],
                        name: v[4],
                        tribes: v[5],
                        neutral: v[6] == "1",
                        dormant_turns: number(7)?,
                    });
                }
                "card_roles" if v.len() == 3 => {
                    b.card_roles.insert(v[1], number(2)?);
                }
                "other_spell" if v.len() >= 2 => {
                    b.other_spells
                        .get_mut(number(1)? as usize)
                        .ok_or(1)?
                        .extend(v[2..].iter().copied());
                }
                "unknown_spell" => b.unknown_spells.extend(v[1..].iter().copied()),
                "paladin" => b.paladin.extend(v[1..].iter().copied()),
                "corpse_spenders" => b.corpse_spenders.extend(v[1..].iter().copied()),
                "native_kindred" => b.native_kindred.extend(v[1..].iter().copied()),
                "devourer" if v.len() >= 6 => {
                    let counts = [
                        v[2].parse().map_err(|_| 1)?,
                        v[3].parse().map_err(|_| 1)?,
                        v[4].parse().map_err(|_| 1)?,
                    ];
                    b.devourer
                        .extend(v[5..].iter().map(|&c| (c, (v[1], counts))));
                }
                "rune" if v[1] == "blood" => b.blood.extend(v[2..].iter().copied()),
                "rune" if v[1] == "unholy" => b.unholy.extend(v[2..].iter().copied()),
                "rune" if v[1] == "frost" => b.frost.extend(v[2..].iter().copied()),
                "coin" => b.coins.extend(v[1..].iter().copied()),
                "tier_aliases" if v.len() >= 3 => {
                    b.tier_aliases.insert(v[1], v[2..].to_vec());
                }
                "deck_identity" if v.len() == 3 => {
                    b.deck_ids.insert(v[1], v[2]);
                }
                "same_name" if v.len() >= 3 => {
                    b.same_name.extend(v[1..].iter().map(|&c| (c, v[1])))
                }
                "discovery_classes" => b.discovery_classes = v[1..].to_vec(),
                "latest" => b.latest.extend(v[1..].iter().copied()),
                "unclassified" => b.unclassified.extend(v[1..].iter().copied()),
                "rarity" => b.rarities.extend(v[2..].iter().map(|&c| (c, v[1]))),
                "card" if v.len() == 15 => {
                    if ids.insert(code(v[1]), v[1]).is_some_and(|x| x != v[1]) {
                        return Err(1);
                    }
                    let flags = flags(v[7]);
                    b.faces.insert(
                        v[1],
                        Face {
                            parts: None,
                            name: v[1],
                            card: cards::definition(v[1]),
                            kind: v[2],
                            cost: number(3)?,
                            atk: number(4)?.into(),
                            hp: number(5)?.into(),
                            dur: number(6)?,
                            flags,
                            school: v[8],
                            legend: v[9] == "1",
                            spell: number(10)?,
                            tribes: v[11],
                            cry: v[12] == "1",
                            cleave: v[13] == "1",
                            neutral: v[14] == "1",
                            echo: v[7].split(',').any(|k| k == "echo"),
                            printed_death: v[7].split(',').any(|k| k == "deathrattle"),
                            quest: v[7].split(',').any(|k| matches!(k, "quest" | "sidequest")),
                            combo: v[7].split(',').any(|k| k == "combo"),
                            casts_when_drawn: v[7].split(',').any(|k| k == "casts_when_drawn"),
                            magnetic: v[7].split(',').any(|k| k == "magnetic"),
                            outcast: v[7].split(',').any(|k| k == "outcast"),
                            grants_corpse: v[2] == "minion"
                                && !v[7].split(',').any(|k| k == "no_corpse"),
                        },
                    );
                }
                "deck" if v.len() == 32 => b.decks[(v[1] == "shaman") as usize] = v[2..].to_vec(),
                "pool" if v.len() >= 2 => {
                    let mut names = vec![];
                    for raw in &v[2..] {
                        // Every frozen menu has unit weight. Reject incompatible upgrades.
                        names.push(raw.strip_suffix(":1").ok_or(1)?);
                    }
                    if let Some(tier) = v[1].strip_prefix("cycle").filter(|_| !names.is_empty()) {
                        b.minion_tiers.insert(tier.parse().map_err(|_| 1)?, v[1]);
                    }
                    b.pools.insert(v[1], names);
                }
                "fragment" if v.len() == 14 => {
                    b.fragments.insert(v[1], Fragment::parse(&v)?);
                }
                "power_recipe" if matches!(v.len(), 5 | 7) => {
                    let mut options = Vec::new();
                    for pair in v[3..].chunks_exact(2) {
                        let name = pair[1];
                        if ids.insert(code(name), name).is_some() {
                            return Err(1);
                        }
                        let recipe = Recipe::new(&b, v[1], v[2], pair[0])?;
                        b.passive_powers.insert(name, recipe.passive(&b, name)?);
                        options.push(name);
                    }
                    b.power_recipes.insert((v[1], v[2]), options);
                }
                "recipe" if matches!(v.len(), 5 | 7) => {
                    let mut options = Vec::new();
                    for pair in v[3..].chunks_exact(2) {
                        let name = pair[1];
                        if ids.insert(code(name), name).is_some() {
                            return Err(1);
                        }
                        b.assembled
                            .insert(name, Recipe::new(&b, v[1], v[2], pair[0])?);
                        options.push(name);
                    }
                    b.recipes.insert((v[1], v[2]), options);
                }
                _ => return Err(1),
            }
        }
        if b.classes.len() != b.other_spells.len()
            || b.osk.len() != 31
            || b.ingredients.len() != 9
            || b.kazakus.len() != 4
            || b.potions.len() != 36 + 126 + 36
        {
            return Err(1);
        }
        b.install_originals()?;
        b.build_potions()?;
        b.prepare_spell_entries(entries)?;
        b.install_creations(crafts)?;
        for &(form, _) in b.devourer.values() {
            b.faces.get_mut(form).ok_or(1)?.card = Card {
                devourer: true,
                ..Card::script(corpses::devourer)
            };
        }
        // Derive once after all card programs are installed. Preserve catalogue
        // order and multiplicity. Never reroll a failed summon or transform.
        let beasts = b.pools["past_minion"]
            .iter()
            .copied()
            .filter(|c| {
                b.faces.get(c).is_some_and(|f| {
                    f.legend && f.tribes.split(',').any(|s| matches!(s, "beast" | "all"))
                })
            })
            .collect();
        b.pools.insert("past_legendary_beasts", beasts);
        let mut priest = Vec::new();
        let mut elementals = Vec::new();
        for &c in &b.pools["past_minion"] {
            let f = b.face(c)?;
            if f.legend && b.card_roles.get(c).is_some_and(|m| m & 1 != 0) {
                priest.push(c);
            }
            if f.tribes
                .split(',')
                .any(|t| matches!(t, "elemental" | "all"))
            {
                elementals.push(c);
            }
        }
        b.pools.insert("past_priest_legends", priest);
        b.pools.insert("past_elementals", elementals);
        for key in ["past_minion", "wave"] {
            let rows: Vec<_> = b
                .pools
                .get(key)
                .ok_or(1)?
                .iter()
                .copied()
                .filter(|c| {
                    b.faces
                        .get(c)
                        .is_some_and(|f| f.kind == "minion" && f.card.playable())
                })
                .collect();
            if rows.is_empty() {
                return Err(1);
            }
            b.playable_history.insert(key, rows);
        }
        if !["priest", "shaman"]
            .iter()
            .all(|c| b.discovery_classes.contains(c))
        {
            return Err(1);
        }
        if b.decks
            .iter()
            .any(|d| d.len() != 30 || d.iter().any(|c| !b.faces.contains_key(c)))
        {
            return Err(1);
        }
        Ok(b)
    }
}
#[derive(Clone)]
struct Piece {
    extras: Option<std::sync::Arc<Attachments>>,
    captivity: i32,
    boons: i32,
    crystal_base: bool,
    fixed_body: bool,
    jade_size: i32,
    immune_weapon: bool,
    entry_others: usize,

    cast_bonus: i32,
    added_tribe: Option<Name>,
    remaining: u8,
    limb_of: i32,
    f: &'static Face,
    atk: i64,
    hp: i64,
    max: i64,
    dur: i32,
    flags: i32,
    silent: bool,
    entered: i32,
    cost_origin: i32,
    order: i32,
    attacks: i32,
    used: i32,
    free: bool,
    freeze: bool,
    fire_locked: bool,
    attack_lock: [u8; 2],
    return_to: Option<Seat>,
    original_controller: Option<Seat>,
    freeze_through: i32,
    immune_attack_turn: i32,
    jailer_immune: bool,
    even_polarity: bool,
    infused_bonus: i32,
    shield_hits: u8,
    aura_health: i64,
    aura_attack: i64,
    mirror: bool,
    spell_mirror: bool,
    locked_until: [i32; 2],
    needs_other_play: bool,
    discount: i32,
    residence: i32,
    hand_entry_turn: i32,
    cast_when_drawn: bool,
    killer: Option<(Id, i32)>,
    fixed: Option<i32>,
    cost_lock: Option<Box<prices::CostLock>>,
    zero_turn: i32,
    health_cost_turn: i32,
    pay_health: bool,
    extra_aura_turn: u16,
    spell_bonus: i32,
    moonlight: i32,
    spell_base_value: Option<i32>,
    starting_owner: Option<Seat>,
    face_replaced: bool,
    played_by: Option<Seat>,
    temporary: bool,
    combined: bool,
    both_choices: bool,
    repeat_on_play: bool,
    repeat_on_cast: bool,
    prepared: i32,
    granted_prepare: bool,
    prep_discount: i32,
    known: bool,
    cooldown: i32,
    dormant: i32,
    cheap_turn: i32,
    aura: i32,
    herald_scale: i32,
    penalty: i32,
    progress: i32,
    quest_keys: u16,
    quest_parent: Id,
    quest_turn: i32,
    schools: u8,
    end_die: bool,
    doom: i32,
    attack_due: i32,
    combo_active: bool,
    outcast_active: bool,
    immune_until_start: bool,
    immune_turn: i32,
    mana_number: i32,
    cast_quote: i32,
    highest_in_hand: bool,
    turn_bonus: i64,
    avatar_waves: u8,
    weapon_growth: i64,
    shifter: Option<history::custody::Shifter>,
    burst_used: bool,
    frenzy_used: bool,
    completions: u8,
    turn_discount: i32,

    nightmare: bool,
    double_cry: bool,
    thaw: bool,
    hide_until_start: bool,
    reborn_full: bool,
    cannot_hit_hero_turn: i32,
    last_declaration_turn: i32,
    attacks_completed: i32,
    last_spell_hit: i32,
    spell_mana_lock: i32,

    copied: bool,
    wingman: bool,
    end_copies: usize,
    fragile: bool,
    hallucinations: u8,
}
impl Piece {
    fn new(f: &'static Face) -> Self {
        Self {
            extras: None,
            jade_size: 0,
            immune_weapon: f.card.aura == Aura::ImmuneWeapon,
            entry_others: 0,

            cast_bonus: 0,
            crystal_base: false,
            captivity: 0,
            boons: 0,
            fixed_body: false,
            added_tribe: None,
            remaining: if f.name == "CATA_550" {
                reserve::TOTAL
            } else {
                0
            },
            limb_of: 0,
            f,
            atk: f.atk,
            hp: f.hp,
            max: f.hp,
            dur: f.dur,
            flags: f.flags,
            silent: false,
            entered: 0,
            cost_origin: 0,
            order: 0,
            attacks: 0,
            used: 0,
            free: true,
            freeze: false,
            fire_locked: f.has_rule("AV_128"),
            attack_lock: [0; 2],
            return_to: None,
            original_controller: None,
            freeze_through: 0,
            immune_attack_turn: 0,
            jailer_immune: false,
            even_polarity: false,
            infused_bonus: 0,
            shield_hits: 0,
            aura_health: 0,
            aura_attack: 0,
            mirror: false,
            spell_mirror: false,
            locked_until: [0; 2],
            needs_other_play: false,
            discount: 0,
            residence: 0,
            hand_entry_turn: 0,
            cast_when_drawn: f.casts_when_drawn,
            killer: None,
            fixed: None,
            cost_lock: None,
            zero_turn: 0,
            health_cost_turn: 0,
            pay_health: false,
            extra_aura_turn: 0,
            spell_bonus: 0,
            moonlight: 0,
            spell_base_value: None,
            starting_owner: None,
            face_replaced: false,
            played_by: None,
            temporary: false,
            combined: false,
            both_choices: false,
            repeat_on_play: false,
            repeat_on_cast: false,
            prepared: 0,
            granted_prepare: false,
            prep_discount: 0,
            known: false,
            cooldown: 0,
            dormant: 0,
            cheap_turn: 0,
            aura: 0,
            herald_scale: 1,
            penalty: 0,
            progress: 0,
            quest_keys: 0,
            quest_parent: 0,
            quest_turn: 0,
            schools: 0,
            end_die: false,
            doom: 0,
            attack_due: 0,
            combo_active: false,
            outcast_active: false,
            immune_until_start: false,
            immune_turn: 0,
            mana_number: 0,
            cast_quote: 0,
            highest_in_hand: false,
            turn_bonus: 0,
            avatar_waves: 0,
            weapon_growth: 0,
            shifter: history::custody::Shifter::printed(f.name),
            burst_used: false,
            frenzy_used: false,
            completions: 0,
            turn_discount: 0,

            nightmare: false,
            double_cry: false,
            thaw: false,
            hide_until_start: matches!(
                f.name,
                "TRL_092" | "TRL_309" | "TTN_923" | "TRL_251" | "TOY_028" | "TRL_319"
            ),
            reborn_full: f.name == "CAP_800",
            cannot_hit_hero_turn: 0,
            last_declaration_turn: 0,
            attacks_completed: 0,
            last_spell_hit: 0,
            spell_mana_lock: 0,

            copied: false,
            wingman: false,
            end_copies: 0,
            fragile: false,
            hallucinations: 0,
        }
    }

    // One reward per attachment. Copied stats and aura refreshes bypass it.
    fn gain_stats(&mut self, atk: i64, hp: i64) {
        self.atk += atk;
        self.hp += hp;
        self.max += hp;
        self.champion_gain(atk, hp);
    }
    fn champion_gain(&mut self, atk: i64, hp: i64) {
        if self.name() == "AV_345" && !self.silent {
            self.atk += atk.max(0);
            self.max += hp.max(0);
            self.hp += hp.max(0);
        }
        if (atk > 0 || hp > 0) && !self.silent && self.name() == "JAIL_330" {
            self.atk += 1;
            self.hp += 1;
            self.max += 1;
        }
    }
    fn upgrade_hand(&mut self, name: Name, progress: i32) {
        let next = &book().faces[name];
        self.atk += next.atk - self.f.atk;
        self.hp += next.hp - self.f.hp;
        self.max += next.hp - self.f.hp;
        self.flags = (self.flags & !self.f.flags) | next.flags;
        self.f = next;
        // An upgrade keeps the original identity, unlike a transformation.
        self.progress = progress;
    }
    fn provides(&self, aura: Aura) -> bool {
        (self.f.card.aura == aura || self.f.second_aura() == Some(aura))
            && !self.silent
            && self.dormant == 0
            && self.hp > 0
    }
    fn local_cost(&self) -> i32 {
        self.stored_price(self.f.cost).min(i64::from(i32::MAX)) as i32
    }
    fn tribes(&self) -> impl Iterator<Item = Name> {
        self.f
            .tribes
            .split(',')
            .filter(|&x| x != "-")
            .chain(self.added_tribe)
    }
    fn balance_half(&self) -> bool {
        matches!(self.name(), "TLC_817t3" | "TLC_817t4")
    }
    fn is_wisp(&self) -> bool {
        matches!(
            self.name(),
            "CORE_CS2_231"
                | "CS2_231"
                | "EDR_851t"
                | "GIL_553t"
                | "GILA_BOSS_55t"
                | "OG_195c"
                | "VAN_CS2_231"
        )
    }
    fn typed(&self) -> bool {
        self.f.tribes != "-" || self.added_tribe.is_some()
    }
    fn tribe(&self, t: Name) -> bool {
        self.tribes().any(|x| x == t || x == "all")
    }
    fn has(&self, flag: i32) -> bool {
        self.flags & flag != 0
    }
    fn name(&self) -> Name {
        self.f.name
    }
}
#[derive(Clone)]
struct PlayReward {
    card: Id,
    source: Id,
    from_deck: bool,
    remaining: Vec<(Name, Id)>,
}
impl PlayReward {
    fn left_deck(&mut self, id: Id) {
        // Keep the offered name and its position. A later return to the deck
        // is not the original residence, even if the physical ID is unchanged.
        if self.from_deck {
            for (_, x) in &mut self.remaining {
                if *x == id {
                    *x = 0;
                }
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum HealExpiry {
    Turn,
    UntilUsed,
}

// Keep the original 20 slots stable for v5 and v6. Extension slots are
// contiguous pairs, seat zero first, never aliases of the other hand.
fn hand_slot(i: Seat, k: usize) -> i32 {
    if k < 10 {
        30 + i as i32 * 10 + k as i32
    } else {
        50 + 2 * i as i32 + (k - 10) as i32
    }
}
impl Side {
    // Grave also contains discarded cards and spent spells. Only destruction counts here.
    fn bury_destroyed(&mut self, id: Id) {
        self.destroyed_cards += 1;
        self.grave.push(id);
    }
    fn hand_space(&self) -> usize {
        self.hand_cap.saturating_sub(self.hand.len())
    }
}

#[derive(Clone, Default)]
struct Side {
    extras: Option<std::sync::Arc<CardHistory>>,
    role: usize,
    original_deck: std::sync::Arc<[Name]>,
    dragon_rush: bool,
    diverse_costs: Option<bool>,
    moonlight: i32,
    beatrix_pick: Option<Name>,
    dragon_deaths: Vec<Name>,
    elementals_played: u32,
    previous_elementals: u32,
    elemental_streak: i32,
    discards: u32,
    imp_rewards: u32,
    parity_hand: Vec<(Id, Name, i32)>,
    crystal_core: bool,
    warp_used: bool,
    starting_hand: Option<std::sync::Arc<[Name]>>,
    turn_draw: Option<draws::TurnDraw>,
    companions: companions::Companions,
    god_discount: i32,
    boon_count: usize,
    boons: i32,
    sisters: [usize; 3],
    rafaams_played: i32,
    tendrils: i32,
    launch_discount: i32,
    launches: u32,
    holy_total: i32,
    cast_schools: u8,
    completed_ritual: bool,
    minion_mana: i32,
    rattle_summons: i32,
    recruit_bonus: (i64, i64),
    shield_recruits: bool,
    last_play_cost: i32,
    last_play_mana: i32,
    last_play: Option<Name>,
    prices: Vec<(i32, Price)>,
    last_minion_play: Option<&'static Face>,
    played_minion: bool,
    previous_minion_play: bool,
    souls: usize,
    pay_with_enemy_health: bool,
    allowed_kind: Option<Name>,
    murloc_health: bool,
    spell_damage_this_turn: i64,
    friendly_death_turn: i32,
    played_quest: bool,
    quests: Vec<Id>,
    leyline: leyline::Upgrades,
    has_fragments: bool,
    burning: Vec<(Id, u8, bool)>,
    hero: Id,
    power: Id,
    extra_power: Option<Id>,
    saved_powers: Vec<Id>,
    future_attack: [i64; 2],
    weapon: Id,
    weapons_equipped: i32,
    deck: Vec<Id>,
    hand: Vec<Id>,
    board: Vec<Id>,
    grave: Vec<Id>,
    secrets: Vec<(Id, Secret)>,
    successful_draws: u32,
    total_draws: i32,
    total_plays: i32,
    destroyed_cards: i32,
    totems_summoned: i32,
    friendly_spell_casts: i32,
    one_mana_plays: i32,
    deaths: Vec<&'static Face>,
    reborn_deaths: Vec<usize>,
    deaths_at_start: usize,
    rush_has_charge: bool,
    deathrattles_this_turn: Vec<Effect>,
    // Only manual minion entries during the owner's most recent turn.
    played_entries: Vec<(Id, i32)>,
    turn_cards: Vec<replay::Record>,
    ammunae: Vec<i32>,
    armor: i32,
    armor_gain_turn: i32,
    armor_loss_turn: i32,
    armor_gained: i64,
    armor_this_turn: i64,
    mana: i32,
    mana_cap: i32,
    hand_cap: usize,
    chef_pending: bool,
    hamuul: Option<(i32, u8)>,
    mograine: Vec<i32>,
    max: i32,
    temp: i32,
    next_mana: i32,
    used: i32,
    owed: i32,
    overloaded_total: i32,
    full_health_rewards: u32,
    holy_shadow: u8,
    spells_finished: i32,
    nature_this_turn: i32,
    spell_last_turn: bool,
    locked: i32,
    herald: i32,
    herald_soldier: Option<Name>,
    imbue: i32,
    imbue_applied: i32,
    fatigue: i32,
    corpses: i32,
    eternal_lives: i32,
    undead_since_end: bool,
    deaths_at_end: usize,
    attacks: i32,
    dragon_discount: i32,
    healing: i32,
    convert_heal: Option<HealExpiry>,
    ancient: Option<Effect>,
    repeat_plays: u8,
    repeat_any: bool,
    yogg_used: bool,
    repeat_school: [bool; 7],
    skills: i32,
    eternal: Vec<Id>,
    jade: i32,
    coin: Option<&'static Face>,
    played_schools: u8,
    amirdrassil_uses: i32,
    previous_schools: u8,

    played: i32,
    non_rogue_cards: i32,
    spells_from_hand: Vec<replay::Record>,
    previous_spells: Vec<replay::Record>,
    outside_plays: i32,
    holy_casts: Vec<replay::Record>,
    // Preserve cast order across nested effects. Only completed casts can be replayed.
    cast_history: Vec<(Id, Name, bool)>,
    hand_cast_count: usize,
    combo_cards: i32,
    healed_turn: i32,
    restored_health: i64,
    healing_this_turn: i64,
    spell_mana_spent: i32,
    expensive_casts: u32,
    last_played_spell: Option<replay::Record>,
    last_played: Option<(Id, &'static Face)>,
    dragons_summoned: i32,
    pirates_summoned: i32,
    beasts_summoned: i32,
    minions_this_turn: u32,
    casts_at_turn_start: usize,
    hero_healed_turn: i32,
    discovered_turn: i32,
    hero_hit_turn: i32,
    solid_alibi: bool,
    wildfire: i64,

    repeat_draws: Vec<(Id, i32)>,
    hero_changed_turn: i32,
    own_health_changes: i32,
    corpses_spent: i32,
    hero_hits: i32,
    hero_damage: i64,
    previous_enemy_damage: i64,
    hero_attack_turn: i32,
    completed_hero_attacks: i32,
    fel_turn: i32,
    hand_fel_casts: i32,
    power_uses: i32,
    location_uses: i32,

    shuffles: i32,
    neptulon: bool,
    // Inject missing history only in rollback tests. Trade is never a shuffle.
    #[cfg(test)]
    unknown_shuffle: bool,

    hero_healing_blocked: bool,
    next_kindred: bool,
    skip_turns: u32,
    turns_started: i32,
    renferal_plays: usize,
    power_deadlines: Vec<i32>,
    played_dragon: bool,
    played_taunt: bool,
    played_undead: bool,
    blood_played: i32,
    played_names: Vec<Name>,
    one_cost_plays: Vec<Name>,
    two_mana_plays: i32,
    murloc_caves: i32,
    quest_rewards: std::collections::VecDeque<Name>,
    adaptations: Vec<Name>,
    mountain_start: usize,
    dusk: bool,
    gorishi: i32,
    damaged_this_turn: Vec<(Id, i32)>,
    tribes: Vec<Name>,
    previous_tribes: Vec<Name>,
    played_tribes: Vec<Name>,
    completed_types: Vec<(Name, Option<Name>)>,
    outside_demons: Option<Vec<Name>>,
    follow: Vec<(Id, Effect)>,
    trail_rewards: Vec<PlayReward>,
    next_tax: i32,
    next_play_tax: [i32; 2],
    timers: Vec<Timer>,
}
#[derive(Clone)]
enum Choice {
    Horror(Option<Name>),
    SecondLessonTarget(Id, Id),
    SetSecret,
    Vault(history::vault::Menu),
    Selection(history::selections::Menu),
    Artifact(history::artifacts::Menu),
    PastCast,
    AzeriteOx(Option<Name>),
    DragonEgg(i32),
    DiscountAndRepeat,
    WindowShopper(i32, i64, i64),
    DeckReward {
        quiver: bool,
    },
    Moonlit,
    SummonSelection,
    Invocation,
    DiscoverCast,
    ShadowVisions,
    Glimmer(Name),
    PainfulChoice,
    Cactus,
    Reflexes(bool),
    Fireheart,
    Counterfeit,
    PotionSize,
    TravelTour,
    CombinedDiscovery,
    RunedSize,
    RunedKey(Name),
    RunedPower(Name, Name),
    GolemSize,
    GolemKeyword(Name),
    GolemBody(Name, Name),
    PotionPart(Name, Option<Name>),
    Teach(Id, i32),
    Nzoth,
    SinfulRitual,
    Boon,
    Contraband,
    Alchemist(Vec<(i32, i32, i32)>),
    Hammer,
    Elise(Option<Name>, Option<Name>),
    ChooseTotem,
    Ammunition,
    Vendor,
    Bribe,
    Investigate,
    Augur(i32),
    Ignite,
    Mother,
    Informant(Id),
    ChooseSpellDestination,
    SpellDestination(Name, Vec<(Name, Option<Box<Piece>>)>),
    TrialPart(Option<Name>),
    TrialLength(Name, Name),
    DrawReward(draws::Reward),
    SplitSpell,
    Opening(Option<i32>),
    Gain(i32, bool),
    Protocol(Id, i32),
    Volley(bool, Vec<Id>),
    Grunty(Vec<Id>, Vec<Id>),
    Bartender,
    Plunder,
    Epoch,
    Amulet,
    Okani(i32),
    Holmes(Name, Vec<Name>),
    Challenge(Option<u8>),
    Griftah(Option<Name>),
    RecruitCopy,
    Rotate,
    Wrap,
    DragonWave,
    TurnDiscount,
    GainAtCost(i32),
    Spot(bool),
    Ring(bool),
    Scripture,
    Champions,
    Shard,
    SeenSpells(Vec<Name>),
    SwapSpells(Option<(Id, i32, Name)>),
    Volume(Vec<(Id, i32, Piece)>),
    Nightshade(bool),
    Sixes,
    Dragons(Option<Name>),
    LionStats(i32, u8),
    AdaptTeam(Vec<(Id, i32)>),
    Adapt {
        entry: i32,
        remaining: u8,
        first: Option<Name>,
    },
    CraftFirst(Name, i32),
    CraftFinish(i32),
    Companion,
    Leyline,
    RepeatSpell,
    TakeMinionAndHeal,
    SpendForStats,
    BuffOrSummon(u8),
    Stegodon,
    Raptor,
    FollowDiscovery,
    Copy(Seat),
    CopyHeldSpell,
    BasicPower,
    TradeDraw,
    DrawAllCopies,
    InspectTop,
    SkeletonKey,
    WantedPoster,
    PastArcane(u8),
    Remnant,
    Skill(i32, Vec<Name>),
    Aim(i32, Vec<Name>),
    Cataclysm(i32),
    Temporary(i32),
    Glaciate,
    Umbra,
    TauntGrant,
    Neon,
    LifeSource(bool),
    Shokk(u8),
    Reload(i32),
    Welcome,
    DragonReturn,
    IvoryKnight,
    Roar,
    CopyOnto(Id, i32),
    Nebula,
    Studies,
    Conflux,
    DiscoverForDeath(i32),
    RuneKeywords(i32),
    SecretPair,
    KeepUndead,
    CloneMinion,
    Trail,
    TakeFromDeck,
    ChooseEdge,
    Geddon,
    TemporaryFromDeck,
    BottomUnchosen,
    DeckMap,
    RemainingOffer {
        from_deck: bool,
    },
    ChooseTwoKeywords,
    DestroyMinions(u32),
    Hunter(u32),
    Treasure(Vec<Name>),
    Eudora(bool),
    BranchingPaths(bool),
    Devastation,
    Elements(bool),
    Stitch(i32, Vec<Name>),
    Illusion,
    Relic,
    Exile(u32),
    Assemble,
    Guess(Name),
    Gift([i32; 3], gifts::Delivery),
    Watfin(watfin::Offer),
    Theft(i32, u8),
    SummonCopy(i64, i64),
    DeckTop(Seat),
    DiscoverDeckTop(Seat),
    Crew(Id, i32, usize),
    InheritDeath(i32),
    FireInherited(i32),
    Flight(i32),
    DualSpell(i32),
    BottomBeast(usize),
    TopSpell,
    Pterrordax,
    Rewind(Box<Duel>, Action, u8),
}
#[derive(Clone)]
struct Pending {
    rewind: Option<(Box<Duel>, Action, Id, u8)>,
    player: Seat,
    after: Option<Effect>,
    completion: Option<Completion>,
    kind: Choice,
    source: Id,
    options: Vec<(Name, Id)>,
}
/// Choose once at game creation. Full preserves the original replay distribution.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum HistoricalPool {
    #[default]
    Full,
    Playable,
}

#[derive(Clone)]
pub struct Duel {
    single_turn: Option<Box<turn::Boundary>>,
    historical_pool: HistoricalPool,
    adjoining: Vec<(Id, i32, Name)>,
    // Scheduled turns, ending in the ordinary slot that must resume.
    turn_slots: std::collections::VecDeque<(Seat, Option<Box<controlled::Pilot>>)>,
    controlled: Option<Box<controlled::Pilot>>,
    request_control: Option<(Seat, Id, i32)>,
    request_end: Option<i32>,
    future_hands: Vec<(i32, Seat, Id, Vec<Id>)>,
    consumed: Vec<(Id, Seat, Id)>,
    disappeared: Vec<Id>,
    p: [Side; 2],
    e: Vec<Piece>,
    stored_minions: Vec<std::sync::Arc<Piece>>,
    prison_discards: Vec<prison::Discard>,
    active: Seat,

    turn: i32,
    turn_deaths: i32,
    order: i32,
    wait: Option<Pending>,
    reactions: std::collections::VecDeque<Reaction>,
    // Source attribution for effects which can put several cards into hand.
    effect_source: Id,
    auto_source: Option<(Id, Seat)>,
    borrowed_rule: Option<(Id, Name)>,
    repeating: Vec<Name>,
    #[cfg(test)]
    failure: diagnostics::Failure,
    #[cfg(test)]
    forger_offers: Vec<Vec<Name>>,
    #[cfg(test)]
    reject_summon: Option<Name>,
    #[cfg(test)]
    reject_transform: Option<Name>,
    #[cfg(test)]
    reject_gain: Option<Name>,
    reaction_count: usize,
    pass_grants_used: usize,
    // (child, original) only while a chain of deathrattle copies resolves.
    death_copies: Vec<(Id, Id)>,
    resolving_reactions: bool,
    has_reserve: bool,
    has_supplier: bool,
    watch_hero_attack: bool,
    has_fan: bool,
    has_fortunes: bool,
    has_damage_redirect: bool,
    pirate_copy: Option<Id>,
    has_genn: bool,
    supplies: Vec<supply::Supply>,
    defer_deaths: usize,
    rng: Random,
    pub winner: i32,
    pub(crate) events: Vec<[i64; 3]>,
    // Sparse indices into this step's trusted audit. The event's seat is
    // the only viewer when its target is still private.
    owner_only_events: Vec<usize>,
    step_log: Option<Vec<training::Event>>,
}
impl Duel {
    fn empty(scene: u32, seed: u32, first: u32) -> Checked<Self> {
        let mut d = Self {
            single_turn: None,
            historical_pool: HistoricalPool::Full,
            p: std::array::from_fn(|i| Side {
                role: (scene as usize - 4) ^ i,
                mana_cap: 10,
                hand_cap: 10,
                ..Side::default()
            }),
            e: vec![],
            stored_minions: Vec::new(),
            prison_discards: vec![],
            active: first as usize - 1,

            turn: 1,
            turn_deaths: 0,
            order: 0,
            wait: None,
            reactions: Default::default(),
            turn_slots: Default::default(),
            controlled: None,
            request_control: None,
            request_end: None,
            future_hands: Vec::new(),
            consumed: Vec::new(),
            disappeared: Vec::new(),
            adjoining: Vec::new(),
            effect_source: 0,
            auto_source: None,
            borrowed_rule: None,
            repeating: Vec::new(),
            #[cfg(test)]
            failure: Default::default(),
            #[cfg(test)]
            forger_offers: vec![],
            #[cfg(test)]
            reject_summon: None,
            #[cfg(test)]
            reject_transform: None,
            #[cfg(test)]
            reject_gain: None,
            reaction_count: 0,
            pass_grants_used: 0,
            death_copies: Vec::new(),
            resolving_reactions: false,
            has_reserve: false,
            has_supplier: false,
            watch_hero_attack: false,
            has_fan: false,
            has_fortunes: false,
            has_damage_redirect: false,
            pirate_copy: None,
            has_genn: false,
            supplies: vec![],
            defer_deaths: 0,
            rng: Random::new(seed),
            winner: 0,
            events: vec![],
            owner_only_events: vec![],
            step_log: None,
        };
        d.alloc("GAME_005")?;
        Ok(d)
    }
    pub fn new(scene: u32, seed: u32, first: u32) -> Checked<Self> {
        Self::new_with_pool(scene, seed, first, HistoricalPool::Full)
    }
    pub fn new_with_pool(
        scene: u32,
        seed: u32,
        first: u32,
        historical_pool: HistoricalPool,
    ) -> Checked<Self> {
        if !(1..=2).contains(&first) || !(4..=5).contains(&scene) {
            return Err(1);
        }
        let first_class = scene as usize - 4;
        let mut d = Self::empty(scene, seed, first)?;
        d.historical_pool = historical_pool;
        for i in 0..2 {
            let role = first_class ^ i;
            d.starting_hero(i, role)?;
            d.selected_deck(i, &book().decks[role], None, None)?;
        }
        d.finish_opening_decks()?;
        Ok(d)
    }
    // Before-deal hooks run after both original decks have been allocated
    // and shuffled. Only original cards supply opening hooks.
    fn finish_opening_decks(&mut self) -> Checked {
        let declares = |i: Seat| {
            self.p[i]
                .deck
                .iter()
                .any(|&x| self.e[x].name() == "JAIL_504")
        };
        match (declares(0), declares(1)) {
            (true, false) => self.active = 1,
            (false, true) => self.active = 0,
            _ => {}
        }
        for i in [self.active, 1 - self.active] {
            if self.p[i].original_deck.contains(&"SW_448")
                && self.p[i].original_deck.iter().all(|&c| {
                    book()
                        .face(c)
                        .is_ok_and(|f| f.kind != "spell" || f.school == "shadow")
                })
            {
                self.install(i, "EX1_625t")?;
            }
            if self.p[i].hamuul.is_some() {
                self.order += 1;
                self.p[i].hamuul = Some((self.order, 0));
                self.imbue(i)?;
            }
        }
        for i in [self.active, 1 - self.active] {
            let sources: Vec<_> = self.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| {
                    matches!(
                        self.e[x].name(),
                        "TIME_020" | "TIME_875t" | "JAIL_384" | "JAIL_397" | "CATA_EVENT_110"
                    ) && self.e[x].original_for(i)
                })
                .collect();
            for source in sources {
                if self.e[source].name() == "TIME_020" {
                    self.p[i].deck.retain(|&x| x != source);
                    self.disappeared.push(source);
                    continue;
                }
                if self.e[source].name() == "TIME_875t" {
                    self.p[i].deck.retain(|&x| x != source);
                    self.insert_shuffled(i, 1 - i, source, false);
                    continue;
                }
                if self.e[source].name() == "JAIL_397" {
                    let pick = self.p[i].beatrix_pick.ok_or(5)?;
                    self.shuffle_generated(i, i, std::iter::repeat_n((pick, None), 10))?;
                    continue;
                }
                if self.e[source].name() == "CATA_EVENT_110" {
                    self.p[i].deck.retain(|&x| x != source);
                    self.shuffle_generated(i, i, essences::NAMES.into_iter().map(|c| (c, None)))?;
                    continue;
                }
                let originals = self.p[i].deck.clone();
                let mut inserted = false;
                for x in originals {
                    if self.p[i].deck.len() >= 99 {
                        break;
                    }
                    if x == source || !self.e[x].f.legend {
                        continue;
                    }
                    let copy = self.alloc(self.e[x].name())?;
                    self.e[copy] = self.e[x].physical_copy();
                    self.e[copy].copied = true;
                    let position = self.rng.below(self.p[i].deck.len() + 1);
                    self.p[i].deck.insert(position, copy);
                    inserted = true;
                }
                self.p[i].shuffles += i32::from(inserted);
            }
        }
        for i in [self.active, 1 - self.active] {
            let guaranteed = self.p[i]
                .deck
                .iter()
                .filter(|&&x| self.e[x].f.main_quest())
                .count();
            if guaranteed > if i == self.active { 3 } else { 4 } {
                return Err(5);
            }
            if guaranteed > 0 {
                self.p[i].deck.sort_by_key(|&x| !self.e[x].f.main_quest());
            }
            self.deal_opening(i);
        }
        self.check_parity();
        self.mulligan(None);
        Ok(())
    }
    fn deal_opening(&mut self, i: Seat) {
        let p = &mut self.p[i];
        p.hand = p
            .deck
            .drain(..if i == self.active { 3 } else { 4 })
            .collect();
    }
    fn role(&self, i: Seat) -> usize {
        self.p[i].role
    }
    fn alloc(&mut self, name: Name) -> Checked<Id> {
        let f = book().face(name).inspect_err(|_| {
            #[cfg(test)]
            {
                self.failure.at("face", name, self.effect_source);
            }
        })?;
        let id = self.e.len();
        self.has_supplier |= matches!(name, "TLC_241" | "WW_333");
        self.has_genn |= name == "CATA_615";
        self.e.push(Piece {
            cost_origin: self.order,
            ..Piece::new(f)
        });
        Ok(id)
    }
    pub fn actor(&self) -> Seat {
        self.wait.as_ref().map_or(self.active, |w| w.player)
    }
    pub fn visible_events(&self, seat: Seat) -> impl Iterator<Item = &[i64; 3]> {
        self.events
            .iter()
            .enumerate()
            .filter_map(move |(index, row)| {
                (row[1] == seat as i64 + 1 || !self.owner_only_events.contains(&index))
                    .then_some(row)
            })
    }
    fn event(&mut self, k: i32, i: Seat, a: impl Into<i64>) {
        self.events.push([k.into(), i as i64 + 1, a.into()])
    }
    fn at(&self, t: i32) -> Id {
        match t {
            0 => 0,
            1 | 2 => self.p[owner(t)].hero,
            10..=26 => self.p[owner(t)].board[t as usize % 10],
            30..=49 => self.p[t as usize / 10 - 3].hand[t as usize % 10],
            50..=53 => self.p[(t as usize - 50) / 2].hand[10 + t as usize % 2],
            _ => unreachable!(),
        }
    }
    fn side(&self, id: Id) -> Seat {
        if self.p[0].hero == id || self.p[0].board.contains(&id) {
            0
        } else {
            1
        }
    }
    fn minions(&self, i: Seat) -> Vec<Id> {
        self.p[i]
            .board
            .iter()
            .copied()
            .filter(|&id| self.e[id].f.kind == "minion" && self.e[id].dormant == 0)
            .collect()
    }
    fn all(&self) -> Vec<Id> {
        [self.minions(0), self.minions(1)].concat()
    }
    fn characters(&self, i: Seat) -> Vec<Id> {
        let mut v = vec![self.p[i].hero];
        v.extend(self.minions(i));
        v
    }
    fn controlled(&self, i: Seat, c: Name) -> bool {
        self.p[i]
            .board
            .iter()
            .chain([&self.p[i].weapon])
            .any(|&id| id != 0 && self.e[id].name() == c)
    }
    fn mul(&self, i: Seat) -> i32 {
        1 << (self.p[i].herald / 2).min(2)
    }
    fn pick(&mut self, key: &str, n: usize, replace: bool) -> Checked<Vec<Name>> {
        let b = book();
        let rows = if self.historical_pool == HistoricalPool::Playable
            && matches!(key, "past_minion" | "wave")
        {
            b.playable_history.get(key)
        } else {
            b.pools.get(key)
        }
        .ok_or(5)?;
        if replace && !rows.is_empty() {
            return Ok((0..n).map(|_| rows[self.rng.below(rows.len())]).collect());
        }
        Ok(self.pick_from(rows.clone(), n))
    }
    fn pick_from<T>(&mut self, mut v: Vec<T>, n: usize) -> Vec<T> {
        let mut ret = vec![];
        for _ in 0..n {
            if v.is_empty() {
                break;
            }
            let j = self.rng.below(v.len());
            ret.push(v.remove(j));
        }
        ret
    }
    fn sample<T: Copy>(&mut self, items: &[T], n: usize) -> Vec<T> {
        let n = n.min(items.len());
        // Match random.sample's switch between its pool and index-set algorithms.
        let mut threshold = 21;
        if n > 5 {
            let mut size = 1;
            while size < 3 * n {
                size *= 4;
            }
            threshold += size;
        }
        if items.len() <= threshold {
            let mut v = items.to_vec();
            return (0..n)
                .map(|_| v.swap_remove(self.rng.below(v.len())))
                .collect();
        }
        let mut sel = vec![];
        while sel.len() < n {
            let j = self.rng.below(items.len());
            if !sel.contains(&j) {
                sel.push(j)
            }
        }
        sel.into_iter().map(|j| items[j]).collect()
    }
    pub(crate) fn audit(&self) -> Vec<i32> {
        let mut data = vec![self.rng.index as i32, self.e.len() as i32];
        for p in &self.p {
            data.extend([p.fatigue, p.hero as i32, p.power as i32, p.weapon as i32]);
            for zone in [&p.deck, &p.hand, &p.board, &p.grave] {
                data.push(zone.len() as i32);
                for &id in zone {
                    data.extend([id as i32, code(self.e[id].name())])
                }
            }
        }
        if self.p.iter().any(|p| !p.secrets.is_empty()) {
            for p in &self.p {
                data.push(p.secrets.len() as i32);
                for &(id, _) in &p.secrets {
                    data.extend([id as i32, code(self.e[id].name())]);
                }
            }
        }
        if self.p.iter().any(|p| !p.quests.is_empty()) {
            data.push(-8);
            for p in &self.p {
                data.push(p.quests.len() as i32);
                data.extend(p.quests.iter().map(|&id| id as i32));
            }
        }
        if self.p.iter().any(|p| !p.extra().void_cards.is_empty()) {
            data.push(-9);
            for p in &self.p {
                data.push(p.extra().void_cards.len() as i32);
                for &id in &p.extra().void_cards {
                    data.extend([id as i32, code(self.e[id].name())]);
                }
            }
        }
        for &(source, owner, x) in &self.consumed {
            data.extend([
                -12,
                source as i32,
                owner as i32 + 1,
                x as i32,
                code(self.e[x].name()),
            ]);
        }
        for (due, i, src, held) in &self.future_hands {
            data.extend([-11, *i as i32 + 1, *due, *src as i32, held.len() as i32]);
            for &x in held {
                data.extend([x as i32, code(self.e[x].name())]);
            }
        }
        let mut count = None;
        for (id, e) in self.e.iter().enumerate() {
            for spell in e.taught_spells() {
                let index = *count.get_or_insert_with(|| {
                    data.extend([-10, 0]);
                    data.len() - 1
                });
                data[index] += 1;
                data.extend([id as i32, code(spell)]);
            }
        }
        if self.p.iter().any(|p| p.extra_power.is_some()) {
            data.push(-3);
            for p in &self.p {
                data.push(i32::from(p.extra_power.is_some()));
                if let Some(x) = p.extra_power {
                    data.push(x as i32);
                }
            }
        }
        data
    }
}

// Most cards and players never allocate this optional state. Branches and
// physical copies share it until one of them changes a field.

#[derive(Default, Clone)]
struct Attachments {
    playback: Option<Box<prison::Playback>>,
    stored_material: Option<std::sync::Arc<Piece>>,
    snapshot: Option<std::sync::Arc<[Piece]>>,
    fortune_top: Option<(Id, Name)>,
    carved: Option<Name>,
    second_carved: Option<Name>,
    halkias: u8,
    forcing_attack: bool,
    rocking: u8,
    watercolor: bool,
    seen_attack: Option<i64>,
    casting_after_spell: bool,
    digits: Option<[i32; 3]>,
    cutter: Option<(i32, Id, i32)>,
    floop: bool,
    rightmost: bool,
    honorable_death: bool,
    barrage_depth: u8,
    absorbed: Option<Id>,
    redirected_to: Option<Id>,
    stored: Option<Name>,
    corrupt_source: Option<Id>,
    loot_partner: Option<(Id, i32)>,
    stat_bonus: Option<(i64, i64)>,
    discard_link: Option<(Id, i32)>,
    held_hammer: Option<(i64, i64)>,
    manastorm: Option<i32>,
    granted_rattles: Vec<Effect>,
    infections: Vec<(Seat, Id, i32)>,
    targeted: Vec<replay::Record>,
    extra_targets: Vec<history::extra_targets::ExtraTarget>,
    spell_kills: Vec<Name>,
    lackey_base: bool,
    ship_parts: Vec<Name>,
    printed_growth: Option<(i64, i64)>,
    automaton_entry: Option<(Seat, i32)>,
    sleep_progress: i32,
    infuse_attack: i64,
    cursed_by: Vec<(Id, i32)>,
    claimed: Vec<(Id, i32)>,
    hunt: Option<(Seat, i32)>,
    shaffar: bool,
    friendly_cast_targets: Vec<(Id, i32)>,
    pro_gamer: Option<u8>,
    remembered_spells: Vec<replay::Record>,
    stored_deck_cards: Vec<Id>,
    rat_sleep: Option<u8>,
    tide_ring: bool,
    additional_attacks: i32,
    until_start_attack: [i32; 2],
    held_upgrades: i32,
    discount_two_turn: Option<i32>,
    drain_turn: Option<i32>,
    display_name: Option<Name>,
    held_cry: Option<Name>,
    magnets: Vec<Name>,
    weapon_rewards: Vec<Effect>,
    portal_id: Option<Id>,
    captive: Option<(Id, i32)>,
    returns: Vec<Name>,
    stolen_minions: Vec<Id>,
    held_spell_costs: Vec<i32>,
    one_cost_turn: Option<i32>,
    drawn_turn: Option<i32>,
    uluu: Option<[u8; 2]>,
    poison_turn: Option<i32>,
    audio_bots: Vec<Id>,
    discarded_cards: Vec<Id>,
    fan_target: Option<(Id, i32)>,
    stationary: bool,
    inspired_turn: Option<i32>,
    amulet: Option<(i32, bool)>,
    okani: Option<Name>,
    pacified_cry: Option<i32>,
    dark_gifts: Vec<u8>,
    immune_until_owner: Option<(Seat, i32)>,
    fire_spell_damage: i32,
    copied_from: Option<Id>,
    echo_copy: bool,
    wind_turn: Option<i32>,
    shadow_reflection: bool,
    haunted: u8,
    eggs: Vec<(Id, i32)>,
    discarded_merchandise: Vec<Id>,
    stiltstepper: Option<(i32, i32)>,
}
impl Piece {
    fn extra(&self) -> &Attachments {
        static EMPTY: std::sync::LazyLock<Attachments> = std::sync::LazyLock::new(Default::default);
        self.extras.as_deref().unwrap_or_else(|| &*EMPTY)
    }
    fn extra_mut(&mut self) -> &mut Attachments {
        std::sync::Arc::make_mut(self.extras.get_or_insert_with(Default::default))
    }
}

#[derive(Default, Clone)]
struct CardHistory {
    harth_used: bool,
    priest_galakrond: bool,
    invokes: u32,
    spore_minions: Vec<Name>,
    eruption_upgrades: i32,
    hoppers: i32,
    outside_minions: Vec<Name>,
    permanent_attack: i64,
    egg_deaths: Vec<(usize, usize)>,
    last_cards: Vec<replay::Record>,
    plays: std::sync::Arc<Vec<replay::Record>>,
    last_friendly_spell: Option<replay::Record>,
    next_both: bool,
    other_choice: Option<Name>,
    last_enemy_spell: Option<replay::Record>,
    last_big_spell: Option<replay::Record>,
    spell_plays: Vec<history::chronicle::Cast>,
    small_plays: Vec<Name>,
    rommath_used: bool,
    fire_streak: u8,
    conduct_turn: Option<i32>,
    bloodbloom: Option<i32>,
    stampede: (i32, i32),
    turn_cards: bool,
    portal_bonus: Option<i64>,
    portal_members: Vec<Id>,
    curse_count: i32,
    vistas: Vec<(i32, Id, usize)>,
    cast_next_draw: u8,
    steward_grants: usize,
    bonelord: Option<(i32, i32)>,
    combo_total: i32,
    photographed: bool,
    developed: bool,
    endless_plagues: bool,
    plagues_shuffled: i32,
    paladin_plays: i32,
    next_draw_discount: i32,
    next_spell_copies: usize,
    next_spell_drain: bool,
    spell_drain_turn: Option<i32>,
    nature_whelps: usize,
    watch_posts: usize,
    power_damage: i64,
    draenei_copies: [u8; 2],
    draenei_flags: i32,
    draenei_rush: i32,
    draenei_mana: i32,
    draenei_hero: i32,
    draenei_debt: i32,
    biologists: Vec<Id>,
    eight_eights: u8,
    odyn: i64,
    totem_attack: i64,
    treant_bonus: i64,
    aegwynn: i32,
    jotun: i32,
    jotun_turn: Option<i32>,
    discarded_cards: Vec<replay::Record>,
    double_battlecries: bool,
    free_spells_next_turn: bool,
    borrowed: Vec<(Id, i32)>,
    power_armor: i32,
    next_power_damage: i64,
    elemental_drain: bool,
    mech_rush: bool,
    bone_piles: Vec<Name>,
    launched_ships: Vec<(Name, Vec<Name>)>,
    next_freeze: bool,
    power_attack: i64,
    power_tax: (i32, i32),
    last_draenei: Option<Name>,
    lackeys: bool,
    digs: i32,
    dig_depth: u8,
    dig_max: u8,
    earthen: i64,
    played_overloads: i32,
    expensive_spell_turn: Option<i32>,
    peddler_guesses: Vec<(Id, Name, Vec<Name>)>,
    forged: bool,
    swap_power_back: bool,
    broken_weapons: Vec<Name>,
    own_turn_hits: i32,
    relic_level: i32,
    own_turn_damage: i64,
    thoridal: Option<(i32, i32)>,
    jade_displays: i64,
    automatons: i64,
    next_beasts: i32,
    next_draenei: i32,
    zerg_attack: i32,
    draenei_attacks: u32,
    protect_dragons: Option<i32>,
    next_triple_cry: bool,
    copy_next_enemy: u32,
    time_travel: Vec<(i32, Vec<(Seat, Id)>)>,
    runi_cry: Option<i32>,
    elusive_until_start: bool,
    spells_no_heroes: Option<i32>,
    next_spell_power: (i32, i32),
    next_fire_power: i32,
    no_overload: Option<i32>,
    ash_draw: (i32, i32),
    armor_minions: (i32, u8),
    corpse_turn: Option<i32>,
    murloc_turn: Option<i32>,
    crusader_turn: Option<i32>,
    invert_turn: Option<i32>,
    wind_turn: Option<i32>,
    next_nature: i32,
    asteroid_bonus: i32,
    rhythms: Vec<(i32, i32, Id, Name)>,
    zarimi: bool,
    edge_turn: Option<i32>,
    health_turn: Option<i32>,
    outcast_plays: i32,
    death_refresh: i32,
    dew_process: i32,
    battlecry_tax: i32,
    void_cards: Vec<Id>,
    void_orders: Vec<i32>,
    issued_spells: Vec<[Id; 3]>,
    manastorm: Vec<(i32, Id)>,
    armor_deadlines: Vec<(i32, i32, Id)>,
    end_deliveries: Vec<(Id, Effect)>,
    triggered_secrets: Vec<Name>,
    secrets_played: i32,
    lunar_deadlines: Vec<i32>,
    hand_deadlines: Vec<(i32, Id, i32, Name)>,
    corrupted_plays: Vec<Name>,
    played_old_god: bool,
    old_god_discount: i32,
    saved_hands: Vec<(Id, Vec<Id>)>,
    investigations: Vec<Name>,
    contraband: Vec<Name>,
    disco: Vec<Id>,
}
impl Side {
    fn extra(&self) -> &CardHistory {
        static EMPTY: std::sync::LazyLock<CardHistory> = std::sync::LazyLock::new(Default::default);
        self.extras.as_deref().unwrap_or_else(|| &*EMPTY)
    }
    fn extra_mut(&mut self) -> &mut CardHistory {
        std::sync::Arc::make_mut(self.extras.get_or_insert_with(Default::default))
    }
}

impl Side {
    fn pop_saved_hand(&mut self) -> Option<(Id, Vec<Id>)> {
        if self.extra().saved_hands.is_empty() {
            None
        } else {
            self.extra_mut().saved_hands.pop()
        }
    }
    fn take_disco(&mut self) -> Vec<Id> {
        if self.extra().disco.is_empty() {
            vec![]
        } else {
            std::mem::take(&mut self.extra_mut().disco)
        }
    }
    fn take_end_deliveries(&mut self) -> Vec<(Id, Effect)> {
        if self.extra().end_deliveries.is_empty() {
            vec![]
        } else {
            std::mem::take(&mut self.extra_mut().end_deliveries)
        }
    }
}
