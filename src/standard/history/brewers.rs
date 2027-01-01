//! Historical hand generators and their live discounts.
use super::wave::Ability;
use super::*;

impl Face {
    pub(in crate::standard) fn libram(&self) -> bool {
        matches!(
            self.name,
            "BT_011"
                | "BT_024"
                | "BT_025"
                | "GDB_137"
                | "GDB_138"
                | "GDB_139"
                | "YOP_011"
                | "YOP_011t"
        )
    }
}

fn prestor(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    for &x in &g.p[i].deck.clone() {
        let e = &g.e[x];
        if e.f.kind != "minion" {
            continue;
        }
        let (atk, hp, cost, owner) = (e.atk, e.max, e.local_cost(), e.starting_owner);
        let c = g.pick("dragon", 1, true)?[0];
        g.e[x] = Piece {
            atk,
            hp,
            max: hp,
            starting_owner: owner,
            face_replaced: true,
            cost_origin: g.order,
            ..Piece::new(book().face(c)?)
        };
        g.e[x].set_cost(cost);
    }
    Ok(())
}

fn finley(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if super::rewards::unique(g, i) {
        let powers = book()
            .classes
            .iter()
            .map(|c| {
                book()
                    .faces
                    .get(format!("{}2", c.power).as_str())
                    .map(|f| f.name)
                    .ok_or(5)
            })
            .collect::<Checked<Vec<_>>>()?;
        let options = g.pick_from(powers, 3);
        g.names(Choice::BasicPower, id, options);
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "RLK_570" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextConcoction);
            Ok(())
        }),
        "RLK_571" => passive.on(End, Historical(Ability::Brew)),
        "RLK_572" => passive.on(AnyMinionDeath, Historical(Ability::Brew)),
        "WW_043" => passive.on(Damaged, Historical(Ability::SludgeCart)),
        "WW_091" => Card {
            aura: Aura::FelDiscountDrain,
            ..Card::script(|g, Play { i, .. }| {
                for _ in 0..2 {
                    g.gain(i, "WW_044t")?;
                }
                Ok(())
            })
        },
        "GDB_141" => passive.on(Death, Historical(Ability::OldLibrams)),
        "GDB_721" => Card::play(Historical(Ability::DiscountLibrams))
            .on(Death, Historical(Ability::DiscountLibrams)),
        "GDB_728" => Card {
            spellburst: Historical(Ability::DrawLibram),
            ..Card::play(Historical(Ability::DrawLibram))
        },
        "BT_011" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Equip("BT_011t"), usize::MAX)?;
            for x in g.minions(1 - i) {
                g.e[x].hp = 1;
                g.e[x].max = 1;
            }
            Ok(())
        }),
        "BT_024" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 8);
            g.spawn_by_card(i, i, "BT_024t", usize::MAX)
        })
        .target(Target::SpellCharacter),
        "BT_011t" | "BT_024t" | "ETC_386t" => passive,
        "RLK_215" => Card::script(|g, Play { i, .. }| {
            for (k, c) in g.pick("outcast", 2, true)?.into_iter().enumerate() {
                let x = g.gain(i, c)?;
                if g.p[i].hand.last() == Some(&x) {
                    g.e[x].discount += 2;
                    if k == 0 {
                        g.p[i].hand.rotate_right(1);
                    }
                }
            }
            Ok(())
        }),
        "SW_078" => Card::script(prestor),
        "ULD_500" => Card::script(finley),
        "ETC_386" => Card::script(|g, Play { i, .. }| {
            let a = 1 + g.attack(i, g.p[i].hero);
            let h = 1 + g.p[i].armor_this_turn;
            for _ in 0..2 {
                g.spawn_group(i, i, "ETC_386t", usize::MAX, |g, x| {
                    g.set_stats(x, a, h);
                    Ok(())
                })?;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn brewers_entry_and_hand_plays() {
        crate::standard::history_tests::verify_history_plays(definition, [12, 5]);
    }
    #[test]
    fn brewers_sludge_damage_cost_drain_and_silence() {
        let mut g = fixture(&["WW_091"]);
        let hero = g.p[0].hero;
        g.damage(hero, 15);
        play(&mut g, 1, 0);
        let pop = g.p[0].board[0];
        assert_eq!(g.p[0].hand.len(), 2);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        play(&mut g, 1, 0);
        assert_eq!(g.e[hero].hp, 19);
        g.discard_hand_card(0, g.p[0].hand[0]);
        g.flush().unwrap();
        assert_eq!(g.e[hero].hp, 23);
        let cart = g.spawn(0, "WW_043", 1).unwrap();
        g.damage(cart, 1);
        g.flush().unwrap();
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].name(), "WW_044t");
        assert_eq!(g.e[*g.p[0].deck.last().unwrap()].name(), "WW_044t");
        g.silence_minion(pop);
        assert_eq!(g.cost(0, x), 3);
        play(&mut g, 1, 0);
        assert_eq!(g.e[hero].hp, 23);
    }
    #[test]
    fn brewers_deaths_mix_and_discount_one_brew_only() {
        let mut g = fixture(&["RLK_570", "GAME_005"]);
        let watcher = g.spawn(0, "RLK_572", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        for i in [0, 1] {
            let x = g.spawn(i, "CS2_182", 0).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].hand.len(), 1);
            assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        }
        assert!(![
            "RLK_570t1",
            "RLK_570t2",
            "RLK_570t3",
            "RLK_570t4",
            "RLK_570t5"
        ]
        .contains(&g.e[g.p[0].hand[0]].name()));
        g.silence_minion(watcher);
        let a = g
            .legal(0)
            .into_iter()
            .find(|a| a[0] == 2 && a[1] == 1)
            .unwrap();
        g.apply(a).unwrap();
        let x = g.gain(0, "RLK_570t1").unwrap();
        assert_eq!(g.cost(0, x), 3);
    }
    #[test]
    fn brewers_librams_draw_and_discounts() {
        let mut g = fixture(&["GDB_721", "GDB_728", "GAME_005"]);
        let a = g.alloc("BT_024").unwrap();
        let b = g.alloc("BT_011").unwrap();
        g.p[0].deck = vec![a, b];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 1);
        play(&mut g, 1, 0);
        assert!(g.p[0].deck.is_empty());
        assert_eq!(g.cost(0, b), 4);
        g.e[g.p[0].board[0]].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!((g.cost(0, a), g.cost(0, b)), (7, 3));
        let y = g.spawn(0, "GDB_141", 0).unwrap();
        g.e[y].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 5);
        let enemy = g.spawn(1, "CS2_182", 0).unwrap();
        g.p[0].mana = 10;
        play(&mut g, 4, 0);
        assert_eq!(g.e[enemy].hp, 1);
        assert_eq!(g.e[g.p[0].weapon].name(), "BT_011t");
        play(&mut g, 4, 1);
        assert!(g.controlled(0, "BT_024t"));
    }
    #[test]
    fn brewers_prestor_finley_and_outcast_edges() {
        let mut g = fixture(&["SW_078", "ULD_500", "RLK_215", "CS2_182"]);
        let x = g.alloc("CS2_182").unwrap();
        let y = g.alloc("GAME_005").unwrap();
        g.p[0].deck = vec![x, y];
        g.buff(x, 2, 2);
        g.e[x].discount = 1;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [x, y]);
        assert!(g.e[x].tribe("dragon"));
        assert_eq!((g.e[x].atk, g.e[x].max, g.e[x].local_cost()), (6, 7, 3));
        play(&mut g, 1, 0);
        let opts = &g.wait.as_ref().unwrap().options;
        assert_eq!(opts.len(), 3);
        let c = opts[0].0;
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.e[g.p[0].power].name(), c);
        assert!(c.ends_with("bp2"));
        g.p[0].mana = 4;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 3);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "CS2_182");
        for k in [0, 2] {
            let e = &g.e[g.p[0].hand[k]];
            assert!(e.f.outcast);
            assert_eq!(e.discount, 2);
        }
    }
    #[test]
    fn brewers_zok_counts_armor_gained_even_if_lost() {
        let mut g = fixture(&["ETC_386"]);
        let h = g.p[0].hero;
        g.p[0].armor = 4;
        g.gain_armor(0, 5);
        g.damage(h, 7);
        g.e[h].turn_bonus += 3;
        play(&mut g, 1, 0);
        for &x in &g.p[0].board[1..] {
            assert_eq!((g.e[x].atk, g.e[x].hp), (4, 6));
        }
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].armor_this_turn, 0);
    }
}
