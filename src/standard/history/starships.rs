//! Starship Pieces, launch rewards and The Exodar's protocols.
use super::*;

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match c {
        "GDB_100" => passive.on(Death, Armor(4)),
        "GDB_101" | "GDB_105" | "GDB_109" => passive,
        "GDB_103" | "GDB_108" => passive, // first-spell price and paid Arcane play
        "GDB_104" => Card {
            spellburst: Thrusters,
            ..passive
        },
        "GDB_106" => Card {
            spellburst: Figurehead,
            ..passive
        },
        "GDB_107" => passive.on(OpponentPlayed, AttackPlayed(0)),
        "GDB_110" => passive.on(AfterAttack, BuffOtherAttack),
        "GDB_876" => Card::script(|g, Play { i, .. }| {
            let mut pool: Vec<_> = book().subtypes["STARSHIP_PIECE"]
                .iter()
                .copied()
                .filter(|c| {
                    book()
                        .card_roles
                        .get(c)
                        .is_some_and(|mask| mask & (1 << g.role(i)) == 0)
                })
                .collect();
            pool.sort_unstable();
            let c = pool[g.rng.below(pool.len())];
            g.gain(i, c)?;
            Ok(())
        }),
        "GDB_111" => passive.on(Death, Silo),
        "GDB_112" => passive.on(Death, Spire),
        "SC_406" => Card::play(RandomDestroy),
        "SC_409" => Card::play(EnemyDamage(1, true)),
        "GDB_130" => Card::script(|g, Play { i, id, .. }| {
            if g.construction(i).is_some() && g.living(i, id) {
                g.buff(id, 2, 2);
            }
            Ok(())
        }),
        "SC_408" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            if g.construction(i).is_some() {
                if let Some(min) = g.p[j].hand.iter().map(|&x| g.cost(j, x)).min() {
                    let cheap: Vec<_> = g.p[j]
                        .hand
                        .iter()
                        .copied()
                        .filter(|&x| g.cost(j, x) == min)
                        .collect();
                    let chosen = cheap[g.rng.below(cheap.len())];
                    g.destroy_stored_matching(j, true, |x, _| x == chosen);
                }
            }
            Ok(())
        }),
        "SC_414" | "SC_414t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 5);
            }
            if g.rule_name(id) == "SC_414t" {
                for _ in 0..g.p[i].launches {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, RandomEnemy(5)));
                }
            }
            Ok(())
        })
        .target(Target::Character),
        "GDB_120" => Card::script(|g, Play { i, id, .. }| {
            if let Some(ship) = g.construction(i) {
                g.deploy_ship(i, ship)?;
                g.reactions
                    .push_back(Reaction::Protocol(i, id, ship, g.e[ship].residence));
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
impl Duel {
    pub(in crate::standard) fn protocol(
        &mut self,
        i: Seat,
        source: Id,
        ship: Id,
        entry: i32,
        command: Name,
    ) -> Checked {
        if !self.living(i, ship) || self.e[ship].residence != entry {
            return Ok(());
        }
        match command {
            "GDB_100a" => {
                let hp = self.e[ship].hp.try_into().map_err(|_| 5)?;
                self.gain_armor(i, hp);
                self.gain_armor(i, hp);
            }
            "GDB_100b" => self.split_hits(
                i,
                source,
                self.attack(i, ship).max(0).try_into().map_err(|_| 5)?,
            )?,
            "GDB_100c" => {
                for part in self.e[ship].extra().ship_parts.clone() {
                    let x = self.alloc(part)?;
                    self.e[x].set_cost(1);
                    self.e[x].copied = true;
                    self.give(i, x);
                }
            }
            _ => return Err(5),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn build(g: &mut Duel, parts: &[Name]) -> Id {
        for &part in parts {
            let x = g.spawn(0, part, usize::MAX).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
        }
        g.construction(0).unwrap()
    }
    #[test]
    fn starship_spellburst_is_shared_and_first_spell_discount_stacks() {
        let mut g = fixture(&["CORE_CS2_023", "CORE_CS2_023"]);
        let ship = build(
            &mut g,
            &["GDB_103", "GDB_103", "GDB_104", "GDB_106", "GDB_108"],
        );
        assert_eq!(g.cost(0, g.p[0].hand[0]), 3);
        g.launch(0, ship).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        g.spawn(0, "GDB_100", 1).unwrap();
        for _ in 0..3 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        g.p[0].deck.clear();
        for _ in 0..10 {
            let x = g.alloc("CS2_182").unwrap();
            g.p[0].deck.push(x);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 5);
        assert_eq!(g.p[1].board.len(), 1);
        assert_eq!(g.p[0].armor, 4);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 3);
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].board.len(), 1);
        assert_eq!(g.p[0].armor, 4);
    }
    #[test]
    fn starship_claw_and_engine_watch_live_attacks() {
        let mut g = fixture(&[]);
        let x = build(&mut g, &["GDB_107", "GDB_110"]);
        g.launch(0, x).unwrap();
        let y = g.spawn(0, "CS2_182", 1).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[1].hand.clear();
        g.p[1].mana = 10;
        let z = g.gain(1, "CS2_182").unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.e[z].hp, 1);
        assert_eq!(g.e[y].atk, 5);
    }
    #[test]
    fn starship_reentry_and_launch_abilities() {
        crate::standard::history_tests::verify_history_plays(definition, [19, 1]);
        let mut g = fixture(&["SC_414"]);
        let x = build(
            &mut g,
            &["SC_406", "SC_409", "GDB_101", "GDB_105", "GDB_109"],
        );
        let enemy = g.spawn(1, "CS2_182", 0).unwrap();
        let h = g.p[1].hero;
        g.apply([10, 10, 0, 0]).unwrap();
        assert_eq!(g.p[0].mana, 5);
        assert!(g.p[1].grave.contains(&enemy));
        assert_eq!(g.e[h].hp, 29);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "SC_414t");
        let mask = RUSH | WIND | SHIELD | DRAIN;
        assert_eq!(g.board_flags(0, x) & mask, mask);
        let stats = (g.e[x].atk, g.e[x].hp);
        g.silence_minion(x);
        assert_eq!(g.board_flags(0, x) & mask, 0);
        assert_eq!(stats, (g.e[x].atk, g.e[x].hp));
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 2, 0);
        assert_eq!(g.board_flags(0, x) & mask, mask);
        assert_eq!(g.e[h].hp, 29);
        g.p[0].mana = 10;
        play(&mut g, 1, 2);
        assert_eq!(g.e[h].hp, 19);
    }
    #[test]
    fn starship_protocols_use_current_body_and_preserve_copies() {
        for k in 0..3 {
            let mut g = fixture(&["GDB_120"]);
            let x = build(&mut g, &["GDB_100", "GDB_100"]);
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].mana, 3);
            assert_eq!(g.p[0].launches, 1);
            assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
            g.apply([5, 0, 0, 1 << k]).unwrap();
            assert_eq!(g.p[0].armor, if k == 0 { 24 } else { 8 });
            assert_eq!(g.e[g.p[1].hero].hp, if k == 1 { 24 } else { 30 });
            assert_eq!(g.p[0].hand.len(), if k == 2 { 2 } else { 0 });
            for &y in &g.p[0].hand {
                assert_eq!(g.e[y].name(), "GDB_100");
                assert_eq!(g.cost(0, y), 1);
            }
            assert!(g.e[x].has(TAUNT));
            g.e[x].hp = 0;
            g.deaths().unwrap();
            assert_eq!(g.p[0].armor, if k == 0 { 32 } else { 16 });
            assert!(g.construction(0).is_none());
        }
    }
    #[test]
    fn starship_attack_deaths_use_current_attack_and_printed_material() {
        let mut g = fixture(&["GDB_130", "SC_408"]);
        let h = g.p[1].hero;
        let x = g.spawn(0, "GDB_111", 0).unwrap();
        g.buff(x, 4, 1);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[h].hp, 24);
        let y = g.construction(0).unwrap();
        assert_eq!(g.e[y].atk, 2);
        g.p[1].hand.clear();
        let a = g.gain(1, "GAME_005").unwrap();
        let b = g.gain(1, "CS2_182").unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[1]].atk, 4);
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].hand, [b]);
        assert!(g.p[1].grave.contains(&a));
        g.p[0].mana = 5;
        g.launch(0, y).unwrap();
        g.buff(y, 2, 0);
        g.e[y].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[h].hp, 20);
        let z = g.spawn(0, "GDB_112", 0).unwrap();
        g.buff(z, 11, 0);
        g.e[z].hp = 0;
        g.deaths().unwrap();
        assert!(g.p[0].board.iter().any(|&x| g.e[x].f.cost == 10));
    }
}
