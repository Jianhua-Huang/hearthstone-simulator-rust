use super::*;

fn omega(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if g.p[i].max >= 10 {
        match g.rule_name(id) {
            "BOT_216" => g.heal(i, g.p[i].hero, 10),
            "BOT_296" if g.living(i, id) => g.buff(id, 10, 0),
            "BOT_543" => g.p[i].extra_mut().spell_drain_turn = Some(g.turn),
            "DAL_770" if t != 0 => g.ability_damage(i, id, t, 10),
            _ => {}
        }
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "BOT_216" | "BOT_296" | "BOT_543" => Card::script(omega),
        "DAL_770" => Card::script(omega).target(Target::AnyMinionIfAvailable),
        "SW_093" => Card::play(HeroAttack(2)),
        "VAC_950" | "TSC_620" => Card::default(),
        "WW_402" => Card::default().on(Window::SpellFinish, NagaSwitch(true)),
        "TID_000" => Card::default().on(Window::End, UnspentBuff),
        "DEEP_029" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana == 0 {
                g.split_hits(i, id, g.p[i].max)?;
            }
            Ok(())
        }),
        "ETC_542" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana == 0 {
                g.lure_attackers(i, id)?;
            }
            Ok(())
        }),
        "ETC_209" => Card::script(|g, Play { i, id, t, .. }| {
            if g.p[i].mana == 0 {
                g.perform(i, id, EnemyDamage(2, true), 0)?;
            } else if t != 0 {
                g.ability_damage(i, id, t, 2);
            }
            Ok(())
        })
        .target(Target::Character),
        "TOY_802" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].refresh_mana(1 + g.e[id].progress);
            Ok(())
        })
        .hand(HandAction::Trade),
        "JAM_029" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[1 - i];
            if p.max > p.mana - p.temp + p.locked && p.max > 0 {
                p.max -= 1;
                g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            }
            Ok(())
        }),
        "REV_318" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "nature");
            g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            Ok(())
        }),
        "DMF_229" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.draw(i).filter(|x| g.p[i].hand.contains(x)) {
                let entry = g.e[x].residence;
                g.e[x].extra_mut().stiltstepper = Some((g.turn, entry));
            }
            Ok(())
        }),
        "SW_074" => Card::script(|g, Play { i, .. }| {
            if !g.p[i].hand.is_empty() {
                let x = g.p[i].hand[g.rng.below(g.p[i].hand.len())];
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),
        "GVG_011" | "WON_314" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_bonus -= 3;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn crystals_omega_threshold_and_saturating_discount() {
        for max in [9, 10, 12] {
            let mut g = fixture(&[
                "BOT_216", "BOT_296", "BOT_543", "DAL_770", "VAC_950", "CS2_029",
            ]);
            g.p[0].max = max;
            g.p[0].mana = 30;
            let h = g.p[0].hero;
            g.e[h].hp = 10;
            for _ in 0..3 {
                play(&mut g, 1, 0);
            }
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, if max >= 10 { 20 } else { 0 });
            assert_eq!(g.p[1].grave.contains(&x), max >= 10);
            let y = g.p[0].board[1];
            assert_eq!(g.e[y].atk, g.e[y].f.atk + if max >= 10 { 10 } else { 0 });
            assert_eq!(g.cost(0, g.p[0].hand[0]), if max >= 10 { 1 } else { 7 });
            play(&mut g, 2, 2);
            assert_eq!(g.e[h].hp, if max >= 10 { 26 } else { 10 });
        }
    }
    #[test]
    fn crystals_finale_only_on_exact_payment() {
        let mut g = fixture(&["DEEP_029"]);
        g.p[0].max = 6;
        g.p[0].mana = 3;
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 24);
        for c in ["ETC_209", "ETC_542"] {
            let mut g = fixture(&[c]);
            let x = g.spawn(1, "CS2_171", 0).unwrap();
            g.p[0].mana = g.cost(0, g.p[0].hand[0]);
            play(&mut g, 1, 0);
            assert!(g.p[1].grave.contains(&x));
        }
    }
    #[test]
    fn crystals_switch_after_correct_card_only() {
        for c in ["TSC_620", "WW_402"] {
            let mut g = fixture(&[c, "GAME_005", "VAC_304", "GAME_005"]);
            g.p[0].max = 10;
            g.p[0].deck.clear();
            for name in ["CS2_029", "VAC_304"] {
                let x = g.alloc(name).unwrap();
                g.p[0].deck.push(x);
            }
            play(&mut g, 1, 0);
            let y = g.p[0].board[0];
            play(&mut g, 1, 0);
            assert_eq!(g.e[y].progress, 0);
            let before = g.p[0].mana;
            play(&mut g, 1, 0);
            assert_eq!(g.e[y].progress, 1);
            play(&mut g, 1, 0);
            assert_eq!(g.e[y].progress, 0);
            if c == "WW_402" {
                assert!(g.p[0].deck.is_empty());
                assert_eq!(g.e[g.p[1].hero].hp, 26);
            } else {
                assert!(g.p[0].mana > before);
            }
        }
    }
    #[test]
    fn crystals_trade_stilt_and_steal_only_empty() {
        let mut g = fixture(&["TOY_802"]);
        g.p[0].max = 10;
        let x = g.p[0].hand[0];
        g.apply([6, 1, 0, 1]).unwrap();
        assert_eq!(g.e[x].progress, 1);
        g.p[0].hand.clear();
        g.p[0].deck.retain(|&y| y != x);
        g.draw_id(0, x);
        g.p[0].mana = 3;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, 3);
        let mut g = fixture(&["JAM_029", "REV_318"]);
        g.p[0].max = 8;
        g.p[1].max = 4;
        g.p[1].mana = 3;
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].max, g.p[1].max), (9, 3));
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].max, 10);
        let mut g = fixture(&["DMF_229"]);
        let x = g.alloc("SW_093").unwrap();
        g.p[0].deck.insert(0, x);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, g.p[0].hero), 6);
    }
    #[test]
    fn crystals_shrink_expires_and_noble_copies() {
        for c in ["GVG_011", "WON_314"] {
            let mut g = fixture(&[c, "SW_074", "CS2_171"]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            let y = g.spawn(0, "TID_000", 0).unwrap();
            play(&mut g, 1, 20);
            assert_eq!(g.attack(1, x), 1);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 2);
            assert_ne!(g.p[0].hand[0], g.p[0].hand[1]);
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(g.attack(1, x), 4);
            assert_eq!(g.e[y].atk, 3);
        }
    }
}
