use super::*;
use draws::{Group, Reward};

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let aura = |aura| Card {
        aura,
        ..Card::default()
    };
    Some(match name {
        "AV_328" => Card::default().on(Death, GuideSpells),
        "BOT_573" => {
            Card::script(|g, Play { i, id, .. }| Group::start(g, i, id, 5, Reward::DistinctSecrets))
        }
        "BOT_404" => Card::script(|g, Play { i, id, .. }| Group::start(g, i, id, 4, Reward::Melon)),
        "LEG_CS3_034" => Card::play(FillWithSpells),
        "JAM_036" => {
            Card::script(|g, Play { i, id, .. }| Group::start(g, i, id, 5, Reward::GiveSpells))
        }
        "ETC_026" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i).into_iter().all(|x| x == id) {
                Group::start(g, i, id, 3, Reward::Solo)?;
            }
            Ok(())
        }),
        "ETC_376" => Card::script(|g, Play { i, id, .. }| {
            Group::start(g, i, id, 2, Reward::Expensive(g.p[i].mana == 0))
        }),
        "DRG_034" => Card::script(|g, Play { i, id, .. }| Group::start(g, i, id, 2, Reward::Added)),
        "SW_111" => Card::default().on(FireFinished, DrawSpells(1)),
        "YOD_017" => {
            Card::script(|g, Play { i, .. }| g.draw_sequence(i, i64::from(g.p[i].played - 1)))
                .when(Condition::Combo)
        }
        "TTN_723" => Card::script(|g, Play { i, .. }| {
            g.tutor(i, Some("mech"), false);
            g.add_price(i, Price::NextTribe("mech", 2));
            Ok(())
        }),
        "WW_351" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor(i, Some("beast"), false) {
                g.e[x].discount += 3;
            }
            Ok(())
        }),
        "DED_505" => Card::play(Hullbreaker).on(Death, Hullbreaker),
        "ETC_068" => Card::script(|g, Play { i, id, .. }| {
            g.fatigue(i);
            let n = g.p[i].fatigue;
            if g.living(i, id) {
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "GIL_620" => aura(Aura::DrawMiniBoard),
        "MIS_026" => aura(Aura::DrawMiniHand),
        "WC_023" => aura(Aura::FirstDrawHealth),
        "EX1_558" => Card::script(|g, Play { i, .. }| {
            let w = g.p[1 - i].weapon;
            if w != 0 {
                let count = g.e[w].dur;
                g.break_weapon(1 - i);
                g.reactions
                    .push_back(Reaction::DrawMore(i, i64::from(count)));
            }
            Ok(())
        }),
        "CFM_020" | "ULD_139" => Card::script(|g, Play { i, id, .. }| {
            let mut seen = std::collections::HashSet::new();
            if !g.p[i].deck.iter().all(|&x| seen.insert(g.e[x].name())) {
                return Ok(());
            }
            if g.rule_name(id) == "CFM_020" {
                g.add_price(i, Price::PowerZero);
            } else {
                for x in g.p[i].hand.clone() {
                    g.copy_to_hand(i, x)?;
                }
            }
            Ok(())
        }),
        "FP1_030" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].next_tax += 5;
            Ok(())
        }),
        "YOD_033" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].extra_mut().battlecry_tax += 5;
            Ok(())
        }),
        "GIL_800" => aura(Aura::FirstFree),
        "DAL_726" => aura(Aura::MurlocsOne),
        "ICC_243" => aura(Aura::CheaperRattles),
        "ETC_371" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::OverloadDiscount);
            Ok(())
        }),
        "BOT_444" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().death_refresh += 1;
            Ok(())
        }),
        "MAW_024" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().dew_process += 1;
            Ok(())
        }),
        "MAW_014" | "TID_719" => Card::script(|g, Play { i, id, .. }| {
            let edge = g.rule_name(id) == "MAW_014";
            let opp = &mut g.p[1 - i];
            let next = opp.turns_started + 1;
            if edge {
                opp.extra_mut().edge_turn = Some(next);
            } else {
                opp.extra_mut().health_turn = Some(next);
            }
            Ok(())
        }),
        "CFM_652" | "RLK_213" | "DMF_528" | "JAM_028" => Card::default(), // intrinsic cost and health payment
        _ => return Option::None,
    })
}
