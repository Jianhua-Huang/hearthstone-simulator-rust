//! Casting a spell and playing the physical card have different lifecycles.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Preference {
    Explicit(Id),
    Bound(Id, i32),
    Any,
    Enemy,
    Minion(Id),
}

impl Book {
    // "elemental" is the historical catalogue prefix for exact-cost spells.
    // Only the known numeric family may have empty tiers; other pool names
    // still use checked lookups.
    pub(super) fn spell_tier(&self, cost: i64) -> Option<&[Name]> {
        self.pools
            .get(format!("elemental{cost}").as_str())
            .filter(|v| !v.is_empty())
            .map(Vec::as_slice)
    }
}

fn school_slot(school: Name) -> Option<usize> {
    ["arcane", "fel", "fire", "frost", "holy", "nature", "shadow"]
        .iter()
        .position(|&s| s == school)
}

pub(super) fn school_bit(school: Name) -> u8 {
    school_slot(school).map_or(0, |slot| 1 << slot)
}

impl Side {
    pub(super) fn played_school_last_turn(&self, school: Name) -> bool {
        self.previous_schools & school_bit(school) != 0
    }
}

impl Duel {
    // Repeated casts keep both numbers from the original acceptance.
    pub(super) fn capture_spell_price(&mut self, i: Seat, id: Id, amount: i32) {
        self.e[id].cast_quote = amount;
        if self.e[id].name() == "BE_086" {
            let hand = &self.p[i].hand;
            let price = self.quoted_cost(i, id);
            self.e[id].highest_in_hand =
                hand.contains(&id) && hand.iter().all(|&x| self.quoted_cost(i, x) <= price);
        }
        if self.e[id].name() == "BE_142" {
            self.e[id].mana_number = self.p[i].mana.max(1);
        }
    }

    pub(super) fn play_repeats(&mut self, i: Seat, id: Id) -> Checked<bool> {
        let f = self.e[id].f;
        let mut twice = self.consume_repeat(i, f.school, true)
            || self.e[id].repeat_on_play
            || self.p[i].repeat_draws.contains(&(id, self.e[id].residence))
            || self.e[id].repeat_on_cast
            || self.repeat_by_provider(i, id);
        if self.p[i].board.iter().any(|&x| {
            let e = &self.e[x];
            e.f.card.repeat_foreign_spells && !e.silent && e.dormant == 0 && e.hp > 0
        }) {
            if book().unknown_spells.contains(f.name) {
                return Err(5);
            }
            twice |= book().other_spells[self.role(i)].contains(f.name);
        }
        Ok(twice)
    }
    pub(super) fn azure_provider(&self, i: Seat, id: Id, name: Name) -> bool {
        let e = &self.e[id];
        e.name() == name
            && !e.silent
            && e.dormant == 0
            && e.hp > 0
            && self.p[i].board.iter().any(|&x| {
                x != id
                    && self.e[x].f.kind == "minion"
                    && self.e[x].hp > 0
                    && self.e[x].tribe("dragon")
            })
    }
    fn repeat_by_provider(&self, i: Seat, id: Id) -> bool {
        (self.e[id].cast_quote == 1 && self.aura_active(i, Aura::RepeatOneCost))
            || (self.e[id].cast_quote <= 2 && self.aura_active(i, Aura::RepeatCheap))
            || (self.e[id].f.school == "arcane" && self.aura_active(i, Aura::RepeatArcane))
            || (self.e[id].f.school == "arcane"
                && self.p[i]
                    .board
                    .iter()
                    .any(|&x| self.azure_provider(i, x, "TIME_852t1")))
    }

    // Simultaneous repeat policies consume together. They take the maximum
    // cast count, not a product. Schools also apply to automatic casts.
    pub(super) fn consume_repeat(&mut self, i: Seat, school: Name, manual: bool) -> bool {
        let p = &mut self.p[i];
        let mut twice = std::mem::take(&mut p.repeat_any);
        if manual && p.repeat_plays > 0 {
            p.repeat_plays -= 1;
            twice = true;
        }
        if let Some(slot) = school_slot(school) {
            twice |= std::mem::take(&mut p.repeat_school[slot]);
        }
        twice
    }

    // A repeat pays once. Each cast still owns its separate Discover offer.
    pub(super) fn repeat_spell(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        arg: i32,
        aimed: bool,
        neighbors: Option<[Id; 2]>,
    ) -> Checked {
        // A paid repeat shares its enclosing death window. An automatic
        // repeat follows the original cast's ordinary death checkpoint.
        if neighbors.is_some() {
            self.defer_deaths += 1;
        }
        self.repeat_iteration(i, id, t, arg, aimed, neighbors, true)
    }

    pub(super) fn repeat_iteration(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        arg: i32,
        aimed: bool,
        neighbors: Option<[Id; 2]>,
        first: bool,
    ) -> Checked {
        self.spell_start(i, id, t, arg, neighbors.is_some() && first)?;
        if self.wait.is_some() || !self.reactions.is_empty() {
            self.reactions
                .push_back(Reaction::RepeatBody(i, id, t, arg, aimed, neighbors, first));
            return Ok(());
        }
        self.repeat_body(i, id, t, arg, aimed, neighbors, first)
    }

    pub(super) fn repeat_body(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        arg: i32,
        aimed: bool,
        neighbors: Option<[Id; 2]>,
        first: bool,
    ) -> Checked {
        // A missing original target fizzles the payload, not the cast receipt.
        let card = self.e[id].f.card;
        let has_target = !aimed
            || card.target == Target::TwoEnemies
            || self.p.iter().any(|p| p.board.contains(&t));
        if has_target {
            if neighbors.is_none() {
                self.automatic_body(i, id, t, arg)?;
                self.deaths()?;
            } else if !self.start_prefix(i, id, card)? {
                self.run_with_neighbors(i, id, t, arg, 0, neighbors)?;
                if card.rewind_retries > 0 && self.aura_active(i, Aura::RetainRewind) {
                    for _ in 0..card.rewind_retries {
                        self.reactions
                            .push_back(Reaction::RetainedRepeat(i, id, t, arg, neighbors));
                    }
                }
            }
        }
        // Keep listener offers in front of the next cast, and release the
        // common death window only after the final cast has finished.
        self.flush()?;
        if self.wait.is_some() || !self.reactions.is_empty() {
            self.reactions
                .push_back(Reaction::FinishRepeat(i, id, aimed));
        } else {
            self.spell_finish(i, id, aimed)?;
        }
        if self.wait.is_some() || !self.reactions.is_empty() {
            if first {
                self.reactions
                    .push_back(Reaction::RepeatAgain(i, id, t, arg, aimed, neighbors));
            } else if neighbors.is_some() {
                self.reactions.push_back(Reaction::ReleaseDeaths);
            }
            return Ok(());
        }
        if first {
            self.repeat_iteration(i, id, t, arg, aimed, neighbors, false)
        } else {
            if neighbors.is_some() {
                self.defer_deaths -= 1;
            }
            self.deaths()
        }
    }

    // Only this spell's own offers are automatic. Independent listeners
    // retain their player, choice events and position in the reaction queue.
    pub(super) fn automatic_body(&mut self, i: Seat, id: Id, t: Id, arg: i32) -> Checked {
        let previous = self.auto_source.replace((id, i));
        let card = self.e[id].f.card;
        if card.before != Effect::None && card.play != Effect::None {
            self.perform(i, id, card.before, usize::MAX)?;
            self.flush()?;
            self.resolve_automatic_choices(i, id)?;
        }
        let retries = if card.rewind_retries > 0 && self.aura_active(i, Aura::RetainRewind) {
            card.rewind_retries
        } else {
            0
        };
        for attempt in 0..=retries {
            self.run_play(Play {
                i,
                id,
                t,
                arg,
                pos: 0,
                first: card.target.first(self.e[id].name(), arg, 0),
                both: self.e[id].selected_both(arg, 0),
                hand_neighbors: None,
                repeat_cry: false,
                submitted_temporary: false,
                rewind_attempt: attempt > 0,
                retained_retries: 0,
            })?;
            self.resolve_automatic_choices(i, id)?;
        }
        self.auto_source = previous;
        Ok(())
    }

    pub(super) fn resolve_automatic_choices(&mut self, i: Seat, id: Id) -> Checked {
        while let Some(w) = self.wait.as_ref() {
            if w.source != id {
                // A separate listener owns the pending decision.
                return Ok(());
            }
            if w.player != i || matches!(w.kind, Choice::Rewind(..)) {
                return Err(5);
            }
            // Use exactly the same masks as a human player, including
            // multi-select offers. Concede is never an automatic choice.
            let options = self.legal(i);
            if options.len() < 2 {
                return Err(5);
            }
            let mask = options[1 + self.rng.below(options.len() - 1)][3];
            self.select(i, mask)?;
        }

        Ok(())
    }

    pub(super) fn cast_deck_spell(&mut self, i: Seat, source: Id, cap: Option<i32>) -> Checked {
        // Filter stored cards before rolling. Duplicates are distinct entries.
        let candidates: Vec<_> = self.p[i]
            .deck
            .iter()
            .enumerate()
            .filter_map(|(pos, &x)| {
                let e = &self.e[x];
                (e.f.kind == "spell" && cap.is_none_or(|max| e.local_cost() <= max)).then_some(pos)
            })
            .collect();
        if !candidates.is_empty() {
            let pos = candidates[self.rng.below(candidates.len())];
            let spell = self.p[i].deck.remove(pos);
            self.cast_random_target(i, spell, Preference::Minion(source))?;
        }
        Ok(())
    }

    pub(super) fn automatic_spell(&mut self, i: Seat, id: Id) -> Checked {
        self.cast_random_target(i, id, Preference::Any)
    }

    pub(super) fn cast_spell_tier(&mut self, i: Seat, tier: i32, count: u8) -> Checked {
        let Some(pool) = book().spell_tier(tier.into()) else {
            return Ok(());
        };
        // Draw each candidate only after the preceding cast's target,
        // automatic choices and nested reactions have consumed their RNG.
        for remaining in (0..count).rev() {
            let c = pool[self.rng.below(pool.len())];
            self.cast_stored(i, c)?;
            if self.winner != 0 || self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                break;
            }
            if remaining > 0 && (self.wait.is_some() || !self.reactions.is_empty()) {
                self.reactions
                    .push_back(Reaction::CastTier(i, tier, remaining));
                break;
            }
        }
        Ok(())
    }

    pub(super) fn cast_pool_sequence(&mut self, i: Seat, pool: Name, n: u8) -> Checked {
        for left in (0..n).rev() {
            let c = self.pick(pool, 1, true)?[0];
            self.cast_stored(i, c)?;
            if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                break;
            }
            if left > 0 && (self.wait.is_some() || !self.reactions.is_empty()) {
                self.reactions
                    .push_back(Reaction::PoolSequence(i, pool, left));
                break;
            }
        }
        Ok(())
    }
    pub(super) fn cast_fire_budget(&mut self, i: Seat, amount: i32) -> Checked {
        self.cast_budget(i, "fyrakk", amount)
    }
    pub(super) fn cast_budget(&mut self, i: Seat, key: Name, mut remaining: i32) -> Checked {
        let mut pool = book().pools[key].clone();
        while remaining > 0 {
            pool.retain(|c| book().faces[c].cost <= remaining);
            if pool.is_empty() {
                break;
            }
            let name = pool[self.rng.below(pool.len())];
            let id = self.alloc(name)?;
            remaining -= self.e[id].f.cost;
            self.cast_random_target(i, id, Preference::Enemy)?;
            if self.wait.is_some() || !self.reactions.is_empty() {
                if remaining > 0 {
                    self.reactions
                        .push_back(Reaction::CastBudget(i, key, remaining));
                }
                break;
            }
            if self.winner != 0 {
                break;
            }
        }
        Ok(())
    }

    pub(super) fn cast_random_target(
        &mut self,
        i: Seat,
        id: Id,
        preference: Preference,
    ) -> Checked {
        let f = self.e[id].f;
        if !f.card.playable() {
            return Err(5);
        }
        self.capture_spell_price(i, id, self.cost(i, id));
        self.p[i].grave.push(id);
        // Resolve a random branch before forming its target list. A failed
        // target search never re-rolls the chosen branch.
        self.e[id].combo_active = (f.combo || f.name == "SC_761") && self.p[i].played > 0;
        let mut arg = -1;
        let combined = self.combined_option(i, &self.e[id]);
        let target_rule = if let Some(label) = combined {
            arg = branch(label, 0);
            match f.card.target {
                Target::Swarm => Target::SpellMinion,
                Target::CharacterOrSummon => Target::SpellCharacter,
                Target::BuffOrSummon | Target::HitOrWave => Target::SpellMinion,
                Target::SmallOrSummon => Target::SmallOrSummon,
                other => other.choice_target(1),
            }
        } else {
            match f.card.target {
                _ if f.name == "BT_196" && self.e[id].extra().drawn_turn == Some(self.turn) => {
                    Target::None
                }
                _ if f.name == "RLK_222" && self.p[i].max < 5 => Target::None,
                _ if f.name == "GDB_456" && self.p[i].previous_elementals == 0 => Target::None,
                _ if f.name == "WW_377" && self.e[id].hand_entry_turn == self.turn => Target::None,
                _ if f.name == "CATA_557" && self.p[i].played_names.contains(&f.name) => {
                    Target::None
                }
                Target::Choose
                | Target::ChooseUpper
                | Target::ChooseSummon
                | Target::SmallOrSummon
                | Target::CharacterOrSummon
                | Target::ChooseSpellMinion
                | Target::HitOrHeal
                | Target::BuffOrSummon
                | Target::HitOrWave
                | Target::WaveOrSleep
                | Target::SummonOrHeal
                | Target::SummonOrDestroy
                | Target::SummonOrBuff
                | Target::DamageOrBuff => {
                    let k = self.rng.below(2);
                    arg = f.card.target.option(f.name, k, 0);
                    f.card.target.choice_target(k)
                }
                Target::Swarm => {
                    if self.rng.below(2) == 0 {
                        arg = branch("ants", 0);
                        Target::None
                    } else {
                        arg = branch("bites", 0);
                        Target::SpellMinion
                    }
                }
                Target::ComboCharacter if self.e[id].combo_active => Target::SpellCharacter,
                Target::ComboCharacter => Target::None,
                target => target,
            }
        };
        if let Preference::Explicit(t) | Preference::Bound(t, _) = preference {
            if target_rule == Target::TwoMinions {
                let mut others = self.all();
                others.retain(|&x| x != t && self.e[x].hp > 0);
                if others.is_empty() {
                    return Ok(());
                }
                arg = others[self.rng.below(others.len())] as i32;
            }
            let t = if target_rule == Target::None { 0 } else { t };
            if target_rule != Target::None && t == 0 {
                return Ok(());
            }
            return self.cast_resolved(i, id, t, arg);
        }
        let mut targets = match target_rule {
            Target::SmallOrSummon => self
                .all()
                .into_iter()
                .filter(|&x| self.attack(self.side(x), x) <= 3)
                .collect(),
            Target::None => vec![],
            Target::SpellMinion | Target::TwoMinions => self.all(),
            Target::SpellLocation => self
                .p
                .iter()
                .flat_map(|p| p.board.iter().copied())
                .filter(|&x| self.e[x].f.kind == "location" && self.e[x].dur > 0)
                .collect(),
            Target::FriendlySpellCharacter => self.characters(i),
            Target::EnemySpellCharacter => self.characters(1 - i),
            Target::TwoEnemies => self.characters(1 - i),
            target @ (Target::FriendlySpellMinion
            | Target::FriendlyMech
            | Target::FriendlyProtoss
            | Target::Wisp
            | Target::SmallSpellMinion
            | Target::LargeSpellMinion
            | Target::SmallEnemySpell(_)
            | Target::EnemySpellMinion
            | Target::DamagedMinion
            | Target::FrozenMinion
            | Target::UndamagedMinion
            | Target::DamagedEnemy
            | Target::LegendaryMinion
            | Target::NonLegendaryMinion { .. }
            | Target::FriendlyTribe(_)) => self
                .all()
                .into_iter()
                .filter(|&x| self.spell_filter(i, target, x))
                .collect(),
            Target::HandMinion => self.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| self.e[x].f.kind == "minion")
                .collect(),
            Target::SpellCharacter => [self.characters(0), self.characters(1)].concat(),
            _ => return Err(5),
        };
        if target_rule != Target::SpellLocation {
            targets.retain(|&x| self.e[x].hp > 0);
        }
        if target_rule != Target::TwoMinions
            && matches!(preference, Preference::Enemy)
            && targets.iter().any(|&x| self.side(x) != i)
        {
            targets.retain(|&x| self.side(x) != i);
        }
        targets.sort_unstable();
        let preferred = match preference {
            Preference::Minion(x) if targets.contains(&x) => Some(x),
            _ => None,
        };
        let target = if let Some(x) = preferred {
            x
        } else if targets.is_empty() {
            if target_rule != Target::None
                && !(combined.is_some()
                    && matches!(
                        f.card.target,
                        Target::SmallOrSummon
                            | Target::SummonOrBuff
                            | Target::BuffOrSummon
                            | Target::HitOrWave
                            | Target::WaveOrSleep
                    ))
            {
                return Ok(());
            }
            0
        } else {
            targets[self.rng.below(targets.len())]
        };
        let arg = if f.card.target.two_targets() {
            targets.retain(|&x| x != target);
            if targets.is_empty() && target_rule == Target::TwoMinions {
                return Ok(());
            }
            if targets.is_empty() {
                0
            } else {
                targets[self.rng.below(targets.len())] as i32
            }
        } else {
            arg
        };
        self.cast_resolved(i, id, target, arg)
    }
    pub(super) fn cast_resolved(&mut self, i: Seat, id: Id, target: Id, arg: i32) -> Checked {
        let target = self.redirect_spell(i, target);
        self.claim_spell_bonus(i, id);
        let f = self.e[id].f;
        let aimed = target != 0
            && (self.e[target].f.kind == "minion"
                || (f.card.target == Target::TwoEnemies && arg != 0));
        if self.consume_repeat(i, f.school, false)
            || self.e[id].repeat_on_cast
            || self.repeat_by_provider(i, id)
        {
            return self.repeat_spell(i, id, target, arg, aimed, None);
        }
        // A single automatic cast shares the final iteration's continuation.
        // A listener may have to choose before the body or before completion.
        self.repeat_iteration(i, id, target, arg, aimed, None, false)
    }

    // A newly generated card enters without paying, play history, or Battlecry.
    // Prison replays carry spell material. A pack always supplies a fresh face.
    pub(super) fn play_generated(
        &mut self,
        i: Seat,
        source: Id,
        c: Name,
        spell: Option<Piece>,
    ) -> Checked {
        let f = book().face(c)?;
        match f.kind {
            "minion" => self.summon_then(i, c, 1, reactions::GroupReward::None),
            "spell" => {
                let x = self.alloc(c)?;
                if let Some(piece) = spell {
                    self.e[x] = piece;
                }
                self.automatic_spell(i, x)?;
            }
            "weapon" if f.card.playable() => {
                self.perform(i, source, Effect::Equip(c), usize::MAX)?
            }
            "location" => {
                if self.p[i].board.len() < 7 {
                    let x = self.alloc(c)?;
                    self.summon(i, x, usize::MAX)?;
                }
            }
            "hero" => {
                let x = self.alloc(c)?;
                self.replace_hero(i, x)?;
            }
            _ => return Err(5),
        }
        Ok(())
    }

    pub(super) fn play_top(&mut self, i: Seat, count: usize) -> Checked {
        for left in (0..count).rev() {
            let Some(&id) = self.p[i].deck.first() else {
                break;
            };
            let f = self.e[id].f;
            if matches!(f.kind, "minion" | "location") && self.p[i].board.len() == 7 {
                self.draw(i);
            } else {
                self.p[i].deck.remove(0);
                match f.kind {
                    "minion" => self.recruit(i, i, id, usize::MAX)?,
                    "location" => self.summon(i, id, usize::MAX)?,
                    "hero" if f.card.playable() => self.replace_hero(i, id)?,
                    "spell" => self.automatic_spell(i, id)?,
                    "weapon" if f.card.playable() => {
                        let old = self.install_weapon(i, id);
                        self.retire_weapon(i, old);
                    }
                    _ => return Err(5),
                }
            }
            self.deaths()?;
            if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                break;
            }
            if left > 0 && (!self.reactions.is_empty() || self.wait.is_some()) {
                self.reactions.push_back(Reaction::Top(i, left));
                break;
            }
        }
        Ok(())
    }
}
