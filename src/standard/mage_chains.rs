//! Follow-ups of historical Mage spells. Capture draw receipts and targets
//! at the point specified by the spell, and resolve later rewards in order.
use super::*;
impl Piece {
    pub(super) fn update_mana_rank(&mut self, max: i32) {
        match self.name() {
            "BAR_044" | "BAR_044t" if max >= 10 => self.upgrade_hand("BAR_044t2", 0),
            "BAR_044" if max >= 5 => self.upgrade_hand("BAR_044t", 0),
            "BAR_536" | "BAR_536t" if max >= 10 => self.upgrade_hand("BAR_536t2", 0),
            "BAR_536" if max >= 5 => self.upgrade_hand("BAR_536t", 0),
            "BAR_305" | "BAR_305t" if max >= 10 => self.upgrade_hand("BAR_305t2", 0),
            "BAR_305" if max >= 5 => self.upgrade_hand("BAR_305t", 0),
            _ => {}
        }
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Target::*;
    Some(match c {
        "JAM_031" => Card::script(|g, Play { i, t, .. }| {
            g.e[t].fragile = true;
            g.copy_current(i, t, usize::MAX).map(|_| ())
        })
        .target(SpellMinion),
        "GDB_305" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), true), usize::MAX)
        }),
        "DRG_321" | "SCH_348" => Card::script(excess).target(SpellMinion),
        "TRL_317" => Card::script(blast),
        "BAR_546" => Card::script(|g, Play { i, .. }| {
            g.p[i].wildfire += 1;
            Ok(())
        }),
        "SW_462" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, prices::Price::NextFire);
            Ok(())
        }),
        "WW_377" => Card::script(heatwave).target(EnemySpellMinion),
        "AV_282t" | "AV_282t3" | "AV_282t5" | "DED_517t" | "DEEP_002t" | "DEEP_002t2"
        | "DEEP_002t3" => Card::default(),
        "REV_845" => Card::default().on(Window::Death, Effect::RandomEnemy(2)),
        "AV_282" | "AV_282t2" | "AV_282t4" | "DEEP_002" | "REV_505" | "BOT_254" => {
            Card::script(summons)
        }
        "TTN_476" | "TOY_037" | "GIFT_02" | "TOY_374" | "BT_021" => Card::script(discover),
        "ETC_535" | "LOOT_103" | "LOOT_103t1" | "LOOT_103t2" => Card::script(generate),
        "TRL_310" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, prices::Price::NextElemental);
            Ok(())
        }),
        "REV_504" => Card::script(|g, Play { i, .. }| {
            g.p[i].solid_alibi = true;
            Ok(())
        }),
        "BAR_305" | "BAR_305t" | "BAR_305t2" => Card::script(flurry),
        "MIS_302" => Card::script(|g, Play { i, t, .. }| {
            g.freeze_target(t);
            g.copy_current(i, t, usize::MAX).map(|_| ())
        })
        .target(SpellMinion),
        "TSC_056" => Card::script(|g, Play { t, .. }| {
            g.e[t]
                .extra_mut()
                .granted_rattles
                .push(Effect::AllDamage(3));
            Ok(())
        })
        .target(SpellMinion),
        "ICC_823" | "SCH_352" | "GVG_005" | "AV_116" => Card::script(copy),
        "BAR_542" | "GIL_548" | "VAC_431" | "TOY_371" | "TSC_055" | "WW_425" => Card::script(draw),
        "MIS_107" | "VAC_520" | "VAC_520t" | "VAC_520t2" | "JAM_002" | "ETC_528" => {
            Card::script(missiles)
        }
        "REV_840" | "LOOT_172" | "VAC_953" => Card::script(wave),
        "TTN_477" => Card::script(hit)
            .target(SpellCharacter)
            .hand(HandAction::Forge("TTN_477t1")),
        "BT_291" | "DEEP_031" | "LOE_002" | "LOE_002t" | "TOY_377" | "TTN_477t1" | "REV_601"
        | "REV_601t" | "RLK_843" => Card::script(hit).target(SpellCharacter),
        "BRM_003" => Card {
            costs_less_per_death: true,
            ..Card::script(hit).target(SpellCharacter)
        },
        "TRL_313" | "DRG_106" | "OG_086" => Card::script(hit).target(SpellMinion),
        "DED_517" => Card::script(hit).target(EnemySpellMinion),
        "GDB_456" => Card::script(hit).target(EnemySpellCharacter),
        _ => return Option::None,
    })
}

fn excess(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let side = g.side(t);
    let board = &g.p[side].board;
    let Some(pos) = board.iter().position(|&x| x == t) else {
        return Ok(());
    };
    let eligible = |x: Id| g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0;
    if !eligible(t) {
        return Ok(());
    }
    // Partition the source quote once, before target shields and immunity.
    let mut packets = Vec::with_capacity(board.len());
    if g.e[id].name() == "SCH_348" {
        let n = i64::from(g.spell(i, 4));
        packets.push((t, n));
        let extra = n - g.e[t].hp;
        if extra > 0 {
            for x in g.neighbors(side, pos) {
                if x != 0 && eligible(x) {
                    packets.push((x, extra));
                }
            }
        }
    } else {
        let mut left = i64::from(g.spell(i, 8));
        let mut cursor = pos;
        let dir = if left <= g.e[t].hp || pos == 0 {
            1
        } else if pos + 1 == board.len() || g.rng.below(2) == 0 {
            -1
        } else {
            1
        };
        while let Some(&x) = board.get(cursor) {
            if left <= 0 || !eligible(x) {
                break;
            }
            let n = left.min(g.e[x].hp);
            packets.push((x, n));
            left -= n;
            cursor = cursor.wrapping_add_signed(dir);
        }
    }
    let mut drains = [0; 7];
    for (k, (x, n)) in packets.into_iter().enumerate() {
        drains[k] = g.deal_from(i, id, x, n);
    }
    if g.board_flags(i, id) & DRAIN != 0 {
        g.drain_group(i, id, drains);
    }
    Ok(())
}
fn blast(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let amount = g.spell(i, 2);
    let mut count = 0;
    let mut drains = [0; 14];
    for (k, x) in g.all().into_iter().enumerate() {
        let hp = g.e[x].hp;
        if hp <= 0 {
            continue;
        }
        drains[k] = g.deal_from(i, id, x, amount);
        if drains[k] > hp && g.active == i {
            count += 1;
        }
    }
    if g.board_flags(i, id) & DRAIN != 0 {
        g.drain_group(i, id, drains);
    }
    g.deaths()?;
    for _ in 0..count {
        g.reactions
            .push_back(Reaction::Effect(i, id, Effect::GainRandom("toki_generate")));
    }
    Ok(())
}
fn heatwave(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if g.e[id].hand_entry_turn == g.turn {
        return g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), true), usize::MAX);
    }
    let Some(k) = g.p[1 - i].board.iter().position(|&x| x == t) else {
        return Ok(());
    };
    let [left, right] = g.neighbors(1 - i, k);
    let n = g.spell(i, 2);
    let mut drains = [0; 3];
    for (k, x) in [left, t, right].into_iter().enumerate() {
        if x != 0 && g.e[x].dormant == 0 && g.e[x].f.kind == "minion" && g.e[x].hp > 0 {
            drains[k] = g.deal_from(i, id, x, n);
        }
    }
    if g.board_flags(i, id) & DRAIN != 0 {
        g.drain_group(i, id, drains);
    }
    Ok(())
}
fn no_minions(g: &Duel, i: Seat) -> bool {
    !g.p[i].deck.iter().any(|&x| g.e[x].f.kind == "minion")
}
fn summons(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let (first, next) = match c {
        "AV_282" => ("AV_282t", Effect::Gain("AV_282t2")),
        "AV_282t2" => ("AV_282t3", Effect::Gain("AV_282t4")),
        "AV_282t4" => return g.spawn_by_card(i, i, "AV_282t5", usize::MAX),
        "DEEP_002" => {
            let chosen = ["DEEP_002t", "DEEP_002t2", "DEEP_002t3"][g.rng.below(3)];
            return g.spawn_by_card(i, i, chosen, usize::MAX);
        }
        "REV_505" => {
            g.summon_then(i, "REV_845", 2, reactions::GroupReward::None);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Armor(4)));
            return Ok(());
        }
        _ => {
            let tier = g.spell_base(i, id, 2).max(0);
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Mage(i, id, Follow::Tier(tier)));
            }
            return Ok(());
        }
    };
    g.spawn_by_card(i, i, first, usize::MAX)?;
    g.reactions.push_back(Reaction::Effect(i, id, next));
    Ok(())
}
fn generate(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let n = match g.e[id].name() {
        "ETC_535" => {
            for pool in ["toki_elemental1", "toki_elemental2", "toki_elemental3"] {
                for c in g.pick(pool, 1, true)? {
                    g.gain(i, c)?;
                }
            }
            return Ok(());
        }
        "LOOT_103" => 1,
        "LOOT_103t1" => 2,
        _ => 3,
    };
    for c in g.pick("toki_generate", n, true)? {
        g.gain(i, c)?;
        if g.p[i].has_fragments {
            g.settle_fragments()?;
        }
    }
    Ok(())
}
fn discover(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let (key, choice) = match g.e[id].name() {
        "TTN_476" => {
            let pool = book().pools["any_spell"]
                .iter()
                .copied()
                .filter(|c| {
                    let bit = casting::school_bit(book().faces[c].school);
                    bit != 0 && g.p[i].cast_schools & bit == 0
                })
                .collect();
            let picks = g.pick_from(pool, 3);
            g.names(Choice::Gain(0, false), id, picks);
            return Ok(());
        }
        "TOY_037" => ("toki_secrets", Choice::GainAtCost(1)),
        "GIFT_02" => ("toki_gift", Choice::Temporary(0)),
        "BT_021" if no_minions(g, i) => {
            for x in g.pick("toki_font", 3, false)? {
                g.gain(i, x)?;
            }
            return Ok(());
        }
        "BT_021" => ("toki_font", Choice::Gain(0, false)),
        "TOY_374" => (g.class_pool(i, "creature")?, Choice::Spot(true)),
        _ => return Err(5),
    };
    let picks = g.pick(key, 3, false)?;
    g.names(choice, id, picks);
    Ok(())
}
fn flurry(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let n = match g.e[id].name() {
        "BAR_305" => 1,
        "BAR_305t" => 2,
        _ => 3,
    };
    let mut targets = g.minions(1 - i);
    targets.sort_unstable();
    if targets.len() > n {
        targets = g.sample(&targets, n);
    }
    for t in targets {
        g.freeze_target(t);
    }
    Ok(())
}
fn copy(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    match c {
        "ICC_823" => {
            let mut candidates: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .collect();
            if let Some(price) = candidates.iter().map(|&x| g.quoted_cost(i, x)).min() {
                candidates.retain(|&x| g.quoted_cost(i, x) == price);
                let x = candidates[if candidates.len() == 1 {
                    0
                } else {
                    g.rng.below(candidates.len())
                }];
                g.copy_to_hand(i, x)?;
            }
        }
        "AV_116" => {
            for n in 7..=10 {
                let ids: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell" && g.quoted_cost(i, x) == n)
                    .collect();
                if !ids.is_empty() {
                    let x = ids[g.rng.below(ids.len())];
                    g.copy_to_hand(i, x)?;
                }
            }
        }
        _ => {
            for t in g.minions(i) {
                let x = g.alloc(g.e[t].name())?;
                if c == "SCH_352" {
                    g.set_stats(x, 1, 1);
                    g.e[x].set_cost(1);
                }
                g.give(i, x);
            }
        }
    }
    Ok(())
}
fn draw(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    use draws::Reward;
    let (n, reward) = match g.e[id].name() {
        "BAR_542" => (2, Reward::RefreshSpells),
        "GIL_548" => (3, Reward::DiscardSpells),
        "VAC_431" => (1, Reward::SummonSpellCost),
        "TOY_371" if no_minions(g, i) => (3, Reward::DiscountThree),
        "TOY_371" => return g.draw_sequence(i, 3),
        "WW_425" => {
            if let Some(x) = g.tutor_matching(i, false, |e| {
                e.f.kind == "spell" && e.f.school == "arcane" && e.name() != "WW_425"
            }) {
                g.p[i].repeat_draws.push((x, g.e[x].residence));
            }
            return Ok(());
        }
        _ => {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.tribe("mech"));
            g.reactions
                .push_back(Reaction::Mage(i, id, Follow::MechDiscount));
            return Ok(());
        }
    };
    draws::Group::start(g, i, id, n, reward)
}
fn missiles(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    match c {
        "JAM_002" => {
            for n in (1..=5).rev() {
                g.reactions
                    .push_back(Reaction::Mage(i, id, Follow::Star(n)));
            }
        }
        "ETC_528" => {
            let n = g.p[i]
                .cast_history
                .iter()
                .filter(|&&(_, name, done)| done && name == c)
                .count()
                + 2;
            for _ in 0..n {
                g.reactions.push_back(Reaction::Mage(i, id, Follow::Beam));
            }
        }
        _ => {
            let n = if c == "MIS_107" {
                if no_minions(g, i) {
                    6
                } else {
                    3
                }
            } else {
                2
            };
            g.split_damage(i, id, g.spell(i, n), HitTargets::EnemyMinions)?;
            let next = match c {
                "VAC_520" => "VAC_520t",
                "VAC_520t" => "VAC_520t2",
                _ => return Ok(()),
            };
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Gain(next)));
        }
    }
    Ok(())
}
fn wave(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let n = if c == "LOOT_172" {
        let deck: Vec<_> = g.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| g.e[x].f.kind == "spell")
            .collect();
        if deck.is_empty() {
            return Ok(());
        }
        let x = deck[g.rng.below(deck.len())];
        g.e[x].local_cost()
    } else {
        2
    };
    let before = g.turn_deaths;
    let targets = g.all();
    g.perform(i, id, Effect::AllDamage(g.spell(i, n)), usize::MAX)?;
    g.deaths()?;
    if c == "VAC_953" && before == g.turn_deaths {
        g.reactions
            .push_back(Reaction::Mage(i, id, Follow::Wave(before)));
    }
    if c == "REV_840" {
        for t in targets {
            if g.e[t].hp <= 0 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon("REV_845")));
            }
        }
    }
    Ok(())
}
fn hit(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let n = match c {
        "LOE_002t" | "DEEP_031" => 6,
        "BT_291" => 5,
        "BRM_003" | "TRL_313" => 4,
        "DRG_106" => 2,
        "RLK_843" => 2 + i32::from(g.p[i].max >= 8),
        "GDB_456" if g.p[i].previous_elementals == 0 => {
            return g.perform(i, id, Effect::RandomEnemy(g.spell(i, 4)), usize::MAX)
        }
        "GDB_456" => 4,
        "DED_517" => 8,
        "OG_086" => {
            let n = g.p[i].mana;
            g.consume_mana(i, n);
            g.quest_event(i, "DRG_323", n);
            g.reactions
                .push_back(Reaction::Mage(i, id, Follow::Forbidden(t, g.e[t].order, n)));
            return Ok(());
        }
        _ => 3,
    };
    let ape = c == "BT_291" && no_minions(g, i);
    let dragon = c == "DRG_106" && g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon"));
    let hp = g.e[t].hp;
    let damage = g.deal_from(i, id, t, g.spell(i, n));
    g.lifesteal(i, id, damage);
    let killed = g.e[t].f.kind == "minion" && hp > 0 && g.e[t].hp <= 0;
    g.deaths()?;
    let after = match c {
        "LOE_002" => Follow::ShuffleTorch,
        "TOY_377" if killed => {
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Summon("CS2_033")));
            return Ok(());
        }
        "REV_601t" => {
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Gain("REV_601")));
            return Ok(());
        }
        "DED_517" if damage > hp => Follow::Goo(damage - hp),
        "TTN_477t1" => {
            g.reactions
                .push_back(Reaction::Mage(i, id, Follow::Again(t, g.e[t].order)));
            Follow::Spells(2)
        }
        "TTN_477" => Follow::Spells(1),
        "DEEP_031" => {
            g.reactions
                .push_back(Reaction::Mage(i, id, Follow::Tier(6)));
            Follow::Bottom
        }
        _ if ape => Follow::Tier(5),
        _ if dragon => Follow::Dragon,
        _ => return Ok(()),
    };
    g.reactions.push_back(Reaction::Mage(i, id, after));
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Follow {
    Star(i32),
    Forbidden(Id, i32, i32),
    Beam,
    ShuffleTorch,
    Tier(i32),
    Bottom,
    Spot,
    Dragon,
    Goo(i64),
    Spells(usize),
    Again(Id, i32),
    Wave(i32),
    MechDiscount,
}
impl Follow {
    pub(super) fn run(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        let prev = std::mem::replace(&mut g.effect_source, id);
        let result = self.apply(g, i, id);
        g.effect_source = prev;
        result
    }
    fn apply(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        match self {
            Self::Forbidden(t, entry, n) if g.e[t].order == entry && g.living(g.side(t), t) => {
                g.ability_damage(i, id, t, g.spell(i, n));
                g.deaths()?;
            }
            Self::Star(n) => {
                let targets = g.minions(1 - i);
                if !targets.is_empty() {
                    let x = targets[g.rng.below(targets.len())];
                    g.ability_damage(i, id, x, g.spell(i, n));
                    g.deaths()?;
                }
            }
            Self::Beam => {
                g.perform(i, id, Effect::RandomEnemy(g.spell(i, 2)), usize::MAX)?;
                g.deaths()?;
            }
            Self::Wave(before) if before == g.turn_deaths => {
                g.perform(i, id, Effect::AllDamage(g.spell(i, 2)), usize::MAX)?;
                g.deaths()?;
            }
            Self::ShuffleTorch => g.shuffle_generated(i, i, std::iter::once(("LOE_002t", None)))?,
            Self::Tier(n) => g.summon_from_tier(i, n, 1)?,
            Self::Bottom => {
                let p = &mut g.p[i];
                let k = p.deck.len().saturating_sub(6);
                p.grave.extend(p.deck.drain(k..));
            }
            Self::Spot if no_minions(g, i) => {
                let opts = g.pick(g.class_pool(i, "creature")?, 3, false)?;
                g.names(Choice::Spot(false), id, opts);
            }
            Self::Dragon => {
                let opts = g.pick(g.class_pool(i, "elise")?, 3, false)?;
                g.names(Choice::Gain(0, false), id, opts);
            }
            Self::Goo(n) if g.p[i].board.len() < 7 => {
                let x = g.alloc("DED_517t")?;
                g.set_stats(x, n, n);
                g.recruit(i, i, x, usize::MAX)?;
            }
            Self::Spells(n) => {
                for c in g.pick("any_spell", n, true)? {
                    g.gain(i, c)?;
                    if g.p[i].has_fragments {
                        g.settle_fragments()?;
                    }
                }
            }
            Self::Again(t, order)
                if g.e[t].order == order
                    && g.e[t].hp > 0
                    && g.p.iter().any(|p| p.hero == t || p.board.contains(&t)) =>
            {
                g.ability_damage(i, id, t, g.spell(i, 3));
                g.deaths()?;
            }
            Self::MechDiscount => {
                for &x in &g.p[i].hand {
                    if g.e[x].f.kind == "minion" && g.e[x].tribe("mech") {
                        g.e[x].discount += 1
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}
