//! Historical listeners, generated repeats and the source of copied cards.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Gazlowe,
    Dream,
    EndSpell,
    FillHands,
    Totems,
    Joust,
    Lilian,
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        match self {
            Self::Gazlowe => {
                let pool: Vec<_> = book().pools["toki_minions"]
                    .iter()
                    .copied()
                    .filter(|c| {
                        book().faces[c]
                            .tribes
                            .split(',')
                            .any(|t| matches!(t, "mech" | "all"))
                    })
                    .collect();
                if !pool.is_empty() {
                    let c = pool[g.rng.below(pool.len())];
                    g.gain(i, c)?;
                }
            }
            Self::Dream => {
                let c = spells::DREAMS[g.rng.below(spells::DREAMS.len())];
                g.gain(i, c)?;
            }
            Self::EndSpell => {
                let p = &g.p[i];
                let spells: Vec<_> = p.cast_history[p.casts_at_turn_start..]
                    .iter()
                    .filter(|row| row.2)
                    .collect();
                if !spells.is_empty() {
                    let &(x, c, _) = spells[g.rng.below(spells.len())];
                    let body = g.e[x].recast_effect(x, c);
                    g.reactions.push_back(Reaction::Effect(i, id, body));
                }
            }
            Self::FillHands => {
                for owner in [i, 1 - i] {
                    let n = 3usize.saturating_sub(g.p[owner].hand.len());
                    g.draw_sequence(owner, n as i64)?;
                }
            }
            Self::Totems => {
                for x in g.minions(i) {
                    if x != id && g.e[x].tribe("totem") {
                        g.buff(x, 1, 1);
                    }
                }
                for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                    let e = &mut g.e[x];
                    if e.f.kind == "minion" && e.tribe("totem") {
                        e.gain_stats(1, 1);
                    }
                }
            }
            Self::Joust => {
                if g.joust_cost(i) > g.joust_cost(1 - i)
                    && g.p[i].grave.contains(&id)
                    && g.p[i].hand_space() > 0
                {
                    g.p[i].grave.retain(|&x| x != id);
                    g.return_minion(i, id, i, 0)?;
                }
            }
            Self::Lilian => {
                g.spawn_group(i, i, "SCH_426t", k, |g, x| {
                    g.reactions
                        .push_back(Reaction::Effect(i, x, Effect::AttackRandom(false)));
                    Ok(())
                })?;
            }
        }
        Ok(())
    }
}

impl Duel {
    // Never search for another printing of the same name. The copied physical
    // card may already have left play or moved into another accessible zone.
    pub(in crate::standard) fn harvest(&mut self, i: Seat, x: Id, c: Name) -> Checked {
        let j = 1 - i;
        if self.e[x].name() != c {
            return Ok(());
        }
        if let Some(k) = self.p[j].hand.iter().position(|&y| y == x) {
            self.p[j].hand.remove(k);
            self.retire_hand_entry(j, x);
            self.give(i, x);
        } else if let Some(k) = self.p[j].deck.iter().position(|&y| y == x) {
            self.p[j].deck.remove(k);
            self.give(i, x);
        } else if self.p[j].board.contains(&x) {
            self.take_control(i, x);
        } else if self.p[j].weapon == x {
            self.p[j].weapon = 0;
            let old = self.install_weapon(i, x);
            self.retire_weapon(i, old);
        } else if let Some(k) = self.p[j].secrets.iter().position(|&(y, _)| y == x) {
            let secret = self.p[j].secrets[k].1;
            if self.can_set(i, secret) {
                self.p[j].secrets.remove(k);
                self.set_secret(i, x, secret);
            }
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let aura = |aura| Card { aura, ..passive };
    let reward = |r| Historical(Ability::Relic(r));
    Some(match name {
        "AT_027" => aura(Aura::PowerDrawFree),
        "GVG_117" => passive.on(OneCostCast, reward(Reward::Gazlowe)),
        "REV_011" => aura(Aura::Harvest),
        "BOT_039" => aura(Aura::RepeatAllDeath),
        "GIL_618" => aura(Aura::EchoMinions),
        "GIL_677" => Card::play(GainRandom("legend")),
        "BOT_700" => passive.on(Death, SummonPair("BOT_312t")),
        "GVG_112" => aura(Aura::MisguidedMinions),
        "AT_124" | "SCH_135" | "GVG_007" | "ICC_289" | "WW_825" => passive, // damage, attack, draw, freeze and summon hooks
        "WC_035" => Card {
            dormant_turns: 2,
            ..passive.on(End, reward(Reward::Dream))
        },
        "AT_128" => passive.on(Death, reward(Reward::Joust)),
        "CFM_808" => passive.on(Declared, reward(Reward::FillHands)),
        "BAR_860" => passive.on(MurlocPlay, EnemyDamage(1, true)),
        "BOT_555" => passive.on(OpponentPlayed, Historical(Ability::Celestia)),
        "CS3_005" => Card::script(|g, Play { i, .. }| {
            if let Some((x, f)) = g.p[1 - i].last_played {
                let y = if g.e[x].name() == f.name && f.kind == "spell" {
                    g.fresh_spell_copy(x)?
                } else {
                    g.alloc(f.name)?
                };
                g.e[y].extra_mut().copied_from = Some(x);
                g.e[y].copied = true;
                g.give(i, y);
            }
            Ok(())
        })
        .when(Condition::Combo),
        "DAL_558" => passive.on(End, reward(Reward::EndSpell)),
        "DMF_709" => passive.on(End, reward(Reward::Totems)),
        "ICC_405" => passive.on(SurvivedDamage, FromPool("legend")),
        "OG_229" => passive.on(End, HealWounded(8)),
        "REV_021" => aura(Aura::ThirdMinionFree),
        "SCH_182" => Card {
            spellburst: StatsFromSpellCost,
            ..passive
        },
        "SCH_426" => passive.on(Death, reward(Reward::Lilian)),
        "SCH_426t" => passive,
        "TSC_073" => passive.on(SpellFinish, HitHeroFromSpellCost),
        "TSC_635" => aura(Aura::FireAndNature).on(FrostFinished, Armor(3)),
        "ULD_262" => passive.on(OtherSummoned, None),
        // These affect deck construction or the opening only. Both historical
        // menus introduce their bodies after the opening has already happened.
        "GIL_692" | "GIL_826" | "DAL_800" | "REV_018" | "YOG_530" => passive,
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn relics_copy_trigger_waits_for_play_and_never_for_summons() {
        let mut g = fixture(&[]);
        let watcher = g.spawn(0, "BOT_555", 0).unwrap();
        g.spawn(1, "CS2_182", 0).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[watcher].name(), "BOT_555");
        g.apply([1, 0, 0, 0]).unwrap();
        g.p[1].mana = 10;
        let e = g.gain(1, "CS2_121").unwrap();
        let slot = g.p[1].hand.len() as i32;
        g.apply([2, slot, 0, 1]).unwrap();
        assert_eq!(g.e[watcher].name(), "CS2_121");
        assert_ne!(e, watcher);
        assert!(g.e[watcher].has(TAUNT));
    }
    #[test]
    fn relics_dream_spell_school_and_attack_changes() {
        let mut g = fixture(&["CORE_CS2_024", "CS2_009"]);
        let y = g.spawn(0, "TSC_635", 0).unwrap();
        let x = g.alloc("CORE_CS2_029").unwrap();
        assert_eq!(g.spell_base(0, x, 1), 3);
        assert_eq!(g.cost(0, g.p[0].hand[1]), 1);
        play(&mut g, 1, 2);
        assert_eq!(g.p[0].armor, 3);
        g.silence_minion(y);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 2);
        assert_eq!(g.spell_base(0, x, 1), 1);
        let mut g = fixture(&[]);
        let a = g.spawn(0, "SCH_135", 0).unwrap();
        let b = g.spawn(1, "CS2_182", 0).unwrap();
        g.fight(0, a, b).unwrap();
        assert_eq!(g.e[a].hp, 9);
        assert!(g.p[1].grave.contains(&b));
    }
    #[test]
    fn relics_vargoth_excludes_previous_turn_spells() {
        let mut g = fixture(&["CORE_CS2_023"]);
        g.p[0].deck = (0..6).map(|_| g.alloc("CS2_182").unwrap()).collect();
        let x = g.spawn(0, "DAL_558", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].hand.len(), 4);
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].board.contains(&x));
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].hand.len(), 5);
    }

    #[test]
    fn relics_generated_bodies_and_hand_actions() {
        crate::standard::history_tests::verify_history_plays(definition, [34, 1]);
    }

    #[test]
    fn relics_harvest_only_the_original_even_with_a_same_name_neighbor() {
        for deck in [true, false] {
            let mut g = fixture(&[]);
            g.spawn(0, "REV_011", 0).unwrap();
            let a = g.alloc("CS2_182").unwrap();
            let b = g.alloc("CS2_182").unwrap();
            g.e[b].set_cost(1);
            if deck {
                g.p[1].deck = vec![a, b];
            } else {
                g.p[1].hand = vec![a, b];
            }
            let y = g.copy_to_hand(0, b).unwrap();
            let mut stale = g.clone();
            stale.p[1].hand.retain(|&x| x != b);
            stale.p[1].deck.retain(|&x| x != b);
            stale.p[1].grave.push(b);
            play(&mut stale, 1, 0);
            assert!(stale.p[0].hand.is_empty());
            play(&mut g, 1, 0);
            assert!(g.p[0].board.contains(&y));
            assert_eq!(g.p[0].hand, [b]);
            assert_eq!(g.cost(0, b), 1);
            let zone = if deck { &g.p[1].deck } else { &g.p[1].hand };
            assert_eq!(zone, &[a]);
        }
    }

    #[test]
    fn relics_discover_and_move_the_original_to_the_board() {
        let mut g = fixture(&["DAL_729"]);
        g.spawn(0, "REV_011", 0).unwrap();
        g.p[1].hand.clear();
        let x = g.gain(1, "CS2_121").unwrap();
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        g.p[1].hand.clear();
        g.summon(1, x, 0).unwrap();
        play(&mut g, 1, 0);
        assert!(g.p[0].board.contains(&x));
        assert!(g.p[1].board.is_empty());
    }

    #[test]
    fn relics_aura_echo_and_magnet_share_one_copy_and_expire() {
        let mut g = fixture(&["BOT_700"]);
        let glinda = g.spawn(0, "GIL_618", 0).unwrap();
        let host = g.spawn(0, "BOT_312t", 1).unwrap();
        g.apply([2, 1, 0, 1]).unwrap();
        assert_eq!(g.p[0].board, [glinda, host]);
        assert_eq!(g.p[0].hand.len(), 1);
        let y = g.p[0].hand[0];
        g.e[y].discount = 10;
        assert_eq!(g.cost(0, y), 1);
        g.e[host].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].board.len(), 3);
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(!g.p[0].hand.contains(&y));
        let mut g = fixture(&["GIL_618", "CS2_121"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 1);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_121");
    }

    #[test]
    fn relics_deck_size_dragon_summons_and_third_minion() {
        let mut g = fixture(&["WW_825"]);
        let x = g.spawn(0, "JAM_030", 0).unwrap();
        g.return_minion(0, x, 0, 0).unwrap();
        g.p[0].hand.swap(0, 1);
        let a = g.p[0].hand[0];
        let b = g.p[0].hand[1];
        g.p[0].deck.truncate(3);
        let d = g.spawn(0, "EX1_563", 0).unwrap();
        g.transform_into(d, "EX1_563").unwrap();
        assert_eq!((g.cost(0, a), g.cost(0, b)), (3, 8));
        g.draw(0);
        assert_eq!(g.cost(0, a), 2);
        play(&mut g, 1, 0);
        let mut g = fixture(&["REV_021", "CS2_121", "CS2_182"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        play(&mut g, 1, 0);
    }

    #[test]
    fn relics_spells_read_quote_and_gazlowe_gives_an_actual_mech() {
        let mut g = fixture(&["CORE_CS2_023", "CORE_CS2_023"]);
        g.spawn(0, "GVG_117", 0).unwrap();
        g.spawn(0, "TSC_073", 1).unwrap();
        let x = g.spawn(0, "SCH_182", 2).unwrap();
        g.e[g.p[0].hand[0]].discount = 2;
        g.p[0].deck = (0..4).map(|_| g.alloc("CS2_182").unwrap()).collect();
        play(&mut g, 1, 0);
        assert_eq!((g.e[x].atk, g.e[x].hp), (2, 5));
        assert_eq!(g.p[0].hand.len(), 4);
        assert!(g.p[0].hand.iter().any(|&x| g.e[x].tribe("mech")));
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 5);
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        assert_eq!(g.e[x].atk, 2);
    }

    #[test]
    fn relics_damage_redirect_and_survival_check() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "AT_124", 0).unwrap();
        let h = g.p[0].hero;
        g.gain_armor(0, 3);
        g.deal(h, 4);
        assert_eq!((g.e[x].hp, g.e[h].hp, g.p[0].armor), (5, 30, 3));
        g.silence_minion(x);
        g.deal(h, 4);
        assert_eq!(g.e[h].hp, 29);
        let y = g.spawn(0, "ICC_405", 1).unwrap();
        g.deal(y, 1);
        g.flush().unwrap();
        assert!(g.e[g.p[0].board[2]].f.legend);
        let n = g.p[0].board.len();
        g.deal(y, 50);
        g.flush().unwrap();
        assert!(g.p[0].board.len() <= n);
    }

    #[test]
    fn relics_necromechanic_doubles_minion_and_weapon_rattles() {
        let mut g = fixture(&[]);
        g.spawn(0, "BOT_039", 0).unwrap();
        let victim = g.spawn(0, "EX1_029", 1).unwrap();
        g.e[victim].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        let w = g.alloc("OG_058").unwrap();
        g.e[w].extra_mut().granted_rattles.push(Effect::Armor(3));
        g.install_weapon(0, w);
        g.break_weapon(0);
        g.flush().unwrap();
        assert_eq!(g.p[0].armor, 6);
    }

    #[test]
    fn relics_dormant_and_power_draw_limits() {
        let mut g = fixture(&["WC_035"]);
        play(&mut g, 1, 0);
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert_eq!(g.e[g.p[0].board[0]].dormant, 0);
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .filter(|&&x| spells::DREAMS.contains(&g.e[x].name()))
                .count(),
            2
        );
        let mut g = fixture(&["AT_027"]);
        g.install(0, "HERO_07bp").unwrap();
        let x = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.cost(0, x), 0);
    }
}
