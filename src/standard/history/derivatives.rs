use super::*;

pub(super) const SEEDS: [Name; 3] = ["REV_360t", "REV_360t1", "REV_360t2"];

pub(in crate::standard) fn derivatives(c: Name) -> &'static [Name] {
    match c {
        "TOY_501" => &["TOY_501t"],
        "TOY_312" => &["TOY_312t"],
        "TOY_513" => &["TOY_513t"],
        "TOY_307" => &["TOY_307t"],
        "TOY_351" => &["TOY_351t"],
        "TOY_811" => &["TOY_811t"],
        "TOY_915" => &["TOY_915t"],
        "TOY_601" => &["TOY_601t"],
        "TOY_380" => &["TOY_380t"],
        "TOY_801" => &["TOY_801t"],
        "TOY_341" => &["TOY_341t"],
        "TOY_340" => &["TOY_340t1"],
        "TOY_375" => &["TOY_375t"],
        "TOY_521" => &["TOY_521t1"],
        "TOY_652" => &["TOY_652t"],
        "TOY_813" => &["TOY_813t"],
        "TOY_828" => &["TOY_828t"],
        "MIS_006" => &["MIS_006t"],
        "MIS_300" => &["MIS_300t"],
        "MIS_307" => &["MIS_307t1"],
        "MIS_025" => &["MIS_025t", "MIS_025t1"],
        _ => &[],
    }
}

impl Duel {
    pub(in crate::standard) fn fan_spirits(&mut self, i: Seat, n: i64) {
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "ETC_522" && !e.silent && e.hp > 0 && e.dormant == 0 {
                self.reactions
                    .push_back(Reaction::Effect(i, x, Effect::FanSpirit(n)));
            }
        }
    }
    pub(in crate::standard) fn advance_wildseeds(&mut self, i: Seat) {
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if SEEDS.contains(&e.name()) && e.dormant > 0 && e.hp > 0 {
                self.reactions
                    .push_back(Reaction::AdvanceDormancy(i, x, e.order, e.name()));
            }
        }
    }

    pub(in crate::standard) fn summon_sized(
        &mut self,
        i: Seat,
        c: Name,
        a: i64,
        h: i64,
    ) -> Checked {
        if self.p[i].board.len() < 7 {
            let x = self.alloc(c)?;
            self.set_stats(x, a, h);
            self.recruit(i, i, x, usize::MAX)?;
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "REV_360t4" | "VAC_413t" | "MIS_307t" | "ETC_522t" | "TSC_919t" => Card::default(),
        "REV_360t" => Card {
            dormant_turns: 1,
            ..Card::default()
        },
        "REV_360t1" => Card {
            dormant_turns: 2,
            ..Card::default()
        },
        "REV_360t2" => Card {
            dormant_turns: 3,
            ..Card::default().on(Awaken, Equip("REV_360t4"))
        },
        "REV_363" | "REV_361" => Card::script(|g, Play { i, id, .. }| {
            let advance = g.e[id].name() == "REV_361";
            let cards = if advance {
                g.pick_from(SEEDS.to_vec(), 2)
            } else {
                SEEDS.to_vec()
            };
            for c in cards {
                g.reactions.push_back(Reaction::Effect(i, id, Summon(c)));
            }
            if advance {
                g.reactions
                    .push_back(Reaction::Effect(i, id, AdvanceWildseeds));
            }
            Ok(())
        }),
        "VAC_413" => Card::default().on(End, Gain("VAC_413t")),
        "SW_075" => Card::default().on(Death, BoarSword),
        "SW_075t" => Card::default().on(AfterAttack, ShatterCrystals),
        "TSC_943" => Card::script(|g, Play { i, .. }| {
            let p = &g.p[i];
            for &x in p.hand.iter().chain(&p.deck).chain([&p.weapon]) {
                if x != 0 && g.e[x].f.kind == "weapon" {
                    g.e[x].atk += 1;
                    g.e[x].dur += 1;
                }
            }
            Ok(())
        }),
        "TSC_919" => Card::default().on(Death, SunkenSentry),
        "TTN_856" => Card::default().on(End, Summon("TTN_900t")),
        "TTN_900t" | "ETC_522" => Card::default(), // counted on summon / hero health gain
        "MIS_307" | "MIS_307t1" => Card::script(|g, Play { i, id, .. }| {
            g.summon_sized(i, "MIS_307t", g.attack(i, id), g.e[id].hp.max(0))
        }),
        "TOY_521" | "TOY_521t1" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextCardThisTurn(2));
            Ok(())
        }),
        "TOY_375" | "TOY_375t" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                let n = g.attack(1 - i, t);
                g.apply_freeze(t);
                g.gain_armor(i, n.min(i32::MAX as i64) as i32);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "TOY_813" | "TOY_813t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.mask_stats(t, g.attack(i, id), g.e[id].hp.max(0));
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "TOY_828" | "TOY_828t" => Card::default().on(Death, UndeadHandBuff),
        "TOY_341" | "TOY_341t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.e[id].progress > 0 {
                g.ability_damage(i, id, t, 4);
            }
            Ok(())
        })
        .target(Target::HeldCharacter),
        "TOY_652" | "TOY_652t" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(i, "gift_demon")?;
            let cards = g.pick(key, 3, false)?;
            g.offer_for(
                i,
                Choice::WindowShopper(g.e[id].local_cost(), g.attack(i, id), g.e[id].hp.max(0)),
                id,
                cards.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "MIS_025" | "MIS_025t" | "MIS_025t1" => Card::default().on(OtherMinion, CopyEqualAttack),
        _ => return Option::None,
    })
}
