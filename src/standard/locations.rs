//! Placement is a card play. Activation spends durability first, so the
//! final use can make room for its own summons even on a full board.
use super::*;
use reactions::GroupReward;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "TIME_211" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.empower_locations(
                    i,
                    "TIME_211t2",
                    "TIME_211t2t",
                    ["TIME_211t1", "TIME_211t1t"],
                )?;
            }
            if !first || both {
                g.empower_locations(
                    i,
                    "TIME_211t1",
                    "TIME_211t1t",
                    ["TIME_211t2", "TIME_211t2t"],
                )?;
            }
            Ok(())
        })
        .target(Target::Choose),
        "TIME_211t1" | "TIME_211t1t" => Card::script(|g, Play { i, id, .. }| {
            let repeat = g.e[id].name() == "TIME_211t1t";
            for c in g.pick("any_spell", g.p[i].hand_space(), true)? {
                let x = g.alloc(c)?;
                g.e[x].temporary = true;
                g.e[x].repeat_on_cast = repeat;
                g.give(i, x);
                if g.p[i].has_fragments {
                    g.settle_fragments()?;
                }
            }
            Ok(())
        }),
        "TIME_211t2" | "TIME_211t2t" => Card::script(|g, Play { i, id, t, .. }| {
            // The reference refuses this copy without an explicit cause
            // while a summon multiplier is active. Keep the charge on rollback.
            if g.summon_quantity(i) > 1 {
                return Err(5);
            }
            let upgraded = g.e[id].name() == "TIME_211t2t";
            let (a, h) = (g.attack(i, t), g.e[t].hp);
            g.copy_group(i, t, usize::MAX, |g, x| {
                if upgraded {
                    g.set_stats(x, 2 * a, 2 * h);
                }
            })
        }),
        "TLC_100" => Card::script(elise::craft),
        "TLC_101t" => Card::default(),
        "TLC_449" => Card::play(Biome),
        "TIME_890t2" => Card::play(Tower),
        "EDR_520" => Card::default(),
        "JAIL_887" => Card::script(prison::discard).on(Window::Death, ReleasePrison),
        "JAIL_887t2" => Card::default().on(Window::End, PlayPrisonDiscard),
        "JAIL_887t3" => Card::default(),
        "CATA_301" => Card::script(|g, Play { i, .. }| {
            g.p[i].convert_heal.get_or_insert(HealExpiry::Turn);
            Ok(())
        }),
        "CATA_527" => Card::script(|g, Play { i, id, t, .. }| {
            g.source_damage(i, id, t, 1, battle::DamageKind::Effect);
            g.deaths()
        })
        .on(Window::Death, Summon("CATA_527t2")),
        "CATA_527t2" => Card::default().on(Window::FelFinished, NagaAtOne),
        "CORE_REV_990" => Card::script(|g, Play { i, id, t, .. }| {
            let side = g.side(t);
            let order = g.e[t].residence;
            g.source_damage(i, id, t, 1, battle::DamageKind::Effect);
            g.deaths()?;
            g.reactions
                .push_back(Reaction::BuffCaptured(side, t, order, 2, 0));
            Ok(())
        }),
        "MEND_044" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 0, 2);
            g.e[t].flags |= TAUNT;
            // The caster's current end and next actual end, independent of
            // the recipient's controller and of extra turns.
            g.e[t].attack_lock[i] = 2;
            Ok(())
        }),
        "CATA_477" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 2, 2);
            Ok(())
        }),
        "TIME_044" | "TIME_044t1" | "TIME_044t2" => Card::script(|g, Play { id, t, .. }| {
            let name = g.e[id].name();
            if name != "TIME_044" {
                g.e[t].extra_mut().granted_rattles.push(DamageHero(2));
            }
            g.buff(t, 2, 1);
            if name == "TIME_044t2" {
                g.e[t].flags |= SHIELD;
            }
            Ok(())
        }),
        "EDR_454" => Card::script(|g, Play { i, t, .. }| {
            let index = g.stored_minions.len();
            g.stored_minions.push(std::sync::Arc::new(g.e[t].clone()));
            g.spawn_group(i, i, "EDR_454t", usize::MAX, |g, x| {
                g.e[x].extra_mut().granted_rattles.push(HatchStored(index));
                Ok(())
            })
        }),
        "EDR_454t" => Card::default(),
        "TIME_810" | "TIME_810t1" | "TIME_810t2" => Card::script(|g, Play { i, id, .. }| {
            let face = g.e[id].name();
            let mut enemies = g.minions(1 - i);
            if face == "TIME_810t2" {
                let least = enemies.iter().map(|&x| g.e[x].hp).min();
                enemies.retain(|&x| Some(g.e[x].hp) == least);
            }
            if !enemies.is_empty() {
                let x = enemies[g.rng.below(enemies.len())];
                let first = if face == "TIME_810" {
                    5
                } else {
                    g.e[x].hp.min(5)
                };
                // Split the budget before shields or other recipient rules.
                g.source_damage(i, id, x, first, battle::DamageKind::Effect);
                if first < 5 {
                    g.source_damage(
                        i,
                        id,
                        g.p[1 - i].hero,
                        5 - first,
                        battle::DamageKind::Effect,
                    );
                }
                g.deaths()?;
            }
            Ok(())
        }),
        "TIME_436" => Card::script(|g, Play { i, .. }| {
            let name = g.pick("conflux", 1, true)?[0];
            g.spawn_by_card(i, i, name, usize::MAX)
        }),
        "TIME_436t1" | "TIME_436t2" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(i, "conflux")?;
            let opts = g.pick(key, 3, false)?;
            g.names(Choice::Conflux, id, opts);
            Ok(())
        }),
        "TIME_446" => Card::script(|g, Play { i, id, .. }| {
            g.discover(i, id, "eternal_hold")?;
            g.reactions
                .push_back(Reaction::Effect(i, id, DiscountIfNoMinions));
            Ok(())
        }),
        "BE_780" => Card::play(SummonTier(5, 1)),
        "JAIL_987" => Card::script(|g, Play { i, .. }| {
            let name = g.pick("blind_spot", 1, true)?[0];
            let x = g.gain(i, name)?;
            g.e[x].needs_other_play = true;
            Ok(())
        }),
        "BE_251" => Card::script(|g, Play { i, id, .. }| {
            // The original draw decides the reward, not a replacement draw
            // or the last card that reached the hand.
            if g.draw(i).is_some_and(|x| g.e[x].f.kind != "minion") {
                g.reactions
                    .push_back(Reaction::Effect(i, id, RefreshMana(2)));
            }
            Ok(())
        }),
        "JAIL_877" => Card::play(Summon("JAIL_877t")),
        "JAIL_877t" => Card::default().on(Window::Death, Draw(1)),
        "BE_561" => Card::script(|g, Play { i, pos, .. }| {
            let insert = if g.single_turn.is_some() {
                pos
            } else {
                usize::MAX
            };
            g.summon_then(i, "BE_561t", 1, GroupReward::Forge(insert));
            Ok(())
        }),
        "BE_561t" | "JAIL_511t" => Card::default(),
        "JAIL_511" => Card::script(|g, Play { i, .. }| {
            let size = g.p[i].hand.len() as i32;
            g.summon_then(i, "JAIL_511t", 1, GroupReward::Spire(size));
            Ok(())
        }),
        "CATA_492" => Card::script(|g, Play { i, id, .. }| {
            g.herald(i, id)?;
            g.reactions.push_back(Reaction::Effect(i, id, Draw(1)));
            Ok(())
        }),
        "CATA_584" => Card::script(|g, Play { i, id, .. }| {
            let fire = g.p[i].played_schools & casting::school_bit("fire") != 0;
            for _ in 0..=usize::from(fire) {
                g.reactions
                    .push_back(Reaction::Hits(i, id, 3, reactions::HitTargets::Enemies));
            }
            Ok(())
        }),
        "FIR_907" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].amirdrassil_uses + 1;
            for effect in [SummonTier(n, 1), Armor(n)] {
                g.reactions.push_back(Reaction::Effect(i, id, effect));
            }
            g.reactions.push_back(Reaction::DrawMore(i, i64::from(n)));
            g.reactions
                .push_back(Reaction::Effect(i, id, RefreshMana(n)));
            g.p[i].amirdrassil_uses = n;
            Ok(())
        }),
        _ => return Option::None,
    })
}

impl Duel {
    // Change only the printed face. Retain charges, cooldown, stored cost
    // and the current card's position. The second branch sees the new faces.
    fn empower_locations(&mut self, i: Seat, base: Name, up: Name, removed: [Name; 2]) -> Checked {
        let p = &self.p[i];
        let mut destroy = Vec::new();
        for &x in p.board.iter().chain(&p.hand).chain(&p.deck) {
            let name = self.e[x].name();
            if name == base {
                self.e[x].f = book().face(up)?;
            } else if removed.contains(&name) {
                destroy.push(x);
            }
        }
        for x in destroy {
            if self.p[i].board.contains(&x) {
                self.destroy_location(i, x)?;
            } else if let Some(k) = self.p[i].hand.iter().position(|&id| id == x) {
                self.p[i].hand.remove(k);
                self.retire_hand_entry(i, x);
                self.p[i].bury_destroyed(x);
            } else if let Some(k) = self.p[i].deck.iter().position(|&id| id == x) {
                self.p[i].deck.remove(k);
                self.p[i].bury_destroyed(x);
            }
        }
        Ok(())
    }
    // A retained face advances only after its work (including a pending
    // discovery) has finished. Removing a spent location keeps its last face.
    pub(super) fn advance_location(&mut self, i: Seat, id: Id) -> Checked {
        if !self.p[i].board.contains(&id) {
            return Ok(());
        }
        let next = match self.e[id].name() {
            "TIME_044" => "TIME_044t1",
            "TIME_044t1" => "TIME_044t2",
            "TIME_810" => "TIME_810t1",
            "TIME_810t1" => "TIME_810t2",
            "TIME_436" => "TIME_436t1",
            "TIME_436t1" => "TIME_436t2",
            _ => return Ok(()),
        };
        self.e[id].f = book().face(next)?;
        Ok(())
    }
    pub(super) fn note_location_play(&mut self, i: Seat, face: &Face) -> Checked {
        for &x in &self.p[i].board {
            let location = &mut self.e[x];
            if location.name() != "BE_780" || location.progress == 7 {
                continue;
            }
            let b = book();
            if b.deck_ids.get(face.name) == Some(&"-") {
                return Err(5);
            }
            for (k, rune) in [&b.blood, &b.frost, &b.unholy].iter().enumerate() {
                if rune.contains(face.name) || rune.contains(b.printing(face.name)) {
                    location.progress |= 1 << k;
                }
            }
        }
        Ok(())
    }
    pub(super) fn location_actions(
        &self,
        i: Seat,
        id: Id,
        slot: i32,
        targets: &[i32],
        actions: &mut Vec<Action>,
    ) {
        let location = &self.e[id];
        if location.cooldown != 0 {
            return;
        }
        let mut activate = |t| actions.push([7, slot, t, 0]);
        if let Some(parts) = book().elise.programs.get(location.name()) {
            if location.dur > 1
                && self.p[i].board.len() == 7
                && (parts.contains(&5) || parts.contains(&7))
            {
                return;
            }
            if parts.contains(&7) {
                for &t in targets {
                    if owner(t) == i {
                        activate(t);
                    }
                }
            } else {
                activate(0);
            }
            return;
        }
        match location.name() {
            "WW_359t" | "WON_053t" => {
                for &t in targets {
                    activate(t);
                }
            }
            "WON_053t2" if location.dur > 1 && self.p[i].board.len() >= 7 => {}
            "VAC_923t" => {
                for &t in targets {
                    if owner(t) == i {
                        activate(t);
                    }
                }
            }
            "GDB_136t" => {
                if let Some(f) = location.extra().stored.and_then(|c| book().face(c).ok()) {
                    let rule = f.card.target;
                    match rule {
                        Target::SpellCharacter
                        | Target::FriendlySpellCharacter
                        | Target::EnemySpellCharacter => {
                            for t in [1, 2].into_iter().chain(self.targets(i, true)) {
                                if (rule == Target::FriendlySpellCharacter && owner(t) != i)
                                    || (rule == Target::EnemySpellCharacter && owner(t) == i)
                                {
                                    continue;
                                }
                                if owner(t) != i && t < 10 && self.board_immune(1 - i, self.at(t)) {
                                    continue;
                                }
                                activate(t);
                            }
                        }
                        Target::SpellMinion
                        | Target::FriendlySpellMinion
                        | Target::EnemySpellMinion
                        | Target::FrozenMinion
                        | Target::DamagedMinion
                        | Target::DamagedEnemy
                        | Target::UndamagedMinion
                        | Target::LegendaryMinion
                        | Target::NonLegendaryMinion { .. }
                        | Target::FriendlyTribe(_)
                        | Target::Wisp
                        | Target::FriendlyProtoss => {
                            for t in self.targets(i, true) {
                                if self.spell_filter(i, rule, self.at(t)) {
                                    activate(t);
                                }
                            }
                        }
                        _ => activate(0),
                    }
                }
            }
            "TIME_211t2" | "TIME_211t2t" | "WON_053t7" => {
                if location.dur == 1 || self.p[i].board.len() < 7 {
                    for &t in targets {
                        if owner(t) == i {
                            activate(t);
                        }
                    }
                }
            }
            "BE_780" if location.progress != 7 => {}
            "BE_561" | "BE_780" if location.dur > 1 && self.p[i].board.len() == 7 => {}
            "CATA_527" | "TLC_433t2" => {
                activate(i as i32 + 1);
                if !self.board_immune(1 - i, self.p[1 - i].hero) {
                    activate(2 - i as i32);
                }
                for &t in targets {
                    activate(t);
                }
            }
            "CATA_477" | "JAIL_887" => {
                for (k, &x) in self.p[i].hand.iter().enumerate() {
                    if location.name() == "JAIL_887" || self.e[x].f.kind == "minion" {
                        activate(hand_slot(i, k));
                    }
                }
            }
            "WW_001t11" | "CORE_REV_990" | "MEND_044" | "TIME_044" | "TIME_044t1"
            | "TIME_044t2" => {
                for &t in targets {
                    activate(t);
                }
            }
            "EDR_454" => {
                for &t in targets {
                    if owner(t) == i && self.e[self.at(t)].tribe("dragon") {
                        activate(t);
                    }
                }
            }
            _ => activate(0),
        }
    }
    pub(super) fn shrine_cast(&mut self, i: Seat, id: Id, mana: i32) -> Checked {
        self.cast_spell_tier(i, mana, 1)?;
        self.complete(
            i,
            Completion::Location {
                id,
                private_target: false,
            },
        )
    }
    pub(super) fn destroy_location(&mut self, i: Seat, id: Id) -> Checked {
        self.remove_location(i, id);
        self.flush()
    }
    pub(super) fn remove_location(&mut self, i: Seat, id: Id) {
        self.p[i].board.retain(|&x| x != id);
        self.p[i].bury_destroyed(id);
        self.refresh_team(i);
        self.equipment_rattles(i, id);
    }
    pub(super) fn activate_location(&mut self, i: Seat, id: Id, t: Id) -> Checked {
        self.p[i].location_uses += 1;
        // Prison discards are public. A buff to a retained hand card is private.
        let private_target =
            t != 0 && self.p[i].hand.contains(&t) && self.e[id].name() != "JAIL_887";
        // Summons go to the right, or into the vacated slot on the final use.
        let pos = if self.single_turn.is_some() && self.e[id].name() == "BE_561" {
            self.p[i].board.iter().position(|&x| x == id).ok_or(3)?
                + usize::from(self.e[id].dur > 1)
        } else {
            0
        };
        self.e[id].dur -= 1;
        self.e[id].cooldown = 2;
        if self.e[id].dur == 0 {
            self.destroy_location(i, id)?;
        }
        if self.e[id].name() == "EDR_520" {
            let mana = self.p[i].mana;
            self.consume_mana(i, mana);
            self.flush()?;
            return self.complete(i, Completion::ShrineCast(id, mana));
        }
        self.run_card(i, id, t, 0, pos)?;
        self.flush()?;
        self.complete(i, Completion::Location { id, private_target })
    }
}
