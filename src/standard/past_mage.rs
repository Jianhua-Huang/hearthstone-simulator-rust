//! Historical Mage spell bodies issued by Toki. Their random discoveries use
//! the current constructed pools for the actual source class.
use super::*;

pub(super) fn definition(c: Name) -> Option<Card> {
    use Target::*;
    Some(match c {
        "AT_005t" | "TID_708t" | "CS2_mirror" => Card::default(),
        "CS2_023" => Card::play(Effect::Draw(2)),
        "BOT_600" => Card::script(|g, Play { i, id, .. }| {
            g.draw_sequence(i, 2)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::OpponentDraw(2)));
            Ok(())
        }),
        "BOT_101" | "GVG_003" | "EX1_180" | "OG_090" | "DRG_270t2" | "WON_037" | "BT_006" => {
            Card::script(generate)
        }
        "DAL_608" | "UNG_941" => Card::script(discover),
        "BAR_541" => Card::script(discover).target(SpellCharacter),
        "BT_002" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.kind == "spell" {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "ULD_726" => Card::script(|g, Play { i, .. }| {
            if let Some(x) =
                g.tutor_matching(i, false, |e| matches!(e.f.card.play, Effect::Secret(_)))
            {
                g.e[x].set_cost(0);
            }
            Ok(())
        }),
        "YOP_019" => Card::play(Effect::Gain("YOP_019t")),
        "YOP_019t" => Card::play(Effect::RefreshMana(2)),
        "TSC_948" => Card::script(|g, Play { i, id, .. }| {
            g.draw_sequence(i, 1 + i64::from(g.e[id].progress > 0))
        }),
        "TTN_085" => Card::play(Effect::Draw(2)),
        "SCH_353" => Card::script(|g, Play { i, id, .. }| {
            g.draw_sequence(i, g.spell_base(i, id, 1).max(0).into())
        }),
        "GIL_147" => Card::script(|g, Play { i, id, .. }| g.split_hits(i, id, g.spell(i, 5))),
        "GVG_001" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::RandomHit(g.spell(i, 4)), usize::MAX)
        }),
        "AT_005" | "CS2_022" | "TID_708" => Card::script(|g, Play { id, t, .. }| {
            let form = match g.e[id].name() {
                "AT_005" => "AT_005t",
                "TID_708" => "TID_708t",
                _ => "CS2_tk1",
            };
            g.transform_into(t, form)
        })
        .target(SpellMinion),
        "UNG_948" => {
            Card::script(|g, Play { i, t, .. }| g.copy_current(i, t, usize::MAX).map(|_| ()))
                .target(FriendlySpellMinion)
        }
        "OG_081" => Card::script(|g, Play { id, t, .. }| {
            g.destroy_by(id, t);
            Ok(())
        })
        .target(FrozenMinion),
        "CS2_027" => Card::play(Effect::SummonMany("CS2_mirror", 2)),
        "CS2_025" | "CS2_026" | "CFM_065" | "WC_041" | "ICC_836" => Card::script(area),
        "SW_107" => Card::script(area).hand(HandAction::Trade),
        "CFM_021" => Card::script(|g, Play { t, .. }| {
            g.freeze_target(t);
            Ok(())
        })
        .target(EnemySpellCharacter),
        "ONY_006" | "EX1_275" | "UNG_910" | "UNG_955" | "DEEP_032" | "BOT_453" => {
            Card::script(adjacent).target(SpellMinion)
        }
        "CS2_031" | "AV_212" | "UNG_018" => Card::script(single).target(SpellCharacter),
        "AT_004" | "AT_001" | "WON_341" | "EX1_179" | "MAW_013" | "GIL_801" | "DAL_577"
        | "DAL_577ts" | "VAC_428" | "SCH_509" => Card::script(single).target(SpellMinion),
        _ => return Option::None,
    })
}
fn generate(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let (pool, count) = match c {
        "BOT_101" => ("toki_minions", 2),
        "GVG_003" => ("toki_minions", 1),
        "EX1_180" => ("toki_generate", 1),
        "BT_006" => ("toki_generate", g.p[i].hand_space()),
        _ => ("toki_generate", 3),
    };
    for name in g.pick(pool, count, true)? {
        if c == "BT_006" {
            g.gain_temporary(i, name, 0)?;
        } else {
            let x = g.alloc(name)?;
            if c == "GVG_003" {
                g.e[x].discount = 3;
            }
            g.give(i, x);
        }
        if g.p[i].has_fragments {
            g.settle_fragments()?;
        }
    }
    Ok(())
}
fn discover(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.e[id].name();
    if c == "BAR_541" {
        g.ability_damage(i, id, t, g.spell(i, 2));
        g.deaths()?;
    }
    let picks = match c {
        "DAL_608" => g.class_picks(i, "elise", |f| f.cost <= 3)?,
        "BAR_541" => g.pick(g.class_pool(i, "orb")?, 3, false)?,
        _ => g.pick(g.class_pool(i, "elise")?, 3, false)?,
    };
    g.names(
        Choice::Gain(if c == "UNG_941" { 2 } else { 0 }, false),
        id,
        picks,
    );
    Ok(())
}
fn area(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let j = 1 - i;
    match c {
        "CS2_025" => g.perform(i, id, Effect::EnemyDamage(g.spell(i, 1), false), usize::MAX)?,
        "CS2_026" => {
            for x in g.minions(j) {
                g.freeze_target(x);
            }
        }
        "WC_041" => {
            for x in g.all() {
                if g.e[x].freeze {
                    g.destroy_by(id, x);
                }
            }
        }
        "ICC_836" => {
            let group = g.minions(j);
            if !group.is_empty() {
                let x = group[g.rng.below(group.len())];
                let order = g.e[x].order;
                g.ability_damage(i, id, x, g.spell(i, 2));
                g.deaths()?;
                g.reactions.push_back(Reaction::FreezeCaptured(j, x, order));
            }
        }
        _ => {
            let n = g.spell(i, if c == "CFM_065" { 2 } else { 3 });
            for x in g.all() {
                g.ability_damage(i, id, x, n);
            }
        }
    }
    Ok(())
}
fn adjacent(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let seat = g.side(t);
    let Some(pos) = g.p[seat].board.iter().position(|&x| x == t) else {
        return Ok(());
    };
    let [left, right] = g.neighbors(seat, pos);
    let group = if c == "BOT_453" {
        [t, left, right]
    } else {
        [left, t, right]
    };
    let mut count = 0;
    for x in group {
        if x == 0 || g.e[x].dormant != 0 || g.e[x].f.kind != "minion" || g.e[x].hp <= 0 {
            continue;
        }
        count += 1;
        if matches!(c, "EX1_275" | "DEEP_032") {
            g.freeze_target(x);
        }
        if c != "DEEP_032" {
            let base = if c == "ONY_006" {
                1 + g.p[i]
                    .hand
                    .iter()
                    .filter(|&&x| x != id && g.e[x].f.kind == "spell")
                    .count() as i32
            } else if c == "UNG_910" && x == t {
                3
            } else if c == "UNG_955" {
                if x == t {
                    15
                } else {
                    4
                }
            } else {
                1
            };
            g.ability_damage(i, id, x, g.spell(i, base));
        }
    }
    if c == "DEEP_032" && count > 0 {
        g.ability_damage(i, id, g.p[i].hero, g.spell(i, count));
    }
    Ok(())
}
fn single(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let frozen = g.e[t].freeze;
    match c {
        "AT_001" | "WON_341" => g.ability_damage(i, id, t, g.spell(i, 25)),
        "AT_004" => g.ability_damage(i, id, t, 2 * g.spell_base(i, id, 1) * g.spell_factor(i)),
        "MAW_013" => g.exile_group(&[t]),
        "GIL_801" if frozen => g.destroy_by(id, t),
        "CS2_031" if frozen => g.ability_damage(i, id, t, g.spell(i, 4)),
        "DAL_577" | "DAL_577ts" if frozen => g.ability_damage(i, id, t, g.spell(i, 2)),
        "GIL_801" | "CS2_031" | "DAL_577" | "DAL_577ts" => g.freeze_target(t),
        "SCH_509" => {
            g.freeze_target(t);
            if g.e[id].combo_active {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
        }
        "VAC_428" => {
            if g.side(t) == i {
                g.e[t].spell_bonus += 1;
            } else {
                g.freeze_target(t);
            }
        }
        "EX1_179" | "UNG_018" | "AV_212" => {
            let before = g.e[t].hp;
            let damage = g.spell(i, 2);
            g.ability_damage(i, id, t, damage);
            let exact = g.e[t].hp == 0 && before == i64::from(damage);
            g.deaths()?;
            if c == "AV_212" && exact {
                for &x in &g.p[i].hand {
                    if g.e[x].f.kind == "spell" {
                        g.e[x].discount += 1;
                    }
                }
            }
            if c == "EX1_179" && frozen {
                g.draw(i);
            }
            if c == "UNG_018" {
                g.gain(i, "UNG_809t1")?;
            }
        }
        _ => return Err(5),
    }
    Ok(())
}
