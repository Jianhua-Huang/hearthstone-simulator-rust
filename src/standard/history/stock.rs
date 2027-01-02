use super::*;
use prices::Price;
impl Side {
    pub(in crate::standard) fn lose_armor(&mut self, n: i32, turn: i32) {
        if n > 0 {
            self.armor_loss_turn = turn;
            self.armor -= n;
        }
    }
    pub(in crate::standard) fn clear_armor(&mut self, turn: i32) {
        self.lose_armor(self.armor, turn);
    }
}
impl Duel {
    fn replace_stored(&mut self, x: Id, c: Name) {
        let old = &self.e[x];
        self.e[x] = Piece {
            starting_owner: old.starting_owner,
            face_replaced: true,
            cost_origin: self.order,
            hand_entry_turn: old.hand_entry_turn,
            ..Piece::new(&book().faces[c])
        };
    }
    pub(in crate::standard) fn legendary_form(&mut self, x: Id, keep: bool) {
        let legends = book()
            .roots
            .iter()
            .copied()
            .filter(|c| {
                let f = book().faces[c];
                f.kind == "minion" && f.legend
            })
            .collect();
        if let Some(c) = self.pick_from(legends, 1).pop() {
            let (a, h, cost) = (self.e[x].atk, self.e[x].max, self.e[x].local_cost());
            self.replace_stored(x, c);
            if keep {
                self.e[x].set_cost(cost);
                self.set_stats(x, a, h);
            }
        }
    }
    pub(super) fn case_weapon(&mut self, i: Seat) -> Checked {
        let pool = book()
            .roots
            .iter()
            .copied()
            .filter(|c| book().faces[c].kind == "weapon")
            .collect();
        if let Some(c) = self.pick_from(pool, 1).pop() {
            self.gain(i, c)?;
        }
        Ok(())
    }
}
fn paint(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let drawn = match c {
        "TOY_376" => g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "frost"),
        "TOY_388" => g.tutor(i, None, false),
        "TOY_916" => g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "shadow"),
        "WW_327" => g.tutor_matching(i, false, |e| e.f.kind == "spell"),
        _ => g.draw(i).filter(|x| g.p[i].hand.contains(x)),
    };
    if let Some(x) = drawn {
        match c {
            "TOY_376" => g.e[x].extra_mut().watercolor = true,
            "TOY_388" => g.legendary_form(x, true),
            "TOY_916" if g.e[x].f.kind == "spell" => {
                let y = g.fresh_spell_copy(x)?;
                g.e[y].temporary = true;
                g.give(i, y);
            }
            "WW_327" => {
                let entry = g.e[id].residence;
                g.e[x].extra_mut().cutter = Some((g.turn, id, entry));
            }
            "GVG_092" if g.e[x].f.kind == "minion" => g.replace_stored(x, "GVG_092t"),
            _ => {}
        }
    }
    Ok(())
}
fn discount(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let rule = match g.rule_name(id) {
        "TSC_936" => Price::NextSpellFree,
        "WW_335" => Price::NextHoly,
        "TID_004" => Price::TwoMurlocs,
        "TTN_095" => Price::NextTribe("elemental", 2),
        "VAC_332" => Price::NextForeign(g.role(i)),
        "GDB_121" => Price::GeneratedDemon(i),
        _ => return Err(5),
    };
    g.add_price(i, rule);
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "DRG_062" => Card::script(|g, Play { i, .. }| {
            let pool = g.class_pool(i, "opponent_class")?;
            for x in g.p[i].deck.clone() {
                if g.e[x].f.neutral {
                    let c = g.pick(pool, 1, true)?[0];
                    g.replace_stored(x, c);
                }
            }
            Ok(())
        }),
        "DRG_077" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                if let Some(x) = g.draw(side) {
                    if g.e[x].tribe("dragon")
                        && g.p[side].hand.contains(&x)
                        && g.p[side].board.len() < 7
                    {
                        g.p[side].hand.retain(|&v| v != x);
                        g.retire_hand_entry(side, x);
                        g.recruit(side, side, x, usize::MAX)?;
                    }
                }
            }
            Ok(())
        }),
        "DRG_092" => Card {
            aura: Aura::DrawLegend,
            ..Card::default()
        },
        "ETC_070" => Card::script(|g, Play { i, id, .. }| {
            g.fatigue(i);
            if g.winner == 0 {
                g.perform(
                    i,
                    id,
                    SummonMany("ETC_070t", g.p[i].fatigue.min(7) as usize),
                    usize::MAX,
                )?;
            }
            Ok(())
        }),
        "ETC_070t" | "GVG_092t" => Card::default(),
        "ETC_098" => {
            Card::script(|g, Play { i, .. }| g.spawn_by_card(i, 1 - i, "ETC_098t", usize::MAX))
        }
        "ETC_098t" => {
            Card::default().on(Window::Death, Historical(super::wave::Ability::CaseWeapon))
        }
        "ETC_350" => Card::script(super::rally::tribes),
        "GDB_121" | "TID_004" | "TSC_936" | "TTN_095" | "VAC_332" | "WW_335" => {
            Card::script(discount)
        }
        "GDB_302" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3.min(g.p[i].deck.len()) {
                let x = g.p[i].deck.remove(0);
                let e = &g.e[x];
                if e.tribe("elemental") || (e.f.kind == "spell" && e.f.school == "fire") {
                    g.draw_id(i, x);
                } else {
                    g.p[i].bury_destroyed(x);
                }
            }
            Ok(())
        }),
        "GVG_092" | "TOY_376" | "TOY_388" | "TOY_916" | "WW_327" => Card::script(paint),
        "LOOT_537" | "REV_246" => Card::script(|g, Play { i, id, .. }| {
            let copied = g.rule_name(id) == "REV_246";
            for &x in &g.p[i].hand {
                let e = &mut g.e[x];
                if copied {
                    if e.extra().copied_from.is_some() {
                        e.discount += 2;
                    }
                } else if !e.original_for(i) {
                    e.discount += 2;
                }
            }
            Ok(())
        }),
        "REV_960" => Card::script(|g, Play { i, .. }| {
            let turn = g.p[1 - i].turns_started + 1;
            let q = &mut g.p[1 - i].extra_mut().ash_draw;
            *q = (turn, if q.0 == turn { q.1 + 1 } else { 1 });
            Ok(())
        }),
        "RLK_545" => Card::script(|g, Play { i, .. }| {
            let spells: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .map(|x| (x, g.cost(i, x)))
                .collect();
            for (x, n) in spells {
                if let Some(pool) = book().spell_tier(i64::from(n) + 3) {
                    let c = pool[g.rng.below(pool.len())];
                    g.replace_stored(x, c);
                    g.e[x].set_cost(n);
                }
            }
            Ok(())
        }),
        "SW_065" => Card::script(|g, Play { i, id, .. }| {
            let deck = &g.p[i].deck;
            let opts: Vec<_> = book().pools[g.class_pool(i, "elise")?]
                .iter()
                .copied()
                .filter(|&c| !deck.iter().any(|&x| g.e[x].name() == c))
                .collect();
            let picks = g.pick_from(opts, 3);
            g.names(Choice::Gain(0, false), id, picks);
            Ok(())
        }),
        "SW_109" => Card::script(super::ritual::highest_fel),
        "TOY_823" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                for &c in g.p[i].original_deck.iter() {
                    if let Some(need) = book().required_runes.get(c) {
                        for (n, flag) in need.iter().zip([DRAIN, REBORN, RUSH]) {
                            if *n > 0 {
                                g.e[id].flags |= flag;
                            }
                        }
                    }
                }
            }
            Ok(())
        }),
        "TOY_880" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..(1 + g.e[id].progress).min(6) {
                if g.p[i].board.len() == 7 {
                    break;
                }
                g.copy_self(i, id, usize::MAX)?;
            }
            Ok(())
        })
        .hand(HandAction::Trade),
        "TRL_247" => Card::script(|g, Play { i, .. }| {
            let records = g.p[i].extra().discarded_cards.clone();
            for r in g.pick_from(records, 3) {
                let x = r.create(g)?;
                g.give(i, x);
            }
            Ok(())
        }),
        "TRL_527" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                if let Some(x) = g.pick_from(g.p[1 - side].deck.clone(), 1).pop() {
                    g.copy_to_hand(side, x)?;
                }
            }
            Ok(())
        }),
        "TTN_469" => Card::script(|g, Play { i, .. }| {
            if g.p[i].armor_gain_turn == g.turn || g.p[i].armor_loss_turn == g.turn {
                g.draw_sequence(i, 2)?;
            }
            Ok(())
        }),
        "TTN_712" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| !e.original_for(i));
            Ok(())
        }),
        "WON_090" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().no_overload = Some(g.turn);
            g.tutor_matching(i, false, |e| book().overload_ids.contains(e.name()));
            Ok(())
        }),
        "WW_326" => Card::script(|g, Play { i, .. }| {
            if g.p[i].previous_elementals == 0 {
                g.overload(i, 2);
            }
            Ok(())
        }),
        "WW_398" => Card::script(|g, Play { i, .. }| {
            let hand = g.p[i].hand.clone();
            for &x in &hand {
                g.shuffle_hand_card(i, i, x, false);
            }
            g.draw_sequence(i, hand.len() as i64)
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn stock_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [33, 3]);
    }
    #[test]
    fn stock_prices_credit_only_matches() {
        let mut g = fixture(&["TID_004", "CS2_120", "CS2_168", "CS2_168", "CS2_168"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        for due in [0, 0, 1] {
            assert_eq!(g.cost(0, g.p[0].hand[0]), due);
            play(&mut g, 1, 0);
        }
        let mut g = fixture(&["GDB_121", "CS2_065", "CS2_065"]);
        let x = g.p[0].hand[1];
        let y = g.p[0].hand[2];
        g.e[x].starting_owner = Some(0);
        play(&mut g, 1, 0);
        assert_eq!((g.cost(0, x), g.cost(0, y)), (1, 0));
    }
    #[test]
    fn stock_paints_and_converts() {
        let mut g = fixture(&["TOY_388"]);
        let x = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert!(g.e[x].f.legend && g.e[x].face_replaced);
        assert_eq!((g.e[x].atk, g.e[x].hp, g.cost(0, x)), (4, 5, 4));
        let mut g = fixture(&["GDB_302"]);
        g.p[0].deck = ["CORE_CS2_029", "CS2_182", "WW_326"]
            .map(|c| g.alloc(c).unwrap())
            .to_vec();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].deck.is_empty());
        let mut g = fixture(&["WW_327"]);
        g.p[0].deck = vec![g.alloc("CORE_CS2_024").unwrap()];
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        assert!(g.e[x].has(TAUNT));
        assert_eq!(g.e[x].hp, 4);
    }
    #[test]
    fn stock_deck_runestones_armor_and_overload() {
        let mut g = fixture(&["TOY_823", "TTN_469"]);
        g.p[0].original_deck = vec!["BE_283", "RLK_223"].into();
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        assert!(g.e[x].has(REBORN) && g.e[x].has(DRAIN) && !g.e[x].has(RUSH));
        g.p[0].armor = 2;
        g.damage(g.p[0].hero, 1);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        let mut g = fixture(&["WON_090"]);
        g.p[0].deck = vec![g.alloc("WW_326").unwrap()];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].owed, 0);
        let mut g = fixture(&["WW_326"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].owed, 2);
    }
}
