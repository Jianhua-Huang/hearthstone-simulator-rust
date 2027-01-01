//! Historical choices bind physical cards until their final selection.
use super::*;

#[derive(Clone)]
pub(in crate::standard) enum Menu {
    Take,
    Give(Id),
    Inspect,
    Tentacle,
    Peddler,
    Guess(Name),
}

impl Duel {
    pub(in crate::standard) fn discover_cost(&mut self, i: Seat, id: Id, cost: i32) -> Checked {
        let key = self.class_pool(i, "ungoro_path")?;
        let pool: Vec<_> = book().pools[key]
            .iter()
            .copied()
            .filter(|&c| book().faces[c].cost == cost)
            .collect();
        let options = self.sample(&pool, 3).into_iter().map(|c| (c, 0)).collect();
        let choice = if self.e[id].name() == "NX2_044" {
            Choice::Vault(Menu::Peddler)
        } else {
            Choice::Gain(0, false)
        };
        self.offer_for(i, choice, id, options);
        Ok(())
    }

    pub(in crate::standard) fn vault_choice(
        &mut self,
        i: Seat,
        source: Id,
        menu: Menu,
        c: Name,
        x: Id,
        options: Vec<(Name, Id)>,
    ) -> Checked<Option<Id>> {
        let j = 1 - i;
        Ok(match menu {
            Menu::Take => {
                let offers = self.distinct_copies(&self.p[i].hand.clone(), false);
                self.offer_for(i, Choice::Vault(Menu::Give(x)), source, offers);
                Some(0)
            }
            Menu::Give(other) => {
                self.exchange_hands_pair(i, x, other);
                Some(0)
            }
            Menu::Inspect => {
                if self.p[j].hand.contains(&x) {
                    self.shuffle_hand_card(i, j, x, false);
                }
                None
            }
            Menu::Tentacle => {
                let Some(k) = self.p[i].deck.iter().position(|&y| y == x) else {
                    return Ok(Some(0));
                };
                let e = &self.e[x];
                let (atk, hp, price) = (e.atk, e.hp, e.local_cost());
                self.p[i].deck.remove(k);
                self.draw_id(i, x);
                if self.p[i].board.len() < 7 {
                    let body = self.alloc("TTN_487t")?;
                    self.set_stats(body, atk, hp);
                    self.e[body].set_cost(price);
                    self.recruit(i, i, body, usize::MAX)?;
                }
                Some(x)
            }
            Menu::Peddler => {
                let mut cards: Vec<_> = options.into_iter().map(|o| o.0).collect();
                self.rng.shuffle(&mut cards);
                self.p[j]
                    .extra_mut()
                    .peddler_guesses
                    .push((source, c, cards));
                Some(self.gain(i, c)?)
            }
            Menu::Guess(real) => {
                if c == real {
                    self.gain(i, c)?;
                }
                None
            }
        })
    }

    fn strikes(&mut self, i: Seat, id: Id, targets: impl IntoIterator<Item = Id>) {
        // Freeze both ends of each strike. Replacements and new tokens are not additional targets.
        for x in targets {
            self.reactions.push_back(Reaction::StrikeEnemy(
                i,
                id,
                self.e[id].order,
                x,
                self.e[x].order,
            ));
        }
    }
}

fn lurker(g: &mut Duel, Play { i, id, mut t, .. }: Play) -> Checked {
    // Resolve the chain before sweeping the mortally wounded. A dead neighbor
    // cannot be hit a second time and blocks retracing the path.
    while t != 0 && g.living(1 - i, t) {
        g.ability_damage(i, id, t, 3);
        if g.e[t].hp > 0 {
            break;
        }
        let Some(k) = g.p[1 - i].board.iter().position(|&x| x == t) else {
            break;
        };
        let choices: Vec<_> = g
            .neighbors(1 - i, k)
            .into_iter()
            .filter(|&x| {
                x != 0 && g.e[x].hp > 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0
            })
            .collect();
        if choices.is_empty() {
            break;
        }
        t = choices[g.rng.below(choices.len())];
    }
    g.deaths()
}

fn attack_all(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.rule_name(id) == "WW_815" {
        if !g.singleton_opening(i) {
            return Ok(());
        }
        g.e[id].immune_turn = g.turn;
    } else {
        let n = g
            .all()
            .iter()
            .filter(|&&x| g.e[x].hp > 0 && g.e[x].hp < g.e[x].max)
            .count() as i64;
        g.buff(id, n, n);
    }
    let mut enemies = g.characters(1 - i);
    g.rng.shuffle(&mut enemies);
    g.strikes(i, id, enemies);
    Ok(())
}

fn boom(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let mut cards = vec![];
    for f in &g.p[i].deaths {
        if f.cost >= 5
            && f.tribes.split(',').any(|t| matches!(t, "mech" | "all"))
            && !cards.contains(&f.name)
        {
            cards.push(f.name)
        }
    }
    for c in g.sample(&cards, 2) {
        g.spawn_group(i, i, c, usize::MAX, |g, x| {
            g.reactions
                .push_back(Reaction::RandomAttack(i, x, g.e[x].order));
            Ok(())
        })?;
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "DAL_087t" | "TTN_487t" | "LOEA16_5t" | "WW_437t" | "TTN_087" => Card::default(),
        "DAL_087" => Card::play(SummonPair("DAL_087t")),
        "RLK_222" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 repeat_cry,
                 ..
             }| {
                g.gain(i, "RLK_222t1")?;
                if !repeat_cry && g.p[i].max >= 5 && t != 0 {
                    g.ability_damage(i, id, t, 2);
                    g.deaths()?;
                }
                Ok(())
            },
        )
        .target(Target::Character),
        "RLK_222t1" => Card::script(|g, Play { i, repeat_cry, .. }| {
            g.gain(i, "RLK_222t2")?;
            if !repeat_cry && g.p[i].max >= 8 {
                g.gain_armor(i, 5);
            }
            Ok(())
        }),
        "RLK_222t2" => Card::script(|g, Play { i, id, .. }| {
            g.split_hits(i, id, if g.p[i].max >= 10 { 14 } else { 7 })
        }),
        "YOG_500" => Card::play(Armor(4)).on(Window::Death, Historical(wave::Ability::ArmorRevive)),
        "WW_437" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().digs >= 2 {
                for _ in 0..6 {
                    g.spawn_by_card(i, i, "WW_437t", usize::MAX)?;
                }
            }
            Ok(())
        }),
        "REV_238" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].hand.is_empty() {
                let options = g.distinct_copies(&g.p[1 - i].hand.clone(), false);
                g.offer_for(i, Choice::Vault(Menu::Take), id, options);
            }
            Ok(())
        }),
        "SCH_603" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].outcast_active {
                let sample = g.sample(&g.p[1 - i].hand.clone(), 3);
                let options = sample.into_iter().map(|x| (g.e[x].name(), x)).collect();
                g.offer_for(i, Choice::Vault(Menu::Inspect), id, options);
            }
            Ok(())
        }),
        "TTN_487" => Card::script(|g, Play { i, id, .. }| {
            let options = g.deck_copy_options(i, true);
            g.offer_for(i, Choice::Vault(Menu::Tentacle), id, options);
            Ok(())
        }),
        "NX2_044" => Card::script(|g, Play { i, id, .. }| g.discover_cost(i, id, 1)),
        "WW_400" => Card::script(|g, Play { i, id, .. }| {
            let a = 1 + g.rng.below(6) as i32;
            let b = 1 + g.rng.below(6) as i32;
            for n in [a, b].into_iter().chain((a == b).then_some(a)) {
                g.reactions.push_back(Reaction::CostDiscovery(i, id, n));
            }
            Ok(())
        }),
        "LOE_092" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::Gain(0, false),
                id,
                vec![("LOEA16_3", 0), ("LOEA16_4", 0), ("LOEA16_5", 0)],
            );
            Ok(())
        }),
        "LOEA16_3" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 10, 10);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "LOEA16_4" => Card::script(|g, Play { i, id, .. }| g.split_hits(i, id, g.spell(i, 10))),
        "LOEA16_5" => Card::script(|g, Play { i, .. }| {
            for _ in g.p[i].board.len()..7 {
                g.spawn_by_card(i, i, "LOEA16_5t", usize::MAX)?;
            }
            Ok(())
        }),
        "TSC_087" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].extra().returns.len() == 3 {
                for c in g.e[id].extra().returns.clone() {
                    g.gain(i, c)?;
                }
            }
            Ok(())
        }),
        "TSC_658" => Card::script(|g, Play { i, id, .. }| {
            for n in g.e[id].extra().held_spell_costs.clone() {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                g.summon_from_tier(i, n, 1)?;
            }
            Ok(())
        }),
        "TID_085" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].progress > 0 {
                g.perform(i, id, HealAllies(6), usize::MAX)?;
            }
            Ok(())
        }),
        "TOY_607" => Card::script(boom),
        "BAR_333" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].outcast_active {
                g.e[id].immune_turn = g.turn;
            }
            let enemies = g.minions(1 - i);
            if let (Some(&a), Some(&b)) = (enemies.first(), enemies.last()) {
                g.strikes(i, id, [a, b]);
            }
            Ok(())
        }),
        "REV_934" | "WW_815" => Card::script(attack_all),
        "ULD_238" => Card::script(|g, Play { i, id, .. }| {
            if super::rewards::unique(g, i) {
                g.split_damage(i, id, 10, HitTargets::EnemyMinions)?;
            }
            Ok(())
        }),
        "BT_230" => Card::script(lurker).target(Target::EnemyIfAny),
        "GIL_825" => Card::play(RepeatFlurry(2, 14)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn vault_summon_return_play_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [21, 9]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(
                g.wait.is_none()
                    && g.p[0].hand.is_empty()
                    && g.p[0].armor == 0
                    && g.p[0].board == [x],
                "{c}"
            );
            n += 1;
        }
        assert_eq!(n, 17);
    }

    #[test]
    fn vault_mana_thresholds_and_armor_revival() {
        for ready in [false, true] {
            let mut g = fixture(&["RLK_222"]);
            let hero = g.p[1].hero;
            let hp = g.e[hero].hp;
            for (threshold, name) in [(5, "RLK_222"), (8, "RLK_222t1"), (10, "RLK_222t2")] {
                g.p[0].max = threshold - i32::from(!ready);
                g.p[0].mana = g.p[0].max;
                assert_eq!(g.e[g.p[0].hand[0]].name(), name);
                assert_eq!(
                    g.legal(0).contains(&[2, 1, 0, g.p[0].board.len() as i32]),
                    threshold != 5 || !ready
                );
                play(&mut g, 1, if ready && threshold == 5 { 2 } else { 0 });
            }
            assert_eq!(g.p[0].armor, if ready { 5 } else { 0 });
            assert_eq!(hp - g.e[hero].hp, if ready { 16 } else { 7 });
        }
        let mut g = fixture(&["YOG_500"]);
        play(&mut g, 1, 0);
        for armor in [4, 0] {
            assert_eq!(g.p[0].armor, armor);
            let x = g.p[0].board[0];
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].board.len(), usize::from(armor == 4));
        }
    }

    #[test]
    fn vault_two_stage_swap_and_inspection_move_only_selected_entities() {
        let mut g = fixture(&["REV_238", "CS2_231", "CS2_182"]);
        g.p[1].hand.clear();
        let take = g.gain(1, "CS2_200").unwrap();
        let send = g.p[0].hand[2];
        g.e[take].discount = 2;
        play(&mut g, 1, 0);
        assert_ne!(g.wait.as_ref().unwrap().options[0].1, send);
        g.apply([5, 0, 0, 1]).unwrap();
        assert!(g.p[1].hand.contains(&take));
        let index = g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|&(_, x)| x == send)
            .unwrap();
        g.apply([5, 0, 0, 1 << index]).unwrap();
        assert_eq!(g.p[1].hand, [send]);
        assert_eq!(g.p[0].hand[1], take);
        assert_eq!(g.e[take].discount, 2);
        let mut g = fixture(&["REV_238"]);
        play(&mut g, 1, 0);
        assert!(g.wait.is_none());
        let mut g = fixture(&["SCH_603"]);
        g.p[1].hand.clear();
        for _ in 0..3 {
            g.gain(1, "CS2_182").unwrap();
        }
        play(&mut g, 1, 0);
        let options = &g.wait.as_ref().unwrap().options;
        assert_eq!(options.len(), 3);
        let chosen = options[2].1;
        g.apply([5, 0, 0, 4]).unwrap();
        assert_eq!(g.p[1].hand.len(), 2);
        assert!(g.p[1].deck.contains(&chosen));
    }

    #[test]
    fn vault_discovery_draws_original_but_summons_a_distinct_tentacle() {
        let mut g = fixture(&["TTN_487"]);
        let x = g.alloc("CS2_182").unwrap();
        g.e[x].gain_stats(2, 1);
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        let y = g.p[0].board[1];
        assert_eq!(g.p[0].hand, [x]);
        assert!(g.p[0].deck.is_empty());
        assert_eq!(
            (g.e[y].name(), g.e[y].atk, g.e[y].hp, g.e[y].local_cost()),
            ("TTN_487t", 6, 6, 4)
        );
        assert!(g.e[y].has(TAUNT));
    }

    #[test]
    fn vault_peddler_delays_private_guess_until_other_turn() {
        let mut a = fixture(&["NX2_044"]);
        play(&mut a, 1, 0);
        let mut b = a.clone();
        a.apply([5, 0, 0, 1]).unwrap();
        b.apply([5, 0, 0, 2]).unwrap();
        assert_eq!(a.view(1), b.view(1));
        let real = a.e[a.p[0].hand[0]].name();
        assert_eq!(book().faces[real].cost, 1);
        for g in [&mut a, &mut b] {
            assert!(g.wait.is_none());
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(g.actor(), 1);
        }
        assert_eq!(a.view(1), b.view(1));
        let slot = a
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|&(c, _)| c == real)
            .unwrap();
        for g in [&mut a, &mut b] {
            g.apply([5, 0, 0, 1 << slot]).unwrap();
        }
        assert_eq!(a.p[1].hand.len(), b.p[1].hand.len() + 1);
        assert!(a.p[1].hand.iter().any(|&x| a.e[x].name() == real));
    }

    #[test]
    fn vault_dice_and_artifact_branches() {
        let mut seen = [false; 2];
        for seed in 0..32 {
            let mut g = fixture(&["WW_400"]);
            g.rng = Random::new(seed);
            play(&mut g, 1, 0);
            let mut costs = vec![];
            while let Some(wait) = &g.wait {
                let cost = book().faces[wait.options[0].0].cost;
                assert!(
                    (1..=6).contains(&cost)
                        && wait
                            .options
                            .iter()
                            .all(|&(c, _)| book().faces[c].cost == cost)
                );
                costs.push(cost);
                g.apply([5, 0, 0, 1]).unwrap();
            }
            let doubles = costs[0] == costs[1];
            assert_eq!(costs.len(), 2 + usize::from(doubles));
            assert_eq!(g.p[0].hand.len(), costs.len());
            seen[usize::from(doubles)] = true;
            if seen == [true, true] {
                break;
            }
        }
        assert_eq!(seen, [true, true]);
        for k in 0..3 {
            let mut g = fixture(&["LOE_092"]);
            let hero = g.p[1].hero;
            let hp = g.e[hero].hp;
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1 << k]).unwrap();
            g.p[0].mana = 10;
            play(&mut g, 1, if k == 0 { 10 } else { 0 });
            match k {
                0 => assert_eq!(g.e[g.p[0].board[0]].atk, 17),
                1 => assert_eq!(hp - g.e[hero].hp, 10),
                _ => assert_eq!(g.p[0].board.len(), 7),
            }
        }
    }

    #[test]
    fn vault_held_spells_do_not_leak_across_bounce() {
        let mut g = fixture(&[
            "TSC_087",
            "TID_085",
            "TSC_658",
            "CORE_CS2_024",
            "CORE_CS2_024",
            "CORE_CS2_004",
            "CORE_CS2_029",
        ]);
        let target = g.spawn(0, "CS2_200", 0).unwrap();
        g.e[target].hp -= 4;
        for t in [2, 2, 10, 2] {
            play(&mut g, 4, t);
        }
        let before = g.p[0].hand[1..].to_vec();
        let sivara = g.p[0].hand[0];
        let hedra = g.p[0].hand[2];
        assert_eq!(g.e[hedra].extra().held_spell_costs, [2, 2, 1, 4]);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0].hand[before.len()..]
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["CORE_CS2_024", "CORE_CS2_024", "CORE_CS2_004"]
        );
        assert_eq!(g.p[0].hand[..before.len()], before);
        g.return_minion(0, sivara, 0, 0).unwrap();
        assert!(g.e[sivara].extra().returns.is_empty());
        play(&mut g, 1, 0);
        assert_eq!(g.e[target].hp, g.e[target].max);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0].board[3..]
                .iter()
                .map(|&x| g.e[x].f.cost)
                .collect::<Vec<_>>(),
            [2, 2, 1, 4]
        );
    }

    #[test]
    fn vault_forced_strikes_do_not_retarget_and_stop_on_death() {
        let mut g = fixture(&["BAR_333"]);
        let foe = g.spawn(1, "CS2_200", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!((g.e[foe].hp, g.e[g.p[0].board[0]].hp), (1, 4));
        let mut g = fixture(&["CS2_182", "BAR_333", "CS2_231"]);
        let a = g.spawn(1, "CS2_200", 0).unwrap();
        let b = g.spawn(1, "CS2_200", 1).unwrap();
        play(&mut g, 2, 0);
        assert_eq!((g.e[a].hp, g.e[b].hp), (4, 7));
        for c in ["REV_934", "WW_815"] {
            let mut g = fixture(&[c]);
            g.p[0].original_deck = ["CS2_182"].into();
            let x = g.spawn(1, "CS2_200", 0).unwrap();
            let h = g.p[1].hero;
            let hp = g.e[h].hp;
            g.e[x].hp -= 1;
            play(&mut g, 1, 0);
            let n = if c == "REV_934" { 4 } else { 3 };
            assert_eq!((hp - g.e[h].hp, 6 - g.e[x].hp), (n, n));
            assert_eq!(g.e[g.p[0].board[0]].hp, if c == "REV_934" { 2 } else { 4 });
        }
    }

    #[test]
    fn vault_neighbor_damage_sweeps_and_no_duplicate_checks() {
        let mut g = fixture(&["BT_230"]);
        for c in ["CS2_231", "CS2_120", "CS2_182", "CS2_231"] {
            g.spawn(1, c, usize::MAX).unwrap();
        }
        play(&mut g, 1, 20);
        assert_eq!(g.p[1].board.len(), 2);
        assert_eq!(g.e[g.p[1].board[0]].hp, 2);
        let mut g = fixture(&["GIL_825"]);
        for c in ["CS2_120", "CS2_231", "CS2_182"] {
            g.spawn(1, c, usize::MAX).unwrap();
        }
        play(&mut g, 1, 0);
        assert!(g.p[1].board.is_empty());
        let mut g = fixture(&["ULD_238", "ULD_238"]);
        let x = g.spawn(1, "CS2_200", 0).unwrap();
        g.p[0].deck = vec![g.alloc("CS2_120").unwrap(), g.alloc("CS2_120").unwrap()];
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].hp, 7);
        g.p[0].deck.pop();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert!(g.p[1].board.is_empty());
    }

    #[test]
    fn vault_resurrection_magnets_and_excavation() {
        for (c, magnet) in [("BOT_603", true), ("CS2_120", true), ("CS2_182", false)] {
            let mut g = fixture(&["TTN_087"]);
            let x = g.spawn(0, c, 0).unwrap();
            let atk = g.e[x].atk;
            g.apply([2, 1, 0, 0]).unwrap();
            assert_eq!(g.p[0].board.len(), if magnet { 1 } else { 2 });
            assert_eq!(g.e[x].atk, atk + if magnet { 3 } else { 0 });
        }
        let mut g = fixture(&["TOY_607"]);
        for c in ["BOT_548", "BOT_548", "BOT_603", "BOT_563"] {
            let x = g.spawn(0, c, 0).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 3);
        assert_eq!(g.p[0].attacks, 2);
        let mut g = fixture(&["WW_437", "WW_437"]);
        g.p[0].extra_mut().digs = 1;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 1);
        g.p[0].extra_mut().digs = 2;
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 7);
        assert!(g.p[0].board[2..]
            .iter()
            .all(|&x| g.e[x].name() == "WW_437t" && g.e[x].has(RUSH)));
    }
}
