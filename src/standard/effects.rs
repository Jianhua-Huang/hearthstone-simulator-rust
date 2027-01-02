use super::*;
impl Duel {
    /// The caller supplies one action from the acting player's current legal list.
    pub fn apply(&mut self, a: Action) -> Checked {
        self.apply_with(|moves| moves.iter().position(|entry| *entry == a))
    }
    /// Choose from this decision's legal actions and commit the selected index.
    /// The table cannot outlive the decision or be reused on another game.
    pub fn apply_with(&mut self, choose: impl FnOnce(&[Action]) -> Option<usize>) -> Checked {
        let moves = self.legal(self.actor());
        let a = choose(&moves)
            .and_then(|k| moves.get(k))
            .copied()
            .ok_or(3)?;
        *self = self.successor(a)?;
        Ok(())
    }
    pub(crate) fn successor(&self, a: Action) -> Checked<Self> {
        let mut next = self.clone();
        let result = next.advance(a);
        if self.single_turn.is_some() {
            next.check_turn_step(self)?;
        }
        result?;
        Ok(next)
    }
    // Work only on a candidate. Offline replay can inspect it on rejection.
    pub(super) fn advance(&mut self, a: Action) -> Checked {
        let actor = self.actor();
        let selecting = a[0] == 5
            && self
                .wait
                .as_ref()
                .is_some_and(|w| !matches!(w.kind, Choice::Opening(_)));
        self.events.clear();
        self.owner_only_events.clear();
        if let Some(log) = &mut self.step_log {
            log.clear();
        }
        self.reaction_count = 0;
        self.pass_grants_used = 0;
        self.resolve(a, 0)?;
        if self.request_end.is_some() || self.request_control.is_some() || self.controlled.is_some()
        {
            self.drive_controlled()?;
        }
        // Check after resolution, on the candidate copy. Do not prune the pool or
        // reveal an unimplemented opponent card before its owner's decision.
        // Repeated discovery may open a new offer during the same selection.
        // Reject an unsupported hand delivery before committing that next offer.
        if self.winner == 0 && (self.wait.is_none() || selecting) {
            let side = if self.wait.is_some() {
                &self.p[actor]
            } else {
                &self.p[self.active]
            };
            for &id in &side.hand {
                let e = &self.e[id];
                if !e.f.card.playable() {
                    #[cfg(test)]
                    self.failure.at("hand", e.name(), self.effect_source);
                    return Err(5);
                }
                #[cfg(test)]
                if side.unknown_shuffle && e.name() == "TLC_520" {
                    return Err(5);
                }
            }
        }
        if self.events.len() > 512 {
            #[cfg(test)]
            self.failure.at("events", "-", self.effect_source);
            return Err(4);
        }
        Ok(())
    }
    pub(super) fn after_rewindable_play(
        &mut self,
        saved: Box<Duel>,
        a: Action,
        id: Id,
        attempt: u8,
    ) -> Checked {
        if let Some(w) = self.wait.as_mut() {
            if w.rewind.is_some() {
                return Err(5);
            }
            w.rewind = Some((saved, a, id, attempt));
        } else if self.p.iter().all(|p| self.e[p.hero].hp > 0) {
            self.offer(
                Choice::Rewind(saved, a, attempt),
                id,
                vec![("", 0), ("", 0)],
            );
        }
        Ok(())
    }
    pub(super) fn resolve(&mut self, a: Action, attempt: u8) -> Checked {
        let [op, s, t, arg] = a;
        let i = self.actor();
        match op {
            0 => {
                self.finish(2 - i as i32);
                return Ok(());
            }
            1 => self.end()?,
            2 => {
                let slot = s as usize - 1;
                let id = self.p[i].hand[slot];
                let retries = self.e[id].f.card.rewind_retries;
                let retained = retries > 0 && self.aura_active(i, Aura::RetainRewind);
                let rewind = !retained && attempt < retries;
                let saved = rewind.then(|| Box::new(self.clone()));
                let (actual, arg) =
                    if self.e[id].f.card.target.two_targets() && self.random_targets() {
                        let pairs: Vec<_> = self
                            .legal(i)
                            .into_iter()
                            .filter(|m| m[0] == 2 && m[1] == s)
                            .collect();
                        let pair = pairs[self.rng.below(pairs.len())];
                        (self.at(pair[2]), pair[3])
                    } else {
                        (self.manual_target(i, a)?, arg)
                    };
                self.play(
                    i,
                    slot,
                    actual,
                    arg,
                    attempt > 0,
                    if retained { retries } else { 0 },
                )?;
                if let Some(saved) = saved {
                    self.after_rewindable_play(saved, a, id, attempt)?;
                }
            }
            3 => {
                let actual = self.manual_target(i, a)?;
                let id = if s == 0 {
                    self.p[i].power
                } else {
                    self.p[i].extra_power.ok_or(3)?
                };
                let rewind = self.e[id].f.card.rewind_retries > attempt;
                let retained = rewind && self.aura_active(i, Aura::RetainRewind);
                let saved = (rewind && !retained).then(|| Box::new(self.clone()));
                self.power(i, s, actual, arg)?;
                if let Some(saved) = saved {
                    self.after_rewindable_play(saved, a, id, attempt)?;
                }
                if retained {
                    self.run_card(i, id, actual, arg, 0)?;
                    self.flush()?;
                }
            }
            4 => self.fight(i, self.at(s), self.at(t))?,
            5 => {
                self.note(i, training::CHOOSE, 0, 0, "", arg.into(), true);
                self.choose(i, arg)?;
            }
            6 if arg == 2 => {
                let x = self.p[i].hand[s as usize - 1];
                let HandAction::Forge(face) = self.e[x].f.card.hand else {
                    return Err(3);
                };
                self.pay(i, 2);
                self.p[i].extra_mut().forged = true;
                if face == "TTN_724t" && self.e[x].name() == face {
                    self.e[x].discount += 2;
                }
                self.e[x].upgrade_hand(face, 0);
                self.e[x].known = false;
                let copies = self.p[i]
                    .board
                    .iter()
                    .filter(|&&y| self.e[y].provides(Aura::ForgeCopy))
                    .count();
                for _ in 0..copies {
                    self.copy_to_hand(i, x)?;
                }
            }
            6 if arg == 1 => {
                self.pay(i, 1);
                let id = self.p[i].hand.remove(s as usize - 1);
                if matches!(self.e[id].name(), "TOY_509" | "TOY_802" | "TOY_880") {
                    self.e[id].progress += 1;
                }
                self.e[id].mirror = false;
                self.release_hand_form(i, id)?;
                // Trade inserts at a random position without a shuffle event.
                let deck = &mut self.p[i].deck;
                deck.insert(self.rng.below(deck.len() + 1), id);
                if self.aura_active(i, Aura::TradeDiscover) {
                    let candidates: Vec<_> = self.p[i]
                        .deck
                        .iter()
                        .copied()
                        .filter(|&x| x != id)
                        .collect();
                    let options = self.distinct_copies(&candidates, false);
                    self.offer_for(i, Choice::TradeDraw, id, options);
                } else {
                    let deck = &mut self.p[i].deck;
                    let drawn = deck.remove(if deck[0] == id { 1 } else { 0 });
                    self.draw_id(i, drawn)
                }
            }
            6 => {
                let id = self.p[i].hand[s as usize - 1];
                let n = self.prep(i, id);
                self.pay(i, n);
                self.e[id].prepared = self.turn;
                self.e[id].prep_discount = n + 1;
                self.e[id].discount += n + 1;
                for &x in &self.p[i].hand {
                    if self.e[x].name() == "JAIL_453" {
                        self.e[x].discount += n;
                    }
                }
            }
            7 => {
                // Pin the target before last-use destruction shifts the board.
                let target = self.manual_target(i, a)?;
                self.note(
                    i,
                    training::LOCATION,
                    self.at(s),
                    target,
                    self.e[self.at(s)].name(),
                    0,
                    false,
                );
                self.activate_location(i, self.at(s), target)?;
            }
            8 => {
                let c = *self.e[self.at(s)]
                    .skills()?
                    .iter()
                    .find(|&&c| code(c) == arg)
                    .ok_or(5)?;
                let actual = self.manual_target(i, a)?;
                self.note(i, training::SKILL, self.at(s), actual, c, 0, false);
                self.use_skill(i, self.at(s), c, actual, true)?;
            }
            10 => self.launch(i, self.at(s))?,
            9 => {
                let card = self.manual_target(i, a)?;
                self.use_rift(i, self.at(s), card)?;
            }
            _ => return Err(3),
        }
        self.flush()?;
        self.check_end();
        Ok(())
    }
    fn power(&mut self, i: Seat, slot: i32, t: Id, arg: i32) -> Checked {
        let id = match slot {
            0 => self.p[i].power,
            1 => self.p[i].extra_power.ok_or(3)?,
            _ => return Err(3),
        };
        self.note(
            i,
            training::POWER,
            id,
            t,
            self.e[id].name(),
            arg.into(),
            false,
        );
        let cost = self.cost(i, id);
        let triggered = if self.e[id].name() == "JAIL_446hp" {
            if !self.spend_corpses(i, cost) {
                return Err(3);
            }
            false
        } else {
            self.pay(i, cost)
        };
        self.consume_combination(i, id);
        self.p[i].used += 1;
        self.p[i].power_uses += 1;
        self.p[i].pay_modifiers(&self.e[id]);
        self.e[id].used += 1;
        if triggered {
            self.flush()?;
            if self.wait.is_some() {
                return self.complete(i, Completion::PaidPower(id, t, arg));
            }
        }
        self.resume_paid_power(i, id, t, arg)
    }
    pub(super) fn resume_paid_power(&mut self, i: Seat, id: Id, t: Id, arg: i32) -> Checked {
        let repeat = self.repeats(i, Aura::RepeatPower);
        let adjacent = if t != 0
            && self.e[t].f.kind == "minion"
            && self.aura_active(i, Aura::PowerNeighbors)
        {
            let j = self.side(t);
            self.p[j]
                .board
                .iter()
                .position(|&x| x == t)
                .map(|k| self.neighbors(j, k))
                .unwrap_or_default()
        } else {
            [0; 2]
        };
        let freeze = self.p[i].extra().next_freeze || self.aura_active(i, Aura::PowerFreeze);
        if self.p[i].extra().next_freeze {
            self.p[i].extra_mut().next_freeze = false;
        }
        let bonus = self.p[i].extra().power_attack;
        self.e[self.p[i].hero].turn_bonus += bonus;
        self.run_card(i, id, t, arg, 0)?;
        if freeze && t != 0 && self.e[t].hp > 0 {
            self.freeze_target(t);
        }
        for x in adjacent {
            if x != 0 && self.e[x].f.kind == "minion" && self.e[x].dormant == 0 {
                self.reactions.push_back(Reaction::NeighborPower(
                    i,
                    id,
                    x,
                    self.e[x].residence,
                    arg,
                    freeze,
                ));
            }
        }
        if repeat {
            self.reactions
                .push_back(Reaction::RepeatPower(i, id, t, arg));
            self.flush()?;
        }
        self.advance_power_charge(i, id)?;
        self.complete(i, Completion::Power)
    }
    pub(super) fn advance_power_charge(&mut self, i: Seat, id: Id) -> Checked {
        if self.p[i].power == id && self.p.iter().all(|p| self.e[p.hero].hp > 0) {
            match self.e[id].name() {
                "TLC_632t" => self.e[id].f = &book().faces["TLC_632t2"],
                "TOY_400t6p" => self.e[id].f = &book().faces["TOY_400t6p2"],
                "TLC_632t2" | "TOY_400t6p2" => {
                    let old = self.p[i].saved_powers.pop().ok_or(5)?;
                    self.p[i].grave.push(id);
                    self.p[i].power = old;
                    self.e[old].used = 0;
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub(super) fn install(&mut self, i: Seat, c: Name) -> Checked {
        let old = self.p[i].power;
        for parked in std::mem::take(&mut self.p[i].saved_powers) {
            self.p[i].grave.push(parked);
        }
        self.p[i].grave.push(old);
        self.p[i].power = self.alloc(c)?;
        if self.e[old].name() == "ICC_827p" && c != "ICC_827p" {
            self.clear_reflections(i);
        }
        if c == "ICC_827p" && self.active == i {
            self.shadow_reflection(i)?;
        }
        Ok(())
    }
    pub(super) fn run_card(&mut self, i: Seat, id: Id, t: Id, arg: i32, pos: usize) -> Checked {
        self.run_with_neighbors(i, id, t, arg, pos, None)
    }
    pub(super) fn run_with_neighbors(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        arg: i32,
        pos: usize,
        hand_neighbors: Option<[Id; 2]>,
    ) -> Checked {
        let f = self.e[id].f;
        let play = Play {
            i,
            id,
            t,
            arg,
            pos,
            first: f.card.target.first(f.name, arg, pos),
            both: self.e[id].selected_both(arg, pos),
            hand_neighbors,
            rewind_attempt: false,
            retained_retries: 0,
            submitted_temporary: false,
            repeat_cry: false,
        };
        self.run_play(play)
    }
    pub(super) fn run_play(&mut self, play: Play) -> Checked {
        self.run_face(play, self.e[play.id].f)
    }
    pub(super) fn run_face(&mut self, play: Play, f: &'static Face) -> Checked {
        let Play { i, .. } = play;
        if f.card.corpse_price > 0 && !self.spend_corpses(i, f.card.corpse_price) {
            return Ok(());
        }
        if f.parts.is_some() {
            return self.queue_parts(play, play.repeat_cry, f);
        }
        self.run_body(play, f)
    }
    pub(super) fn run_body(&mut self, play: Play, f: &Face) -> Checked {
        let Play { i, id, .. } = play;
        if f.card.condition == Condition::KillWithTwo {
            let t = play.t;
            if t != 0 && self.p[1 - i].board.contains(&t) && self.e[t].hp > 0 {
                self.ability_damage(i, id, t, 2);
                let lethal = self.e[t].hp <= 0;
                self.deaths()?;
                // The hit's own death, not a later death or a reborn copy.
                if lethal && self.p[1 - i].grave.contains(&t) {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, f.card.play));
                }
            }
            return Ok(());
        }
        if let Some(script) = f.card.script {
            let previous = std::mem::replace(&mut self.effect_source, id);
            let borrowed = self.borrowed_rule;
            self.borrowed_rule =
                (play.repeat_cry && f.name != self.e[id].name()).then_some((id, f.name));
            let result = script(self, play);
            self.borrowed_rule = borrowed;
            #[cfg(test)]
            if result.is_err() {
                self.failure.at("script", f.name, id);
            }
            self.effect_source = previous;
            result
        } else {
            self.perform(i, id, f.card.play, usize::MAX)
        }
    }
    fn play(
        &mut self,
        i: Seat,
        slot: usize,
        t: Id,
        arg: i32,
        rewind_attempt: bool,
        retained_retries: u8,
    ) -> Checked {
        let hand = &self.p[i].hand;
        let id = hand[slot];
        let committed = (self.e[id].hand_entry_turn == self.turn
            && self.p[1 - i]
                .secrets
                .iter()
                .any(|&(_, s)| s == Secret::Vein))
        .then(|| self.e[id].physical_copy());
        let neighbors = [
            hand.get(slot.wrapping_sub(1)).copied().unwrap_or(0),
            hand.get(slot + 1).copied().unwrap_or(0),
        ];
        let f = self.e[id].f;
        let n = self.cost(i, id);
        let submitted_cost = n;
        if f.name == "TIME_600" {
            self.e[id].spell_base_value = Some(if slot * 2 + 1 == hand.len() { 5 } else { 3 });
        }
        if f.kind == "spell" {
            self.capture_spell_price(i, id, n);
        }
        if f.name == "JAIL_501" {
            let amount = self.p[i].mana.max(1);
            let e = &mut self.e[id];
            e.mana_number = amount;
            e.atk += i64::from(amount) - f.atk;
            e.hp += i64::from(amount) - f.hp;
            e.max += i64::from(amount) - f.hp;
        }
        // Corrupt compares both hand quotes before payment, but advances
        // only the same physical cards still held at play completion.
        for &x in &self.p[i].hand {
            if x != id
                && (matches!(
                    self.e[x].name(),
                    "EDR_846" | "TOY_341" | "TOY_341t" | "BE_EVENT_104"
                ) || self.e[x].corrupt_form().is_some())
                && n > self.cost(i, x)
            {
                self.e[x].extra_mut().corrupt_source = Some(id);
            }
        }
        let progress = self.e[id].progress;
        let resource = self.resource(i, id, n);
        if self.p[i].extra().corpse_turn == Some(self.turn) {
            self.p[i].extra_mut().corpse_turn = None;
        }
        if f.kind == "minion" {
            let (turn, left) = self.p[i].extra().armor_minions;
            if turn == self.turn && left > 0 {
                self.p[i].extra_mut().armor_minions.1 -= 1;
            }
            if self.p[i].extra().murloc_turn == Some(self.turn) && self.e[id].tribe("murloc") {
                self.p[i].extra_mut().murloc_turn = None;
            }
            if self.p[i].extra().crusader_turn == Some(self.turn) && book().paladin.contains(f.name)
            {
                self.p[i].extra_mut().crusader_turn = None;
            }
        }
        if f.kind == "spell" && self.p[i].extra().bloodbloom == Some(self.turn) {
            self.p[i].extra_mut().bloodbloom = None;
        }
        if self.murloc_payment(i, id, n) {
            self.p[i].murloc_health = false;
        }
        let mut triggered = false;
        let n = if resource == rules::Resource::EnemyHealth {
            self.p[i].pay_with_enemy_health = false;
            self.lose_health(1 - i, i64::from(n));
            0
        } else if resource == rules::Resource::Health {
            let absorbed = n.min(self.p[i].armor);
            self.p[i].lose_armor(absorbed, self.turn);
            self.lose_health(i, i64::from(n - absorbed));
            self.e[id].health_cost_turn = 0;
            0
        } else if resource == rules::Resource::Corpses {
            self.spend_corpses(i, n);
            0
        } else if resource == rules::Resource::Armor {
            self.p[i].lose_armor(n, self.turn);
            0
        } else {
            triggered = self.pay(i, n);
            n
        };
        // The source does not advance from its own payment.
        self.e[id].progress = progress;
        self.e[id].cheap_turn = 0;
        if f.kind == "spell" {
            self.claim_spell_bonus(i, id);
        }
        self.consume_combination(i, id);
        let paid_keywords = self.p[i].pay_modifiers(&self.e[id]);
        if f.kind == "minion" && self.e[id].tribe("draenei") && self.p[i].extra().draenei_debt != 0
        {
            let n = std::mem::take(&mut self.p[i].extra_mut().draenei_debt);
            self.overload(i, n);
        }
        if f.kind == "spell" && n > 0 {
            self.p[i].spell_mana_spent += n;
            let pending = self.reactions.len();
            self.quest_event(i, "DRG_323", n);
            triggered |= self.reactions.len() > pending;
            for &x in &self.p[i].board {
                let e = &mut self.e[x];
                if e.spell_mana_lock > 0 {
                    e.spell_mana_lock = (e.spell_mana_lock - n).max(0);
                    if e.spell_mana_lock == 0 {
                        e.freeze = false;
                    }
                }
            }
        }
        if matches!(f.name, "TLC_428" | "TLC_366" | "TLC_816" | "TLC_600") {
            self.p[i].next_kindred = false;
        }
        self.note_location_play(i, f)?;
        if f.kind == "spell" {
            let record = replay::Record::capture(id, &self.e[id], f);
            self.p[i].last_played_spell = Some(record);
            self.p[i].spells_from_hand.push(record);
            if essences::NAMES.contains(&f.name) {
                self.capture_adjoining(i, slot, &essences::NAMES);
            }
        } else if history::wave::CREW.contains(&f.name) {
            self.capture_adjoining(i, slot, &history::wave::CREW);
        }
        let hidden = matches!(f.card.play, Effect::Secret(_)) || f.card.disguised;
        self.note(i, training::PLAY, id, t, f.name, 0, hidden);
        self.p[i].hand.remove(slot);
        if self.e[id].extra().stiltstepper == Some((self.turn, self.e[id].residence)) {
            self.e[self.p[i].hero].turn_bonus += 4;
            self.e[id].extra_mut().stiltstepper = None;
        }
        if self.e[id].extra().shadow_reflection {
            self.e[id].extra_mut().shadow_reflection = false;
        }
        if self.e[self.p[i].power].name() == "ICC_827p" {
            self.update_reflections(i, f);
        }
        self.release_hand_form(i, id)?;
        if self.e[id].extra().haunted > 0 {
            let count = std::mem::take(&mut self.e[id].extra_mut().haunted);
            self.reactions.push_back(Reaction::Effect(
                i,
                id,
                Effect::SummonMany("RLK_822t", count.into()),
            ));
        }
        self.check_parity();
        self.check_area_quests(i);
        self.e[id].mirror = false;
        self.e[id].spell_mirror = false;
        let submitted_temporary = std::mem::take(&mut self.e[id].temporary);
        let destination = if f.card.disguised && arg >= 8 {
            1 - i
        } else {
            i
        };
        let pos = if f.card.disguised {
            (arg % 8) as usize
        } else if f.card.target.two_targets() {
            0
        } else if arg >= 0 {
            arg as usize
        } else if arg < -1 {
            ((-arg - 10) % 8) as usize
        } else {
            0
        };
        // Pin both selected entities before spell-start effects can shift slots.
        let arg = if f.card.target.two_targets() {
            self.at(arg) as i32
        } else {
            arg
        };
        let old_weapon = self.p[i].weapon;
        match f.kind {
            "weapon" => {
                self.install_weapon(i, id);
            }
            "hero" => self.replace_hero(i, id)?,
            "spell" => self.p[i].grave.push(id),
            "minion" | "location" => {}
            _ => return Err(5),
        }
        if self.p[i].has_fragments {
            self.settle_fragments()?;
        }
        self.event(1, i, 0);
        if book().paladin.contains(f.name) {
            self.p[i].extra_mut().paladin_plays += 1;
        }
        self.p[i].last_play_cost = submitted_cost;
        self.p[i].last_play_mana = n;
        if f.kind == "minion" {
            self.p[i].minion_mana += n;
        }
        let previous = self.p[i].last_play.replace(f.name);
        if f.name == "ETC_742" {
            self.e[id].progress =
                i32::from(previous.is_some_and(|c| book().face(c).is_ok_and(|p| p.cost == 1)));
        }
        if f.name == "EDR_812" {
            self.e[id].extra_mut().stored = previous;
        }
        if f.kind == "minion" {
            self.commit_minion(i, f)?;
            if self.e[id].tribe("draenei") {
                self.p[i].extra_mut().last_draenei = Some(f.name);
            }
            if self.e[id].starting_owner != Some(i) && f.name != "TTN_481" {
                self.p[i].extra_mut().outside_minions.push(f.name);
            }
            if self.e[id].starting_owner != Some(i) && self.e[id].tribe("demon") {
                if let Some(plays) = &mut self.p[i].outside_demons {
                    plays.push(f.name);
                }
            }
        }
        if self.e[self.p[1 - i].hero].hp <= 0 {
            if matches!(f.kind, "minion" | "location") {
                self.p[i].grave.push(id);
            }
            return Ok(());
        }
        if f.kind == "spell" && f.school == "fire" && n > 0 {
            let n = i64::from(n);
            for &x in &self.p[i].board {
                let e = &mut self.e[x];
                if e.f.card.grow_on_fire && !e.silent {
                    e.atk += n;
                    e.hp += n;
                    e.max += n;
                }
            }
        }
        if f.kind == "weapon" {
            self.retire_weapon(i, old_weapon);
        }
        self.e[id].combo_active = (f.combo || f.name == "SC_761") && self.p[i].played > 0;
        self.e[id].outcast_active = neighbors.contains(&0);
        if self.e[id].extra().rightmost || (neighbors[1] == 0 && self.controlled(i, "BOT_103")) {
            self.e[id].extra_mut().rightmost = neighbors[1] == 0;
        }
        self.p[i].played += 1;
        self.p[i].total_plays += 1;
        self.p[i].one_mana_plays += i32::from(n == 1);
        for x in neighbors {
            if x != 0 && self.e[x].name() == "GDB_341" && self.p[i].hand.contains(&x) {
                self.e[x].discount += 1;
            }
        }
        if matches!(f.card.play, Effect::Secret(_)) {
            for &x in &self.p[i].hand {
                let e = &mut self.e[x];
                match e.name() {
                    "LOOT_080" => e.advance_spellstone(1, "LOOT_080t2"),
                    "LOOT_080t2" => e.advance_spellstone(1, "LOOT_080t3"),
                    _ => {}
                }
            }
        }
        if f.outcast {
            self.p[i].extra_mut().outcast_plays += 1;
        }
        self.p[i].two_mana_plays += i32::from(n == 2);
        if f.kind == "minion" && f.cost == 1 {
            self.p[i].one_cost_plays.push(f.name);
        }
        self.p[i].outside_plays += i32::from(self.e[id].starting_owner != Some(i));
        self.p[i].played_quest |= f.quest;
        if book().overload_ids.contains(f.name) {
            self.p[i].extra_mut().played_overloads += 1;
        }
        if !self.p[i].played_names.contains(&f.name) {
            self.p[i].played_names.push(f.name);
        }
        self.p[i].combo_cards += i32::from(f.combo);
        if f.combo {
            self.p[i].extra_mut().combo_total += 1;
        }
        if f.kind == "minion" {
            self.p[i].minions_this_turn += 1;
            self.p[i].played_taunt |= self.e[id].has(TAUNT);
            self.p[i].elementals_played += u32::from(self.e[id].tribe("elemental"));
            // Kindred reads printed types. Game-wide type counts include grants.
            self.p[i].played_dragon |= self.e[id].tribe("dragon");
            if f.tribes != "-" {
                self.p[i].tribes.extend(f.tribes.split(','));
            }
            for tribe in self.e[id].tribes() {
                if !self.p[i].played_tribes.contains(&tribe) {
                    self.p[i].played_tribes.push(tribe);
                }
            }
        }
        let play = Play {
            i,
            id,
            t,
            arg,
            pos,
            first: f.card.target.first(f.name, arg, pos),
            both: self.e[id].selected_both(arg, pos),
            hand_neighbors: Some(neighbors),
            rewind_attempt,
            retained_retries,
            submitted_temporary,
            repeat_cry: false,
        };
        if let Some(mut material) = committed {
            if self.consume_secret(1 - i, Secret::Vein) {
                material.copied = true;
                material.known = false;
                material.set_cost(0);
                for _ in 0..self.secret_triggers(1 - i) {
                    let x = self.alloc(material.name())?;
                    material.cost_origin = self.order;
                    material.extra_mut().copied_from = Some(id);
                    self.e[x] = material.clone();
                    self.give(1 - i, x);
                }
            }
        }
        // Payment listeners see the card outside hand, but before a minion
        // enters. A pending choice owns the remaining work, never the debit.
        if triggered || self.wait.is_some() {
            self.flush()?;
            if self.wait.is_some() {
                return self.complete(i, Completion::PaidPlay(play, destination, paid_keywords));
            }
        }
        self.resume_paid_play(play, destination, paid_keywords)
    }
    pub(super) fn resume_paid_play(
        &mut self,
        play: Play,
        destination: Seat,
        paid_keywords: prices::Payment,
    ) -> Checked {
        let Play {
            i,
            id,
            t,
            arg,
            pos,
            hand_neighbors: Some(neighbors),
            ..
        } = play
        else {
            return Err(5);
        };
        let f = self.e[id].f;
        let aimed_at_minion =
            (t != 0 && self.e[t].f.kind == "minion") || f.card.target == Target::TwoEnemies;
        let replacement = if f.kind == "spell"
            && i == self.active
            && !self.p[1 - i].secrets.is_empty()
            && !self.secrets_blocked()
        {
            self.p[1 - i].secrets.iter().copied().find(|&(_, s)| {
                matches!(
                    s,
                    Secret::OhMyYogg | Secret::IceTrap | Secret::ImprovedIceTrap
                )
            })
        } else {
            None
        };
        if let Some((secret, _)) = replacement {
            self.reveal(1 - i, secret);
        }
        let countered = replacement.is_some()
            || i == self.active
                && match f.kind {
                    "spell" => {
                        self.consume_secret(1 - i, Secret::Counter)
                            || self.okani_counter(1 - i, f.kind)
                    }
                    "minion" => {
                        self.consume_secret(1 - i, Secret::Objection)
                            || self.okani_counter(1 - i, f.kind)
                    }
                    _ => false,
                };
        if countered {
            self.adjoining.clear();
            self.progress_hand(i, id);
            // Counterspell prevents resolution, but a cast from hand still started.
            if f.kind == "spell" {
                if let Some((_, s)) = replacement {
                    if matches!(s, Secret::IceTrap | Secret::ImprovedIceTrap) {
                        self.p[i].grave.retain(|&x| x != id);
                        self.e[id].known = true;
                        self.e[id].discount -= if s == Secret::ImprovedIceTrap { 2 } else { 1 };
                        self.give_from(i, id, training::RETURN);
                    } else {
                        self.cast_spell_tier(i, self.p[i].last_play_cost, 1)?;
                    }
                }
                self.notify_spell_start(i, id, t, true)?;
            } else {
                self.p[i].grave.push(id);
            }
            self.p[i].blood_played += book()
                .devourer
                .get(f.name)
                .map_or(0, |(_, counts)| i32::from(counts[0]));
            self.event(9, i, 0);
            if play.submitted_temporary {
                self.quest_event(i, "TLC_446", 1);
            }
            self.progress_stored_on_play(i, id);
            self.record_turn_card(i, id, f);
            self.return_supplied(i, id)?;
            self.check_secrets(1 - i, SecretEvent::Played(id, f.kind, true));
            return self.flush();
        }
        let mut play = play;
        if f.kind == "spell"
            && i == self.active
            && t != 0
            && self.e[t].f.kind == "minion"
            && self.e[t].hp > 0
            && self.e[t].dormant == 0
            && self.p[self.side(t)].board.contains(&t)
            && self.p[1 - i].board.len() < 7
            && self.consume_secret(1 - i, Secret::Spellbender)
        {
            for _ in 0..self.secret_triggers(1 - i) {
                let previous = play.t;
                self.spawn_group(1 - i, 1 - i, "tt_010a", usize::MAX, |_, x| {
                    if play.t == previous {
                        play.t = x;
                    }
                    Ok(())
                })?;
            }
        }
        if f.kind == "spell" {
            play.t = self.redirect_spell(i, play.t);
        }
        let t = play.t;
        // Consume player grants even when this physical spell already repeats.
        let twice = f.kind == "spell" && self.play_repeats(i, id)?;
        let mut completion = Completion::Card {
            submitted_temporary: play.submitted_temporary,
            paid_rattle: None,
            destroy_paid: None,
            added_tribe: self.e[id].added_tribe,
            before_cast: self.order,
            draenei_copies: 0,
            echo: f.echo
                || matches!(f.name, "GIL_677" | "BOT_700" | "LOOT_504")
                || (f.kind == "minion" && self.aura_active(i, Aura::EchoMinions)),
            copied_from: self.e[id].extra().copied_from,
            source: id,
            face: f,
            aimed_at_minion,
            twice,
            extra: if f.school == "shadow" {
                self.p[i].ancient.take()
            } else {
                None
            },
        };
        self.progress_hand(i, id);
        if f.kind == "minion" {
            let first_undead = self.e[id].tribe("undead") && !self.p[i].played_undead;
            self.p[i].played_undead |= first_undead;
            let bonus = first_undead && self.e[self.p[i].power].name() == "END_003p";
            if let Some(host) = self.magnetic_host(i, id, pos) {
                self.attach_magnet(i, id, host);
                if bonus {
                    self.buff(host, self.p[i].imbue_applied.max(1), 0);
                }
                return self.complete(i, completion);
            }
            if bonus {
                self.buff(id, self.p[i].imbue_applied.max(1), 0);
            }
        }
        if matches!(f.kind, "minion" | "location") {
            // Payment listeners can draw and summon into the last slot.
            // The paid body cannot enter or fire its battlecry in that case.
            if self.p[destination].board.len() >= 7 {
                self.p[i].grave.push(id);
                return self.complete(i, completion);
            }
            self.e[id].played_by = Some(i);
            if !self.p[1 - i].secrets.is_empty() {
                self.e[id].entry_others = self.minions(destination).len();
            }
            self.e[id].flags |= paid_keywords.flags;
            if f.kind == "minion" && self.p[i].extra().eight_eights > 0 {
                self.p[i].extra_mut().eight_eights -= 1;
                self.mask_stats(id, 8, 8);
            }
            if f.kind == "minion"
                && self.e[id].tribe("draenei")
                && self.p[i].extra().draenei_copies[0] > 0
            {
                let pending = &mut self.p[i].extra_mut().draenei_copies;
                if let Completion::Card { draenei_copies, .. } = &mut completion {
                    *draenei_copies = pending[0];
                }
                *pending = [pending[1], 0];
            }
            if f.kind == "minion" && self.e[id].tribe("draenei") {
                self.apply_draenei_keywords(i, id);
            }
            if self.p[i].extra().next_draenei > 0
                && f.kind == "minion"
                && self.e[id].tribe("draenei")
            {
                let times = std::mem::take(&mut self.p[i].extra_mut().next_draenei);
                for _ in 0..times {
                    self.buff(id, 2, 1);
                }
            }
            if f.kind == "minion" && !self.p[i].adaptations.is_empty() {
                for choice in self.p[i].adaptations.clone() {
                    self.apply_adaptation(id, choice)?;
                }
            }
            if f.kind == "minion" && destination == i {
                let n = self.p[i]
                    .board
                    .iter()
                    .filter(|&&x| self.e[x].provides(Aura::Rancher))
                    .count();
                for _ in 0..n {
                    self.buff(id, 1, 1);
                    self.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::SummonAtSource("RLK_970t"));
                }
            }
            let rattle = f.kind == "minion"
                && (f.printed_death || !self.e[id].extra().granted_rattles.is_empty());
            let experiment = rattle && self.aura_active(i, Aura::Experimenter);
            if rattle && self.aura_active(i, Aura::RattleReborn) {
                self.e[id].flags |= REBORN;
            }
            self.summon(destination, id, pos)?;
            if experiment {
                self.e[id].end_die = true;
            }
            if rattle {
                if let Completion::Card {
                    paid_rattle,
                    destroy_paid,
                    ..
                } = &mut completion
                {
                    if paid_keywords.destroy {
                        *destroy_paid = Some((destination, self.e[id].residence));
                    }
                    *paid_rattle = Some(self.e[id].order);
                }
            }
            if f.kind == "minion" && destination == i {
                self.p[i].played_entries.push((id, self.e[id].order));
                if self.e[id].tribe("draenei") {
                    self.draenei_payment_rewards(i, id);
                }
                if self.p[i].extra().draenei_attacks > 0 && self.e[id].tribe("draenei") {
                    for _ in 0..std::mem::take(&mut self.p[i].extra_mut().draenei_attacks) {
                        self.reactions
                            .push_back(Reaction::RandomAttack(i, id, self.e[id].order));
                    }
                }
            }
        }
        // Entry listeners may kill the entrant or open a choice. Resume the
        // original paid play exactly once without paying or summoning again.
        if matches!(f.kind, "minion" | "location") && !self.reactions.is_empty() {
            self.flush()?;
            if self.wait.is_some() {
                self.reactions
                    .push_back(Reaction::ResumePlay(play, completion));
                return Ok(());
            }
        }
        if twice {
            self.repeat_spell(i, id, t, arg, aimed_at_minion, Some(neighbors))?;
            return self.complete(i, completion);
        }
        if f.kind == "spell" {
            self.spell_start(i, id, t, arg, true)?;
            if self.wait.is_some() {
                self.reactions
                    .push_back(Reaction::ResumePlay(play, completion));
                return Ok(());
            }
        }
        self.finish_play(play, completion)
    }

    // A direct Discover owns its suffix. A choice opened by a draw or another
    // nested reaction must finish its own work before the suffix can run.
    pub(super) fn start_prefix(&mut self, i: Seat, id: Id, card: Card) -> Checked<bool> {
        if card.before == Effect::None || card.play == Effect::None {
            return Ok(false);
        }
        self.perform(i, id, card.before, usize::MAX)?;
        if let Some(pending) = self.wait.as_mut() {
            pending.after = Some(card.play);
            return Ok(true);
        }
        self.flush()?;
        if self.wait.is_some() {
            self.reactions.push_back(Reaction::Effect(i, id, card.play));
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn finish_play(&mut self, play: Play, completion: Completion) -> Checked {
        let Play { i, id, t, .. } = play;
        let Completion::Card { face: f, .. } = completion else {
            return Err(5);
        };
        if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
            return Ok(());
        }
        if f.kind == "location" {
            return self.complete(i, completion);
        }
        let card = f.card;
        if self.e[id].nightmare && self.p[i].board.len() < 7 {
            if let Some(k) = self.p[i].board.iter().position(|&x| x == id) {
                self.copy_group(i, id, k + 1, |g, x| {
                    g.e[x].atk = 2;
                    g.e[x].hp = 2;
                    g.e[x].max = 2;
                })?;
            }
        }
        let repeats = if card.condition == Condition::Kindred
            && std::mem::take(&mut self.p[i].next_kindred)
        {
            2
        } else {
            1
        };
        let cry = f.cry || self.e[id].extra().held_cry.is_some();
        let runi = cry && self.p[i].extra().runi_cry == Some(self.turn);
        if runi {
            self.p[i].extra_mut().runi_cry = None;
        }
        let extra_cries = if cry && self.p[i].extra().next_triple_cry {
            self.p[i].extra_mut().next_triple_cry = false;
            self.e[id].extra_mut().pacified_cry = Some(self.e[id].residence);
            2
        } else {
            usize::from(
                (cry && (runi || self.e[id].double_cry || self.repeats(i, Aura::RepeatBattlecry)))
                    || (f.kind == "minion"
                        && (cry || self.e[id].combo_active)
                        && self.p[i].board.iter().any(|&x| {
                            x != id
                                && self.e[x].name() == "TRL_092"
                                && !self.e[x].silent
                                && self.e[x].hp > 0
                                && self.e[x].dormant == 0
                        })),
            )
        };
        if f.parts.is_some() || self.qualifies(i, id, t)? {
            if self.start_prefix(i, id, card)? {
                for _ in 0..extra_cries {
                    self.reactions.push_back(Reaction::RepeatCry(play, f));
                }
                return self.complete(i, completion);
            } else {
                self.run_play(play)?;
                for _ in 0..extra_cries {
                    self.reactions.push_back(Reaction::RepeatCry(play, f));
                }
                // One payment, one spell or minion, but every accepted
                // outcome runs its own payload and Battlecry batch.
                if play.retained_retries > 0 {
                    for _ in 0..play.retained_retries {
                        let next = Play {
                            rewind_attempt: true,
                            retained_retries: 0,
                            ..play
                        };
                        self.reactions.push_back(Reaction::Retained(next, f));
                        for _ in 0..extra_cries {
                            self.reactions.push_back(Reaction::RepeatCry(next, f));
                        }
                    }
                }
                if repeats == 2 || (card.combo_repeats_play && self.e[id].combo_active) {
                    self.reactions.push_back(Reaction::Effect(i, id, card.play));
                }
            }
        }
        self.deaths()?;
        self.complete(i, completion)
    }
}
