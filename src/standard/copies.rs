//! Copies keep only the state appropriate to the destination. A transform
//! replaces a board entry in place, while a new summon gets a new identity.
use super::*;

impl Book {
    // Only populated tiers are indexed. A historical minion can have a
    // printed cost outside the format's pools. Never roll a different tier.
    pub(super) fn evolution_pool(&self, cost: i32, increase: i32) -> Option<Name> {
        let tier = if cost > 10 {
            cost
        } else {
            (cost + increase).min(10)
        };
        self.minion_tiers.get(&tier).copied()
    }
}

impl Piece {
    pub(super) fn physical_copy(&self) -> Self {
        let mut copy = Self {
            limb_of: 0,
            return_to: None,
            original_controller: None,
            killer: None,
            last_declaration_turn: 0,
            starting_owner: None,
            played_by: None,
            ..self.clone()
        };
        if self.f.card.trigger == Some((Window::Death, Effect::ReviveVictims)) {
            if !copy.extra().returns.is_empty() {
                copy.extra_mut().returns.clear();
            }
        }
        if copy.extra().forcing_attack
            || copy.extra().casting_after_spell
            || copy.extra().seen_attack.is_some()
            || copy.extra().rocking != 0
            || copy.extra().barrage_depth != 0
            || copy.extra().rightmost
            || copy.extra().honorable_death
        {
            let extra = copy.extra_mut();
            extra.forcing_attack = false;
            extra.casting_after_spell = false;
            extra.seen_attack = None;
            extra.rocking = 0;
            extra.barrage_depth = 0;
            extra.rightmost = false;
            extra.honorable_death = false;
        }
        // Continuous bonuses are re-derived for the new recipient.
        copy.max -= copy.aura_health;
        copy.hp = copy.hp.min(copy.max);
        copy.aura_health = 0;
        copy.aura_attack = 0;
        copy
    }

    // Rules data survives recasts, unlike payment, position and temporary modifiers.
    fn spell_payload(&self) -> Option<&Attachments> {
        self.extras.as_deref().filter(|a| {
            a.snapshot.is_some()
                || a.stored_material.is_some()
                || a.stat_bonus.is_some()
                || (self.f.kind == "spell" && !a.returns.is_empty())
        })
    }

    pub(super) fn inherit_spell(&mut self, original: &Piece) {
        self.spell_base_value = original.spell_base_value;
        if let Some(a) = original.spell_payload() {
            let target = self.extra_mut();
            target.snapshot = a.snapshot.clone();
            target.stored_material = a.stored_material.clone();
            target.stat_bonus = a.stat_bonus;
            target.returns.clone_from(&a.returns);
        }
    }
    pub(super) fn recast_effect(&self, id: Id, name: Name) -> Effect {
        if self.name() == name
            && (self.spell_base_value.is_some() || self.spell_payload().is_some())
        {
            Effect::CastAbsorbed(id)
        } else {
            Effect::CastNamed(name)
        }
    }
}

impl Duel {
    pub(super) fn fresh_spell_copy(&mut self, id: Id) -> Checked<Id> {
        let x = self.alloc(self.e[id].name())?;
        let (src, dst) = self.e.split_at_mut(x);
        let original = &src[id];
        let copy = &mut dst[0];
        copy.copied = true;
        copy.inherit_spell(original);
        Ok(x)
    }

    pub(super) fn recover_discard(&mut self, i: Seat, discarded: Id) -> Checked {
        let original = &self.e[discarded];
        let x = if original.f.kind == "spell" {
            self.fresh_spell_copy(discarded)?
        } else {
            self.alloc(original.name())?
        };
        self.e[x].discount = 1;
        self.give(i, x);
        Ok(())
    }
    pub(super) fn copy_to_hand(&mut self, i: Seat, x: Id) -> Checked<Id> {
        let mut copy = self.e[x].physical_copy();
        let other = &self.p[1 - i];
        if other.hand.contains(&x) || other.board.contains(&x) || other.deck.contains(&x) {
            copy.extra_mut().copied_from = Some(x);
        }
        self.deliver_copy(i, copy)
    }
    pub(super) fn deliver_copy(&mut self, i: Seat, material: Piece) -> Checked<Id> {
        let copy = self.alloc(material.name())?;
        self.e[copy] = material;
        self.e[copy].cost_origin = self.order;
        self.e[copy].copied = true;
        self.e[copy].known = false;
        self.give(i, copy);
        Ok(copy)
    }
    pub(super) fn copy_current(&mut self, i: Seat, id: Id, pos: usize) -> Checked<Id> {
        let mut copy = 0;
        self.copy_group(i, id, pos, |_, x| {
            if copy == 0 {
                copy = x
            }
        })?;
        Ok(copy)
    }
    pub(super) fn copy_group(
        &mut self,
        i: Seat,
        id: Id,
        pos: usize,
        finish: impl FnMut(&mut Self, Id),
    ) -> Checked {
        self.copy_group_with_limit(i, id, pos, usize::MAX, finish)
    }

    fn copy_group_with_limit(
        &mut self,
        i: Seat,
        id: Id,
        pos: usize,
        limit: usize,
        mut finish: impl FnMut(&mut Self, Id),
    ) -> Checked {
        // The reserve must be installed from the actual copy, before entry:
        // silenced copies have no appendages and fresh copies start at 99.
        if self.e[id].name() == "CATA_550" {
            for offset in 0..self.summon_quantity(i).min(limit) {
                if self.p[i].board.len() == 7 {
                    break;
                }
                let copy = self.e.len();
                self.e.push(Piece {
                    attacks: 0,
                    end_copies: 0,
                    ..self.e[id].physical_copy()
                });
                self.summon(i, copy, pos.saturating_add(offset))?;
                finish(self, copy);
                self.refresh_team(i);
            }
            return Ok(());
        }
        let name = self.e[id].name();
        for offset in 0..self.summon_quantity(i).min(limit) {
            let copy = self.spawn(i, name, pos.saturating_add(offset))?;
            if copy == 0 {
                break;
            }
            self.e[copy] = Piece {
                order: self.e[copy].order,
                residence: self.e[copy].residence,
                cost_origin: self.order,
                entered: self.turn,
                attacks: 0,
                end_copies: 0,
                ..self.e[id].physical_copy()
            };
            if self.p[i].crystal_core {
                self.e[copy].apply_crystal_base();
            }
            finish(self, copy);
            self.refresh_team(i);
        }
        Ok(())
    }

    pub(super) fn copy_self(&mut self, i: Seat, id: Id, k: usize) -> Checked {
        let own_rattle = self.e[id].f.card.trigger == Some((Window::Death, Effect::CopySelf));
        if self.living(i, id)
            || (own_rattle && (self.p[i].deck.contains(&id) || self.p[i].hand.contains(&id)))
        {
            self.copy_current(i, id, usize::MAX)?;
            return Ok(());
        }
        // Only a natural death uses the original slot and a full-health copy.
        if !own_rattle || !self.p[i].grave.contains(&id) || self.e[id].hp > 0 || self.e[id].max <= 0
        {
            return Ok(());
        }
        // Keep the existing 30-descendant limit per root, including doubled summons.
        const MAX_DESCENDANTS: usize = 30;
        let root = self
            .death_copies
            .iter()
            .rev()
            .find(|(child, _)| *child == id)
            .map_or(id, |&(_, root)| root);
        let remaining = MAX_DESCENDANTS
            .saturating_sub(self.death_copies.iter().filter(|(_, r)| *r == root).count());
        if remaining > 0 {
            self.copy_group_with_limit(i, id, k, remaining, |g, x| {
                g.e[x].hp = g.e[x].max;
                g.e[x].freeze = false;
                g.death_copies.push((x, root));
            })?;
        }
        Ok(())
    }
    pub(super) fn change_tier(&mut self, x: Id, delta: i32) -> Checked {
        let cost = self.e[x].f.cost;
        let pool = if delta < 0 {
            book()
                .minion_tiers
                .range(..=(cost + delta).max(0))
                .next_back()
                .map(|(_, &p)| p)
        } else {
            book().evolution_pool(cost, delta)
        };
        if let Some(key) = pool {
            self.transform_from(x, key)?;
        }
        Ok(())
    }

    pub(super) fn transform_from(&mut self, id: Id, key: &str) -> Checked {
        if !self.p.iter().any(|p| p.board.contains(&id)) {
            return Ok(());
        }
        let Some(&name) = self.pick(key, 1, true)?.first() else {
            return Ok(());
        };
        self.transform_into(id, name)
    }
    pub(super) fn copy_over_neighbors(&mut self, i: Seat, id: Id) -> Checked {
        let Some(k) = self.p[i].board.iter().position(|&x| x == id) else {
            return Ok(());
        };
        if self.e[id].dormant != 0 || self.e[id].hp <= 0 {
            return Ok(());
        }
        // Capture physical neighbors, never skip over a location or sleeper.
        for x in self.neighbors(i, k) {
            if x != 0 && self.living(i, x) && self.e[x].f.kind == "minion" && self.e[x].dormant == 0
            {
                self.transform_material(x, self.e[id].name(), Some(id))?;
            }
        }
        Ok(())
    }
    pub(super) fn transform_into(&mut self, id: Id, name: Name) -> Checked {
        self.transform_material(id, name, None)
    }
    pub(super) fn transform_material(
        &mut self,
        id: Id,
        name: Name,
        mut material: Option<Id>,
    ) -> Checked {
        // An earlier listener may already have removed the recipient.
        // Check before rolling replacement effects or touching its new zone.
        let i = self.side(id);
        let Some(pos) = self.p[i].board.iter().position(|&x| x == id) else {
            return Ok(());
        };
        // Replace the requested destination before checking its executable body.
        let e = &self.e[id];
        let name = if e.name() == "EDR_529" && !e.silent && e.hp > 0 && e.dormant == 0 {
            let cost = book().face(name)?.cost;
            let Some(key) = book().evolution_pool(cost, 2) else {
                return Ok(());
            };
            let replacement = self.pick(key, 1, true)?[0];
            material = None;
            replacement
        } else {
            name
        };
        #[cfg(test)]
        if self.reject_transform == Some(name) {
            return Err(5);
        }
        let f = book().face(name).inspect_err(|_| {
            #[cfg(test)]
            self.failure.at("transform", name, self.effect_source);
        })?;
        if self.e[id].name() == "REV_925" && !self.e[id].silent && self.e[id].hp > 0 {
            if let Some(x) = material {
                self.copy_current(i, x, usize::MAX)?;
            } else {
                self.spawn_by_card(i, i, name, usize::MAX)?;
            }
            return Ok(());
        }
        if f.card.play == Effect::Missing {
            #[cfg(test)]
            {
                self.failure.at("transform", name, self.effect_source);
            }
            return Err(5);
        }
        let replacement = if let Some(source) = material {
            self.e[source].physical_copy()
        } else {
            Piece {
                dormant: f.card.dormant_turns,
                ..Piece::new(f)
            }
        };
        self.order += 1;
        let old = &self.e[id];
        self.e[id] = Piece {
            order: old.order,
            residence: self.order,
            original_controller: old.original_controller,
            cost_origin: self.order,
            entered: old.entered,
            attacks: old.attacks,
            starting_owner: old.starting_owner,
            face_replaced: true,
            ..replacement
        };
        self.watch_hero_attack |= name == "SW_436";
        self.has_supplier |= matches!(name, "TLC_241" | "WW_333");
        self.has_damage_redirect |= matches!(name, "TRL_535" | "VAC_501" | "AT_124");
        // A transform retains the original slot and emits no summon for its
        // body. Colossal appendages still enter through the usual summon path.
        if self.p[i].crystal_core {
            self.e[id].apply_crystal_base();
        }
        self.appendages(i, id, pos)?;
        self.wake_on_full_board(i);
        self.refresh_team(i);
        Ok(())
    }
}
