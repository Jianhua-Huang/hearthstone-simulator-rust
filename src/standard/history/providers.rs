use super::*;
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        // The engine evaluates these from the live board or on payment.
        "BAR_082" | "BAR_537" | "BAR_545" | "DMF_217" | "GVG_006" | "ICC_083" | "ICC_706"
        | "LOE_038" | "ULD_214" | "VAC_440" | "BAR_917" | "VAC_429" => Card::default(),
        "DRG_088" | "ETC_337" | "GIL_119" | "GVG_122" | "SCH_146" | "SW_446" | "TRL_092"
        | "LOE_051" | "LOE_107" | "LOOT_048" | "LOOT_193" | "LOOT_365" | "OG_034" | "TTN_713"
        | "VAC_936" => Card::default(),
        "GIL_207" | "GIL_607t" | "GIL_678" | "GIL_680" | "GIL_510" | "MIS_300" | "MIS_300t"
        | "SW_306" | "KAR_205" | "RLK_532" | "WON_098" => Card::default(),
        "VAC_337" => Card::default().hand(HandAction::Trade),
        "GIL_835" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.heal(i, t, 2);
            }
            Ok(())
        })
        .target(Target::Character),
        "WON_027" => Card::script(|g, Play { i, id, .. }| {
            let group: Vec<_> = g
                .minions(i)
                .into_iter()
                .filter(|&x| g.e[x].name() == "WON_027")
                .map(|x| (x, g.e[x].residence))
                .collect();
            if !group.is_empty() {
                let opts = g.sample(&adapt::OPTIONS, 3);
                g.names(Choice::AdaptTeam(group), id, opts);
            }
            Ok(())
        }),
        "MIS_006" | "MIS_006t" => Card::script(|g, Play { i, id, .. }| {
            let discount = g.source_attack(i, id).clamp(0, i64::from(i32::MAX)) as i32;
            let opts = g.pick("undead", 3, false)?;
            g.names(Choice::Gain(discount, false), id, opts);
            Ok(())
        }),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn providers_check_physical_plays() {
        crate::standard::history_tests::verify_history_plays(definition, [41, 2]);
    }
    #[test]
    fn providers_cost_layers_and_first_taunt_are_live() {
        for (name, seat, c, amount) in [
            ("BAR_082", 0, "BT_008", 1),
            ("BAR_545", 0, "CS2_029", 2),
            ("GVG_006", 0, "CORE_GVG_085", 1),
            ("ICC_083", 1, "CS2_029", 5),
            ("ICC_706", 0, "CS2_029", 6),
            ("ICC_706", 1, "CS2_029", 6),
            ("LOE_038", 0, "CS2_029", 5),
            ("ULD_214", 1, "CS2_029", 3),
            ("VAC_440", 1, "CS2_029", 6),
        ] {
            let mut g = fixture(&[c]);
            let x = g.p[0].hand[0];
            let base = g.cost(0, x);
            let y = g.spawn(seat, name, 0).unwrap();
            assert_eq!(
                g.cost(0, x),
                if name == "BAR_082" { base - 1 } else { amount },
                "{name}"
            );
            g.silence_minion(y);
            assert_eq!(g.cost(0, x), base);
        }
        let mut g = fixture(&["CORE_GVG_085", "CORE_GVG_085"]);
        g.spawn(0, "BAR_537", 0).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 2);
    }
    #[test]
    fn providers_echoes_and_first_giant_use() {
        for c in [
            "GIL_207", "GIL_607t", "GIL_678", "GIL_680", "GIL_835", "WON_027",
        ] {
            let mut g = fixture(&[c]);
            let x = g.spawn(0, "GIL_510", 0).unwrap();
            play(&mut g, 1, if c == "GIL_835" { 1 } else { 0 });
            if g.wait.is_some() {
                g.apply([5, 0, 0, 1]).unwrap();
            }
            assert_eq!(g.e[x].atk, g.e[x].f.atk + 1, "{c}");
            assert!(g.e[g.p[0].hand[0]].temporary);
            g.apply([1, 0, 0, 0]).unwrap();
            assert!(g.p[0].hand.is_empty());
        }
        let mut g = fixture(&["MIS_300"]);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "MIS_300t");
    }
    #[test]
    fn providers_draw_and_discard_use_different_events() {
        for c in ["SW_306", "VAC_337"] {
            let mut g = fixture(&[]);
            let x = g.alloc(c).unwrap();
            g.p[0].deck.insert(0, x);
            g.draw(0);
            g.flush().unwrap();
            assert_eq!(g.p[0].hand.len(), 2);
            assert_ne!(g.p[0].hand[0], g.p[0].hand[1]);
        }
        for c in ["KAR_205", "RLK_532", "WON_098"] {
            let mut g = fixture(&[c]);
            let x = g.p[0].hand[0];
            g.discard_hand_card(0, x);
            g.flush().unwrap();
            assert!(g.living(0, x));
            assert!(!g.p[0].grave.contains(&x));
        }
    }
    #[test]
    fn providers_attack_scaling_and_spell_protection() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "VAC_936", 0).unwrap();
        let t = g.spawn(1, "CS2_182", 0).unwrap();
        g.combat(0, x, t).unwrap();
        g.flush().unwrap();
        assert!(g.p[1].grave.contains(&t));
        let a = g.spawn(0, "GVG_122", 1).unwrap();
        assert_ne!(g.board_flags(0, x) & ELUSIVE, 0);
        g.silence_minion(a);
        assert_eq!(g.board_flags(0, x) & ELUSIVE, 0);
        g.spawn(0, "LOE_051", 0).unwrap();
        assert_eq!((g.board_spell_damage(0), g.board_spell_damage(1)), (2, 2));
        g.spawn(0, "SW_446", 0).unwrap();
        g.damage(g.p[1].hero, 1);
        assert_eq!(g.e[g.p[1].hero].hp, 28);
    }
    #[test]
    fn providers_shark_repeats_a_battlecry_once() {
        let mut g = fixture(&["SW_070"]);
        g.spawn(0, "TRL_092", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
    }
}
