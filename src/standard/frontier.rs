//! The Final Frontier. Its cost override applies to the physical discovery,
//! not to copies or to later cards of the same name.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Action {
    Bot,
    Recruit,
    Dragonlord,
    Mechathun,
    Blood,
    BloodCopies,
    DiscardAll,
    Discard(u8),
    Tier(i32),
    Expansions([i32; 3], usize),
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use self::Action::*;
    use Effect::Frontier;
    Some(match name {
        "ULD_193" | "ULD_721" | "UNG_806" | "UNG_852" | "OG_141" | "DMF_070" | "AV_141t"
        | "AT_120" | "CORE_EX1_586" | "SW_062" | "VAC_439" | "BT_155t" | "REV_375t"
        | "TOY_601t2" | "NX2_033" | "TID_712" | "TID_712t" | "TID_712t2" => Card::default(),
        "BT_155" => Card::default().on(Window::Death, Effect::SummonAtSource("BT_155t")),
        "CORE_REV_375" => Card::default().on(Window::Death, Effect::SummonAtSource("REV_375t")),
        "ETC_086" => Card::default().on(Window::Death, Effect::EnemyEffect(3, false)),
        "OG_317" => Card::default().on(Window::Death, Frontier(Dragonlord)),
        "BOT_424" => Card::default().on(Window::Death, Frontier(Mechathun)),
        "TRL_541" => Card::default().on(Window::Death, Frontier(Blood)),
        "TRL_541t" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[i].hero, 3);
            g.deaths()
        }),
        "DAL_553" => Card::default().on(Window::End, Effect::FromPool("cycle6")),
        "OG_042" => Card::default().on(Window::End, Frontier(Recruit)),
        "TOY_601" | "TOY_601t" => Card::default().on(Window::End, Frontier(Bot)),
        "CFM_308" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.gain_armor(i, 10);
            }
            if !first || both {
                g.p[i].refresh_mana(g.p[i].max);
            }
            Ok(())
        })
        .target(Target::Choose),
        "CORE_MAW_034" => Card::script(|g, Play { i, id, .. }| {
            let deck = std::mem::take(&mut g.p[i].deck);
            g.p[i].grave.extend(deck);
            g.e[id].jailer_immune = true;
            Ok(())
        }),
        "ONY_004" => Card::play(Effect::SummonMany("ONY_001t", 6)),
        "CORE_REV_906" | "REV_906" | "REV_906t" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.rule_name(id) == "REV_906t" {
                6 + g.e[id].infused_bonus
            } else {
                5
            };
            g.split_hits(i, id, n)
        }),
        "OG_134" => Card::script(|g, Play { i, .. }| {
            g.cast_pool_sequence(i, "any_spell", g.p[i].hand_cast_count.min(30) as u8)
        }),
        "DMF_188" => Card::script(|g, Play { i, .. }| {
            for c in g.p[i].extra().corrupted_plays.clone() {
                let x = g.gain(i, c)?;
                g.e[x].zero_turn = g.turn;
            }
            Ok(())
        }),
        "WORK_043" => Card::play(Frontier(Expansions([0; 3], 0))),
        "OG_133" => Card::script(|g, Play { i, .. }| {
            let deaths = g.p[i]
                .deaths
                .iter()
                .enumerate()
                .filter_map(|(k, f)| f.printed_death.then_some(k))
                .collect();
            g.reactions.push_back(Reaction::ReturnReborn(
                i,
                Box::new(summons::Returns::without_attack(deaths)),
            ));
            Ok(())
        }),
        "ULD_304" => Card::script(|g, Play { i, id, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "spell" {
                    let n = g.cost(i, x);
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Frontier(Tier(n))));
                }
            }
            Ok(())
        }),
        "NEW1_030" | "CS3_036" | "LEG_CS3_036" => Card::script(|g, Play { i, id, .. }| {
            let mut count = 0;
            for x in [g.minions(0), g.minions(1)].concat() {
                if x != id && g.e[x].hp > 0 {
                    g.destroy_by(id, x);
                    count += 1;
                }
            }
            g.deaths()?;
            let discard = if g.rule_name(id) != "NEW1_030" {
                Discard(count)
            } else {
                DiscardAll
            };
            g.reactions
                .push_back(Reaction::Effect(i, id, Frontier(discard)));
            Ok(())
        }),
        _ => return None,
    })
}

impl Action {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use self::Action::*;
        match self {
            Bot => g.summon_then(i, "TOY_601t2", 1, reactions::GroupReward::RandomAttack),
            Recruit => g.pull_from_deck(i, |_| true, 0)?,
            Mechathun => {
                let p = &g.p[i];
                if p.board.is_empty() && p.hand.is_empty() && p.deck.is_empty() {
                    g.finish(i as i32 + 1);
                }
            }
            Dragonlord => {
                let dragons: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
                    .collect();
                for (n, x) in dragons.into_iter().enumerate() {
                    if g.p[i].board.len() >= 7 {
                        break;
                    }
                    g.p[i].hand.retain(|&z| z != x);
                    g.retire_hand_entry(i, x);
                    g.recruit(i, i, x, k.saturating_add(n))?;
                }
            }
            Blood => {
                for seat in 0..2 {
                    g.shuffle_generated(i, seat, std::iter::once(("TRL_541t", None)))?;
                }
            }
            BloodCopies => {
                for _ in 0..2 {
                    g.shuffle_generated(i, i, std::iter::once(("TRL_541t", None)))?;
                }
            }
            DiscardAll => {
                for x in g.p[i].hand.clone() {
                    g.discard_hand_card(i, x);
                }
            }
            Discard(n) => {
                for _ in 0..n {
                    g.discard_one(i, Effect::DiscardRandom);
                }
            }
            Tier(n) => {
                if g.p[i].board.len() < 7 {
                    g.summon_from_tier(i, n, 1)?;
                }
            }
            Expansions(mut used, n) => {
                if g.p[i].board.len() >= 7 {
                    return Ok(());
                }
                let mut choices = vec![];
                for &x in &g.p[i].deck {
                    let e = &g.e[x];
                    if e.f.kind != "minion" {
                        continue;
                    }
                    let b = book();
                    let set = *b
                        .minion_sets
                        .get(e.name())
                        .or_else(|| b.minion_sets.get(b.printing(e.name())))
                        .ok_or(5)?;
                    if !used[..n].contains(&set) {
                        choices.push((x, set));
                    }
                }
                if !choices.is_empty() {
                    let (x, set) = choices[g.rng.below(choices.len())];
                    used[n] = set;
                    g.p[i].deck.retain(|&z| z != x);
                    g.recruit(i, i, x, usize::MAX)?;
                    if n + 1 < used.len() {
                        g.reactions.push_back(Reaction::Effect(
                            i,
                            id,
                            Effect::Frontier(Expansions(used, n + 1)),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

// Printed Whelp subtype in this catalogue, independent of Dragon tribe changes.
pub(super) fn whelp(c: Name) -> bool {
    matches!(
        c,
        "BOT_066"
            | "BRM_004"
            | "CATA_132t"
            | "CATA_210t"
            | "CATA_464"
            | "CATA_484"
            | "CATA_556"
            | "DRG_054"
            | "EX1_116t"
            | "FIR_927"
            | "ONY_001t"
            | "RLK_915"
            | "TIME_045"
            | "TIME_056"
            | "TOY_386"
            | "TTN_718"
            | "WW_819"
    )
}

impl Duel {
    pub(super) fn substitute_hands(&mut self, i: Seat, id: Id, target: Id) -> bool {
        if self.e[id].name() != "TID_712" || self.e[id].silent || !self.living(i, id) {
            return false;
        }
        let mut found = false;
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if matches!(e.name(), "TID_712t" | "TID_712t2") && e.hp > 0 && e.dormant == 0 {
                self.reactions
                    .push_back(Reaction::NeptulonHand(i, x, e.order, target));
                found = true;
            }
        }
        found
    }
}
