//! Modifiers on manual hero power use, and Sea Reaver's draw receipt.
use super::wave::Ability;
use super::*;
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    let aura = |aura| Card {
        aura,
        ..Card::default()
    };
    Some(match name {
        "DRG_401" => Card::script(|g, Play { i, .. }| {
            g.swap_main_powers();
            g.p[i].extra_mut().swap_power_back ^= true;
            Ok(())
        }),
        "BAR_544" => Card::script(|g, Play { i, .. }| {
            for t in g.characters(1 - i) {
                if g.e[t].hp > 0 {
                    g.reactions
                        .push_back(Reaction::FirePower(i, t, g.e[t].residence));
                }
            }
            Ok(())
        }),
        "EX1_006" => Card::default().on(Window::Start, Historical(Ability::Alarm)),
        "ULD_229" => Card::script(|g, _| {
            let [a, b] = &mut g.p;
            if let (Some(x), Some(y)) = (a.deck.first_mut(), b.deck.first_mut()) {
                std::mem::swap(x, y);
                g.check_parity();
            }
            Ok(())
        }),
        "TOY_895" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(g.side(t), t) {
                let (a, b) = (g.e[id].hp, g.e[t].hp);
                g.set_stats(id, g.e[id].atk, b);
                g.set_stats(t, g.e[t].atk, a);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "AT_130" => Card::default(), // draw_card
        "AT_003" => aura(Aura::PowerDamage(1)),
        "YOD_008" => aura(Aura::PowerDamage(2)),
        "AT_008" => aura(Aura::PowerUnlimited),
        "GVG_087" => aura(Aura::AimedShot),
        "ICC_068" => aura(Aura::PowerFreeze),
        "ICC_902" => aura(Aura::PowerOff),
        "TRL_315" => aura(Aura::PowerKill),
        "TRL_319" => aura(Aura::PowerNeighbors),
        "YOP_030" => aura(Aura::PowerDiscount),
        "AT_086" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[1 - i];
            let due = p.turns_started + 1;
            let old = p.extra().power_tax;
            p.extra_mut().power_tax = (due, if old.0 == due { old.1 + 5 } else { 5 });
            Ok(())
        }),
        "AT_098" => Card::script(|g, Play { i, .. }| g.install(i, g.e[g.p[1 - i].power].name())),
        "AT_115" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextPower(2));
            Ok(())
        }),
        "AV_115" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::FreePower);
            g.p[i].extra_mut().next_freeze = true;
            Ok(())
        }),
        "ETC_385" => {
            Card::play(Historical(Ability::Panther)).on(Window::Death, Historical(Ability::Panther))
        }
        "SCH_283" => Card::script(|g, Play { i, .. }| {
            if g.p[i].used > 0 {
                g.draw(i);
            }
            Ok(())
        }),
        "TRL_407" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::TurnFreePower);
            Ok(())
        }),
        _ => return Option::None,
    })
}

impl Duel {
    pub(in crate::standard) fn swap_main_powers(&mut self) {
        let [a, b] = &mut self.p;
        std::mem::swap(&mut a.power, &mut b.power);
        std::mem::swap(&mut a.saved_powers, &mut b.saved_powers);
        self.e[a.power].used = 0;
        self.e[b.power].used = 0;
        for i in 0..2 {
            if self.e[self.p[1 - i].power].name() == "ICC_827p" {
                self.clear_reflections(i);
            }
        }
    }
    pub(in crate::standard) fn fire_power(&mut self, i: Seat, t: Id, entry: i32) -> Checked {
        let x = self.p[i].power;
        let f = self.e[x].f;
        if f.card.manual_locked || (f.card.needs_area && self.p[i].board.len() == 7) {
            return Ok(());
        }
        let minion = self.e[t].f.kind == "minion";
        let target = match f.card.target {
            Target::SpellCharacter => t,
            Target::FriendlyMinion | Target::AnyTribeIfAny(_) if minion => t,
            Target::FriendlyMinion | Target::AnyTribeIfAny(_) => return Ok(()),
            _ if matches!(f.name, "HERO_05bp" | "HERO_05bp2")
                && self.aura_active(i, Aura::AimedShot) =>
            {
                t
            }
            _ => 0,
        };
        if target != 0
            && (self.e[t].residence != entry
                || !self.characters(1 - i).contains(&t)
                || self.e[t].hp <= 0)
        {
            return Ok(());
        }
        let arg = if f.card.target == Target::PowerChoice {
            if let Some(label) = self.combined_option(i, &self.e[x]) {
                code(label)
            } else {
                code(&format!("{}{}", f.name, ["a", "b"][self.rng.below(2)]))
            }
        } else {
            0
        };
        let previous = self.auto_source.replace((x, i));
        self.run_card(i, x, target, arg, 0)?;
        self.resolve_automatic_choices(i, x)?;
        self.auto_source = previous;
        if target != 0 && self.e[t].hp > 0 && self.aura_active(i, Aura::PowerFreeze) {
            self.freeze_target(t);
        }
        self.advance_power_charge(i, x)?;
        self.deaths()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn inspire_all_reenter() {
        crate::standard::history_tests::verify_history_plays(definition, [22, 0]);
    }
    #[test]
    fn inspire_swap_exchanges_current_power_and_refreshes() {
        let mut g = fixture(&["DRG_401"]);
        g.install(0, "HERO_08bp").unwrap();
        g.install(1, "HERO_01bp").unwrap();
        g.apply([3, 0, 2, 0]).unwrap();
        play(&mut g, 1, 0);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].armor, 2);
        g.apply([1, 0, 0, 0]).unwrap();
        g.install(1, "HERO_05bp").unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[0].power].name(), "HERO_05bp");
        assert_eq!(g.e[g.p[1].power].name(), "HERO_01bp");
    }
    #[test]
    fn inspire_apprentice_spends_charges_without_manual_use() {
        let mut g = fixture(&["TOY_400t6", "BAR_544"]);
        g.install(0, "HERO_01bp").unwrap();
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        let y = g.spawn(1, "CS2_182", 1).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].power].name(), "HERO_01bp");
        assert_eq!((g.p[0].mana, g.p[0].power_uses, g.p[0].armor), (1, 0, 2));
        assert_eq!([x, y].iter().filter(|&&t| g.e[t].hp <= 0).count(), 1);
        assert_eq!(g.e[g.p[1].hero].hp, 25);
    }
    #[test]
    fn inspire_alarm_swaps_without_granting_lifesteal() {
        let mut g = fixture(&["CS2_182"]);
        let x = g.spawn(0, "EX1_006", 0).unwrap();
        let y = g.p[0].hand[0];
        g.perform(0, x, Effect::Historical(Ability::Alarm), 0)
            .unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand, [x]);
        assert_eq!(g.p[0].board, [y]);
        assert!(!g.e[y].has(DRAIN));
    }
    #[test]
    fn inspire_neighbors_and_freeze_apply_once_each() {
        let mut g = fixture(&["AV_115"]);
        g.install(0, "HERO_08bp").unwrap();
        g.spawn(0, "TRL_319", 0).unwrap();
        g.spawn(0, "AT_003", 1).unwrap();
        for _ in 0..3 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].power), 0);
        g.apply([3, 0, 21, 0]).unwrap();
        assert_eq!(g.cost(0, g.p[0].power), 2);
        for &x in &g.p[1].board {
            assert_eq!(g.e[x].hp, 3);
            assert!(g.e[x].freeze);
        }
        assert_eq!(g.p[0].used, 1);
    }
    #[test]
    fn inspire_disabling_both_sides_and_costs() {
        let mut g = fixture(&["AT_086", "AT_115"]);
        g.install(0, "HERO_08bp").unwrap();
        g.install(1, "HERO_08bp").unwrap();
        let stop = g.spawn(1, "ICC_902", 0).unwrap();
        assert!(!g.legal(0).iter().any(|a| a[0] == 3));
        g.silence_minion(stop);
        g.spawn(0, "AT_008", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        for cost in [0, 2, 2] {
            assert_eq!(g.cost(0, g.p[0].power), cost);
            g.apply([3, 0, 2, 0]).unwrap();
        }
        assert_eq!(g.p[0].mana, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 27);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.cost(1, g.p[1].power), 7);
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert_eq!(g.cost(1, g.p[1].power), 2);
    }
    #[test]
    fn inspire_sea_reaver_draw_and_power_kill() {
        let mut g = fixture(&[]);
        g.install(0, "HERO_08bp").unwrap();
        let x = g.spawn(0, "TRL_315", 0).unwrap();
        let target = g.spawn(1, "CS2_231", 0).unwrap();
        let card = g.alloc("AT_130").unwrap();
        g.p[0].deck = vec![card];
        g.apply([3, 0, 20, 0]).unwrap();
        assert_eq!(g.p[0].hand, [card]);
        assert_eq!(g.e[x].hp, 3);
        assert!(g.p[1].grave.contains(&target));
    }
}
