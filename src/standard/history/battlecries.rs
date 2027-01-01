use super::*;

fn flank<const A: i32, const H: i32>(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if let Some(index) = g.p[i].board.iter().position(|&x| x == id) {
        for x in g.neighbors(i, index) {
            if x != 0 && g.living(i, x) && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 {
                g.buff(x, A, H);
            }
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Target::{AnyMinionIfAvailable, FriendlyTribeIfAny};
    Some(match name {
        "AT_012" | "WON_058" => {
            Card::play(BothHeroesDamage(4)).on(Window::ManualPower, BothHeroesDamage(4))
        }
        "AT_049" | "WON_085" => Card::play(TotemAttack).on(Window::ManualPower, TotemAttack),
        "ICC_028" => Card::script(flank::<0, 2>),
        "LOOT_167" => Card::script(flank::<2, 2>),
        "SW_054" => Card::script(flank::<1, 1>),
        "BOT_540" | "GVG_120" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::AnyTribeIfAny(if name == "BOT_540" {
            "mech"
        } else {
            "beast"
        })),
        "CFM_656" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                g.e[x].flags &= !STEALTH;
            }
            Ok(())
        }),
        "CFM_668" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                if g.living(i, id) {
                    g.copy_current(i, id, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "KAR_065" | "WON_305" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.copy_current(i, t, usize::MAX)?;
            }
            Ok(())
        })
        .target(FriendlyTribeIfAny("beast")),
        "CFM_688" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(1 - i)
                .iter()
                .any(|&t| g.board_flags(1 - i, t) & TAUNT != 0)
            {
                g.e[id].flags |= CHARGE;
            }
            Ok(())
        }),
        "CS2_150" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, 2);
            Ok(())
        })
        .target(Target::Character),
        "DAL_147" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].tribe("dragon") {
                    g.e[x].gain_stats(3, 3);
                }
            }
            Ok(())
        }),
        "DMF_231" => Card::script(|g, Play { i, .. }| {
            if let Some((&left, rest)) = g.p[i].hand.split_first() {
                let right = rest.last().copied();
                g.copy_to_hand(i, left)?;
                if let Some(x) = right {
                    g.copy_to_hand(i, x)?;
                }
            }
            Ok(())
        }),
        "DMF_525" | "TSC_034" => Card::script(|g, Play { i, id, .. }| {
            let tribes = if g.rule_name(id) == "DMF_525" {
                ["mech", "dragon", "pirate"]
            } else {
                ["murloc"; 3]
            };
            for tribe in tribes {
                g.tutor(i, Some(tribe), false);
            }
            Ok(())
        }),
        "GIL_648" => Card::script(|g, Play { i, .. }| {
            for (x, _) in g.p[1 - i].secrets.clone() {
                g.remove_secret(1 - i, x);
            }
            Ok(())
        }),
        "GVG_053" => Card::play(Armor(5)),
        "GVG_099" => Card::play(RandomHit(4)),
        "LOOT_122" => Card::play(BreakWeapon),
        "ULD_189" => Card::play(DoubleHealth),
        "EX1_561" | "MIS_703" => Card::script(|g, Play { i, t, .. }| {
            let t = if t == 0 { g.p[i].hero } else { t };
            let side = g.side(t);
            let hp = g.e[t].max.min(15);
            if hp != g.e[t].hp {
                g.e[t].hp = hp;
                g.note_hero_health_change(side);
                g.check_full_health(side);
            }
            Ok(())
        })
        .target(if name == "MIS_703" {
            Target::None
        } else {
            Target::Hero
        }),
        "YOD_014" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.e[t].atk.max(0));
            }
            Ok(())
        })
        .target(AnyMinionIfAvailable),
        "YOD_043" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                if g.e[x].tribe("murloc") {
                    g.e[x].flags |= SHIELD;
                }
            }
            Ok(())
        }),
        "TOY_891" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.iter().any(|&x| g.e[x].f.kind == "location") {
                g.draw_sequence(i, 2)?;
            }
            Ok(())
        }),
        "RLK_535" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, DiscardRandom));
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
