use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Rock,
    Parcel,
    Patron,
    Serve,
    Beat(i32),
    Cast(i32),
}
fn body(r: Reward) -> Effect {
    Effect::Historical(Ability::Response(r))
}
pub(in crate::standard) fn beat(n: i32) -> Effect {
    body(Reward::Beat(n))
}
pub(in crate::standard) fn serve() -> Effect {
    body(Reward::Serve)
}
pub(in crate::standard) fn cast(n: i32) -> Effect {
    body(Reward::Cast(n))
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        use Reward::*;
        match self {
            Beat(n) => {
                if g.living(i, id) {
                    g.e[id].progress += 1;
                    g.tutor_matching(i, false, |e| e.local_cost() == n);
                }
            }
            Cast(n) => g.cast_spell_tier(i, n, 1)?,
            Parcel => {
                if g.rng.below(2) == 0 {
                    g.draw(i);
                }
            }
            Patron => {
                if g.living(i, id) && g.e[id].progress != g.turn {
                    g.e[id].progress = g.turn;
                    g.spawn_by_card(i, i, "TOY_651", usize::MAX)?;
                }
            }
            Serve => {
                let max = g.p[i].hand.iter().map(|&x| g.cost(i, x)).max();
                let choices = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| Some(g.cost(i, x)) == max)
                    .collect();
                if let Some(x) = g.pick_from(choices, 1).pop() {
                    g.e[x].discount += 1;
                }
            }
            Rock => {
                if g.living(i, id) && !g.e[id].silent {
                    g.buff(id, 1, 0);
                    let swings = g.e[id].extra().rocking;
                    let targets = g
                        .minions(1 - i)
                        .into_iter()
                        .filter(|&x| g.e[x].hp > 0)
                        .collect();
                    if swings < 30 {
                        if let Some(t) = g.pick_from(targets, 1).pop() {
                            let entry = g.e[id].residence;
                            g.e[id].extra_mut().rocking = swings + 1;
                            g.combat(i, id, t)?;
                            if swings == 0 {
                                g.reactions.push_back(Reaction::RockEnd(id, entry));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
impl Duel {
    pub(in crate::standard) fn lion_stats(&mut self, x: Id, left: u8) {
        self.names(
            Choice::LionStats(self.e[x].residence, left),
            x,
            vec!["WORK_025a", "WORK_025b"],
        );
    }
    pub(in crate::standard) fn send_whelps(&mut self, i: Seat, target: Id) -> Checked {
        let order = self.e[target].order;
        for _ in 0..2 {
            self.spawn_group(i, i, "TTN_727t", usize::MAX, |g, x| {
                g.reactions
                    .push_back(Reaction::StrikeEnemy(i, x, g.e[x].order, target, order));
                Ok(())
            })?;
        }
        Ok(())
    }
}
fn borrow(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let draw = g.rule_name(id) == "DRG_031";
    let eligible = |e: &Piece| e.f.kind == "minion" && e.f.printed_death;
    let target = if draw {
        g.tutor_matching(i, false, eligible)
    } else {
        let options = g.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| eligible(&g.e[x]))
            .collect();
        g.pick_from(options, 1).pop()
    };
    if let Some(x) = target {
        let mut bodies = vec![];
        g.e[x].capture_rattles(x, &mut bodies);
        g.e[id].extra_mut().granted_rattles.extend(bodies);
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let p = Card::default();
    Some(match c {
        "AT_031" | "AV_251" | "DAL_592" | "DMF_124" | "DMF_124t" | "DMF_248" | "DMF_248t"
        | "ETC_422" | "SCH_276" | "TTN_727" | "TTN_727t" | "TTN_731" | "TTN_733" | "VAC_527"
        | "VAC_920" => p,
        "BOT_559" => Card {
            aura: Aura::CopyIntoDeck,
            ..p
        },
        "DAL_759" | "TTN_466" => Card {
            aura: Aura::DamageArmor,
            ..p
        },
        "DRG_031" => Card::script(borrow).when(Condition::Combo),
        "LOOT_520" => Card::script(borrow),
        "ETC_419" => p.on(AfterAttack, body(Reward::Rock)),
        "ETC_534" => Card {
            aura: Aura::FragileOnOne,
            ..p
        },
        "LOE_119" => Card {
            aura: Aura::LimitHeroHit,
            ..p
        },
        "SCH_157" => Card {
            spellburst: cast(0),
            ..p
        },
        "TOY_651" => p.on(ArmorGained, body(Reward::Patron)),
        "TRL_570" => p.on(BigHeroHeal, Draw(1)),
        "ULD_161" => p.on(Declared, OwnHeroDamage(3)),
        "VAC_441" => p.on(OwnDraw, body(Reward::Parcel)),
        "WORK_025" => Card::script(|g, Play { id, .. }| {
            g.lion_stats(id, 3);
            Ok(())
        }),
        "WORK_025a" | "WORK_025b" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                if g.rule_name(id) == "WORK_025a" {
                    g.buff(t, 2, 0);
                } else {
                    g.buff(t, 0, 2);
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "WORK_040" => Card {
            aura: Aura::TemporaryDraw,
            ..p
        },
        "WW_333" => Card {
            aura: Aura::MurlocRefill,
            ..p
        },
        "WW_322" => Card::script(|g, Play { i, .. }| g.excavate_with_price(i, true)),
        "DEEP_033" => Card::script(|g, Play { i, id, .. }| {
            let options = [TAUNT, SHIELD, ELUSIVE, DRAIN, POISON, REBORN, RUSH, WIND];
            if g.living(i, id) {
                let available = options.into_iter().filter(|&v| !g.e[id].has(v)).collect();
                for flag in g.pick_from(available, 2) {
                    g.e[id].flags |= flag;
                }
            }
            g.excavate(i)
        }),
        "VAC_442" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 1 + g.p[i].elemental_streak);
            }
            Ok(())
        })
        .target(Target::Character),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn responses_paths() {
        crate::standard::history_tests::verify_history_plays(
            |c| if c == "WW_333" { None } else { definition(c) },
            [30, 5],
        );
    }
    #[test]
    fn responses_refill_and_silence() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "WW_333", 0).unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 3);
        assert!(g.p[0].hand.iter().all(|&a| g.e[a].tribe("murloc")));
        g.return_minion(0, x, 0, 0).unwrap();
        g.p[0].hand.retain(|&v| v == x);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 3);
        g.dispel_treasure(x);
        g.p[0].hand.clear();
        g.flush().unwrap();
        assert!(g.p[0].hand.is_empty());
    }
    #[test]
    fn responses_stats_and_damage() {
        let mut g = fixture(&["WORK_025", "VAC_442"]);
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        for choice in [1, 2, 1] {
            g.apply([5, 0, 0, choice]).unwrap();
        }
        assert_eq!((g.e[x].atk, g.e[x].hp), (6, 3));
        g.p[0].elemental_streak = 3;
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        let mut g = fixture(&["DEEP_033"]);
        play(&mut g, 1, 0);
        let e = &g.e[g.p[0].board[0]];
        assert!(e.tribe("beast") && e.tribe("undead"));
        assert_eq!(e.flags.count_ones(), 2);
        assert_eq!(g.p[0].extra().digs, 1);
    }
    #[test]
    fn responses_combat_and_freeze() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "TTN_727", 0).unwrap();
        let h = g.p[1].hero;
        g.combat(0, x, h).unwrap();
        assert_eq!(g.e[h].hp, 18);
        g.spawn(0, "AV_251", 3).unwrap();
        g.apply_freeze(h);
        g.flush().unwrap();
        assert_eq!(g.e[h].hp, 15);
        g.spawn(1, "LOE_119", 0).unwrap();
        g.damage(h, 7);
        assert_eq!(g.e[h].hp, 14);
        let mut g = fixture(&[]);
        let x = g.spawn(0, "ETC_419", 0).unwrap();
        for _ in 0..3 {
            g.spawn(1, "CS2_231", 0).unwrap();
        }
        g.combat(0, x, g.p[1].board[0]).unwrap();
        assert_eq!(g.e[x].atk, g.e[x].f.atk + 3);
        assert!(g.p[1].board.is_empty());
    }
    #[test]
    fn responses_one_damage_armor_draw_and_heal() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "VAC_527", 0).unwrap();
        g.damage(x, 8);
        assert_eq!(g.e[x].hp, 5);
        g.spawn(1, "ETC_534", 0).unwrap();
        g.damage(x, 5);
        g.flush().unwrap();
        g.deaths().unwrap();
        assert!(!g.p[0].board.contains(&x));
        let mut g = fixture(&[]);
        g.spawn(0, "TOY_651", 0).unwrap();
        g.gain_armor(0, 2);
        g.flush().unwrap();
        assert_eq!(g.p[0].board.len(), 2);
        g.gain_armor(0, 2);
        g.flush().unwrap();
        assert_eq!(g.p[0].board.len(), 3);
        g.spawn(0, "TRL_570", 3).unwrap();
        g.spawn(1, "WORK_040", 0).unwrap();
        let h = g.p[0].hero;
        g.damage(h, 7);
        g.heal(0, h, 2);
        g.flush().unwrap();
        assert!(g.p[0].hand.is_empty());
        g.damage(h, 3);
        g.heal(0, h, 3);
        g.flush().unwrap();
        assert!(g.e[g.p[0].hand[0]].temporary);
    }
    #[test]
    fn responses_corruption_and_shuffle() {
        let mut g = fixture(&["CS2_182", "CS2_182", "DMF_124", "DMF_248"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].atk, 4);
        let w = g.p[0].hand[1];
        assert_eq!((g.e[w].name(), g.e[w].dur), ("DMF_248t", 3));
        let mut g = fixture(&["GDB_303"]);
        g.p[0].deck.clear();
        g.spawn(0, "BOT_559", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 10);
        assert!(g.p[0].deck.iter().all(|&x| g.e[x].discount == 2));
    }
}
