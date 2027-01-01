//! Historical cards reachable through specific standard generation effects.
use super::*;
mod afterlife;
pub(super) mod aimed;
mod amber;
pub(super) mod amulets;
mod armory;
pub(super) mod artifacts;
pub(super) mod awakening;
mod battlecries;
mod branches;
mod brewers;
mod brood;
mod caravan;
mod carnival;
pub(super) mod chronicle;
mod classic;
mod clues;
mod colossal;
mod combat;
mod concoctions;
mod crystals;
pub(super) mod custody;
mod cycles;
mod deathwatch;
mod demons;
pub(super) mod derivatives;
mod discovery;
mod dragons;
mod draw;
pub(super) mod drinks;
mod dungeoneers;
mod editions;
mod encore;
pub(super) mod epochs;
mod escorts;
mod eudora;
mod exchange;
mod exiles;
pub(super) mod expeditions;
pub(super) mod extra_targets;
mod fixed;
mod flashback;
mod forms;
mod fortunes;
mod frozen;
mod giants;
mod growth;
mod harth;
mod healing;
mod hunting;
mod iconic;
mod inspire;
pub(super) mod keepsakes;
mod kin;
mod knights;
mod legacies;
mod legends;
pub(super) mod lessons;
mod limited;
pub(super) mod listeners;
mod magnets;
mod masks;
mod material;
mod menus;
pub(super) mod mysteries;
mod nature;
mod nostalgia;
mod one_cost;
mod packets;
mod passives;
mod payment;
mod persistent;
mod plagues;
mod portal;
pub(super) mod primes;
mod professions;
mod providers;
pub(super) mod quickdraw;
mod raiders;
pub(super) mod rally;
mod redirect;
mod relics;
pub(super) mod remains;
mod remembrance;
mod remix;
pub(super) mod responders;
pub(super) mod responses;
mod rewards;
mod ritual;
mod roster;
pub(super) mod rotating;
mod runi;
pub(super) mod selections;
mod sentries;
mod simple;
mod spellbooks;
mod starships;
mod stealth;
pub(super) mod stock;
mod strength;
mod supply;
mod targets;
mod tavish;
mod tickets;
mod tokens;
pub(super) mod tours;
mod transforms;
mod travelers;
mod treasures;
mod turns;
mod ungoro;
mod ungoro_choices;
mod upgrades;
mod upkeep;
mod valley;
pub(super) mod vault;
pub(super) mod volleys;
mod watchers;
pub(super) mod wave;
mod winds;
mod wishes;
mod zephrys;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "TID_077" | "TTN_459" | "OG_308" => Card::default(), // intrinsic cost and attack kill reward
        "JAM_030" => Card::default(),                        // price follows the current deck size
        "TRL_300" => Card::default(), // intrinsic_cost tracks actual spell mana paid.
        // Printed keywords, spell damage and adjacent strikes live on the face.
        "AT_101" | "GVG_070" | "CFM_666" | "CS1_069" | "CS2_187" | "DAL_085" | "DRG_073"
        | "DRG_079" | "DRG_310" | "EX1_028" | "EX1_563" | "FP1_008" | "GIL_545" | "ICC_032"
        | "LOOT_137" | "LOOT_315" | "NEW1_023" | "OG_145" | "SCH_310" | "ULD_274" | "CS3_021"
        | "CS2_200" | "CS2_201" | "GVG_044" | "AT_087" | "AT_095" | "AT_114" | "BOT_603"
        | "BOT_604" | "BT_423" | "DRG_061" | "EX1_032" | "EX1_522" => Card::default(),
        "OG_300" | "CFM_634" => Card::default(), // attack_rewards checks the actual killing exchange.
        "GIL_156" => Card::default(),            // wounded attack restriction
        "GIL_646" | "YOP_035" => Card::default(), // power multiplier and damage cap
        "AT_113" => Card::default().on(Window::ManualPower, Gain("CS2_152")),
        "AV_129" => Card::default().on(Window::Damaged, TeamAttack(1)),
        "BRM_019" => Card::default().on(Window::Damaged, SummonIfAlive("BRM_019")),
        "UNG_087" => Card::default().on(Window::Damaged, OwnHeroDamage(3)),
        "EX1_004" => Card::default().on(Window::End, Priestess),
        "OG_158" => Card::default().on(Window::Death, BuffRandomAlly),
        "OG_179" => Card::default().on(Window::Death, RandomEnemy(1)),
        "REV_952" => Card::default().on(Window::Death, GivePair("CS2_101t", false)),
        "RLK_957" => Card::default().on(Window::Death, Banshee),
        "RLK_609" => Card::default().on(Window::FireFinished, AllDamage(1)),
        "SCH_231" => Card {
            spellburst: BuffSelf(2, 0),
            ..Card::default()
        },
        "REV_839" => Card::default().on(Window::End, BuffSelf(0, 1)),
        "NEW1_012" | "WON_031" => Card::default().on(Window::SpellFinish, BuffSelf(1, 0)),
        "CS2_235" => Card::default().on(Window::MinionHealed, Draw(1)),
        "CS3_014" => Card::default().on(Window::Overheal, Draw(1)),
        "EX1_001" => Card::default().on(Window::CharacterHealed, BuffSelf(2, 0)),
        "VAC_512" | "AT_026" => Card {
            mirror_to_hero: true,
            ..Card::default()
        },
        "AT_082" => Card::default().on(Window::ManualPower, BuffSelf(1, 0)),
        "AT_059" => Card::default().on(Window::ManualPower, EmptyHandShot),
        "AV_137" => Card::default().on(Window::OpponentSpellFinish, Summon("AV_137")),
        "BOT_031" | "CFM_646" | "EX1_029" => Card::default().on(Window::Death, DamageHero(2)),
        "BOT_059" => Card::default().on(Window::Damaged, Armor(2)),
        "CFM_691" | "WON_067" => Card::default().on(Window::Death, JadeGolem),
        "CFM_343" | "WON_303" => Card::play(JadeGolem),
        "GIL_667" => Card::default().on(Window::Death, HealHero(6)),
        "CFM_120" => Card::default().on(Window::Death, HealHeroes(4)),
        "FP1_001" => Card::default().on(Window::Death, HealOpponent(5)),
        "OG_147" => Card::default().on(Window::Death, HealOpponent(8)),
        "GVG_069" => Card::play(HealHero(8)),
        "OG_234" | "WON_315" => Card::script(|g, Play { i, t, .. }| {
            g.heal(i, t, 5);
            Ok(())
        })
        .target(Target::Character),
        "EX1_593" => Card::play(DamageHero(3)),
        "ICC_468" => Card::default().on(Window::Declared, DamageHero(2)),
        "SCH_616" => Card::default().on(Window::Declared, Draw(2)),
        "KAR_036" => Card::default().on(Window::SpellFinish, BuffSelf(0, 1)),
        "BOT_910" => Card::play(BuffHand(2, 2)),
        "BRM_024" | "CFM_671" => Card::script(|g, Play { i, id, .. }| {
            let j = 1 - i;
            let crusher = g.rule_name(id) == "BRM_024";
            let boosted = if crusher {
                g.e[g.p[j].hero].hp <= 15
            } else {
                g.characters(j).iter().any(|&x| g.e[x].freeze)
            };
            if boosted {
                let n = if crusher { 3 } else { 2 };
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "MIS_306" | "EX1_243" => Card::script(|g, Play { i, id, .. }| {
            g.overload(i, if g.e[id].name() == "MIS_306" { 4 } else { 2 });
            Ok(())
        }),
        "YOP_022" => Card::script(|g, Play { i, t, .. }| {
            g.overload(i, 1);
            if t != 0 {
                g.buff(t, 3, 3);
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "AT_043" => Card::script(|g, Play { i, id, .. }| {
            for x in g.p[i].hand.clone() {
                g.discard_hand_card(i, x);
            }
            g.reactions
                .push_back(Reaction::Effect(i, id, CommunionMana));
            Ok(())
        }),
        "BAR_313" => Card::play(BuffSelf(3, 3)).when(Condition::Healed),
        "UNG_848" => Card::play(OtherMinionsEffect(2)),
        "KAR_061" => Card::play(DrawTribes),
        "CS2_147" | "DRG_054" | "EX1_015" | "EX1_284" => Card::play(Draw(1)),
        "OG_151" => Card::default().on(Window::Death, AllDamage(1)),
        "KAR_029" => Card::default().on(Window::Death, Draw(1)),
        "EX1_097" => Card::default().on(Window::Death, AllCharacterDamage(2)),
        "EX1_399" => Card::default().on(Window::Damaged, BuffSelf(3, 0)),
        "DS1_055" => Card::play(HealAllies(2)),
        "UNG_100" => Card::script(|g, Play { i, id, .. }| {
            g.adapt_offer(i, id, g.e[id].residence, 1, Option::None);
            Ok(())
        }),
        "DMF_111" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_bonus += 3;
                g.e[t].extra_mut().drain_turn = Some(g.turn);
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("demon")),
        "CS2_152" | "EX1_116t" | "GIL_682t" => Card::default(),
        "CS2_151" => Card::play(Summon("CS2_152")),
        "EX1_116" | "GIL_682" => Card::script(|g, Play { i, id, .. }| {
            let token = if g.rule_name(id) == "GIL_682" {
                "GIL_682t"
            } else {
                "EX1_116t"
            };
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, OpponentToken(token)));
            }
            Ok(())
        }),
        _ => {
            return amber::definition(name)
                .or_else(|| lessons::definition(name))
                .or_else(|| mysteries::definition(name))
                .or_else(|| brewers::definition(name))
                .or_else(|| plagues::definition(name))
                .or_else(|| magnets::definition(name))
                .or_else(|| fortunes::definition(name))
                .or_else(|| remix::definition(name))
                .or_else(|| deathwatch::definition(name))
                .or_else(|| tickets::definition(name))
                .or_else(|| starships::definition(name))
                .or_else(|| carnival::definition(name))
                .or_else(|| healing::definition(name))
                .or_else(|| runi::definition(name))
                .or_else(|| payment::definition(name))
                .or_else(|| raiders::definition(name))
                .or_else(|| clues::definition(name))
                .or_else(|| frozen::definition(name))
                .or_else(|| travelers::definition(name))
                .or_else(|| amulets::definition(name))
                .or_else(|| sentries::definition(name))
                .or_else(|| escorts::definition(name))
                .or_else(|| keepsakes::definition(name))
                .or_else(|| inspire::definition(name))
                .or_else(|| editions::definition(name))
                .or_else(|| giants::definition(name))
                .or_else(|| armory::definition(name))
                .or_else(|| caravan::definition(name))
                .or_else(|| encore::definition(name))
                .or_else(|| exiles::definition(name))
                .or_else(|| hunting::definition(name))
                .or_else(|| tours::definition(name))
                .or_else(|| epochs::definition(name))
                .or_else(|| quickdraw::definition(name))
                .or_else(|| one_cost::definition(name))
                .or_else(|| concoctions::definition(name))
                .or_else(|| chronicle::definition(name))
                .or_else(|| awakening::definition(name))
                .or_else(|| artifacts::definition(name))
                .or_else(|| rally::definition(name))
                .or_else(|| vault::definition(name))
                .or_else(|| legacies::definition(name))
                .or_else(|| relics::definition(name))
                .or_else(|| remembrance::definition(name))
                .or_else(|| nostalgia::definition(name))
                .or_else(|| nature::definition(name))
                .or_else(|| packets::definition(name))
                .or_else(|| passives::definition(name))
                .or_else(|| persistent::definition(name))
                .or_else(|| portal::definition(name))
                .or_else(|| rewards::definition(name))
                .or_else(|| redirect::definition(name))
                .or_else(|| professions::definition(name))
                .or_else(|| primes::definition(name))
                .or_else(|| ritual::definition(name))
                .or_else(|| roster::definition(name))
                .or_else(|| simple::definition(name))
                .or_else(|| strength::definition(name))
                .or_else(|| upgrades::definition(name))
                .or_else(|| targets::definition(name))
                .or_else(|| kin::definition(name))
                .or_else(|| supply::definition(name))
                .or_else(|| battlecries::definition(name))
                .or_else(|| branches::definition(name))
                .or_else(|| brood::definition(name))
                .or_else(|| combat::definition(name))
                .or_else(|| colossal::definition(name))
                .or_else(|| classic::definition(name))
                .or_else(|| afterlife::definition(name))
                .or_else(|| exchange::definition(name))
                .or_else(|| extra_targets::definition(name))
                .or_else(|| custody::definition(name))
                .or_else(|| cycles::definition(name))
                .or_else(|| demons::definition(name))
                .or_else(|| derivatives::definition(name))
                .or_else(|| discovery::definition(name))
                .or_else(|| dragons::definition(name))
                .or_else(|| draw::definition(name))
                .or_else(|| forms::definition(name))
                .or_else(|| fixed::definition(name))
                .or_else(|| flashback::definition(name))
                .or_else(|| growth::definition(name))
                .or_else(|| limited::definition(name))
                .or_else(|| legends::definition(name))
                .or_else(|| material::definition(name))
                .or_else(|| menus::definition(name))
                .or_else(|| turns::definition(name))
                .or_else(|| ungoro::definition(name))
                .or_else(|| ungoro_choices::definition(name))
                .or_else(|| watchers::definition(name))
                .or_else(|| tokens::definition(name))
                .or_else(|| transforms::definition(name))
                .or_else(|| treasures::definition(name))
                .or_else(|| eudora::definition(name))
                .or_else(|| knights::definition(name))
                .or_else(|| iconic::definition(name))
                .or_else(|| harth::definition(name))
                .or_else(|| stealth::definition(name))
                .or_else(|| spellbooks::definition(name))
                .or_else(|| valley::definition(name))
                .or_else(|| providers::definition(name))
                .or_else(|| responders::definition(name))
                .or_else(|| selections::definition(name))
                .or_else(|| stock::definition(name))
                .or_else(|| aimed::definition(name))
                .or_else(|| responses::definition(name))
                .or_else(|| expeditions::definition(name))
                .or_else(|| listeners::definition(name))
                .or_else(|| upkeep::definition(name))
                .or_else(|| drinks::definition(name))
                .or_else(|| remains::definition(name))
                .or_else(|| crystals::definition(name))
                .or_else(|| wishes::definition(name))
                .or_else(|| zephrys::definition(name))
                .or_else(|| masks::definition(name))
                .or_else(|| winds::definition(name))
                .or_else(|| tavish::definition(name))
                .or_else(|| rotating::definition(name))
                .or_else(|| dungeoneers::definition(name))
                .or_else(|| wave::definition(name))
                .or_else(|| volleys::definition(name))
        }
    })
}
