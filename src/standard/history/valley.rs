use super::*;

impl Duel {
    pub(in crate::standard) fn after_dredge(&mut self, i: Seat, id: Id, x: Id) -> Checked {
        let minion = self.e[x].f.kind == "minion";
        match self.e[id].name() {
            "TID_099" if minion && self.e[x].local_cost() == 1 && self.p[i].board.len() < 7 => {
                self.p[i].deck.retain(|&y| x != y);
                self.recruit(i, i, x, usize::MAX)?;
            }
            "TID_003" if minion && self.e[x].tribe("murloc") => {
                self.copy_group(i, x, usize::MAX, |g, y| g.set_stats(y, 2, 2))?;
            }
            "TID_700" => self.e[x].set_cost(6),
            "NX2_018" if self.e[x].tribe("undead") => {
                self.ability_damage(i, id, self.p[1 - i].hero, 5)
            }
            "TID_714" => self.gain_armor(i, self.e[x].local_cost()),
            "TSC_911" => self.e[x].discount += 1,
            _ => {}
        }
        Ok(())
    }
}
fn two(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = match g.rule_name(id) {
        "AV_136" => "AV_136t",
        "AV_219" => "AV_219t",
        _ => "AV_323t",
    };
    for _ in 0..2 {
        g.gain(i, c)?;
    }
    Ok(())
}
fn rifts(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let hero = g.rule_name(id) == "AV_316";
    if hero {
        g.perform(i, id, Effect::AllDamage(3), 0)?;
        g.deaths()?;
    }
    let n = if hero { 3 } else { 1 };
    g.shuffle_generated(i, i, std::iter::repeat_n(("AV_316t4", None), n))?;
    g.draw_sequence(i, n as i64)
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "TID_099" | "TID_003" | "TID_700" | "NX2_018" | "TID_714" | "TSC_911" => Card::play(Dredge),
        "AV_219t" | "AV_323t" | "AV_342t" | "AV_203t" | "AV_204t2" | "AV_316t" | "AV_146"
        | "AV_124" => Card::default(),
        "AV_125" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.minions(i).len() >= 3 {
                g.buff(id, 2, 2);
            }
            Ok(())
        }),
        "AV_136" | "AV_219" | "AV_323" => Card::script(two),
        "AV_136t" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 0, 2);
            Ok(())
        })
        .target(Target::SpellMinion),
        "AV_339" => Card::default().on(Window::AttackedMinion, Summon("AV_342t")),
        "AV_401" => Card::default().on(Window::SpellFinish, BuffRandomHand(1, 1)),
        "AV_711" => Card::script(|g, Play { i, id, pos, .. }| {
            if g.p[i].hand.iter().any(|&x| {
                book()
                    .card_roles
                    .get(g.e[x].name())
                    .is_some_and(|m| m & (1 << g.role(i)) == 0)
            }) {
                g.copy_self(i, id, pos)?;
            }
            Ok(())
        }),
        "AV_203p" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextCardThisTurn(2));
            Ok(())
        }),
        "AV_204" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].completed_hero_attacks;
            for _ in 0..2 {
                g.spawn_group(i, i, "AV_204t2", usize::MAX, |g, x| {
                    g.buff(x, n, 0);
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "AV_204p" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 2;
            Ok(())
        }),
        "AV_205" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            p.mana_cap = 20;
            p.max = (p.max + 1).min(p.mana_cap);
            g.draw(i);
            Ok(())
        }),
        "AV_205p" => Card::script(|g, Play { i, arg, .. }| {
            if arg != code("AV_205pa") {
                g.draw(i);
            }
            if arg != code("AV_205pb") {
                let p = &mut g.p[i];
                p.max = (p.max + 1).min(p.mana_cap);
            }
            Ok(())
        })
        .target(Target::PowerChoice),
        "AV_205pb" => Card::play(Draw(1)),
        "AV_205a" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            p.max = (p.max + 1).min(p.mana_cap);
            Ok(())
        }),
        "AV_206" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(2, true), 0)?;
            g.perform(i, id, Equip("AV_146"), 0)
        }),
        "AV_206p" => Card::play(BuffRandomHand(4, 4)),
        "AV_316" | "AV_316hp" => Card::script(rifts),
        "AV_316t4" => Card::play(Summon("AV_316t")),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn valley_dredge_moves_or_copies_only_the_selected_entity() {
        for (c, card) in [
            ("TID_099", "CS2_171"),
            ("TID_003", "CS2_168"),
            ("TID_700", "CS2_182"),
            ("NX2_018", "RLK_909t"),
            ("TID_714", "CS2_182"),
            ("TSC_911", "CS2_182"),
            ("TID_099", "CS2_182"),
        ] {
            let mut g = fixture(&[c]);
            let owner = usize::from(c == "TID_700");
            let x = g.alloc(card).unwrap();
            g.p[owner].deck = vec![x];
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1]).unwrap();
            if c == "TID_099" && card == "CS2_171" {
                assert!(g.p[0].board.contains(&x));
                assert!(g.p[0].deck.is_empty());
                continue;
            }
            assert_eq!(g.p[owner].deck, vec![x]);
            match c {
                "TID_003" => {
                    let y = g.p[0].board[1];
                    assert_eq!((g.e[y].atk, g.e[y].hp), (2, 2));
                    assert_ne!(x, y);
                }
                "TID_700" => assert_eq!(g.e[x].local_cost(), 6),
                "TID_714" => assert_eq!(g.p[0].armor, 4),
                "TSC_911" => assert_eq!(g.e[x].local_cost(), 3),
                "NX2_018" => assert_eq!(g.e[g.p[1].hero].hp, 25),
                _ => assert_eq!(g.p[0].board.len(), 1),
            }
        }
    }
    #[test]
    fn valley_guff_split_power_and_real_cap() {
        for label in ["AV_205pa", "AV_205pb"] {
            let mut g = fixture(&["AV_205"]);
            g.p[0].max = 10;
            play(&mut g, 1, 0);
            assert_eq!((g.p[0].max, g.p[0].mana_cap), (11, 20));
            g.apply([3, 0, 0, code(label)]).unwrap();
            assert_eq!(g.p[0].max, if label == "AV_205pa" { 12 } else { 11 });
            assert_eq!(g.p[0].hand.len(), if label == "AV_205pa" { 1 } else { 2 });
        }
    }
    #[test]
    fn valley_cariel_halves_before_armor_and_keeps_durability() {
        let mut g = fixture(&["AV_206", "CS2_171"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        g.damage(g.p[0].hero, 5);
        assert_eq!(g.p[0].armor, 2);
        g.spend_durability(0, w);
        assert_eq!(g.e[w].dur, 5);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].hp, 5);
    }
    #[test]
    fn valley_scabbs_returns_minions_and_kurtrus_refreshes() {
        let mut g = fixture(&["AV_203", "AV_204"]);
        let t = g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[0].hand.contains(&t));
        assert_eq!(g.p[0].board.len(), 2);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
        g.p[0].mana = 10;
        g.p[0].completed_hero_attacks = 3;
        play(&mut g, 1, 0);
        g.apply([3, 0, 0, 0]).unwrap();
        let x = g.p[0].board[2];
        assert_eq!(g.e[x].atk, 4);
        let y = g.spawn(1, "CS2_171", 0).unwrap();
        g.combat(0, x, y).unwrap();
        g.flush().unwrap();
        assert!(g.legal(0).contains(&[3, 0, 0, 0]));
    }
    #[test]
    fn valley_rifts_cast_when_drawn_and_continue() {
        let mut g = fixture(&["AV_316"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].board.len(), 4);
    }
    #[test]
    fn valley_minions_generate_and_resolve_real_rewards() {
        for (c, t) in [
            ("AV_136", "AV_136t"),
            ("AV_219", "AV_219t"),
            ("AV_323", "AV_323t"),
        ] {
            let mut g = fixture(&[c]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand.len(), 2);
            assert!(g.p[0].hand.iter().all(|&x| g.e[x].name() == t));
            play(&mut g, 1, if c == "AV_136" { 10 } else { 0 });
        }
        let mut g = fixture(&["AV_711", "AV_125", "CS2_029"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 2);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[2]].atk, 6);
        let mut g = fixture(&["GAME_005", "CS2_171"]);
        g.spawn(0, "AV_401", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].hp, 2);
        for (c, t) in [("AV_124", "AV_211t"), ("AV_339", "AV_342t")] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            let y = g.spawn(1, "CS2_172", 0).unwrap();
            g.combat(0, x, y).unwrap();
            g.flush().unwrap();
            assert!(g.controlled(0, t), "{c}");
        }
    }
}
