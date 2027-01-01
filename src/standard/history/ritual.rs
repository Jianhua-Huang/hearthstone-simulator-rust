use super::*;

fn fragment(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if let Some(x) = g.select_tutor(i, None, |e| e.name() == "SCH_307t") {
        g.p[i].bury_destroyed(x);
        if g.rule_name(id) == "SCH_704" {
            g.e[g.p[i].hero].turn_bonus += 5;
        } else if g.living(i, id) {
            g.buff(id, 3, 3);
        }
    }
    Ok(())
}

pub(super) fn highest_fel(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let any = g.rule_name(id) == "SW_109";
    let mut rows: Vec<_> = g.p[i]
        .hand
        .iter()
        .copied()
        .filter(|&x| g.e[x].f.kind == "spell" && (any || g.e[x].f.school == "fel"))
        .collect();
    let Some(price) = rows.iter().map(|&x| g.quoted_cost(i, x)).max() else {
        return Ok(());
    };
    rows.retain(|&x| g.quoted_cost(i, x) == price);
    let x = rows[if rows.len() == 1 {
        0
    } else {
        g.rng.below(rows.len())
    }];
    g.p[i].hand.retain(|&y| y != x);
    g.retire_hand_entry(i, x);
    g.automatic_spell(i, x)
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "AV_286" => Card::script(highest_fel),
        "AT_019" => Card::default().on(Death, DelayedHorse),
        "BT_850" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::script(|g, Play { i, .. }| {
                for _ in 0..3 {
                    g.spawn_by_card(i, 1 - i, "BT_850t", usize::MAX)?;
                }
                Ok(())
            })
        },
        "BT_850t" => Card::default(), // Death count belongs to the dormant watcher.
        "SCH_704" | "SCH_343" => Card::script(fragment),
        "NX2_026" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].progress >= 3 && g.p[i].board.len() < 7 {
                if let Some(x) = g.select_tutor(i, Option::None, |e| {
                    e.f.kind == "minion" && e.name() != "NX2_026" && e.tribe("demon")
                }) {
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "MAW_009" | "MAW_009t" => Card::default().on(Declared, PackAttack),
        "LEG_RLK_082" => Card::default().on(Death, ReturnForHealth),
        "TOY_520" => Card::script(|g, Play { i, .. }| g.temporary_secret(i, 2, "secret_pair")),
        "MIS_914" => Card::script(|g, Play { i, id, .. }| {
            for &c in &g.p[i].extra().triggered_secrets {
                g.reactions.push_back(Reaction::Effect(i, id, CastNamed(c)));
            }
            Ok(())
        }),
        "BAR_879" => Card::script(|g, Play { i, .. }| {
            for (x, _) in g.p[i].secrets.clone() {
                if g.p[i].board.len() == 7 {
                    break;
                }
                g.remove_secret(i, x);
                let c = g.e[x].name();
                g.spawn_group(i, i, "BAR_879t", usize::MAX, |g, y| {
                    g.e[y].extra_mut().granted_rattles.push(RestoreSecret(c));
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "BAR_879t" => Card::default().on(Death, None),
        _ => return Option::None,
    })
}
