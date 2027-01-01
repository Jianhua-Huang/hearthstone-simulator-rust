//! Attack rewards that need the defender, the weapon that actually struck,
//! or the attacker's original presence. Ordinary triggers share Effect.
use super::*;

const AMMO: [Name; 4] = ["JAIL_458t1", "JAIL_458t2", "JAIL_458t3", "JAIL_458t4"];

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let hit = |body| passive.on(AfterAttack, body);
    Some(match name {
        "CORE_BT_120" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.reactions.push_back(Reaction::Challenge {
                    i,
                    id,
                    target: t,
                    orders: [g.e[id].order, g.e[t].order],
                    names: [g.e[id].name(), g.e[t].name()],
                    previous: Option::None,
                    remaining: 30,
                });
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "CAP_000" => passive.on(StealthAttack, BuffStealthAttacker),
        "CAP_005" => passive.on(StealthAttack, DiscountHandThree),
        "CAP_006" => Card::script(|g, Play { i, id, t, .. }| {
            let n = if g.e[id].progress > 0 { 3 } else { 1 };
            g.ability_damage(i, id, t, g.spell(i, n));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "JAIL_435" => Card::play(LureAttackers).hand(HandAction::Prepare),
        "EDR_014" => Card::play(AttackTwo).when(Condition::PaidAtMostThree),
        "BE_564" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deaths.len() > g.p[i].deaths_at_start {
                g.perform(i, id, AttackRandom(false), usize::MAX)?;
            }
            Ok(())
        }),
        "DINO_413" => Card::script(|g, Play { i, id, .. }| {
            let freeze = g.qualifies_kindred(i, id);
            g.p[i].next_kindred = false;
            let enemy = 1 - i;
            let selected = g.sample(&g.minions(enemy), 2);
            for &t in &selected {
                g.ability_damage(i, id, t, 2);
            }
            if freeze {
                for t in selected {
                    g.reactions
                        .push_back(Reaction::FreezeCaptured(enemy, t, g.e[t].order));
                }
            }
            Ok(())
        }),
        "TLC_825" => Card::script(|g, Play { i, id, t, .. }| {
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            if t != 0 && g.qualifies_kindred(i, id) {
                let order = g.e[t].order;
                for _ in 0..=usize::from(twice) {
                    g.reactions
                        .push_back(Reaction::MatriarchHit(i, id, t, order));
                }
            }
            Ok(())
        })
        .target(Target::KindredEnemy),
        "TLC_840" => hit(DamageHero(2)),
        "CAP_003" => hit(Draw(1)),
        "JAIL_030" => hit(Escape),
        "TTN_812" => hit(Gain("TTN_812t")),
        "NX2_006" => passive.on(HeroAttacked, Summon("NX2_006t")),
        "TTN_812t" | "NX2_006t" | "TRL_223" | "LOOT_218" | "TLC_247" => passive,
        "BE_552" => hit(Gain("BE_553t")),
        "TLC_833" => hit(Summon("TLC_903t")),
        "JAIL_450" => hit(Summon("HERO_11bpt")),
        "JAIL_730" => hit(Gain("JAIL_732")),
        "TLC_478" => hit(AllDamage(1)),
        "END_016" => hit(DiscardHighest),
        "BE_558" => hit(HealthToArmor),
        "CATA_467" => hit(BuffRandomAttack),
        "EDR_416" => hit(Summon("EDR_416t")),
        "EDR_416t" => Card {
            dormant_turns: 2,
            ..passive
        },
        "JAIL_329" => hit(BuffPaladins),
        "CAP_103" => hit(FireCannons),
        "BE_771" => hit(Lash),
        "JAIL_458" => Card::play(Ammunition),
        "JAIL_875" | "EDR_842" => passive,
        c if AMMO.contains(&c) => passive,
        _ => return Option::None,
    })
}

impl Duel {
    pub(super) fn reveal_attacker(&mut self, i: Seat, id: Id) {
        if !self.e[id].has(STEALTH) {
            return;
        }
        if self.e[id].name() != "BT_713t" || self.e[id].silent {
            self.e[id].flags &= !STEALTH;
        }
        if self.e[id].f.kind != "minion" {
            return;
        }
        for (_, listener, body) in self.listeners(i, |w, _| w == Window::StealthAttack) {
            let task = match body {
                Effect::BuffStealthAttacker => {
                    Reaction::BuffCaptured(i, id, self.e[id].residence, 2, 2)
                }
                _ => Reaction::Effect(i, listener, body),
            };
            self.reactions.push_back(task);
        }
        // Board listeners may suspend for a choice before the held cards advance.
        // Snapshot the actual hand cards so new draws never inherit the old event.
        for (seat, side) in self.p.iter().enumerate() {
            for &x in &side.hand {
                if self.e[x].name() == "CAP_006" && self.e[x].progress == 0 {
                    self.reactions.push_back(Reaction::HeldStealth(seat, x));
                }
            }
        }
    }

    pub(super) fn attack_rewards(
        &mut self,
        i: Seat,
        id: Id,
        w: Id,
        t: Id,
        attack: i64,
        killed: bool,
    ) {
        if id == self.p[i].hero {
            if killed {
                let mut swings = 0;
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if e.name() == "TRL_241" && !e.silent && e.hp > 0 && e.dormant == 0 {
                        swings += 1;
                    }
                    if e.name() == "TRL_223" && !e.silent && e.dormant == 0 && e.hp > 0 {
                        self.reactions
                            .push_back(Reaction::Effect(i, x, Effect::Draw(1)));
                    }
                }
                if swings > 0 {
                    self.e[id].extra_mut().additional_attacks += swings;
                }
            }
            if w != 0 {
                if self.e[w].name() == "TOY_400t7" && self.e[t].f.kind == "minion" {
                    self.e[id].extra_mut().additional_attacks += 1;
                }
                if let Some((Window::HeroAttacked, body)) = self.e[w].f.card.trigger {
                    self.reactions.push_back(Reaction::Effect(i, w, body));
                }
                for &body in &self.e[w].extra().weapon_rewards {
                    self.reactions.push_back(Reaction::Effect(i, w, body));
                }
                // A weapon can already be in the grave on the last swing.
                // Capture its attack value before retirement, not on resume.
                let name = self.e[w].name();
                if name == "TIME_020t1" && killed {
                    self.reactions
                        .push_back(Reaction::Effect(i, w, Effect::DrawPortal));
                } else if name == "BE_055t" {
                    if let Some(c) = self.e[w].extra().carved {
                        self.reactions
                            .push_back(Reaction::Effect(i, w, Effect::CastNamed(c)));
                    }
                } else if name == "AV_202t2" && self.e[t].f.kind == "minion" {
                    let n = self.attack(self.side(t), t).max(0);
                    self.reactions.push_back(Reaction::WeaponHit(i, w, t, n));
                } else if matches!(name, "JAIL_875" | "EDR_842") || AMMO.contains(&name) {
                    self.reactions
                        .push_back(Reaction::WeaponHit(i, w, t, attack));
                } else {
                    self.capture(i, w, Window::AfterAttack);
                }
            }
        } else if !self.e[id].silent && self.e[id].hp > 0 {
            let card = match self.e[id].name() {
                "TTN_733" if killed => {
                    self.heal(i, id, self.e[id].max);
                    return;
                }
                "DAL_592" | "BT_487" | "TOY_103" | "OG_308" if killed => {
                    self.e[id].attacks = self.e[id].attacks.saturating_sub(1).max(0);
                    return;
                }
                "BT_123t" if killed => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Armor(10)));
                    return;
                }
                "RLK_913" if killed => {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        id,
                        Effect::Summon(self.e[t].name()),
                    ));
                    return;
                }
                "SW_024" if killed && self.e[id].extra().forcing_attack => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::BuffSelf(3, 3)));
                    return;
                }
                "GIL_547" | "OG_300" if killed => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::BuffSelf(2, 2)));
                    return;
                }
                "CFM_634" if killed => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::Grant(STEALTH)));
                    return;
                }
                "UNG_075" if self.e[t].f.kind == "hero" => {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        id,
                        Effect::EvolveAttacker(self.e[id].residence),
                    ));
                    return;
                }
                "TLC_247" if killed => self.e[t].name(),
                "LOOT_218" if self.e[t].f.kind == "hero" => "LOOT_218",
                _ => return,
            };
            self.reactions
                .push_back(Reaction::Effect(i, id, Effect::Gain(card)));
        }
    }

    pub(super) fn ammunition(&mut self, i: Seat, w: Id) {
        if self.p[i].weapon == w && self.e[w].dur > 0 {
            let options = AMMO
                .into_iter()
                .filter(|&c| c != self.e[w].name())
                .map(|c| (c, 0))
                .collect();
            self.offer_for(i, Choice::Ammunition, w, options);
        }
    }

    pub(super) fn weapon_hit(&mut self, i: Seat, w: Id, t: Id, attack: i64) -> Checked {
        let other_targets = |g: &Self| {
            g.characters(1 - i)
                .into_iter()
                .filter(|&x| x != t && g.e[x].hp > 0)
                .collect::<Vec<_>>()
        };
        match self.e[w].name() {
            "AV_202t2" => self.ability_damage(i, w, self.p[1 - i].hero, attack),
            "JAIL_875" => {
                let options = self.pick("staff_druid", 3, false)?;
                self.names(
                    Choice::Gain(attack.try_into().map_err(|_| 4)?, false),
                    w,
                    options,
                );
            }
            "EDR_842" => {
                let mut v = other_targets(self);
                v.sort_unstable();
                if !v.is_empty() {
                    let x = v[self.rng.below(v.len())];
                    self.ability_damage(i, w, x, attack);
                }
            }
            name => {
                match name {
                    "JAIL_458t1" => {
                        for x in self.sample(&other_targets(self), 2) {
                            self.freeze_target(x);
                        }
                    }
                    "JAIL_458t2" => self.perform(i, w, Effect::EnemyDamage(1, true), usize::MAX)?,
                    "JAIL_458t3" => {
                        if self.p[i].board.len() < 7 {
                            let c = self.pick("ammo_earth", 1, true)?[0];
                            let x = self.alloc(c)?;
                            self.e[x].flags |= TAUNT;
                            self.recruit(i, i, x, usize::MAX)?;
                        }
                    }
                    "JAIL_458t4" => {
                        self.perform(i, w, Effect::GainDiscounted("ammo_air", 2), usize::MAX)?
                    }
                    _ => return Err(5),
                }
                self.deaths()?;
                self.reactions
                    .push_back(Reaction::Effect(i, w, Effect::Ammunition));
                return Ok(());
            }
        }
        self.deaths()
    }

    pub(super) fn discard_one(&mut self, i: Seat, effect: Effect) {
        let mut choices = self.p[i].hand.clone();
        if choices.is_empty() {
            return;
        }
        if effect != Effect::DiscardRandom {
            let key = |&x: &Id| self.quoted_cost(i, x);
            let best = if effect == Effect::DiscardHighest {
                choices.iter().map(key).max()
            } else {
                choices.iter().map(key).min()
            };
            choices.retain(|x| Some(key(x)) == best);
        }
        let x = choices[if choices.len() == 1 && effect != Effect::DiscardRandom {
            0
        } else {
            self.rng.below(choices.len())
        }];
        self.discard_hand_card(i, x);
    }
    pub(super) fn discard_hand_card(&mut self, i: Seat, x: Id) {
        self.p[i].discards += 1;
        self.p[i]
            .extra_mut()
            .discarded_cards
            .push(replay::Record::capture(x, &self.e[x], self.e[x].f));
        self.refresh_team(i);
        // A public discard remains observable if Rewind restores this hand slot.
        self.e[x].known = true;
        self.p[i].hand.retain(|&y| x != y);
        self.p[i].grave.push(x);
        self.observe(i, |w, _| w == Window::Discarded);
        if matches!(self.e[x].name(), "KAR_205" | "RLK_532" | "WON_098") {
            self.reactions.push_back(Reaction::DiscardSummon(i, x));
        }
        if self.e[x].name() == "UNG_836" {
            self.p[i].grave.pop();
            self.buff(x, 2, 2);
            self.give(i, x);
        }
        if self.e[x].name() == "TRL_252" {
            for _ in 0..2 {
                self.reactions
                    .push_back(Reaction::DrawnCopy(i, Box::new(self.e[x].physical_copy())));
            }
        }
        if self.e[x].name() == "SCH_147" {
            self.reactions
                .push_back(Reaction::Death(i, x, usize::MAX, [0, 0], self.order));
        }
        if self.e[x].name() == "WW_044t" {
            self.reactions
                .push_back(Reaction::Effect(i, x, Effect::Sludge));
        }
        if self.e[x].name() == "CATA_499" {
            self.reactions
                .push_back(Reaction::Effect(i, x, Effect::SummonAcolytes));
        }
        if self.e[x].f.kind == "minion" {
            for &source in &self.p[i].board {
                let e = &self.e[source];
                if e.name() == "CATA_494" && !e.silent && e.dormant == 0 && e.hp > 0 {
                    self.reactions.push_back(Reaction::DiscardCopy(i, x));
                }
            }
        }
    }
}

impl Duel {
    pub(super) fn lure_attackers(&mut self, i: Seat, id: Id) -> Checked {
        let j = 1 - i;

        if self.living(i, id) {
            for x in self.minions(j) {
                self.reactions.push_back(Reaction::ForcedDuel(
                    j,
                    x,
                    self.e[x].order,
                    id,
                    self.e[id].order,
                    false,
                ));
            }
        }

        Ok(())
    }
}
