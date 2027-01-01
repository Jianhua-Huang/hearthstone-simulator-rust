//! Paid Draenei effects and Velen's history. Summoning a body never consumes a hand promise.
use super::wave::Ability;
use super::*;

pub(super) fn recount(g: &mut Duel, i: Seat, id: Id, k: usize) {
    let mut rattles = Vec::new();
    for r in g.p[i].extra().plays.iter() {
        let f = r.face;
        if f.name == "GDB_131"
            || f.kind != "minion"
            || !f.tribes.split(',').any(|s| s == "draenei" || s == "all")
        {
            continue;
        }
        if f.cry {
            g.reactions.push_back(Reaction::VelenCry(i, id, k, f));
        }
        if f.has_printed_rattle() {
            Piece::new(f).capture_rattles(id, &mut rattles);
            for body in rattles.drain(..) {
                g.reactions
                    .push_back(Reaction::GrantedDeath(i, id, k, [0, 0], g.order, body));
            }
        }
    }
}
impl Duel {
    pub(in crate::standard) fn apply_draenei_keywords(&mut self, i: Seat, id: Id) {
        let h = self.p[i].extra();
        if h.draenei_flags == 0 && h.draenei_rush == 0 {
            return;
        }
        let h = self.p[i].extra_mut();
        self.e[id].flags |= std::mem::take(&mut h.draenei_flags);
        let n = std::mem::take(&mut h.draenei_rush);
        if n > 0 {
            self.buff(id, 0, 2 * n);
            self.e[id].flags |= RUSH;
        }
    }
    pub(in crate::standard) fn draenei_payment_rewards(&mut self, i: Seat, id: Id) {
        let h = self.p[i].extra();
        if h.draenei_mana == 0 && h.draenei_hero == 0 {
            return;
        }
        let a = self.attack(i, id).max(0);
        let h = self.p[i].extra_mut();
        let hero = std::mem::take(&mut h.draenei_hero);
        let mana = std::mem::take(&mut h.draenei_mana);
        self.e[self.p[i].hero].turn_bonus += a * i64::from(hero);
        if mana > 0 {
            self.p[i].refresh_mana((a * i64::from(mana)).min(i64::from(i32::MAX)) as i32);
        }
    }
}
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "GDB_131" => passive.on(Death, Historical(Ability::Velen)),
        "GDB_135" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().draenei_mana += 1;
            Ok(())
        }),
        "GDB_232" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().draenei_hero += 1;
            Ok(())
        }),
        "GDB_861" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().draenei_rush += 1;
            Ok(())
        }),
        "GDB_444" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, prices::Price::NextTribe("draenei", 2));
            g.p[i].extra_mut().draenei_debt += 2;
            Ok(())
        }),
        "GDB_450" => Card::script(|g, Play { i, id, .. }| {
            let before = g.e[id].flags;
            for _ in 0..2 {
                g.grant_bonus(i, id);
            }
            let mut gained = g.e[id].flags & !before;
            if !g.living(i, id) {
                for flag in g.sample(
                    &[TAUNT, SHIELD, ELUSIVE, DRAIN, POISON, REBORN, RUSH, WIND],
                    2,
                ) {
                    gained |= flag;
                }
            }
            g.p[i].extra_mut().draenei_flags |= gained;
            Ok(())
        }),
        "GDB_471" => passive.on(End, Historical(Ability::CrewReward)),
        "GDB_862" => passive.on(Death, Historical(Ability::Galaxy)),
        "GDB_874" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].extra_mut().biologists.push(id);
            Ok(())
        }),
        "GDB_443" => Card::script(|g, Play { i, id, .. }| {
            let mut spells = vec![];
            for &x in &g.p[i].deck {
                let e = &g.e[x];
                if e.f.kind == "spell" && !spells.iter().any(|&(c, _)| c == e.name()) {
                    spells.push((e.name(), x));
                }
            }
            let options = g.sample(&spells, 3);
            g.offer_for(i, Choice::TakeFromDeck, id, options);
            Ok(())
        }),
        "GDB_230" => passive.on(EitherEnd, SwapStats),
        "TOY_878" => passive.on(OpponentPlayed, Historical(Ability::Celestia)),
        "AV_343" => Card::script(|g, Play { i, .. }| {
            if let Some(x) =
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.local_cost() <= 3)
            {
                g.e[x].zero_turn = g.turn;
            }
            Ok(())
        }),
        "DAL_551" | "DAL_576" | "SW_057" => passive,
        "DRG_231" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.iter().all(|&x| !g.e[x].f.neutral) {
                for c in g.pick("opponent_class5", 5, true)? {
                    g.gain(i, c)?;
                }
            }
            Ok(())
        }),
        "DRG_322" => Card::script(|g, Play { i, .. }| {
            if g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon")) {
                g.add_price(i, prices::Price::NextSpellFree);
            }
            Ok(())
        }),
        "MAW_017" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].deck.iter().all(|&x| !g.e[x].f.neutral) {
                g.mask_stats(t, 1, 1);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "SCH_149" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let (a, h) = g.all().iter().fold((0, 0), |(a, h), &x| {
                    (a.max(g.attack(g.side(x), x)), h.max(g.e[x].hp))
                });
                g.mask_stats(id, a, h);
            }
            Ok(())
        }),
        "SW_444" => Card::script(|g, Play { i, .. }| {
            if g.p.iter().any(|p| p.hero_hit_turn == g.turn) {
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "shadow");
            }
            Ok(())
        }),
        "WORK_031" => Card::script(|g, Play { i, .. }| {
            if let Some(cost) = g.p[i].hand.iter().map(|&x| g.cost(i, x)).max() {
                let pool: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.cost(i, x) == cost)
                    .collect();
                let x = pool[g.rng.below(pool.len())];
                g.p[i].hand.retain(|&y| y != x);
                g.retire_hand_entry(i, x);
                g.p[i].deck.insert(0, x);
                g.check_parity();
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
    fn exiles_return_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [22, 0]);
    }
    #[test]
    fn exiles_hero_damage_debt_and_protection_apply_once() {
        let mut g = fixture(&[
            "GDB_444", "CS2_231", "GDB_861", "GDB_232", "GDB_135", "GDB_230",
        ]);
        g.p[0].max = 10;
        play(&mut g, 1, 0);
        let y = g.spawn(0, "GDB_232", 0).unwrap();
        assert_eq!(g.e[y].hp, 4);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].owed, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].owed, 2);
        play(&mut g, 1, 0);
        let x = *g.p[0].board.last().unwrap();
        assert!(g.e[x].has(RUSH));
        assert_eq!(g.e[x].hp, 6);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, g.p[0].hero), 4);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, 9);
    }
    #[test]
    fn exiles_velen_repeats_only_played_others_both_windows() {
        let mut g = fixture(&["GDB_722", "GDB_131", "GDB_232"]);
        g.spawn(0, "GDB_722", 0).unwrap();
        play(&mut g, 1, 0);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        let target = g.p[0].hand[0];
        let x = g.p[0].board[2];
        let a = g.e[target].atk;
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[target].atk, a + 4);
        assert_eq!(g.p[0].extra().plays.len(), 2);
    }
    #[test]
    fn exiles_astronaut_and_next_turn_spell() {
        let mut g = fixture(&["GDB_443", "GDB_874"]);
        let c = g.alloc("CORE_CS2_029").unwrap();
        g.p[0].deck = vec![c];
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].hand[1], c);
        assert_eq!(g.cost(0, c), 0);
        play(&mut g, 1, 0);
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.wait.is_none());
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.wait.is_some());
        g.apply([5, 0, 0, 1]).unwrap();
    }
}
