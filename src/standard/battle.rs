use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DamageKind {
    Combat,
    Ability,
    Effect,
}
#[derive(Clone, Copy)]
enum Healing {
    SplitSpell,
    Effect,
    Spell,
    Drain,
}

impl Piece {
    pub(super) fn shares_stat_gains(&self) -> bool {
        matches!(
            self.name(),
            "CATA_139t" | "CATA_139t2" | "CATA_139t3" | "CATA_139t4"
        )
    }
    // Death history and adjacent copies freeze the same current attachments.
    // The new carrier executes them later. Linked draws keep their original identity.
    pub(super) fn capture_rattles(&self, id: Id, captured: &mut Vec<Effect>) {
        use Effect::*;
        if self.silent {
            return;
        }
        let card = self.f.card;
        if let Some((Window::Death, body)) = card.trigger {
            if card.before != None {
                captured.push(card.before);
            }
            match body {
                HatchWhelp => captured.push(HatchGrown(self.progress)),
                DamageGrowth => captured.push(DeathDamage(1 + self.attacks_completed)),
                CastStored => captured.extend(self.extra().absorbed.map(CastAbsorbed)),
                RecoverDiscards => captured.extend(
                    self.extra()
                        .discarded_cards
                        .iter()
                        .copied()
                        .map(RecoverBase),
                ),
                DiscardLinked => captured.push(DiscardFrom(id, self.order)),
                Historical(history::wave::Ability::Gorefiend) => {
                    captured.extend(self.extra().returns.iter().enumerate().map(|(n, &name)| {
                        Historical(history::wave::Ability::GorefiendVictim(name, n))
                    }));
                }
                SummonDiscoveries | ReviveVictims => {
                    captured.extend(self.extra().returns.iter().copied().map(SummonAtSource));
                }
                _ => captured.push(body),
            }
        } else if card.trigger == Some((Window::End, ConsumeDeckMinion)) {
            captured.extend(self.extra().returns.iter().copied().map(Gain));
        }

        if let Some((Window::Death, body)) = self.f.second_trigger() {
            captured.push(body);
        }
        captured.extend_from_slice(&self.extra().granted_rattles);
    }
}
impl Face {
    pub(super) fn has_printed_rattle(&self) -> bool {
        matches!(
            self.card.trigger,
            Some((Window::Death, _)) | Some((Window::End, Effect::ConsumeDeckMinion))
        ) || matches!(self.second_trigger(), Some((Window::Death, _)))
            || self.name == "EDR_454t"
    }
}
impl Duel {
    // Adding a health aura raises current health. Losing one only clamps
    // health to the lower maximum and never resurrects a dying recipient.
    pub(super) fn refresh_team(&mut self, i: Seat) {
        if self.p[i].board.len() >= 4 && self.e[self.p[i].power].name() == "ICC_829p" {
            self.check_horsemen(i);
        }
        let protected = self.aura_active(i, Aura::FreezeProtection);
        let board = &self.p[i].board;
        let (mut team, mut pirates, mut demons) = (0, 0, 0);
        for &x in board {
            team += i64::from(self.e[x].provides(Aura::TeamStats));
            pirates += i64::from(self.e[x].provides(Aura::PirateStats));
            demons += i64::from(self.e[x].provides(Aura::DemonStats));
        }
        for &x in board {
            let e = &mut self.e[x];
            if e.hp <= 0 || e.dormant != 0 || e.f.kind != "minion" {
                continue;
            }
            if protected {
                e.freeze = false;
                e.freeze_through = 0;
                e.fire_locked = false;
            } else if (e.fire_locked || e.name() == "VAC_328") && !e.silent {
                e.freeze = true;
            }
            let mut bonus = team - i64::from(e.provides(Aura::TeamStats));
            if pirates > 0 && e.tribe("pirate") {
                bonus += pirates - i64::from(e.provides(Aura::PirateStats));
            }
            if demons > 0 && e.tribe("demon") {
                bonus += 2 * (demons - i64::from(e.provides(Aura::DemonStats)));
            }
            if e.name() == "CATA_493" && !e.silent {
                bonus += 2 * i64::from(self.p[i].discards);
            }
            if e.name() == "TTN_401" && !e.silent {
                bonus += self.p[i].extra().automatons
                    - i64::from(e.extra().automaton_entry == Some((i, e.residence)));
            }
            let (a, h) = e.persistent_bonus(&self.p[i]);
            e.aura_attack = bonus + a + self.p[i].extra().permanent_attack;
            bonus += h;
            let history = self.p[i].extra();
            if history.totem_attack != 0 && e.tribe("totem") {
                e.aura_attack += history.totem_attack;
            }
            if history.treant_bonus != 0 && book().treant_family.contains(e.name()) {
                e.aura_attack += history.treant_bonus;
                bonus += history.treant_bonus;
            }
            if e.name() == "CS2_101t" {
                e.aura_attack += self.p[i].recruit_bonus.0;
                bonus += self.p[i].recruit_bonus.1;
            }
            let change = bonus - e.aura_health;
            if change != 0 {
                e.max += change;
                e.hp = (e.hp + change.max(0)).min(e.max);
                e.aura_health = bonus;
            }
        }
    }
    // A mirror observes public plays, never summons or later transforms.
    // A new commitment also resets buffs when it has the same printed face.
    pub(super) fn bind_mirror(&mut self, i: Seat, x: Id) {
        let current = &self.e[x];
        if current.silent || (!current.mirror && current.name() != "DINO_407") {
            return;
        }
        if let Some(face) = self.p[1 - i].last_minion_play {
            self.e[x] = Piece {
                mirror: true,
                cost_origin: self.order,
                atk: 3,
                hp: 4,
                max: 4,
                ..Piece::new(face)
            };
        } else if current.mirror && current.name() != "DINO_407" {
            self.e[x] = Piece::new(&book().faces["DINO_407"]);
        }
    }
    pub(super) fn commit_minion(&mut self, i: Seat, face: &'static Face) -> Checked {
        if face.atk == 1 || face.hp == 1 {
            self.p[i].extra_mut().small_plays.push(face.name);
        }
        if face.name == "BOT_283" {
            self.p[i].extra_mut().hoppers += 1;
        }
        for &x in &self.p[i].hand {
            let old = &self.e[x];
            if !old.silent && (old.name() == "BOT_434" || old.extra().floop) {
                self.e[x] = Piece {
                    atk: 3,
                    hp: 4,
                    max: 4,
                    fixed: Some(4),
                    cost_origin: self.order,
                    residence: old.residence,
                    hand_entry_turn: old.hand_entry_turn,
                    starting_owner: old.starting_owner,
                    face_replaced: true,
                    ..Piece::new(face)
                };
                self.e[x].extra_mut().floop = true;
            }
        }
        self.p[i].note_sister(face.name);
        self.p[i].rafaams_played += i32::from(fabled::rafaam(face.name));
        self.p[i].last_minion_play = Some(face);
        self.p[i].played_minion = true;
        for k in 0..self.p[1 - i].hand.len() {
            let x = self.p[1 - i].hand[k];
            self.bind_mirror(1 - i, x);
        }
        if self.p[i].board.iter().any(|&x| {
            self.e[x]
                .f
                .card
                .trigger
                .is_some_and(|(w, _)| w == Window::RepeatMinionCommit)
        }) {
            let identity = |c: Name| {
                book()
                    .deck_ids
                    .get(c)
                    .copied()
                    .filter(|&d| d != "-")
                    .unwrap_or(c)
            };
            let current = identity(face.name);
            if self.p[i]
                .played_names
                .iter()
                .any(|&c| identity(c) == current)
            {
                self.observe(i, |w, _| w == Window::RepeatMinionCommit);
                self.flush()?; // paid-play continuation owns any pending choice
            }
        }
        Ok(())
    }
    pub(super) fn gain_armor(&mut self, i: Seat, n: i32) {
        self.armor_reward(i, n, false);
    }
    pub(super) fn armor_reward(&mut self, i: Seat, n: i32, bonus: bool) {
        if n > 0 {
            self.p[i].armor += n;
            self.p[i].armor_gained += i64::from(n);
            self.p[i].armor_this_turn += i64::from(n);
            self.e[self.p[i].hero].turn_bonus += self.p[i].extra().odyn * i64::from(n);
            for &x in &self.p[i].hand {
                let e = &mut self.e[x];
                match e.name() {
                    "LOOT_051" => e.advance_spellstone(n, "LOOT_051t1"),
                    "LOOT_051t1" => e.advance_spellstone(n, "LOOT_051t2"),
                    _ => {}
                }
            }
            self.p[i].armor_gain_turn = self.turn;
            for (_, x, body) in self.listeners(i, |w, _| w == Window::ArmorGained) {
                if !bonus || body != Effect::ExtraArmor {
                    self.reactions.push_back(Reaction::Effect(i, x, body));
                }
            }
        }
    }
    // Stored destruction moves physical cards to the grave without board
    // deaths or discard events. Commit both players before resolving deaths.
    pub(super) fn destroy_stored(&mut self, hands: bool, matches: impl Fn(&Piece) -> bool) {
        for i in 0..2 {
            self.destroy_stored_for(i, hands, &matches);
        }
    }
    pub(super) fn destroy_stored_for(
        &mut self,
        i: Seat,
        hands: bool,
        matches: impl Fn(&Piece) -> bool,
    ) {
        self.destroy_stored_matching(i, hands, |_, e| matches(e));
    }
    pub(super) fn destroy_stored_matching(
        &mut self,
        i: Seat,
        hands: bool,
        matches: impl Fn(Id, &Piece) -> bool,
    ) {
        let p = &mut self.p[i];
        {
            let mut keep = |&x: &Id| {
                if matches(x, &self.e[x]) {
                    p.destroyed_cards += 1;
                    p.grave.push(x);
                    if self.e[x].name() == "WW_044t" {
                        self.reactions
                            .push_back(Reaction::Effect(i, x, Effect::Sludge));
                    }
                    false
                } else {
                    true
                }
            };
            if hands {
                p.hand.retain(&mut keep);
            }
            p.deck.retain(keep);
        }
    }
    pub(super) fn return_minion(&mut self, i: Seat, x: Id, owner: Seat, discount: i32) -> Checked {
        let jade = self.e[x].jade_size;
        let printed = self.e[x].extra().printed_growth;
        let ship = self.e[x].extra().ship_parts.clone();
        let lesson = self.e[x].lesson();
        if self.p[owner].hand_space() == 0 {
            self.e[x].hp = 0;
            return self.deaths();
        }
        self.p[i].board.retain(|&id| id != x);
        self.refresh_team(i);
        self.e[x] = Piece {
            known: true,
            cost_origin: self.order,
            discount,
            starting_owner: self.e[x].starting_owner,
            face_replaced: self.e[x].face_replaced,
            ..Piece::new(self.e[x].f)
        };
        self.e[x].imprint_growth(printed);
        self.e[x].assemble_ship(&ship);
        self.e[x].restore_lesson(lesson);
        if jade > 0 {
            self.e[x].imprint_jade(jade);
        }
        if self.p[i].crystal_core {
            self.e[x].apply_crystal_base();
        }
        self.give_from(owner, x, training::RETURN);
        self.capture(owner, x, Window::ReturnedToHand);
        Ok(())
    }
    // A physical hand card leaves even when the destination deck is full.
    // One semantic shuffle, even if capacity admits just part of the group.
    pub(super) fn shuffle_generated(
        &mut self,
        actor: Seat,
        owner: Seat,
        cards: impl Iterator<Item = (Name, Option<i32>)>,
    ) -> Checked {
        let before = self.p[owner].deck.len();
        for (name, gift) in cards {
            if self.p[owner].deck.len() >= 99 {
                break;
            }
            let x = self.alloc(name)?;
            self.replace_coin(owner, x);
            if self.p[owner].launches > 0 {
                self.e[x].upgrade_after_launch();
            }
            if let Some(gift) = gift {
                self.grant_gift(x, gift)?;
            }
            let k = self.rng.below(self.p[owner].deck.len() + 1);
            if self.p[owner].crystal_core {
                self.e[x].apply_crystal_base();
            }
            self.p[owner].deck.insert(k, x);
            self.note_plague(owner, x);
            if actor == owner {
                self.shuffled_card(owner, x);
            }
            if let Some(gift) = gift {
                self.notify_gift(owner, gift);
            }
        }
        if owner == actor && self.p[owner].deck.len() > before {
            self.note_shuffle(owner);
        }
        Ok(())
    }

    // A shuffle credits the issuer only for an insertion into their own deck.
    pub(super) fn shuffle_hand_card(
        &mut self,
        actor: Seat,
        owner: Seat,
        x: Id,
        reset: bool,
    ) -> bool {
        self.p[owner].hand.retain(|&y| y != x);
        self.retire_hand_entry(owner, x);
        self.insert_shuffled(actor, owner, x, reset)
    }

    pub(super) fn shuffle_board_minion(&mut self, actor: Seat, x: Id) {
        let controller = self.side(x);
        let owner = self.e[x]
            .original_controller
            .or(self.e[x].played_by)
            .or(self.e[x].starting_owner)
            .unwrap_or(controller);
        self.shuffle_minion_into(actor, x, owner);
    }
    pub(super) fn shuffle_minion_into(&mut self, actor: Seat, x: Id, owner: Seat) {
        let controller = self.side(x);
        if self.p[owner].deck.len() >= 99 {
            // A board shuffle refused by capacity is a destruction, with deaths.
            self.e[x].hp = 0;
            return;
        }
        self.note(actor, training::FORGET, 0, x, "", 0, false);
        self.p[controller].board.retain(|&id| id != x);
        self.refresh_team(controller);
        self.insert_shuffled(actor, owner, x, true);
    }

    pub(super) fn reset_deck_minion(&mut self, x: Id) {
        let e = &mut self.e[x];
        let mut reset = Piece {
            starting_owner: e.starting_owner,
            face_replaced: e.face_replaced,
            cost_origin: self.order,
            ..Piece::new(e.f)
        };
        // Keep the generated card's effect, not discounts or transient cast state.
        match e.f.kind {
            "spell" => reset.inherit_spell(e),
            "weapon" if e.name() == "BE_055t" => {
                if let Some(c) = e.extra().carved {
                    reset.extra_mut().carved = Some(c);
                }
            }
            "minion" => {
                reset.imprint_growth(e.extra().printed_growth);
                reset.assemble_ship(&e.extra().ship_parts);
                reset.restore_lesson(e.lesson());
                if e.name() == "TLC_841t" && e.extra().stored_material.is_some() {
                    reset.extra_mut().stored_material = e.extra().stored_material.clone();
                }
            }
            _ => {}
        }
        *e = reset;
    }
    // Trigger per inserted card. Quest progress remains once per shuffle.
    pub(super) fn shuffled_card(&mut self, i: Seat, x: Id) {
        if self.e[x].name().starts_with("DRG_660") {
            self.p[i].extra_mut().priest_galakrond = true;
        }
        self.copy_shuffled_to_hand(i, x);
        for &watcher in &self.p[i].board {
            if self.e[watcher].provides(Aura::CopyIntoDeck) {
                self.reactions.push_back(Reaction::ShuffleExtra(
                    i,
                    Box::new(self.e[x].physical_copy()),
                ));
            }
        }
    }
    pub(super) fn copy_shuffled_to_hand(&mut self, i: Seat, x: Id) {
        for &watcher in &self.p[i].board {
            if self.e[watcher].provides(Aura::CopyShuffled) {
                self.reactions
                    .push_back(Reaction::DrawnCopy(i, Box::new(self.e[x].physical_copy())));
            }
        }
    }
    pub(super) fn insert_shuffled(&mut self, actor: Seat, owner: Seat, x: Id, reset: bool) -> bool {
        if self.p[owner].deck.len() >= 99 {
            self.p[owner].bury_destroyed(x);
            return false;
        }
        if reset {
            self.reset_deck_minion(x);
        } else {
            let e = &mut self.e[x];
            e.known = false;
            e.mirror = false;
            e.prepared = 0;
            e.discount -= std::mem::take(&mut e.prep_discount);
        }
        let p = &mut self.p[owner];
        p.deck.insert(self.rng.below(p.deck.len() + 1), x);
        self.note_plague(owner, x);
        if actor == owner {
            self.shuffled_card(owner, x);
            self.note_shuffle(owner);
        }
        true
    }
    pub(super) fn retire_hand_entry(&mut self, i: Seat, id: Id) {
        self.p[i].trail_rewards.retain_mut(|reward| {
            reward.left_deck(id);
            reward.card != id
        });
        self.p[i].burning.retain(|&(x, ..)| x != id);
        self.p[i].follow.retain(|&(x, _)| x != id);
    }

    fn enter_hand(&mut self, i: Seat, id: Id) {
        self.remix_hand(id, true);
        if self.e[id].name().starts_with("DRG_660") {
            self.p[i].extra_mut().priest_galakrond = true;
        }
        if matches!(self.e[id].name(), "VAC_464t29" | "VAC_464t30") && self.p[i].hand.contains(&id)
        {
            self.assemble_quel_delar(i, id);
        }
        if self.e[id].name().starts_with("RLK_570t") && self.p[i].hand.contains(&id) {
            self.mix_concoction(i, id);
        }
        if book()
            .card_roles
            .get(self.e[id].name())
            .is_some_and(|mask| mask & (1 << 3) == 0)
        {
            self.p[i].non_rogue_cards += 1;
        }
        if matches!(self.e[id].name(), "TSC_955t" | "JAM_037t") {
            self.p[i].extra_mut().turn_cards = true;
        }
        if self.p[i].extra().lackeys {
            self.e[id].empower_lackey();
        }
        self.e[id].update_mana_rank(self.p[i].max);
        if self.p[i].launches > 0 {
            self.e[id].upgrade_after_launch();
        }
        if self.e[id].name() == "TLC_452" {
            self.sync_osk(i, false);
        }
        if self.e[id].name() == "TIME_619t" {
            self.e[id].flags |= self.p[i].boons;
            self.e[id].boons |= self.p[i].boons;
        }
        if self.p[i].crystal_core {
            self.e[id].apply_crystal_base();
        }
        self.e[id].hand_entry_turn = self.turn;
        self.bind_mirror(i, id);
        if matches!(self.e[id].shifter, Some(history::custody::Shifter::Fortune)) {
            self.has_fortunes = true;
            self.refresh_fortune(i, id);
        }
        self.order += 1;
        self.e[id].residence = self.order;
        let e = &mut self.e[id];
        if e.extra().discard_link.is_some() || e.extra().corrupt_source.is_some() {
            let extra = e.extra_mut();
            extra.discard_link = None;
            extra.corrupt_source = None;
        }
        if self.e[id].f.card.held_mana > 0
            || matches!(
                self.e[id].name(),
                "TOY_341" | "TOY_341t" | "JAIL_432" | "JAIL_433" | "EDR_846" | "TIME_702"
            )
        {
            self.e[id].progress = 0;
        }
        self.p[i].has_fragments |= self.e[id].f.card.family.is_some()
            || self.e[id].balance_half()
            || matches!(self.e[id].name(), "GDB_118t" | "GDB_118t2");
        let source = self.effect_source;
        self.observe(i, |w, x| w == Window::HandEntry && x != source);
        if self.p[i].hand_space() > 0
            && self.aura_active(i, Aura::CopyForeign)
            && book()
                .card_roles
                .get(self.e[id].name())
                .is_some_and(|m| m & (1 << self.role(i)) == 0)
        {
            for &x in &self.p[i].board {
                if self.e[x].provides(Aura::CopyForeign)
                    && self.e[x].name() != self.e[source].name()
                {
                    self.reactions.push_back(Reaction::Courier(
                        i,
                        x,
                        Box::new(self.e[id].physical_copy()),
                    ));
                }
            }
        }
    }

    pub(super) fn give(&mut self, i: Seat, id: Id) {
        self.give_from(i, id, training::GAIN);
    }
    pub(super) fn give_from(&mut self, i: Seat, id: Id, kind: i64) {
        if kind != training::DRAW {
            self.note(
                i,
                kind,
                self.effect_source,
                id,
                self.e[id].name(),
                i64::from(self.p[i].hand_space() > 0),
                kind != training::RETURN || !self.e[id].known,
            );
        }
        self.replace_coin(i, id);
        self.retire_hand_entry(i, id);
        if self.p[i].hand_space() == 0 {
            self.p[i].bury_destroyed(id)
        } else {
            self.p[i].hand.push(id);
            self.enter_hand(i, id);
            self.check_parity();
            self.check_area_quests(i);
        }
    }

    pub(super) fn exchange_hands_pair(&mut self, i: Seat, a: Id, b: Id) {
        let j = 1 - i;
        let (Some(left), Some(right)) = (
            self.p[i].hand.iter().position(|&x| x == a),
            self.p[j].hand.iter().position(|&x| x == b),
        ) else {
            return;
        };
        self.p[i].hand[left] = b;
        self.p[j].hand[right] = a;
        for (owner, x) in [(i, b), (j, a)] {
            self.retire_hand_entry(1 - owner, x);
            self.e[x].known = true;
            self.enter_hand(owner, x);
        }
        self.check_parity();
    }

    pub(super) fn mix_hands(&mut self, i: Seat) {
        let j = 1 - i;
        let split = self.p[i].hand.len();
        let original = [self.p[i].hand.as_slice(), self.p[j].hand.as_slice()].concat();
        if original.len() < 2 {
            return;
        }
        let mut mixed = original.clone();
        // Match the reference's conditional shuffle, including rejected rolls.
        loop {
            mixed.copy_from_slice(&original);
            self.rng.shuffle(&mut mixed);
            if mixed == original {
                continue;
            }
            if split == 0
                || split == mixed.len()
                || mixed[..split].iter().any(|x| self.p[j].hand.contains(x))
            {
                break;
            }
        }
        // Both allocations must be complete before hand-entry observers run.
        self.p[i].hand.copy_from_slice(&mixed[..split]);
        self.p[j].hand.copy_from_slice(&mixed[split..]);
        for (k, &id) in mixed.iter().enumerate() {
            self.e[id].known = false;
            let owner = if k < split { i } else { j };
            if original[..split].contains(&id) != (owner == i) {
                self.retire_hand_entry(1 - owner, id);
                self.enter_hand(owner, id);
            }
        }
    }
    // A countered card also completes a hand play. Only actual mana spent
    // counts for Lotus Troublemaker, including on copies still in the deck.
    pub(super) fn progress_stored_on_play(&mut self, i: Seat, source: Id) {
        let paid_two = self.p[i].last_play_mana == 2;
        for &x in &self.p[i].hand {
            if x != source {
                self.e[x].needs_other_play = false;
            }
        }
        if paid_two {
            for &x in self.p[i].hand.iter().chain(&self.p[i].deck) {
                if x != source && self.e[x].name() == "JAIL_470" {
                    self.e[x].completions += 1;
                }
            }
        }
    }
    pub(super) fn gain(&mut self, i: Seat, c: Name) -> Checked<Id> {
        #[cfg(test)]
        if self.reject_gain == Some(c) {
            return Err(5);
        }
        let id = self.alloc(c)?;
        self.give(i, id);
        Ok(id)
    }
    pub(super) fn gain_temporary(&mut self, i: Seat, c: Name, discount: i32) -> Checked<Id> {
        let id = self.alloc(c)?;
        self.e[id].temporary = true;
        self.e[id].discount = discount;
        self.give(i, id);
        Ok(id)
    }
    pub(super) fn fatigue(&mut self, i: Seat) {
        self.p[i].fatigue += 1;
        self.damage(self.p[i].hero, self.p[i].fatigue);
        self.resolve_hero_deaths();
    }
    pub(super) fn draw(&mut self, i: Seat) -> Option<Id> {
        self.draw_for(i, &mut None)
    }
    pub(super) fn draw_for(
        &mut self,
        i: Seat,
        pending: &mut Option<Box<draws::Group>>,
    ) -> Option<Id> {
        if self.p.iter().any(|p| self.e[p.hero].hp <= 0) && self.defer_deaths == 0 {
            return None;
        }
        if self.p[i].deck.is_empty() {
            self.fatigue(i);
            return None;
        }
        if let Some(t) = &mut self.single_turn {
            if self.p[i].deck.iter().any(|&x| self.e[x].f.kind == "hidden") {
                t.blocked = 7;
                return None;
            }
        }
        let id = self.p[i].deck.remove(0);
        self.draw_card(i, id, pending);
        Some(id)
    }
    pub(super) fn draw_id(&mut self, i: Seat, id: Id) {
        self.draw_card(i, id, &mut None)
    }
    pub(super) fn draw_card(&mut self, i: Seat, id: Id, pending: &mut Option<Box<draws::Group>>) {
        if let Some(t) = &mut self.single_turn {
            if self.e[id].f.kind == "hidden" {
                t.blocked = 7;
                return;
            }
        }
        self.note(
            i,
            training::DRAW,
            self.effect_source,
            0,
            self.e[id].name(),
            i64::from(self.p[i].hand_space() > 0),
            true,
        );
        if self.p[i].hand_space() > 0 {
            self.event(5, i, 0);
            self.p[i].successful_draws += 1;
            self.p[i].total_draws += 1;
            self.count_sleepers(i, "TTN_840", 1, 4);
            if i == self.active
                && self.p[i].successful_draws == 2
                && self.consume_secret(1 - i, Secret::Shenanigans)
            {
                self.e[id] = Piece {
                    starting_owner: self.e[id].starting_owner,
                    face_replaced: true,
                    cost_origin: self.order,
                    ..Piece::new(&book().faces["EX1_014t"])
                };
            }
            let (turn, stacks) = self.p[i].extra().ash_draw;
            if turn == self.p[i].turns_started {
                for _ in 0..stacks {
                    self.reactions.push_back(Reaction::HeroDamage(i, 2));
                }
            }
            if self.aura_active(i, Aura::DrawLegend) {
                self.legendary_form(id, false);
            }
            self.observe(i, |w, _| w == Window::OwnDraw);
            if self.p[i].successful_draws == 2 {
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if e.name() == "TTN_731" && !e.silent && e.hp > 0 && e.dormant == 0 {
                        self.reactions
                            .push_back(Reaction::DestroyPresent(i, x, e.residence));
                    }
                }
            }
            if self.effect_source != 0
                && self.e[self.effect_source].f.kind == "hero_power"
                && self.aura_active(i, Aura::PowerDrawFree)
            {
                self.e[id].set_cost(0);
            }
            if self.e[id].name() == "BT_196" {
                self.e[id].extra_mut().drawn_turn = Some(self.turn);
            }
            if self.p[i].extra().next_draw_discount > 0 {
                self.e[id].discount +=
                    std::mem::take(&mut self.p[i].extra_mut().next_draw_discount);
            }
            self.e[id].discount += self.p[i]
                .board
                .iter()
                .filter(|&&x| {
                    let e = &self.e[x];
                    matches!(e.name(), "AT_014" | "WON_061")
                        && !e.silent
                        && e.hp > 0
                        && e.dormant == 0
                })
                .count() as i32;
            self.apply_draw_magic(i, id);
            let casts = self.e[id].cast_when_drawn;
            if matches!(self.e[id].name(), "SW_306" | "VAC_337") {
                self.reactions
                    .push_back(Reaction::DrawnCopy(i, Box::new(self.e[id].physical_copy())));
            }
            for &x in &self.p[i].board {
                let e = &self.e[x];
                if e.name() == "BRM_031" && !e.silent && e.dormant == 0 && e.hp > 0 {
                    let copy = if casts {
                        Piece::new(self.e[id].f)
                    } else {
                        self.e[id].physical_copy()
                    };
                    self.reactions
                        .push_back(Reaction::DrawnCopy(i, Box::new(copy)));
                }
            }
            if self.e[id].f.kind == "spell" && self.p[i].extra().next_spell_copies > 0 {
                for _ in 0..std::mem::take(&mut self.p[i].extra_mut().next_spell_copies) {
                    self.reactions
                        .push_back(Reaction::DrawnCopy(i, Box::new(self.e[id].physical_copy())));
                }
            }
            for &watcher in &self.p[1 - i].board {
                let e = &self.e[watcher];
                if !e.silent && e.hp > 0 && e.dormant == 0 {
                    match e.name() {
                        "BAR_074" if self.cost(i, id) < 10 => self.e[id].discount -= 1,
                        "CFM_851" => self.reactions.push_back(Reaction::BuffCaptured(
                            1 - i,
                            watcher,
                            e.residence,
                            1,
                            1,
                        )),
                        _ => {}
                    }
                }
                if self.e[watcher].provides(Aura::CopyOpponentDraw) {
                    // Freeze the card before hand-entry transformations.
                    let mut material = if casts {
                        Piece::new(self.e[id].f)
                    } else {
                        self.e[id].physical_copy()
                    };
                    material.extra_mut().copied_from = Some(id);
                    self.reactions
                        .push_back(Reaction::Alabaster(1 - i, Box::new(material)));
                }
            }
            if casts {
                self.reactions
                    .push_back(Reaction::DrawCast(i, id, pending.take()));
                return;
            }
        }
        if self.aura_active(i, Aura::TemporaryDraw) || self.aura_active(1 - i, Aura::TemporaryDraw)
        {
            self.e[id].temporary = true;
        }
        self.give_from(i, id, training::DRAW);
        if self.p[i].hand.contains(&id) {
            if self.p[i].successful_draws == 1 && self.aura_active(i, Aura::FirstDrawHealth) {
                self.e[id].pay_health = true;
            }
            if matches!(self.e[id].name(), "WON_038" | "GVG_007") {
                self.reactions.push_back(Reaction::Effect(
                    i,
                    id,
                    Effect::Historical(history::wave::Ability::NonMechs),
                ));
            }
            if self.e[id].name() == "SC_012" {
                self.reactions
                    .push_back(Reaction::DrawnCopy(i, Box::new(self.e[id].physical_copy())));
            }
            if self.e[id].name() == "AT_130" {
                self.reactions.push_back(Reaction::Effect(
                    i,
                    id,
                    Effect::Historical(history::wave::Ability::SeaReaver),
                ));
            }
            if self.e[id].name() == "TTN_715" {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::GainRandom("dragon")));
            }
            if self.e[id].name() == "DAL_185" {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::HealHero(4)));
            }
            if self.e[id].f.kind == "minion" {
                if self.e[id].tribe("beast") {
                    let n = self.p[i]
                        .board
                        .iter()
                        .filter(|&&x| self.e[x].provides(Aura::BeastTrainer))
                        .count() as i64;
                    if n > 0 {
                        self.e[id].gain_stats(2 * n, 2 * n);
                    }
                }
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if e.provides(Aura::DrawMinionCopy) {
                        self.reactions.push_back(Reaction::DrawnCopy(
                            i,
                            Box::new(self.e[id].physical_copy()),
                        ));
                    }
                    if e.provides(Aura::DrawMiniBoard) || e.provides(Aura::DrawMiniHand) {
                        self.reactions.push_back(Reaction::DrawMini(
                            i,
                            Box::new(self.e[id].physical_copy()),
                            e.f.card.aura == Aura::DrawMiniBoard,
                        ));
                    }
                    if e.f.card.copy_drawn_minions && !e.silent && e.hp > 0 && e.dormant == 0 {
                        self.reactions.push_back(Reaction::DrawCopy(i, id));
                    }
                }
            }
            let side = match self.e[id].name() {
                "EDR_260t" | "TLC_513t2" | "TTN_083t" => i,
                "CAP_400t2t" => 1 - i,
                _ => return,
            };
            self.reactions.push_back(Reaction::DrawSummon(i, side, id));
        }
    }
    pub(super) fn begin(&mut self) -> Checked {
        let i = self.active;
        if self.p[i].extra().swap_power_back {
            self.p[i].extra_mut().swap_power_back = false;
            self.swap_main_powers();
        }
        for p in &mut self.p {
            p.deaths_at_start = p.deaths.len();
        }
        self.p[1 - i].successful_draws = 0;
        self.p[1 - i].hero_healing_blocked = false;
        let p = &mut self.p[i];
        p.turns_started += 1;
        for &x in p.hand.iter().chain(&p.deck).chain(&p.board) {
            if self.e[x].name() == "NX2_033" && !self.e[x].silent {
                self.e[x].even_polarity = !self.e[x].even_polarity;
            }
        }
        p.successful_draws = 0;
        self.e[p.hero].immune_until_start = false;
        if p.extra().elusive_until_start {
            p.extra_mut().elusive_until_start = false;
        }
        if std::mem::take(&mut self.e[p.hero].hide_until_start) {
            self.e[p.hero].flags &= !STEALTH;
        }
        self.e[p.hero].atk += p.future_attack[0];
        p.future_attack = [p.future_attack[1], 0];
        p.played_entries.clear();
        p.damaged_this_turn.clear();
        let [cards, minions] = std::mem::take(&mut p.next_play_tax);
        let spells = std::mem::take(&mut p.next_tax);
        let free_spells = p.extra().free_spells_next_turn;
        if free_spells {
            p.extra_mut().free_spells_next_turn = false;
        }
        let cries = p.extra().battlecry_tax;
        let nature = p.extra().next_nature;
        if nature > 0 {
            p.extra_mut().next_nature = 0;
        }
        if cries > 0 {
            p.extra_mut().battlecry_tax = 0;
        }
        for (n, rule) in [
            (cards, Price::TurnCards(cards)),
            (minions, Price::TurnMinions(minions)),
            (spells, Price::TurnSpells(spells)),
            (cries, Price::TurnBattlecries(cries)),
            (nature, Price::TurnNature(nature)),
        ] {
            if n != 0 {
                self.add_price(i, rule);
            }
        }
        if free_spells {
            self.add_price(i, Price::TurnSpellSet(0));
        }
        let p = &mut self.p[i];
        p.max = (p.max + 1).min(p.mana_cap);
        p.solid_alibi = false;
        if matches!(p.max, 5 | 10) {
            for &x in p.hand.iter().chain(&p.deck) {
                self.e[x].update_mana_rank(p.max);
            }
        }
        p.locked = p.owed.min(p.max);
        p.owed = 0;
        p.mana = p.max - p.locked;
        for &id in &p.board {
            if self.e[id].name() == "CATA_210" && !self.e[id].silent && self.e[id].dormant == 0 {
                self.e[id].progress += 1;
            }
            if std::mem::take(&mut self.e[id].hide_until_start) {
                self.e[id].flags &= !STEALTH;
            }
            if self.e[id].name() == "TLC_446t1" {
                self.e[id].used = 0;
            }
            self.e[id].cooldown = (self.e[id].cooldown - 1).max(0)
        }
        for &id in &self.p[1 - i].board {
            self.e[id].penalty = 0
        }
        self.return_travelers(i)?;
        // Return the original physical group before turn-start listeners and draw.
        while self.future_hands.first().is_some_and(|r| r.0 == self.turn) {
            let (_, owner, source, held) = self.future_hands.remove(0);
            let previous = std::mem::replace(&mut self.effect_source, source);
            for x in held {
                self.buff(x, 5, 5);
                self.give(owner, x);
            }
            self.effect_source = previous;
        }
        self.note(i, training::BEGIN, 0, 0, "", 0, false);
        if self.e[self.p[i].power].name() == "ICC_827p" {
            self.shadow_reflection(i)?;
        }
        self.event(10, i, 0);
        self.rock_and_curses(i, true);
        self.replay_vista(i);
        if !self.p[i].extra().peddler_guesses.is_empty() {
            for (id, real, cards) in std::mem::take(&mut self.p[i].extra_mut().peddler_guesses) {
                self.reactions
                    .push_back(Reaction::PeddlerGuess(i, id, real, cards));
            }
        }
        for x in self.p[i].take_disco() {
            if self.p[i].secrets.iter().any(|&(id, _)| id == x) {
                self.remove_secret(i, x);
            }
        }
        self.check_secrets(i, SecretEvent::Start);
        self.sync_osk(i, true);
        for owner in [i, 1 - i] {
            self.quest_event(owner, "TLC_602", 1);
        }
        self.check_area_quests(i);
        let started = self.p[i].turns_started;
        let p = &mut self.p[i];
        let before = p.power_deadlines.len();
        p.power_deadlines.retain(|&x| x > started);
        if before != p.power_deadlines.len() {
            p.filled_crystals(2 * (before - p.power_deadlines.len()) as i32);
        }
        if self.p[i].extra().lunar_deadlines.contains(&started) {
            self.p[i]
                .extra_mut()
                .lunar_deadlines
                .retain(|&deadline| deadline > started);
            self.add_price(i, Price::CardsOne);
        }
        let p = &mut self.p[i];
        p.temp = std::mem::take(&mut p.next_mana);
        p.mana += p.temp;
        self.hand_start(i);
        if !self.p[i].extra().biologists.is_empty() {
            for x in std::mem::take(&mut self.p[i].extra_mut().biologists) {
                self.reactions
                    .push_back(Reaction::Effect(i, x, Effect::ClassDiscover("LOE_115b")));
            }
        }
        for id in self.all() {
            if self.e[id].doom == self.turn {
                self.e[id].hp = 0
            }
        }
        self.deaths()?;
        self.turn_triggers(Window::Start)
    }
    pub(super) fn end(&mut self) -> Checked {
        let i = self.active;
        self.note(i, training::END, 0, 0, "", 0, false);
        self.event(11, i, 0);
        for &x in &self.p[i].quests {
            if self.e[x].name() == "DRG_324" && self.e[x].quest_turn != self.turn {
                self.e[x].progress = 0;
            }
        }
        if !self.p[i].extra().investigations.is_empty() {
            self.p[i].extra_mut().investigations.clear();
        }
        self.check_secrets(1 - i, SecretEvent::End);
        self.rock_and_curses(i, false);
        self.held_end(i);
        self.turn_triggers(Window::End)
    }
    pub(super) fn hide_hand(&mut self, i: Seat) -> Vec<Id> {
        let hand = std::mem::take(&mut self.p[i].hand);
        for &x in &hand {
            self.e[x].known = false;
        }
        self.p[i].has_fragments = false;
        hand
    }
    pub(super) fn replace_with_starting_hand(&mut self, i: Seat, source: Id) -> Checked {
        let names = self.p[i].starting_hand.clone().ok_or(5)?;
        let saved = self.hide_hand(i);
        self.p[i].extra_mut().saved_hands.push((source, saved));
        for &name in names.iter() {
            self.gain(i, name)?;
        }
        Ok(())
    }

    pub(super) fn finish_turn(&mut self) -> Checked {
        let i = self.active;
        if let Some((source, originals)) = self.p[i].pop_saved_hand() {
            // Discard the entire temporary residence, including later draws.
            // Restore the actual originals. Nested returns unwind one at a
            // time so entry listeners and choices precede the next return.
            self.hide_hand(i);
            let previous = std::mem::replace(&mut self.effect_source, source);
            for x in originals {
                self.give(i, x);
            }
            self.effect_source = previous;
            self.reactions.push_back(Reaction::FinishTurn);
            return self.flush();
        }
        self.return_borrowed(i);
        if !self.p[i].extra().hand_deadlines.is_empty() {
            for (due, x, entry, name) in std::mem::take(&mut self.p[i].extra_mut().hand_deadlines) {
                if self.e[x].name() != name || self.e[x].residence != entry {
                    continue;
                }
                if due > self.p[i].turns_started {
                    self.p[i]
                        .extra_mut()
                        .hand_deadlines
                        .push((due, x, entry, name));
                } else if let Some(k) = self.p[i].hand.iter().position(|&y| y == x) {
                    self.p[i].hand.remove(k);
                    self.retire_hand_entry(i, x);
                    self.p[i].bury_destroyed(x);
                }
            }
        }
        if !self.p[i].burning.is_empty() {
            for (x, remaining, summon) in std::mem::take(&mut self.p[i].burning) {
                let Some(pos) = self.p[i].hand.iter().position(|&id| id == x) else {
                    continue;
                };
                if remaining > 1 {
                    self.p[i].burning.push((x, remaining - 1, summon));
                } else {
                    self.p[i].hand.remove(pos);
                    self.p[i].bury_destroyed(x);
                    if summon {
                        self.spawn(i, "CATA_EVENT_001", usize::MAX)?;
                    }
                }
            }
        }
        self.deaths()?;
        let borrowed: Vec<_> = self.p[i]
            .board
            .iter()
            .copied()
            .filter(|&x| {
                let e = &self.e[x];
                e.hp > 0
                    && e.return_to == Some(1 - i)
                    && e.extra().amulet.is_some_and(|(turn, _)| turn == self.turn)
            })
            .collect();
        if !borrowed.is_empty() {
            for x in borrowed {
                self.restore_control(x, 1 - i);
            }
            self.deaths()?;
        }
        // End-of-turn listeners have finished. Only the previous controller's
        // own end returns the surviving physical minion.
        let returning: Vec<_> = self.p[1 - i]
            .board
            .iter()
            .copied()
            .filter(|&x| self.e[x].return_to == Some(i) && self.e[x].hp > 0)
            .collect();
        if !returning.is_empty() {
            for x in returning {
                self.restore_control(x, i);
            }
            self.deaths()?;
        }
        self.reactions.push_back(Reaction::ChangeTurn);
        self.flush()
    }
    pub(super) fn change_turn(&mut self) -> Checked {
        let i = self.active;
        self.grow_portal(i);
        let p = &mut self.p[i];
        if p.chef_pending && p.turns_started >= 5 {
            p.chef_pending = false;
            p.max = p.mana_cap.min(10);
            p.locked = p.locked.min(p.max);
            p.mana = p.max - p.locked + p.temp;
        }
        self.p[1 - i].previous_enemy_damage = if self.p[1 - i].hero_hit_turn == self.turn {
            self.p[1 - i].hero_damage
        } else {
            0
        };
        for id in std::mem::take(&mut self.p[i].eternal) {
            if self.p[i].grave.contains(&id) {
                self.p[i].grave.retain(|&j| j != id);
                // A spent spell returns as the same entity with its base
                // definition, without the discount that paid for its last cast.
                self.e[id] = Piece::new(self.e[id].f);
                self.e[id].known = true;
                self.give(i, id);
            }
        }
        let p = &mut self.p[i];
        for &x in &p.hand {
            let e = &mut self.e[x];
            match e.name() {
                "GIL_200" | "GIL_200t" => e.swap_held_stats("GIL_200", "GIL_200t"),
                "GIL_201" | "GIL_201t" => e.swap_held_stats("GIL_201", "GIL_201t"),
                "GIL_202" | "GIL_202t" => e.swap_held_stats("GIL_202", "GIL_202t"),
                "GIL_528" | "GIL_528t" => e.swap_held_stats("GIL_528", "GIL_528t"),
                "GIL_529" | "GIL_529t" => e.swap_held_stats("GIL_529", "GIL_529t"),
                "WORK_050" => e.upgrade_hand("WORK_050t", 0),
                "WORK_050t" => e.upgrade_hand("WORK_050", 0),
                "TTN_930" => {
                    e.progress += 1;
                    if e.progress == 3 {
                        e.upgrade_hand("TTN_930t", 3);
                    }
                }
                _ => {}
            }
        }
        p.mana -= p.temp;
        if p.weapon != 0 && self.e[p.weapon].name() == "EDR_525" {
            self.e[p.weapon].flags &= !POISON;
        }
        p.temp = 0;
        if p.convert_heal == Some(HealExpiry::Turn) {
            p.convert_heal = None;
        }
        p.holy_shadow = 0;
        p.allowed_kind = None;
        p.finish_fire_turn(self.turn);
        p.spell_last_turn = p.spells_finished > 0;
        p.spells_finished = 0;
        p.nature_this_turn = 0;
        p.clear_power_damage_bonus();
        p.minions_this_turn = 0;
        if p.extra().protect_dragons == Some(p.turns_started) {
            p.extra_mut().protect_dragons = None;
        }
        p.trail_rewards.clear();
        p.follow.clear();
        p.previous_schools = std::mem::take(&mut p.played_schools);
        p.previous_spells = std::mem::take(&mut p.spells_from_hand);
        p.previous_tribes = std::mem::take(&mut p.tribes);
        p.previous_elementals = std::mem::take(&mut p.elementals_played);
        p.elemental_streak = if p.previous_elementals > 0 {
            p.elemental_streak + 1
        } else {
            0
        };
        p.previous_minion_play = std::mem::take(&mut p.played_minion);
        p.expire_prices();
        p.repeat_draws.clear();
        p.played = 0;
        p.played_dragon = false;
        p.played_taunt = false;
        p.played_undead = false;
        p.combo_cards = 0;
        p.undead_since_end = false;
        p.deaths_at_end = p.deaths.len();

        p.used = 0;
        self.e[p.power].used = 0;
        let power = p.power;
        if let Some(pool) = history::rotating::rotation(self.e[power].name()) {
            let mut candidates = pool.iter().copied().filter(|&c| c != self.e[power].name());
            let next = candidates
                .nth(if pool.len() == 2 {
                    0
                } else {
                    self.rng.below(pool.len() - 1)
                })
                .unwrap();
            self.e[power].upgrade_hand(next, 0);
        }
        if let Some(extra) = p.extra_power {
            self.e[extra].used = 0;
        }

        self.e[p.hero].atk = 0;
        self.e[p.hero].flags &= !DRAIN;
        for &id in p.board.iter().chain([&p.hero]) {
            if self.e[id].name() == "UNG_065t" {
                self.e[id].progress = 0;
            }
            if !self.e[id].fire_locked
                && (self.e[id].name() != "VAC_328" || self.e[id].silent)
                && self.e[id].spell_mana_lock == 0
                && self.e[id].freeze_through <= self.turn
            {
                self.e[id].freeze = false;
            }
        }
        // Expiry belongs to this global turn, even for an opponent's deathrattle.
        for p in &mut self.p {
            let mut expired = Vec::new();
            p.hand.retain(|&id| {
                if std::mem::take(&mut self.e[id].temporary) {
                    expired.push(id);
                    false
                } else {
                    true
                }
            });
            expired.sort_unstable();
            p.grave.extend(expired);
        }
        for p in &self.p {
            for &id in p.board.iter().chain([&p.hero]) {
                self.e[id].attacks = 0;
                if let Some(extra) = &mut self.e[id].extras {
                    if extra.additional_attacks != 0 || extra.until_start_attack[1 - i] != 0 {
                        let extra = std::sync::Arc::make_mut(extra);
                        extra.additional_attacks = 0;
                        extra.until_start_attack[1 - i] = 0;
                    }
                }
                self.e[id].end_copies = 0;
                self.e[id].turn_bonus = 0;
                self.e[id].avatar_waves = 0;
                self.e[id].attack_lock[i] = self.e[id].attack_lock[i].saturating_sub(1);
                if self.e[id].has(GOD) {
                    self.e[id].free = true
                }
            }
        }
        // Resolve end-of-turn effects and lethal damage before the draw.
        // No 90th turn, including scheduled extra or controlled turns.
        if self.turn >= 89 {
            self.check_end();
            if self.winner == 0 {
                self.finish(3);
            }
            return Ok(());
        }
        if self.single_turn.is_some() {
            self.check_end();
            self.single_turn.as_mut().unwrap().ended = true;
            return Ok(());
        }
        self.turn += 1;
        self.turn_deaths = 0;
        if !self.p[i].turn_cards.is_empty() || !self.p[i].extra().last_cards.is_empty() {
            let previous = std::mem::take(&mut self.p[i].turn_cards);
            self.p[i].extra_mut().last_cards = previous;
        }
        let turns_finished = self.p[i].turns_started;
        for p in &mut self.p {
            p.deathrattles_this_turn.clear();
            p.healing_this_turn = 0;
            p.armor_this_turn = 0;
            p.casts_at_turn_start = p.cast_history.len();
            p.prices.retain(|&(_,rule)|{
                !matches!(rule, Price::SpellFiveUntil(owner, due) if owner == i && due <= turns_finished)
            });
            p.turn_cards.clear();
            p.repeat_any = false;
            if p.extra().death_refresh > 0 {
                p.extra_mut().death_refresh = 0;
            }
            p.spell_damage_this_turn = 0;
            p.holy_casts.clear();
        }
        loop {
            let (seat, control) = self
                .turn_slots
                .pop_front()
                .unwrap_or((1 - self.active, None));
            self.active = seat;
            self.controlled = control;
            if self.p[seat].skip_turns == 0 {
                break;
            }
            self.p[seat].skip_turns -= 1;
        }
        if self.watch_hero_attack {
            for seat in 0..2 {
                for &x in &self.p[seat].board {
                    if self.e[x].name() == "SW_436" {
                        self.e[x].extra_mut().seen_attack = None;
                    }
                }
            }
        }
        self.begin()
    }
    pub(super) fn overload(&mut self, i: Seat, n: i32) {
        if self.p[i].extra().no_overload == Some(self.turn) {
            return;
        }
        self.p[i].owed += n;
        self.p[i].overloaded_total += n;
        for &x in &self.p[i].hand {
            let e = &mut self.e[x];
            match e.name() {
                "LOOT_064" => e.advance_spellstone(n, "LOOT_064t1"),
                "LOOT_064t1" => e.advance_spellstone(n, "LOOT_064t2"),
                _ => {}
            }
        }
        self.event(20, i, n);
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "LOE_018" && e.hp > 0 && !e.silent && e.dormant == 0 {
                self.reactions
                    .push_back(Reaction::BuffCaptured(i, x, e.residence, n.into(), 0));
            }
        }
    }
    // Report a queued debit trigger so callers can suspend the paid action
    // before its payload without flushing unrelated work on every payment.
    pub(super) fn pay(&mut self, i: Seat, n: i32) -> bool {
        let pending = self.reactions.len();
        self.consume_mana(i, n);
        self.event(0, i, n);
        self.reactions.len() > pending
    }
    pub(super) fn consume_mana(&mut self, i: Seat, n: i32) {
        for &id in &self.p[i].hand {
            let e = &mut self.e[id];
            if e.f.card.held_mana > 0 {
                e.progress = (e.progress + n).min(e.f.card.held_mana);
            }
        }
        self.p[i].mana -= n;
        self.p[i].temp = (self.p[i].temp - n).max(0);
        if n > 0 && self.p[i].mana == 0 {
            self.observe(i, |w, _| w == Window::LastMana);
            self.check_secrets(1 - i, SecretEvent::Exhausted);
        }
    }
    // Freeze the multiplier after selecting a card. Extra entries use that
    // selection, even if the first delivery introduces another provider.
    pub(super) fn summon_quantity(&self, owner: Seat) -> usize {
        let providers = self.p[owner]
            .board
            .iter()
            .filter(|&&x| {
                let e = &self.e[x];
                e.f.card.double_summons && !e.silent && e.hp > 0 && e.dormant == 0
            })
            .count();
        1 << providers
    }
    pub(super) fn spawn_by_card(&mut self, owner: Seat, i: Seat, c: Name, k: usize) -> Checked {
        self.spawn_group(owner, i, c, k, |_, _| Ok(()))
    }
    pub(super) fn spawn_group(
        &mut self,
        owner: Seat,
        i: Seat,
        c: Name,
        k: usize,
        mut follow: impl FnMut(&mut Self, Id) -> Checked,
    ) -> Checked {
        for offset in 0..self.summon_quantity(owner) {
            let x = self.spawn(i, c, k.saturating_add(offset))?;
            if x == 0 {
                break;
            }
            follow(self, x)?;
        }
        Ok(())
    }
    pub(super) fn recruit(&mut self, owner: Seat, i: Seat, id: Id, k: usize) -> Checked {
        self.recruit_with(owner, i, id, k, |_, _| {})
    }

    pub(super) fn recruit_with(
        &mut self,
        owner: Seat,
        i: Seat,
        id: Id,
        k: usize,
        mut entered: impl FnMut(&mut Self, Id),
    ) -> Checked {
        let count = self.summon_quantity(owner);
        // Move the actual selected entity once. Copies retain stored buffs
        // but have independent identity and are outside the opening decks.
        let material = (count > 1).then(|| self.e[id].physical_copy());
        self.summon(i, id, k)?;
        entered(self, id);
        if let Some(piece) = material {
            for offset in 1..count {
                if self.p[i].board.len() == 7 {
                    break;
                }
                let x = self.e.len();
                self.e.push(Piece {
                    cost_origin: self.order,
                    ..piece.clone()
                });
                self.summon(i, x, k.saturating_add(offset))?;
                entered(self, x);
            }
        }
        Ok(())
    }
    pub(super) fn spawn(&mut self, i: Seat, c: Name, k: usize) -> Checked<Id> {
        if self.p[i].board.len() >= 7 {
            return Ok(0);
        }
        let id = self.alloc(c)?;
        self.summon(i, id, k)?;
        Ok(id)
    }
    pub(super) fn summon(&mut self, i: Seat, id: Id, k: usize) -> Checked {
        self.summon_with_dormancy(i, id, k, self.e[id].f.card.dormant_turns)
    }
    pub(super) fn summon_dormant_group(
        &mut self,
        i: Seat,
        c: Name,
        k: usize,
        turns: i32,
    ) -> Checked {
        for offset in 0..self.summon_quantity(i) {
            if self.p[i].board.len() == 7 {
                break;
            }
            let x = self.alloc(c)?;
            self.summon_with_dormancy(i, x, k.saturating_add(offset), turns)?;
        }
        Ok(())
    }
    pub(super) fn wake_on_full_board(&mut self, i: Seat) {
        if self.p[i].board.len() == 7 {
            for &x in &self.p[i].board {
                let e = &mut self.e[x];
                if e.dormant != 0 && e.hp > 0 && e.name() == "MEND_040" && !e.silent {
                    e.dormant = 0;
                    e.entered = self.turn;
                }
            }
        }
    }
    fn summon_with_dormancy(&mut self, i: Seat, id: Id, k: usize, turns: i32) -> Checked {
        if self.p[i].extra().lackeys {
            self.e[id].empower_lackey();
        }
        let n = self.p[i].board.len();
        if n >= 7 {
            return Err(5);
        }
        // A summon bypasses battlecry, but never silently bypass unknown ongoing text.
        #[cfg(test)]
        if self.reject_summon == Some(self.e[id].name()) {
            return Err(5);
        }
        if self.e[id].f.card.play == Effect::Missing {
            #[cfg(test)]
            self.failure
                .at("summon", self.e[id].name(), self.effect_source);
            return Err(5);
        }
        self.watch_hero_attack |= self.e[id].name() == "SW_436";
        self.has_supplier |= matches!(self.e[id].name(), "TLC_241" | "WW_333");
        self.has_damage_redirect |= matches!(self.e[id].name(), "TRL_535" | "VAC_501" | "AT_124");
        self.order += 1;
        let e = &mut self.e[id];
        if self.p[i].crystal_core {
            e.apply_crystal_base();
        }
        e.mirror = false;
        e.order = self.order;
        e.residence = self.order;
        if e.extra().forcing_attack {
            e.extra_mut().forcing_attack = false;
        }
        e.killer = None;
        e.last_declaration_turn = 0;
        e.entered = self.turn;
        e.dormant = turns;
        if e.name() == "TTN_900t" {
            let count = self.p[i].extra().earthen;
            self.p[i].extra_mut().earthen += 1;
            if !e.silent {
                e.gain_stats(2 * count, 2 * count);
            }
        }
        if e.name() == "TTN_401" {
            self.p[i].extra_mut().automatons += 1;
            e.extra_mut().automaton_entry = Some((i, self.order));
        }
        if matches!(e.name(), "TOY_866" | "TSC_657" | "BT_850" | "TTN_840") {
            e.extra_mut().sleep_progress = 0;
        }
        if turns == 0 && self.p[i].extra().next_beasts > 0 && e.tribe("beast") {
            let n = std::mem::take(&mut self.p[i].extra_mut().next_beasts);
            e.gain_stats(n.into(), n.into());
        }
        e.temporary = false;
        self.p[i].board.insert(k.min(n), id);
        for reward in &mut self.p[i].trail_rewards {
            reward.left_deck(id);
        }
        let minion = e.f.kind == "minion";
        if e.name() == "TIME_619t" {
            e.flags |= self.p[i].boons;
            e.boons |= self.p[i].boons;
        }
        let summoned_rattle =
            minion && !e.silent && (e.f.printed_death || !e.extra().granted_rattles.is_empty());
        if summoned_rattle {
            self.p[i].rattle_summons += 1;
        }
        if minion
            && self.p[i]
                .extra()
                .protect_dragons
                .is_some_and(|due| self.p[i].turns_started <= due)
            && e.tribe("dragon")
        {
            e.flags |= TAUNT | SHIELD;
        }
        if minion && self.p[i].neptulon && e.tribe("elemental") {
            e.atk = 5;
            e.hp = 5;
            e.max = 5;
        }
        self.check_area_quests(i);
        self.note(
            i,
            training::SUMMON,
            self.effect_source,
            id,
            self.e[id].name(),
            k.min(n) as i64,
            false,
        );
        self.summoned(i, id, k.min(n))?;
        self.settle_supplies()?;
        self.wake_on_full_board(i);
        if self.e[id].recruit_body() {
            if self.p[i].shield_recruits {
                self.e[id].flags |= SHIELD;
            }
            if self.p[i].extra().steward_grants > 0 {
                let n = std::mem::take(&mut self.p[i].extra_mut().steward_grants);
                let bonus = 3 * n as i64;
                self.buff(id, bonus, bonus);
                self.e[id]
                    .extra_mut()
                    .granted_rattles
                    .push(Effect::Historical(history::wave::Ability::Steward(n)));
            }
        }
        self.refresh_team(i);
        if minion {
            if matches!(self.e[id].name(), "BAR_074" | "BAR_075" | "BAR_076") {
                self.p[i].extra_mut().watch_posts += 1;
            }
            self.p[i].dragons_summoned += i32::from(self.e[id].tribe("dragon"));
            self.p[i].totems_summoned += i32::from(self.e[id].tribe("totem"));
            self.p[i].beasts_summoned += i32::from(self.e[id].tribe("beast"));
            self.event(2, i, 0);
            let power = self.p[i].power;
            if self.e[power].name() == "JAIL_EVENT_101hp" && self.e[id].tribe("demon") {
                self.e[power].used = 0;
            }
            self.capture_flowers(i, id);
            if self.e[id].f.cry && self.e[id].dormant == 0 {
                for pos in 0..self.p[i].hand.len() {
                    let x = self.p[i].hand[pos];
                    if self.e[x].name() == "CFM_064" {
                        self.buff(x, 1, 1);
                    }
                }
            }
            if i != self.active {
                for (_, source, body) in self.listeners(1 - i, |w, _| w == Window::OpponentSummoned)
                {
                    self.reactions.push_back(Reaction::EnemyEntry(
                        i,
                        id,
                        self.e[id].residence,
                        source,
                        body,
                    ));
                }
            }
            for (_, x, body) in self.listeners(i, |w, x| {
                x != id
                    && matches!(
                        w,
                        Window::OtherSummoned | Window::PiranhaSummoned | Window::SummonBonus
                    )
            }) {
                let e = &self.e[x];
                let incoming = &self.e[id];
                match e.name() {
                    "DMF_237" | "DMF_520" | "OG_310" | "WON_310" | "TSC_922" | "TTN_078"
                    | "TTN_479" | "YOG_512" => {
                        if incoming.dormant == 0
                            && match e.name() {
                                "DMF_237" | "OG_310" | "WON_310" => incoming.hp == 1,
                                "DMF_520" => self.board_flags(i, id) & RUSH != 0,
                                "TSC_922" => incoming.f.cost == 1,
                                "TTN_078" => self.attack(i, id) > self.attack(i, x),
                                "TTN_479" => incoming.tribe("elemental"),
                                _ => incoming.tribe("undead"),
                            }
                        {
                            self.reactions.push_back(match body {
                                Effect::BuffSelf(a, h) => Reaction::BuffCaptured(
                                    i,
                                    id,
                                    incoming.residence,
                                    a.into(),
                                    h.into(),
                                ),
                                Effect::Grant(SHIELD) => {
                                    Reaction::ShieldCaptured(i, id, incoming.residence)
                                }
                                Effect::Grant(_) => Reaction::Effect(i, id, body),
                                _ => Reaction::Effect(i, x, body),
                            });
                        }
                    }
                    "ULD_262" if incoming.dormant == 0 => {
                        self.reactions.push_back(Reaction::SetSummonHealth(
                            i,
                            id,
                            incoming.residence,
                            e.hp,
                        ));
                    }
                    "EX1_084" if incoming.dormant == 0 && self.attack(i, id) <= 3 => {
                        self.reactions
                            .push_back(Reaction::Effect(i, id, Effect::Grant(CHARGE)));
                    }
                    "RLK_924" => {
                        if incoming.dormant == 0 && self.attack(i, id) < self.attack(i, x) {
                            self.reactions.push_back(Reaction::Effect(
                                i,
                                id,
                                Effect::Grant(SHIELD | RUSH),
                            ));
                        }
                    }
                    "TOY_511" => {
                        if self.pirate_copy != Some(id)
                            && incoming.tribe("pirate")
                            && incoming.dormant == 0
                        {
                            self.reactions.push_back(Reaction::PirateRaid(
                                i,
                                id,
                                incoming.residence,
                            ));
                        }
                    }
                    "UNG_900" => {
                        if incoming.dormant == 0 {
                            self.reactions.push_back(Reaction::TriggerRattle(
                                i,
                                id,
                                incoming.order,
                            ));
                        }
                    }
                    "TRL_901" | "OG_313" | "WON_009" => {
                        if incoming.dormant == 0 && incoming.tribe("beast") {
                            self.reactions.push_back(Reaction::BuffCaptured(
                                i,
                                id,
                                incoming.residence,
                                1,
                                1,
                            ));
                        }
                    }
                    "BAR_063" => {
                        if incoming.dormant == 0 && incoming.tribe("murloc") {
                            self.reactions.push_back(Reaction::BuffCaptured(
                                i,
                                id,
                                incoming.residence,
                                1,
                                0,
                            ));
                            self.reactions
                                .push_back(Reaction::Effect(i, id, Effect::Grant(RUSH)));
                        }
                    }
                    "TSC_638" if incoming.name() != "TSC_638" => continue,
                    "TOY_518" if !incoming.tribe("pirate") => continue,
                    "RLK_824" if !incoming.tribe("undead") => continue,
                    "WON_065" | "TOY_518" | "RLK_824" => {
                        if let Effect::BuffSelf(a, h) = body {
                            self.reactions.push_back(Reaction::BuffCaptured(
                                i,
                                id,
                                incoming.residence,
                                a.into(),
                                h.into(),
                            ));
                        }
                    }
                    _ => self.reactions.push_back(Reaction::Effect(i, x, body)),
                }
            }
            if self.e[id].tribe("pirate") {
                self.p[i].pirates_summoned += 1;
                self.observe(i, |w, x| x != id && w == Window::PirateSummoned);
            }
            if summoned_rattle {
                self.observe(i, |w, x| x != id && w == Window::RattleSummoned);
            }
            if self.e[id].name() == "CAP_400t2t" {
                for _ in 0..self.p[i].imp_rewards {
                    self.reactions.push_back(Reaction::BuffCaptured(
                        i,
                        id,
                        self.e[id].residence,
                        2,
                        2,
                    ));
                }
            }
            if self.e[id].dormant == 0 && self.e[id].tribe("beast") {
                self.observe(i, |w, x| x != id && w == Window::BeastSummoned);
            }
            if self.e[id].tribe("mech") {
                self.observe(i, |w, x| x != id && w == Window::MechSummoned);
            }
            if self.e[id].tribe("elemental") {
                self.observe(i, |w, _| w == Window::ElementalSummoned);
            }
            if self.e[id].tribe("murloc") {
                if self.e[id].dormant == 0 && self.e[id].hp > 0 {
                    self.quest_event(i, "TLC_426", 1);
                    for _ in 0..self.p[i].murloc_caves {
                        self.reactions.push_back(Reaction::BuffCaptured(
                            i,
                            id,
                            self.e[id].residence,
                            1,
                            1,
                        ));
                    }
                }
                self.observe(i, |w, x| x != id && w == Window::MurlocSummoned);
            }
            if self.e[id].tribe("demon") {
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if !e.silent
                        && e.hp > 0
                        && e.f.card.trigger == Some((Window::DemonSummoned, Effect::AbsorbDemon))
                    {
                        self.reactions.push_back(Reaction::BuffCaptured(
                            i,
                            x,
                            e.residence,
                            self.attack(i, id),
                            self.e[id].max,
                        ));
                    }
                }
            }
        }
        Ok(())
    }
    pub(super) fn buff(&mut self, id: Id, atk: impl Into<i64>, hp: impl Into<i64>) {
        let hp = hp.into();
        let atk = atk.into();
        if hp != 0 && self.e[id].f.kind == "hero" {
            let owner = self.side(id);
            self.note_hero_health_change(owner);
            if hp > 0 {
                self.fan_spirits(owner, hp);
            }
        }
        let e = &mut self.e[id];
        e.gain_stats(atk, hp);
        self.stat_gain(id, atk, hp);
    }
    pub(super) fn set_stats(&mut self, id: Id, atk: i64, hp: i64) {
        let e = &mut self.e[id];
        // This relation is layered above a fixed stat assignment.
        let hp = if e.name() == "CATA_493" {
            hp + e.aura_health
        } else {
            hp
        };
        let gains = (atk - e.atk, hp - e.max);
        e.atk = atk;
        e.max = hp;
        e.hp = hp;
        e.champion_gain(gains.0, gains.1);
        self.stat_gain(id, gains.0, gains.1);
    }
    pub(super) fn stat_gain(&mut self, id: Id, atk: i64, hp: i64) {
        if atk > 0 && self.e[id].name() == "VAC_920" && !self.e[id].silent {
            let side = self.side(id);
            if self.living(side, id) {
                self.reactions
                    .push_back(Reaction::Effect(side, id, history::responses::serve()));
            }
        }
        if (atk <= 0 && hp <= 0) || !self.e[id].shares_stat_gains() {
            return;
        }
        let i = self.side(id);
        if !self.p[i].board.contains(&id) {
            return;
        }
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "CATA_139" && !e.silent && e.hp > 0 && e.dormant == 0 {
                self.reactions.push_back(Reaction::BuffCaptured(
                    i,
                    x,
                    e.residence,
                    atk.max(0),
                    hp.max(0),
                ));
            }
        }
    }
    pub(super) fn damage(&mut self, id: Id, n: impl Into<i64>) {
        self.deal(id, n);
    }
    pub(super) fn replace_loss(&self, i: Seat) -> bool {
        self.active == i
            && self.p[i].board.iter().any(|&x| {
                let e = &self.e[x];
                e.name() == "CATA_155" && !e.silent && e.hp > 0 && e.dormant == 0
            })
    }
    pub(super) fn note_hero_health_change(&mut self, i: Seat) {
        self.p[i].hero_changed_turn = self.turn;
        if self.active == i {
            self.p[i].own_health_changes += 1;
        }
    }
    pub(super) fn lose_health(&mut self, i: Seat, n: i64) {
        let hero = self.p[i].hero;
        if self.replace_loss(i) {
            self.buff(hero, 0, n);
        } else {
            self.e[hero].hp -= n;
            if n != 0 {
                self.note_hero_health_change(i);
            }
        }
    }
    // Armor absorbs health loss but still counts as damage. A shield prevents it.
    pub(super) fn deal(&mut self, id: Id, n: impl Into<i64>) -> i64 {
        let n = n.into();
        let target = self.damage_recipient(id, n);
        self.deal_to(target, n)
    }
    pub(super) fn deal_to(&mut self, id: Id, n: i64) -> i64 {
        self.apply_damage_to(self.active, self.effect_source, id, n)
    }
    pub(super) fn remove_divine_shield(&mut self, j: Seat, id: Id) {
        self.e[id].shield_hits = 0;
        self.e[id].flags &= !SHIELD;
        if self.e[id].f.kind == "minion" {
            self.observe(j, |w, x| {
                w == Window::FriendlyShieldLost || (w == Window::OwnShieldLost && x == id)
            });
        }
    }
    fn apply_damage_to(&mut self, actor: Seat, source: Id, id: Id, n: i64) -> i64 {
        if n <= 0 || self.e[id].dormant > 0 {
            return 0;
        }
        let j = self.side(id);
        if id == self.p[1 - actor].hero
            && source != 0
            && self.e[source].extra().pacified_cry == Some(self.e[source].residence)
        {
            return 0;
        }
        if self.board_immune(j, id) {
            return 0;
        }
        let mut n = n;
        if id == self.p[j].hero {
            for &x in self.p.iter().flat_map(|p| &p.board) {
                let e = &self.e[x];
                if e.name() == "SW_446" && !e.silent && e.hp > 0 && e.dormant == 0 {
                    n += 1;
                }
            }
        }
        if id == self.p[j].hero
            && self.p[j].weapon != 0
            && self.e[self.p[j].weapon].name() == "ETC_078t"
        {
            n += 1;
        }
        if self.e[id].hallucinations > 0 {
            n *= 1i64 << self.e[id].hallucinations;
        }
        if self.e[id].f.kind == "minion" && (self.active != j || self.e[id].hp == self.e[id].max) {
            for &x in &self.p[1 - j].board {
                let e = &self.e[x];
                // Both combat hits see the same providers, including the
                // defender taking lethal damage in this exchange.
                if ((e.f.card.aura == Aura::DoubleUndamagedEnemy
                    && self.e[id].hp == self.e[id].max)
                    || (e.f.card.aura == Aura::Enchanter && self.active != j))
                    && !e.silent
                    && e.dormant == 0
                {
                    n *= 2;
                }
            }
        }
        let n = match self.e[id].name() {
            "YOP_035" if !self.e[id].silent => 1,
            "CATA_208" if !self.e[id].silent => n + 1,
            "TIME_060" if !self.e[id].silent => n * 2,
            _ => n,
        };
        if self.e[id].has(SHIELD) {
            self.e[id].shield_hits += 1;
            if self.e[id].shield_hits < 3 && self.aura_active(j, Aura::ExtraShieldHits) {
                return 0;
            }
            self.remove_divine_shield(j, id);
            return 0;
        }
        let weapon = self.p[j].weapon;
        let n = if self.p[j].hero == id && weapon != 0 && self.e[weapon].name() == "AV_146" {
            n / 2 + n % 2
        } else {
            n
        };
        if self.p[j].hero == id && weapon != 0 && self.e[weapon].name() == "CORE_BT_781" {
            self.spend_durability(j, weapon);
            return 0;
        }
        let n = if self.e[id].f.kind == "minion"
            && self.p[j].board.iter().any(|&x| {
                self.e[x].name() == "TTN_858" && !self.e[x].silent && self.e[x].dormant == 0
            }) {
            n.min(2)
        } else {
            n
        };
        let n = if (self.p[j].hero == id
            && (self.p[j].solid_alibi || self.aura_active(j, Aura::LimitHeroHit)))
            || (self.e[id].name() == "VAC_527" && !self.e[id].silent)
        {
            n.min(1)
        } else {
            n
        };
        if self.p[j].hero == id
            && j != self.active
            && self.e[id].hp > 0
            && n - i64::from(self.p[j].armor) >= self.e[id].hp
            && !self.replace_loss(j)
            && self.consume_secret(j, Secret::IceBlock)
        {
            self.e[id].immune_turn = self.turn;
            return 0;
        }
        let absorbed = if self.p[j].hero == id {
            n.min(self.p[j].armor.into()) as i32
        } else {
            0
        };
        if self.p[j].hero == id {
            if self.p[j].hero_hit_turn != self.turn {
                self.p[j].hero_damage = 0;
                self.p[j].hero_hits = 0;
            }
            self.p[j].hero_hit_turn = self.turn;
            self.p[j].hero_damage += n;
            self.p[j].hero_hits += 1;
            if self.active == j {
                let counters = self.p[j].extra_mut();
                counters.own_turn_hits += 1;
                counters.own_turn_damage += n;
            }
        }
        self.p[j].lose_armor(absorbed, self.turn);
        if self.p[j].hero == id {
            self.lose_health(j, n - i64::from(absorbed));
        } else {
            self.e[id].hp -= n;
        }
        self.note(actor, training::DAMAGE, source, id, "", n, false);
        self.event(6, j, n);
        if id == self.p[j].hero && n > 0 {
            if (0..2).any(|seat| self.aura_active(seat, Aura::HeroShieldAfterDamage)) {
                self.e[id].immune_turn = self.turn;
            }
            self.check_secrets(j, SecretEvent::HeroDamage(n));
        }
        if j == self.active {
            let p = &mut self.p[j];
            let entry = (id, self.e[id].order);
            if p.damaged_this_turn.len() < 4 && !p.damaged_this_turn.contains(&entry) {
                p.damaged_this_turn.push(entry);
            }
            if p.damaged_this_turn.len() == 4 {
                if let Some(t) = &mut self.single_turn {
                    if t.uncertain_tusk {
                        t.blocked = 7;
                    }
                }
                for &x in p.hand.iter().chain(&p.deck) {
                    if self.e[x].name() == "JAIL_421" {
                        self.reactions.push_back(Reaction::SummonStored(j, x));
                    }
                }
            }
        }
        if self.e[id].name() == "AV_143" && self.e[id].hp == 0 && j != self.active {
            self.e[id].extra_mut().honorable_death = true;
        }
        self.capture(j, id, Window::Damaged);
        if self.e[id].hp > 0
            && self.e[id]
                .f
                .card
                .trigger
                .is_some_and(|(w, _)| w == Window::SurvivedDamage)
        {
            self.capture(j, id, Window::SurvivedDamage);
        }
        if n == 1 && self.e[id].name() == "TID_713" && self.e[id].hp > 0 && !self.e[id].silent {
            self.destroy_by(id, id);
        }
        if self.e[id].f.card.mirror_to_hero && !self.e[id].silent {
            self.reactions.push_back(Reaction::MirrorDamage(j, id, n));
        }
        if self.e[id].name() == "RLK_212" && !self.e[id].silent && self.e[id].hp > 0 {
            self.reactions.push_back(Reaction::ReflectDamage(j, id, n));
        }
        if !self.e[id].silent && self.e[id].hp > 0 && !self.e[id].frenzy_used {
            let body = history::rally::frenzy(self.e[id].name(), n);
            if body != Effect::None {
                self.e[id].frenzy_used = true;
                self.reactions.push_back(Reaction::Effect(j, id, body));
            }
        }
        if self.e[id].f.kind == "minion" {
            if self.e[id].hp > 0
                && (self.aura_active(1 - j, Aura::Acidmaw)
                    || (n == 1
                        && (self.aura_active(j, Aura::FragileOnOne)
                            || self.aura_active(1 - j, Aura::FragileOnOne))))
            {
                self.reactions
                    .push_back(Reaction::DestroyPresent(j, id, self.e[id].residence));
            }
            for side in [self.active, 1 - self.active] {
                self.observe(side, |w, _| {
                    w == Window::MinionHit || (side == j && w == Window::FriendlyMinionHit)
                });
            }
            if self.e[id].hp > 0 {
                for &x in &self.p[j].board {
                    let source = &self.e[x];
                    if !source.silent && source.hp > 0 && source.dormant == 0 {
                        if let Some((Window::AllySurvived, body)) = source.f.card.trigger {
                            self.reactions.push_back(Reaction::Effect(j, id, body));
                        }
                    }
                }
            }
        } else if id == self.p[j].hero {
            let own_turn = self.active == j;
            self.observe(j, |w, _| {
                w == Window::OwnHeroHitEitherTurn || (own_turn && w == Window::OwnHeroHit)
            });
        }
        if self.e[id].name() == "CATA_586" && !self.e[id].silent && self.e[id].hp > 0 {
            self.reactions
                .push_back(Reaction::Effect(j, id, Effect::Summon("CATA_586")));
        }
        if self.e[id].fragile && !self.e[id].silent {
            self.e[id].hp = 0;
        }
        n
    }
    pub(super) fn lifesteal(&mut self, i: Seat, source: Id, amount: i64) {
        if amount > 0 && self.board_flags(i, source) & DRAIN != 0 {
            self.drain_group(i, source, [amount]);
        }
    }
    pub(super) fn drain_group(
        &mut self,
        i: Seat,
        source: Id,
        amounts: impl IntoIterator<Item = i64>,
    ) {
        let own = self.p[i].hero;
        if self.aura_active(i, Aura::DrainDamage) {
            for n in amounts {
                if n > 0 {
                    self.deal(self.p[1 - i].hero, n);
                }
            }
            return;
        }
        let both = self.e[source].name() == "BE_000";
        let enemy = self.p[1 - i].hero;
        let packets = amounts
            .into_iter()
            .filter(|&n| n > 0)
            .flat_map(|n| std::iter::once((own, n)).chain(both.then_some((enemy, n))));
        self.resolve_healing(i, source, Healing::Drain, packets);
    }
    pub(super) fn fire_immune(&self, id: Id) -> bool {
        self.e[id].name() == "FIR_959" && !self.e[id].silent
    }
    pub(super) fn deal_from(&mut self, i: Seat, source: Id, target: Id, n: impl Into<i64>) -> i64 {
        self.source_damage(i, source, target, n.into(), DamageKind::Ability)
    }

    // Combat takes a snapshot of both combatants' keywords before either hit.
    // Ability damage carries its own source through the normal packet path.
    pub(super) fn source_damage(
        &mut self,
        i: Seat,
        source: Id,
        target: Id,
        n: i64,
        kind: DamageKind,
    ) -> i64 {
        let target = self.damage_recipient(target, n);
        self.damage_to(i, source, target, n, kind)
    }
    fn damage_to(&mut self, i: Seat, source: Id, target: Id, n: i64, kind: DamageKind) -> i64 {
        let f = self.e[source].f;
        if f.kind == "spell" && f.school == "fire" && self.fire_immune(target) {
            return 0;
        }
        let mut amount = n;
        if f.name == "VAC_936" && !self.e[source].silent && self.e[target].f.kind == "minion" {
            amount = amount.saturating_mul(8);
        }
        if amount > 0 && matches!(f.kind, "hero_power" | "power") {
            amount += self.p[i].wildfire + self.p[i].extra().next_power_damage;
            for &x in &self.p[i].board {
                let e = &self.e[x];
                if let Aura::PowerDamage(n) = e.f.card.aura {
                    if !e.silent && e.dormant == 0 && e.hp > 0 {
                        amount += i64::from(n);
                    }
                }
            }
            amount *= i64::from(self.power_factor(i));
        }
        if amount > 0 && f.kind == "minion" {
            let mut doubles = 0;
            for &x in &self.p[i].board {
                let e = &self.e[x];
                if e.silent || e.hp <= 0 || e.dormant > 0 {
                    continue;
                }
                match e.f.card.aura {
                    Aura::ElementalDamage if self.e[source].tribe("elemental") => amount += 1,
                    Aura::BeastDamage if self.e[source].tribe("beast") => doubles += 1,
                    _ if e.name() == "CAP_104"
                        && i == self.active
                        && self.e[source].tribe("pirate") =>
                    {
                        amount += 1
                    }
                    _ => {}
                }
            }
            amount *= 1i64 << doubles;
        }
        if amount > 0
            && f.kind == "spell"
            && f.school == "nature"
            && self.p[i].board.contains(&target)
            && !self.e[target].silent
            && self.e[target].dormant == 0
        {
            match self.e[target].name() {
                "TIME_214" => {
                    self.buff(target, 2, 1);
                    return 0;
                }
                "TIME_217" => {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        target,
                        Effect::FromPool("cycle5"),
                    ));
                    return 0;
                }
                _ => {}
            }
        }
        if amount > 0 && f.kind == "spell" && self.e[target].f.kind == "minion" {
            for &x in self.p[0].board.iter().chain(&self.p[1].board) {
                // Providers stay active for all packets in a single damage batch,
                // including those already hit lethally before the death check.
                let e = &self.e[x];
                if e.f.card.aura == Aura::DoubleMinionSpellDamage && !e.silent && e.dormant == 0 {
                    amount *= 2;
                }
            }
        }
        // Spell-like damage from a minion uses its keywords too. Blocked
        // packets and hero damage cannot kill via Poisonous.
        let poison = kind != DamageKind::Combat
            && (matches!(f.kind, "minion" | "spell")
                || (f.kind == "weapon" && f.flags & POISON != 0))
            && self.e[target].f.kind == "minion"
            && self.board_flags(i, source) & POISON != 0;
        let was_alive = self.e[target].hp > 0;
        let stolen_attack = (f.name == "AV_313" && !self.e[source].silent)
            .then(|| self.attack(self.side(target), target));
        let dealt = self.apply_damage_to(i, source, target, amount);
        if dealt > 0 && matches!(f.kind, "hero_power" | "power") {
            self.p[i].extra_mut().power_damage += dealt;
            if self.e[target].f.kind == "minion" && self.e[target].hp <= 0 {
                for &x in &self.p[i].board {
                    if self.e[x].provides(Aura::PowerKill) {
                        self.reactions
                            .push_back(Reaction::Effect(i, x, Effect::Draw(1)));
                    }
                }
            }
        }
        if dealt >= 3 && f.kind == "minion" && i == self.active {
            self.check_secrets(1 - i, SecretEvent::EnemyHit(source, self.e[source].order));
        }
        self.damage_receipt(i, target, dealt, false);
        if dealt > 0
            && f.kind == "minion"
            && ((!self.e[source].silent
                && matches!(f.name, "TTN_077" | "AV_133" | "GVG_002" | "BAR_888t"))
                || self.e[source].extra().magnets.contains(&"TTN_077"))
        {
            self.freeze_target(target);
        }
        if dealt > 0 && f.card.aura == Aura::DamageArmor && !self.e[source].silent {
            self.reactions.push_back(Reaction::Effect(
                i,
                source,
                Effect::Armor(dealt.min(i32::MAX as i64) as i32),
            ));
        }
        if kind == DamageKind::Ability && dealt > 0 && f.kind == "minion" {
            // Ability damage reveals a minion without declaring an attack.
            if self.e[source].name() != "BT_713t" || self.e[source].silent {
                self.e[source].flags &= !STEALTH;
            }
        }
        // Check the actual damage result before Poisonous or destruction can alter it.
        if was_alive
            && dealt > 0
            && i == self.active
            && f.kind == "minion"
            && self.e[target].hp <= 0
            && !self.e[source].silent
        {
            if self.e[target].hp < 0 {
                self.capture(i, source, Window::Overkill);
            } else if self.side(target) != i {
                self.capture(i, source, Window::HonorableKill);
                for &x in &self.p[i].board {
                    if self.e[x].provides(Aura::Wyverns) {
                        self.reactions.push_back(Reaction::Effect(
                            i,
                            source,
                            Effect::Summon("AV_293t"),
                        ));
                    }
                }
                if let Some(a) = stolen_attack {
                    self.reactions.push_back(Reaction::BuffCaptured(
                        i,
                        source,
                        self.e[source].residence,
                        a,
                        0,
                    ));
                }
            }
        }
        if dealt > 0
            && f.name == "BT_731"
            && !self.e[source].silent
            && self.e[target].f.kind == "minion"
            && self.e[target].hp > 0
            && !poison
        {
            self.reactions
                .push_back(Reaction::Spore(target, self.e[target].residence));
        }
        if dealt > 0 && poison {
            self.e[target].hp = 0;
        }
        if was_alive && dealt > 0 && self.e[target].hp <= 0 {
            self.record_lethal(source, target);
        }
        if dealt > 0 && f.kind == "spell" {
            self.p[i].spell_damage_this_turn += dealt;
            // Track the first actual packet per listener, not per controller.
            // A minion summoned after an earlier spell can still trigger.
            for &x in &self.p[i].board {
                let e = &mut self.e[x];
                if let Some((Window::FirstSpellDamage, body)) = e.f.card.trigger {
                    if e.last_spell_hit != self.turn && !e.silent && e.dormant == 0 && e.hp > 0 {
                        e.last_spell_hit = self.turn;
                        self.reactions.push_back(Reaction::Effect(i, x, body));
                    }
                }
            }
        }
        dealt
    }
    pub(super) fn ability_damage(&mut self, i: Seat, source: Id, target: Id, n: impl Into<i64>) {
        let dealt = self.deal_from(i, source, target, n);
        self.lifesteal(i, source, dealt);
    }
    pub(super) fn check_full_health(&mut self, i: Seat) {
        let e = &self.e[self.p[i].hero];
        if e.hp == e.max && e.hp > 0 {
            for _ in 0..std::mem::take(&mut self.p[i].full_health_rewards) {
                self.reactions.push_back(Reaction::HeroDamage(1 - i, 15));
            }
        }
    }
    pub(super) fn heal(&mut self, i: Seat, id: Id, n: impl Into<i64>) {
        self.heal_group(i, [id], n, false);
    }
    pub(super) fn heal_spell(&mut self, i: Seat, id: Id, n: impl Into<i64>) {
        self.heal_group(i, [id], n, true);
    }
    pub(super) fn heal_group(
        &mut self,
        i: Seat,
        ids: impl IntoIterator<Item = Id>,
        n: impl Into<i64>,
        spell: bool,
    ) {
        let n = n.into();
        let flow = if spell {
            Healing::Spell
        } else {
            Healing::Effect
        };
        self.resolve_healing(i, self.effect_source, flow, ids.into_iter().map(|x| (x, n)));
    }
    // A single valid batch consumes every pending conversion for its source
    // controller. Full health is eligible. Empty and stale batches are not.
    pub(super) fn split_heal(&mut self, i: Seat, source: Id, target: Id) {
        self.resolve_healing(i, source, Healing::SplitSpell, [(target, 1)]);
    }
    pub(super) fn heal_from(&mut self, i: Seat, source: Id, target: Id, amount: i64) {
        self.resolve_healing(i, source, Healing::Effect, [(target, amount)]);
    }
    pub(super) fn heal_all_to_max(&mut self, i: Seat, id: Id) {
        let packets: Vec<_> = [self.characters(0), self.characters(1)]
            .concat()
            .into_iter()
            .map(|x| (x, self.e[x].max))
            .collect();
        self.resolve_healing(i, id, Healing::Spell, packets);
    }
    pub(super) fn converts_healing(&self, i: Seat) -> bool {
        self.p[i].convert_heal.is_some()
            || self.p[i].extra().invert_turn == Some(self.turn)
            || self.aura_active(i, Aura::InvertHealing)
    }
    pub(super) fn prevents_healing(&self, j: Seat, id: Id) -> bool {
        (id == self.p[j].hero && self.p[j].hero_healing_blocked)
            || self.aura_active(1 - j, Aura::PreventHealing)
    }
    fn resolve_healing(
        &mut self,
        i: Seat,
        source: Id,
        flow: Healing,
        packets: impl IntoIterator<Item = (Id, i64)>,
    ) -> i32 {
        let mut over = 0;
        let spell = matches!(flow, Healing::Spell | Healing::SplitSpell)
            || (matches!(flow, Healing::Drain) && self.e[source].f.kind == "spell");
        let convert = self.converts_healing(i);
        let bonus = if convert && matches!(flow, Healing::Spell) {
            i64::from(self.spell_base(i, source, 0))
        } else {
            0
        };
        let multiplier = if spell {
            i64::from(self.spell_factor(i))
        } else if !convert && matches!(self.e[source].f.kind, "hero_power" | "power") {
            i64::from(self.power_factor(i))
        } else {
            1
        };
        let healing_factor = 1i64
            << self.p[i]
                .board
                .iter()
                .filter(|&&x| self.e[x].provides(Aura::DoubleHealing))
                .count();
        for (x, n) in packets {
            if self.e[x].hp <= 0
                || self.e[x].dormant != 0
                || !self.p.iter().any(|p| p.hero == x || p.board.contains(&x))
            {
                continue;
            }
            if convert {
                self.p[i].convert_heal = None;
                let damage = (n + bonus) * multiplier;
                if source == 0 {
                    let x = self.damage_recipient(x, damage);
                    let dealt = self.deal_to(x, damage);
                    self.damage_receipt(i, x, dealt, false);
                } else {
                    self.source_damage(i, source, x, damage, DamageKind::Effect);
                }
            } else {
                let j = self.side(x);
                if !self.prevents_healing(j, x) {
                    let amount = (n + i64::from(self.p[i].healing)) * multiplier * healing_factor;
                    over += i32::from(self.restore_health(i, j, x, amount));
                }
            }
        }
        over
    }
    pub(super) fn heal_others_count(&mut self, i: Seat, id: Id, n: i64) -> i32 {
        let v = self.minions(i);
        self.resolve_healing(
            i,
            id,
            Healing::Effect,
            v.into_iter().filter(|&x| x != id).map(|x| (x, n)),
        )
    }
    fn restore_health(&mut self, i: Seat, j: Seat, id: Id, n: i64) -> bool {
        let missing = self.e[id].max - self.e[id].hp;
        let excess = (n - missing).max(0);
        let attempted = n;
        let n = n.min(missing);
        if n > 0 {
            self.p[i].healed_turn = self.turn;
            self.p[i].restored_health += n;
            self.count_sleepers(i, "DAL_357", n.min(5) as i32, 5);
            self.p[i].healing_this_turn += n;
            self.e[id].hp += n;
            self.note(i, training::HEAL, self.effect_source, id, "", n, false);
            self.event(15, j, n);
            if self.p[j].hero == id {
                self.p[j].hero_healed_turn = self.turn;
                self.fan_spirits(j, n);
                self.note_hero_health_change(j);
                self.check_full_health(j);
            }
            let big_hero_heal = i == j && id == self.p[i].hero && n >= 3;
            self.observe(i, |w, _| {
                w == Window::OwnHeal || (big_hero_heal && w == Window::BigHeroHeal)
            });
            let minion = self.e[id].f.kind == "minion";
            for side in [self.active, 1 - self.active] {
                self.observe(side, |w, _| {
                    w == Window::CharacterHealed
                        || (minion && w == Window::MinionHealed)
                        || (minion && side == j && w == Window::AllyMinionHealed)
                });
            }
            if j != i {
                let mut attackers: Vec<_> = self
                    .minions(i)
                    .into_iter()
                    .filter(|&x| {
                        let e = &self.e[x];
                        e.f.card.attack_healed_enemy && e.hp > 0 && !e.silent
                    })
                    .collect();
                attackers.sort_by_key(|&x| self.e[x].order);
                for x in attackers {
                    self.reactions
                        .push_back(Reaction::FollowAttack(i, x, id, self.e[id].order));
                }
            }
        }
        if attempted > 0 {
            self.healing_rewards(i, j, id, n, excess);
        }
        if excess > 0 {
            self.capture(j, id, Window::Overheal);
        }
        excess > 0
    }
    pub(super) fn spell(&self, i: Seat, n: i32) -> i32 {
        self.spell_base(i, self.effect_source, n) * self.spell_factor(i)
    }
    pub(super) fn board_spell_damage(&self, i: Seat) -> i32 {
        self.school_spell_damage(i, "-")
    }
    fn school_spell_damage(&self, i: Seat, school: Name) -> i32 {
        let shared = self.p[1 - i]
            .board
            .iter()
            .filter(|&&x| {
                let e = &self.e[x];
                e.name() == "LOE_051" && !e.silent && e.dormant == 0
            })
            .count() as i32;
        2 * shared
            + self.p[i]
                .board
                .iter()
                .filter(|&&id| {
                    let e = &self.e[id];
                    e.dormant == 0 && !e.silent
                })
                .map(|&id| {
                    let e = &self.e[id];
                    let school_bonus = match school {
                        "nature" if e.provides(Aura::NatureSpellDamage) => 3,
                        "fire" => {
                            e.extra().fire_spell_damage
                                + 2 * i32::from(e.provides(Aura::FireAndNature))
                        }
                        _ => 0,
                    };
                    school_bonus
                        + if e.name() == "TRL_312" && e.hp < e.max {
                            e.f.spell + e.spell_bonus + 2
                        } else if e.name() == "TTN_071" {
                            e.f.spell + e.spell_bonus + self.p[i].cast_schools.count_ones() as i32
                        } else if e.hp >= e.max && e.f.has_rule("END_022") {
                            e.f.spell + e.spell_bonus - book().faces["END_022"].spell
                        } else {
                            e.f.spell + e.spell_bonus
                        }
                })
                .sum::<i32>()
    }
    pub(super) fn spell_base(&self, i: Seat, source: Id, n: i32) -> i32 {
        let source = &self.e[source];
        let bonus = self.school_spell_damage(i, source.f.school)
            + self.p[i]
                .extra()
                .thoridal
                .filter(|&(turn, _)| turn == self.turn)
                .map_or(0, |(_, n)| n);
        let local = if source.f.kind == "spell" {
            source.spell_bonus + source.moonlight + source.cast_bonus
        } else {
            0
        };
        let doubles = self.p[i]
            .board
            .iter()
            .filter(|&&x| self.e[x].provides(Aura::DoubleSpellBonus))
            .count();
        n + ((bonus + local) << doubles)
    }
    fn record_deathrattles(&mut self, i: Seat, id: Id) {
        let captured = &mut self.p[i].deathrattles_this_turn;
        let start = captured.len();
        self.e[id].capture_rattles(id, captured);
        if captured.len() == start {
            return;
        }
        for &x in &self.p[i].board {
            let receiver = &mut self.e[x];
            if receiver.f.card.inherits_deaths
                && receiver.hp > 0
                && !receiver.silent
                && receiver.dormant == 0
            {
                receiver
                    .extra_mut()
                    .granted_rattles
                    .extend_from_slice(&captured[start..]);
            }
        }
    }

    pub(super) fn copy_adjacent_rattles(&mut self, i: Seat, id: Id) {
        let Some(k) = self.p[i].board.iter().position(|&x| x == id) else {
            return;
        };
        if self.e[id].hp <= 0 || self.e[id].dormant != 0 {
            return;
        }
        let mut captured = Vec::new();
        for x in self.neighbors(i, k) {
            if x == 0 {
                continue;
            }
            let donor = &self.e[x];
            if donor.f.kind == "minion" && donor.hp > 0 && donor.dormant == 0 {
                donor.capture_rattles(x, &mut captured);
            }
        }
        if !captured.is_empty() {
            self.e[id].extra_mut().granted_rattles.extend(captured);
        }
    }

    pub(super) fn deaths(&mut self) -> Checked {
        self.refresh_team(0);
        self.refresh_team(1);
        if self.defer_deaths > 0 {
            return self.flush();
        }
        let mut dead = vec![];
        for i in 0..2 {
            for (k, &id) in self.p[i].board.iter().enumerate() {
                let e = &self.e[id];
                if e.f.kind == "minion" && e.hp <= 0 {
                    let adjacent = if matches!(
                        e.f.card.trigger,
                        Some((Window::Death, Effect::Neighbors | Effect::RushNeighbors))
                    ) || e
                        .extra()
                        .granted_rattles
                        .iter()
                        .any(|v| matches!(v, Effect::Neighbors | Effect::RushNeighbors))
                    {
                        self.neighbors(i, k)
                    } else {
                        [0, 0]
                    };
                    dead.push((i != self.active, e.order, i, k, id, adjacent))
                }
            }
        }
        dead.sort_unstable();
        self.turn_deaths += dead.len() as i32;
        if !dead.is_empty() {
            for i in 0..2 {
                self.count_sleepers(i, "TOY_866", dead.len() as i32, 7);
                for &x in &self.p[i].hand {
                    if self.e[x].name() == "LOOT_149" {
                        self.e[x].discount += dead.len() as i32;
                    }
                }
            }
        }
        // Capture each victim's attack before any member of this death batch leaves.
        if !dead.is_empty() {
            for side in [self.active, 1 - self.active] {
                for &x in &self.p[side].board {
                    if self.e[x].provides(Aura::GainDeathAttack) {
                        for &(_, _, owner, _, victim, _) in &dead {
                            let n = self.attack(owner, victim);
                            if n > 0 {
                                self.reactions.push_back(Reaction::BuffCaptured(
                                    side,
                                    x,
                                    self.e[x].residence,
                                    n,
                                    0,
                                ));
                            }
                        }
                    }
                }
            }
        }
        // Only Sinfueled Golem needs an attack snapshot. Take it before any
        // minion in the simultaneous death batch leaves the board.
        let mut attacks = [0; 14];
        if !dead.is_empty() {
            for i in 0..2 {
                let p = &self.p[i];
                if p.hand.iter().any(|&x| self.e[x].name() == "REV_843")
                    || (self.aura_active(i, Aura::InfuseDeck)
                        && p.deck.iter().any(|&x| self.e[x].name() == "REV_843"))
                {
                    for &(_, _, side, k, x, _) in &dead {
                        if side == i {
                            attacks[7 * i + k] = self.attack(i, x);
                        }
                    }
                }
            }
        }
        // Capture before any aura provider leaves the board in this batch,
        // including a copied deathrattle on a different carrier.
        for &(_, _, i, _, id, _) in &dead {
            let e = &self.e[id];
            let needs_attack = |body: &Effect| {
                matches!(
                    body,
                    Effect::Beetles
                        | Effect::DrawAttack
                        | Effect::DrawIfTwoAttack
                        | Effect::SplitAttack
                        | Effect::GiveAttack
                        | Effect::DragonBreath
                        | Effect::Historical(
                            history::wave::Ability::AttackWave
                                | history::wave::Ability::Bovine
                                | history::wave::Ability::Hydra
                                | history::wave::Ability::Remains(
                                    history::remains::Reward::Rats
                                        | history::remains::Reward::Chimaera
                                )
                                | history::wave::Ability::PullSmaller
                        )
                        | Effect::RefreshAttack
                        | Effect::AttackAsArmor
                        | Effect::Silo
                        | Effect::Spire
                        | Effect::ReturnVillain
                        | Effect::BeastByAttack
                )
            };
            if [e.f.card.trigger, e.f.second_trigger()]
                .into_iter()
                .flatten()
                .any(|(w, body)| w == Window::Death && needs_attack(&body))
                || e.extra().granted_rattles.iter().any(needs_attack)
            {
                self.e[id].atk = self.attack(i, id);
            }
        }
        let mut rebirths = Vec::new();
        for &(_, order, i, k, id, _) in &dead {
            let fallen_attack = attacks[7 * i + k];
            self.note(
                i,
                training::DEATH,
                0,
                id,
                self.e[id].name(),
                k as i64,
                false,
            );
            self.p[i].board.retain(|&x| x != id);
            self.p[i].bury_destroyed(id);
            let death = self.p[i].deaths.len();
            self.p[i].deaths.push(self.e[id].f);
            if self.e[id].name() == "EDR_454t" {
                for &effect in &self.e[id].extra().granted_rattles {
                    if let Effect::HatchStored(index) = effect {
                        self.p[i].extra_mut().egg_deaths.push((death, index));
                    }
                }
            }
            if let Some((source, entry)) = self.e[id].killer {
                if self.e[source].residence == entry
                    && !self.e[source].silent
                    && self.e[source].extra().hunt == Some((self.active, self.turn))
                {
                    self.e[source].extra_mut().hunt = None;
                    self.reactions.push_back(Reaction::Effect(
                        self.active,
                        source,
                        history::awakening::hunt(),
                    ));
                }
                if self.e[source].f.kind == "spell" && self.e[source].residence == entry {
                    let c = self.e[id].name();
                    self.e[source].extra_mut().spell_kills.push(c);
                }
            }
            let name = self.e[id].name();
            if self.e[id].tribe("dragon") {
                self.p[i].dragon_deaths.push(self.e[id].name());
            }
            if self.e[id].has(REBORN) {
                rebirths.push(Reaction::Reborn(i, id, k, self.p[i].deaths.len() - 1));
            }
            self.p[i].friendly_death_turn = self.turn;
            self.advance_rats(i);
            self.record_deathrattles(i, id);
            if name == "BT_850t" {
                for owner in 0..2 {
                    self.count_sleepers(owner, "BT_850", 1, 3);
                }
            }
            let beast = self.e[id].tribe("beast");
            if beast {
                self.count_sleepers(i, "GVG_035", 1, 2);
                self.count_sleepers(i, "WON_011", 1, 2);
            }
            let undead = self.e[id].tribe("undead");
            let murloc = self.e[id].tribe("murloc");
            let mech = self.e[id].tribe("mech");
            self.p[i].undead_since_end |= undead;
            for (_, listener, body) in self.listeners(i, |w, x| {
                x != id
                    && (matches!(w, Window::FriendlyDeath | Window::AnyMinionDeath)
                        || (murloc && w == Window::FriendlyMurlocDeath)
                        || (mech && w == Window::FriendlyMechDeath)
                        || (beast && w == Window::FriendlyBeastDeath)
                        || (undead && w == Window::FriendlyUndeadDeath))
            }) {
                let body = if let Effect::SummonTier(delta, count) = body {
                    // Friendly-death listeners use the victim's printed cost.
                    Effect::SummonTier(self.e[id].f.cost.saturating_add(delta), count)
                } else if body == Effect::FeedOnDeath {
                    Effect::BuffSelf(self.e[id].f.atk as i32, self.e[id].f.hp as i32)
                } else if body == Effect::ReviveWithoutTaunt {
                    // Plaguemaw listens to the dying minion, unlike the
                    // printed-face check for the later resurrection spell.
                    if !self.e[id].has(TAUNT) {
                        continue;
                    }
                    Effect::SummonWithoutTaunt(self.e[id].name())
                } else if body == Effect::RememberFallen {
                    Effect::GainSmallCopy(self.e[id].name())
                } else if body == Effect::ShuffleDeadForOne {
                    Effect::ShuffleOneCostCopy(self.e[id].name())
                } else {
                    body
                };
                self.reactions
                    .push_back(Reaction::Effect(i, listener, body));
            }
            if self.e[id].f.grants_corpse {
                self.gain_corpse(i);
            }
            self.event(7, i, 0);
            for owner in 0..2 {
                let n = self.p[owner].extra().death_refresh;
                if n > 0 {
                    self.reactions
                        .push_back(Reaction::Effect(owner, id, Effect::RefreshMana(n)));
                }
            }
            if self.p[i].dusk && self.e[id].name() == "TLC_513t2" {
                self.reactions
                    .push_back(Reaction::ReturnNinja(i, id, self.e[id].residence));
            }
            let demon = self.e[id].tribe("demon");
            for &x in &self.p[i].hand {
                if demon && self.e[x].name() == "DAL_561" {
                    self.e[x].discount += 1;
                }
                let e = &mut self.e[x];
                if matches!(e.name(), "GVG_063" | "SCH_618") && !e.silent {
                    e.atk += 1;
                    if e.name() == "SCH_618" {
                        e.max += 1;
                        e.hp += 1;
                    }
                }
                if e.name() == "BT_481" {
                    e.progress = (e.progress + 1).min(10);
                }
                e.infuse(beast, fallen_attack);
            }
            if self.aura_active(i, Aura::InfuseDeck) {
                for &x in &self.p[i].deck {
                    self.e[x].infuse(beast, fallen_attack);
                }
            }
            if i != self.active {
                self.check_secrets(i, SecretEvent::FriendlyDeath(id, self.e[id].name(), k));
                if self.e[id].entered + 1 == self.turn
                    && self.p[i].played_entries.contains(&(id, order))
                {
                    self.check_secrets(i, SecretEvent::Death(self.e[id].name(), k));
                }
            }
            for seat in [self.active, 1 - self.active] {
                for &x in &self.p[seat].board {
                    let e = &self.e[x];
                    if e.name() == "REV_916" && !e.silent && e.hp > 0 && e.dormant == 0 {
                        self.reactions.push_back(Reaction::Painting(
                            seat,
                            x,
                            e.residence,
                            self.e[id].name(),
                        ));
                    }
                }
            }
            let own_turn = self.active != i;
            self.observe(1 - i, |w, _| {
                matches!(w, Window::EnemyDiedEitherTurn | Window::AnyMinionDeath)
                    || (own_turn && w == Window::EnemyDied)
            });
        }
        for &(_, _, i, k, id, _) in &dead {
            self.contribute(i, id, k)?;
        }
        // The entire lethal batch grants corpses before hero recovery.
        self.resolve_hero_deaths();
        // Reactions captured above precede all deathrattles and reborn copies.
        for &(_, _, i, k, id, adjacent) in &dead {
            if !self.e[id].silent {
                self.reactions
                    .push_back(Reaction::Death(i, id, k, adjacent, self.order));
            }
        }
        self.reactions.extend(rebirths);
        self.flush()
    }

    pub(super) fn rattles_blocked(&self) -> bool {
        (0..2).any(|i| self.aura_active(i, Aura::StopRattles))
    }
    pub(super) fn death_effects(
        &mut self,
        i: Seat,
        id: Id,
        k: usize,
        adjacent: [Id; 2],
        captured_order: i32,
    ) -> Checked {
        if self.rattles_blocked() {
            return Ok(());
        }
        // Accept each ability once and finish its repetitions before proceeding
        // to the next grant. The death batch has already removed dead providers.
        let card = self.e[id].f.card;
        let count = 1 + usize::from(self.repeats(i, Aura::RepeatMinionDeath));
        if matches!(
            card.trigger,
            Some((Window::Death, _)) | Some((Window::End, Effect::ConsumeDeckMinion))
        ) {
            for _ in 0..count {
                if card.before != Effect::None {
                    self.reactions.push_back(Reaction::GrantedDeath(
                        i,
                        id,
                        k,
                        adjacent,
                        captured_order,
                        card.before,
                    ));
                }
                self.reactions
                    .push_back(Reaction::DeathBody(i, id, k, adjacent, captured_order));
            }
        }
        let granted_count = if self.e[id].name() == "RLK_912" && !self.e[id].silent {
            2
        } else {
            count
        };
        let extra = self.e[id]
            .f
            .second_trigger()
            .and_then(|(w, b)| (w == Window::Death).then_some(b));
        // Read a fixed snapshot before this activation grants any more
        // deathrattles. Never combine runs across a different effect.
        for effect in extra
            .into_iter()
            .chain(self.e[id].extra().granted_rattles.iter().copied())
        {
            if let Effect::Pass(kind, n) = effect {
                let repeats = n.checked_mul(granted_count).ok_or(4)?;
                if let Some(Reaction::Pass(owner, source, prev, count)) = self.reactions.back_mut()
                {
                    if (*owner, *source, *prev) == (i, id, kind) {
                        *count = count.checked_add(repeats).ok_or(4)?;
                        continue;
                    }
                }
                self.reactions
                    .push_back(Reaction::Pass(i, id, kind, repeats));
            } else {
                for _ in 0..granted_count {
                    self.reactions.push_back(Reaction::GrantedDeath(
                        i,
                        id,
                        k,
                        adjacent,
                        captured_order,
                        effect,
                    ));
                }
            }
        }
        // One activation can repeat, but a later death cannot return the same weapon twice.
        if self.e[id]
            .extra()
            .granted_rattles
            .iter()
            .any(|e| matches!(e, Effect::RestoreWeapon(_)))
        {
            self.e[id]
                .extra_mut()
                .granted_rattles
                .retain(|effect| !matches!(effect, Effect::RestoreWeapon(_)));
        }
        Ok(())
    }

    pub(super) fn equipment_rattles(&mut self, i: Seat, id: Id) {
        if self.rattles_blocked() {
            return;
        }
        let count = 1 + usize::from(self.repeats(i, Aura::RepeatAllDeath));
        let e = &self.e[id];
        let printed =
            e.f.card
                .trigger
                .and_then(|(w, b)| (w == Window::Death && !e.silent).then_some(b));
        for effect in printed
            .into_iter()
            .chain(e.extra().granted_rattles.iter().copied())
        {
            for _ in 0..count {
                self.reactions.push_back(Reaction::Effect(i, id, effect));
            }
        }
    }

    pub(super) fn printed_death(
        &mut self,
        i: Seat,
        id: Id,
        k: usize,
        adjacent: [Id; 2],
        captured_order: i32,
    ) -> Checked {
        let card = self.e[id].f.card;

        if self.e[id].f.card.trigger == Some((Window::Death, Effect::DamageGrowth)) {
            // The death batch fixes recipients before any earlier rattle summons.
            let amount = 1 + self.e[id].attacks_completed;
            for t in self.characters(1 - i) {
                if self.e[t].order <= captured_order {
                    self.ability_damage(i, id, t, amount);
                }
            }
        } else if self.e[id].f.card.trigger == Some((Window::Death, Effect::Neighbors)) {
            self.buff_neighbors(i, adjacent);
        } else if card.trigger == Some((Window::Death, Effect::RushNeighbors)) {
            self.rush_neighbors(i, adjacent);
        } else if let Some((Window::Death, body)) = card.trigger {
            self.perform(i, id, body, k)?;
        }
        if self.e[id].f.card.trigger == Some((Window::End, Effect::ConsumeDeckMinion)) {
            for name in self.e[id].extra().returns.clone() {
                self.gain(i, name)?;
            }
        }
        Ok(())
    }

    pub(super) fn reborn(&mut self, i: Seat, id: Id, k: usize, death: usize) -> Checked {
        let child = self.spawn(i, self.e[id].name(), k)?;
        if child != 0 {
            if self.e[id].reborn_full {
                let (original, spawned) = self.e.split_at_mut(child);
                let e = &original[id];
                let fresh = &mut spawned[0];
                fresh.atk = e.atk;
                fresh.hp = e.max;
                fresh.max = e.max;
                fresh.flags |= e.flags;
                if !e.extra().granted_rattles.is_empty()
                    || !fresh.extra().granted_rattles.is_empty()
                {
                    fresh
                        .extra_mut()
                        .granted_rattles
                        .clone_from(&e.extra().granted_rattles);
                }
            } else {
                self.e[child].hp = 1;
            }
            self.e[child].reborn_full = false;
            self.p[i].reborn_deaths.push(death);
            self.e[child].flags &= !REBORN;
            for &x in &self.p[i].board {
                if x != child && self.e[x].provides(Aura::CopyReborn) {
                    self.reactions
                        .push_back(Reaction::CopyPlayed(i, child, self.e[child].order));
                }
            }
            self.event(8, i, 0)
        }

        Ok(())
    }
    pub(super) fn fight(&mut self, i: Seat, id: Id, t: Id) -> Checked {
        self.e[id].attacks += 1;
        self.combat(i, id, t)
    }
    pub(super) fn combat(&mut self, i: Seat, id: Id, t: Id) -> Checked {
        self.begin_attack(i, id, t, false)
    }
    pub(super) fn begin_attack(&mut self, i: Seat, id: Id, t: Id, excess: bool) -> Checked {
        // Forced attacks count for cost modifiers without spending an attack charge.
        self.p[i].attacks += 1;
        self.e[id].last_declaration_turn = self.turn;
        if id == self.p[i].hero {
            self.p[i].hero_attack_turn = self.turn;
            let w = self.p[i].weapon;
            if w != 0 && self.e[w].name() == "CS2_097" {
                self.heal_from(i, w, id, 3);
            }
        }
        self.reveal_attacker(i, id);
        if self.e[id].name() == "YOD_006" && !self.e[id].silent {
            self.perform(i, id, Effect::TemporaryMana, usize::MAX)?;
        }
        if self.e[id].f.kind == "minion" {
            let mut sources = self.minions(i);
            sources.sort_by_key(|&x| self.e[x].order);
            for x in sources {
                let e = &self.e[x];
                if x != id
                    && e.name() == "VAC_938"
                    && !e.silent
                    && e.hp > 0
                    && self.e[id].tribe("pirate")
                {
                    self.buff(id, 1, 1);
                    continue;
                }
                if x != id && e.f.card.share_health && !e.silent && e.hp > 0 {
                    let hp = e.hp;
                    self.e[id].max = hp;
                    self.e[id].hp = hp;
                }
            }
        }
        // Only the declaration has to meet Taunt and Rush restrictions.
        let t = if self.random_targets() {
            let mut targets = self.characters(1 - i);
            targets.retain(|&x| self.e[x].hp > 0);
            self.random_target(targets)?
        } else {
            t
        };
        self.note(i, training::ATTACK, id, t, self.e[id].name(), 0, false);
        if self.e[t].name() == "TTN_711" && !self.e[t].silent {
            self.reactions
                .push_back(Reaction::DrawMore(self.side(t), 1));
        }
        if self.e[id].name() == "WW_419" && !self.e[id].silent && self.rng.below(2) == 1 {
            self.e[self.p[i].hero].turn_bonus += 3;
            return Ok(());
        }
        let t = self.attack_redirect(i, id, t)?;
        if self.e[id].name() == "TTN_330"
            && !self.e[id].silent
            && self.e[t].f.kind == "minion"
            && self.living(self.side(t), t)
        {
            let owner = self.side(t);
            self.return_minion(owner, t, i, 0)?;
            if self.p[i].hand.contains(&t) {
                self.e[id].extra_mut().stolen_minions.push(t);
            }
            return self.flush();
        }
        if id == self.p[i].hero
            && self.p[i].weapon != 0
            && matches!(self.e[self.p[i].weapon].name(), "ONY_005ta3" | "VAC_464t4")
            && self.e[t].f.kind == "minion"
        {
            self.dispel_treasure(t);
        }
        if self.side(t) != i {
            self.check_secrets(1 - i, SecretEvent::Attack(id, t));
        }
        if !self.e[id].silent {
            match self.e[id].name() {
                "AT_031" if self.e[t].f.kind == "hero" => {
                    self.gain(i, "GAME_005")?;
                }
                "SCH_276" if self.e[t].f.kind == "minion" => self.dispel_treasure(t),
                "TTN_727" => self.send_whelps(i, t)?,
                _ => {}
            }
        }
        if self.e[id].name() == "SCH_135"
            && !self.e[id].silent
            && self.e[t].f.kind == "minion"
            && self.e[t].hp > 0
        {
            self.mask_stats(t, 3, 3);
        }
        if self.e[id].f.card.declaration_damage > 0 && !self.e[id].silent {
            let n = self.e[id].f.card.declaration_damage;
            self.ability_damage(i, id, t, n);
            self.deaths()?;
        }
        if id == self.p[i].hero {
            self.observe(i, |w, _| w == Window::HeroDeclared);
            if self.e[t].f.kind == "minion"
                && self.e[t].hp > 0
                && self.p[i]
                    .board
                    .iter()
                    .any(|&x| self.e[x].provides(Aura::PiercingSight))
            {
                self.set_stats(t, self.e[t].atk, 1 + self.e[t].aura_health);
            }
        }
        self.capture(i, id, Window::Declared);
        self.capture_magnets(i, id, Window::Declared);
        self.reactions.push_back(Reaction::Strike(i, id, t, excess));
        self.flush()
    }

    pub(super) fn apply_freeze(&mut self, t: Id) {
        if !self.e[t].freeze
            && (self.e[t].f.kind != "minion"
                || !self.aura_active(self.side(t), Aura::FreezeProtection))
        {
            self.e[t].freeze = true;
            self.frozen_prey(t);
        }
    }
    pub(super) fn freeze_target(&mut self, t: Id) {
        if self.e[t].freeze
            || (self.e[t].f.kind == "minion"
                && self.aura_active(self.side(t), Aura::FreezeProtection))
        {
            return;
        }
        let i = self.side(t);
        let misses_next = i == self.active
            && !self
                .legal(i)
                .iter()
                .any(|a| matches!(a[0], 4 | 8) && self.at(a[1]) == t);
        self.e[t].freeze = true;
        self.e[t].freeze_through = self.turn + if misses_next { 2 } else { 0 };
        self.frozen_prey(t);
    }

    fn combat_damage(&mut self, source: Id, target: Id, n: i64) -> Checked<i64> {
        if self.e[source].name() == "JAIL_443"
            && !self.e[source].silent
            && self.e[target].f.kind == "hero"
        {
            let j = self.side(target);
            let room = 99usize.saturating_sub(self.p[j].deck.len());
            for _ in 0..room.min(n.max(0) as usize) {
                let x = self.alloc("JAIL_443t")?;
                let k = self.rng.below(self.p[j].deck.len() + 1);
                self.p[j].deck.insert(k, x);
            }
            return Ok(0);
        }
        let dealt = self.damage_to(self.side(source), source, target, n, DamageKind::Combat);
        if dealt > 0
            && self.e[target].hp == 0
            && self.e[target].f.kind == "minion"
            && matches!(self.e[source].name(), "ONY_003" | "AV_124")
            && !self.e[source].silent
            && self.side(source) == self.active
        {
            self.reactions.push_back(Reaction::Effect(
                self.active,
                source,
                if self.e[source].name() == "AV_124" {
                    Effect::Summon("AV_211t")
                } else {
                    Effect::Draw(1)
                },
            ));
        }
        if dealt > 0
            && self.e[target].hp <= 0
            && self.e[source].name() == "WON_143"
            && !self.e[source].silent
            && self.side(source) == self.active
        {
            self.reactions.push_back(Reaction::Effect(
                self.active,
                source,
                Effect::FromPool("amalgam_one"),
            ));
        }
        if dealt > 0
            && matches!(
                self.e[source].name(),
                "ICC_088"
                    | "CS2_033"
                    | "ICC_833t"
                    | "BAR_888t"
                    | "AV_257t"
                    | "AV_282t"
                    | "AV_282t3"
                    | "AV_282t5"
                    | "YOD_029t"
                    | "NX2_037t"
                    | "NX2_037t2"
            )
            && !self.e[source].silent
        {
            self.freeze_target(target);
        }
        Ok(dealt)
    }

    pub(super) fn strike(&mut self, i: Seat, id: Id, t: Id, excess: bool) -> Checked {
        let j = self.side(t);
        let hero = self.p[i].hero == id;
        let w = if hero { self.p[i].weapon } else { 0 };
        if (!hero && !self.p[i].board.contains(&id))
            || (t != self.p[j].hero && !self.p[j].board.contains(&t))
        {
            return Ok(());
        }
        let mut a = self.attack(i, id);
        if self.e[id].name() == "TID_080" && !self.e[id].silent {
            a += 3;
        }
        let b = if self.p[j].hero == t {
            0
        } else {
            self.attack(j, t)
        };

        // Split before applying shield or armor, only for the indicated forced strike.
        let spill = if excess && t != self.p[j].hero {
            (a - self.e[t].hp.max(0)).max(0)
        } else {
            0
        };
        // Capture attack-only immunity and poison before either hit can
        // remove its provider. Forced attacks may have a friendly defender.
        let protected = self.protected_attacker(i, id);
        let attacker_poison =
            self.board_flags(i, id) & POISON != 0 || (w != 0 && self.e[w].has(POISON));
        let defender_poison = self.board_flags(j, t) & POISON != 0;
        let hit = self.damage_recipient(t, a - spill);
        let dealt = self.combat_damage(id, hit, a - spill)?;
        if self.e[id].name() == "CFM_333" && !self.e[id].silent && self.e[t].f.kind == "minion" {
            self.reactions.push_back(Reaction::ReflectDamage(i, id, a));
        }
        let mut total = dealt + self.deal(self.p[j].hero, spill);
        let back = if protected {
            id
        } else {
            self.damage_recipient(id, b)
        };
        let counter = if protected {
            0
        } else {
            self.combat_damage(t, back, b)?
        };
        let mutalisk = self.e[id].name() == "SC_022" && !self.e[id].silent;
        if (w != 0 && self.e[w].f.cleave)
            || ((self.e[id].f.cleave || mutalisk) && !self.e[id].silent)
            || self.e[id].extra().magnets.contains(&"TTN_471")
        {
            if let Some(pos) = self.p[j].board.iter().position(|&x| x == t) {
                if mutalisk
                    && self
                        .neighbors(j, pos)
                        .into_iter()
                        .any(|x| x == 0 || self.e[x].f.kind != "minion" || self.e[x].dormant > 0)
                {
                    total += self.deal_from(i, id, self.p[j].hero, a);
                }
                for (k, x) in self.p[j].board.clone().into_iter().enumerate() {
                    if k.abs_diff(pos) == 1 && self.e[x].f.kind == "minion" {
                        total += self.deal_from(i, id, x, a);
                    }
                }
            }
        }
        self.lifesteal(
            i,
            if w != 0 && self.board_flags(i, w) & DRAIN != 0 {
                w
            } else {
                id
            },
            total,
        );
        self.lifesteal(j, t, counter);
        if dealt > 0 && attacker_poison && self.e[hit].f.kind == "minion" {
            self.destroy_by(id, hit);
        }
        if counter > 0 && self.e[back].f.kind == "minion" && defender_poison {
            self.destroy_by(t, back);
        }
        // Record the killing exchange before a weapon can lose its final charge.
        if dealt > 0 && self.e[hit].hp <= 0 && self.e[hit].f.kind == "minion" {
            self.credit_kill(if w != 0 { w } else { id }, hit);
        }
        if counter > 0 && self.e[back].hp <= 0 && self.e[back].f.kind == "minion" {
            self.credit_kill(t, back);
        }
        let attack_kill = dealt > 0 && self.e[hit].hp <= 0 && self.e[hit].f.kind == "minion";
        if attack_kill && self.e[id].name() == "DMF_087" && !self.e[id].silent && self.e[hit].hp < 0
        {
            let excess = (-self.e[hit].hp).min(dealt);
            self.ability_damage(i, id, self.p[1 - i].hero, excess);
        }
        if w != 0 && self.p[i].weapon == w {
            if self.e[w].name() == "EX1_411" && self.e[t].f.kind == "minion" {
                self.e[w].atk = (self.e[w].atk - 1).max(0);
            } else {
                self.spend_durability(i, w);
            }
        }
        if hero {
            self.p[i].completed_hero_attacks += 1;
        } else {
            self.e[id].attacks_completed += 1;
            if self.e[self.p[i].power].name() == "AV_204p" {
                self.e[self.p[i].power].used = 0;
            }
        }
        if t == self.p[j].hero {
            self.check_secrets(j, SecretEvent::HeroAttacked(id, self.e[id].order));
        }
        // The weapon observes attack_finished before deathrattle work.
        // deaths() removes casualties before flushing the captured effects.
        if !hero {
            if matches!(self.e[id].name(), "CORE_CFM_344" | "CFM_344")
                && !self.e[id].silent
                && self.e[id].hp > 0
                && self.e[hit].f.kind == "minion"
                && dealt > 0
                && self.e[hit].hp <= 0
            {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::RecruitMurlocs));
            }
            let mech = self.e[id].tribe("mech");
            let pirate = self.e[id].tribe("pirate");
            self.wave_attack_listeners(i, id);
            for &x in &self.p[i].board {
                let e = &self.e[x];
                if e.name() == "SC_009" && !e.silent && e.dormant == 0 && e.hp > 0 {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        x,
                        Effect::RandomEnemy(if self.e[id].zerg() { 2 } else { 1 }),
                    ));
                }
            }
            if self.e[id].hp > 0 {
                self.capture_magnets(i, id, Window::AfterAttack);
            }
            if self.e[id].hp > 0 {
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if e.name() == "BAR_847" && !e.silent && e.hp > 0 && e.dormant == 0 {
                        self.reactions.push_back(Reaction::BuffCaptured(
                            i,
                            id,
                            self.e[id].residence,
                            1,
                            1,
                        ));
                    }
                }
            }
            self.observe(i, |w, x| {
                (x == id && w == Window::AfterAttack)
                    || w == Window::AllyAttack
                    || (mech && w == Window::MechAttack)
                    || (pirate && w == Window::PirateAttack)
            });
        }
        self.attack_rewards(i, id, w, if attack_kill { hit } else { t }, a, attack_kill);
        for _ in 0..self.e[id].avatar_waves {
            let body = if hero {
                Effect::EnemyEffect(2, true)
            } else {
                Effect::EnemyDamage(2, true)
            };
            self.reactions.push_back(Reaction::Effect(i, id, body));
        }
        // The attack event still reaches a lethally wounded defender.
        self.capture(j, t, Window::AfterDefending);
        self.deaths()?;
        self.reactions.push_back(Reaction::AfterStrike(i, id, t));
        self.flush()
    }
    // Deathrattles need the original killer even after earlier reactions.
    // A new board entrance or transformation invalidates this reference.
    fn record_lethal(&mut self, source: Id, target: Id) {
        if (self.e[source].f.kind == "minion"
            || (self.e[source].f.kind == "spell"
                && self.p.iter().any(|p| {
                    p.board
                        .iter()
                        .any(|&x| self.e[x].name() == "SCH_224" && !self.e[x].burst_used)
                })))
            && self.e[target].f.kind == "minion"
        {
            self.e[target].killer = Some((source, self.e[source].residence));
        }
    }
    pub(super) fn destroy_by(&mut self, source: Id, target: Id) {
        if self.e[target].hp > 0 {
            self.record_lethal(source, target);
            self.e[target].hp = 0;
        }
    }
    fn credit_kill(&mut self, source: Id, target: Id) {
        if self.e[source].f.card.trigger == Some((Window::Death, Effect::ReviveVictims)) {
            let name = self.e[target].name();
            self.e[source].extra_mut().returns.push(name);
        }
    }
    pub(super) fn attack_unvisited(
        &mut self,
        i: Seat,
        id: Id,
        order: i32,
        mut visited: Vec<(Id, i32)>,
    ) -> Checked {
        if !self.p[i].board.contains(&id)
            || self.e[id].order != order
            || self.e[id].hp <= 0
            || self.e[id].dormant != 0
        {
            return Ok(());
        }
        let mut pool = self.all();
        pool.retain(|&x| x != id && self.e[x].hp > 0 && !visited.contains(&(x, self.e[x].order)));
        if !pool.is_empty() {
            pool.sort_unstable();
            let target = pool[self.rng.below(pool.len())];
            visited.push((target, self.e[target].order));
            self.combat(i, id, target)?;
            self.reactions
                .push_back(Reaction::AttackNext(i, id, order, visited));
        }
        Ok(())
    }
    pub(super) fn after_strike(&mut self, i: Seat, id: Id, t: Id) -> Checked {
        if self.e[id].name() == "CFM_697"
            && !self.e[id].silent
            && self.living(i, id)
            && self.e[t].f.kind == "hero"
        {
            self.transform_from(id, book().minion_tiers[&6])?;
            return Ok(());
        }
        if matches!(self.e[id].name(), "ONY_005ta9" | "VAC_464t27")
            && !self.e[id].silent
            && self.living(i, id)
            && self.e[t].f.kind == "minion"
        {
            let form = if self.e[id].name() == "VAC_464t27" {
                "VAC_464t27t"
            } else {
                "ONY_005ta9t"
            };
            self.transform_into(id, form)?;
        }
        let hero = self.p[i].hero == id;
        if hero {
            self.observe(i, |w, _| w == Window::HeroAttacked);
            let mut attackers = self.minions(i);
            attackers.sort_by_key(|&x| self.e[x].order);
            for x in attackers {
                if self.e[x].f.card.follow_hero && !self.e[x].silent {
                    self.reactions
                        .push_back(Reaction::FollowAttack(i, x, t, self.e[t].order));
                }
            }
        } else if self.p[i].board.contains(&id) {
            if t != self.p[1 - i].hero && !self.e[id].silent && self.e[id].hp > 0 {
                match self.e[id].f.card.on_minion_attack {
                    cards::Contact::Others => {
                        let n = self.attack(i, id);
                        let mut dealt = 0;
                        for x in self.minions(1 - i) {
                            if x != t {
                                dealt += self.deal(x, n);
                            }
                        }
                        self.lifesteal(i, id, dealt);
                        self.deaths()?;
                    }

                    cards::Contact::None => {}
                }
                self.capture(i, id, Window::AttackedMinion);
            }
            if let Some(pos) = self.p[i].board.iter().position(|&x| x == id) {
                let nearby = self.neighbors(i, pos);
                self.observe(i, |w, x| {
                    w == Window::NearbyAttack && (x == id || nearby.contains(&x))
                });
            }
        }
        self.flush()
    }
    // Triggering the previous weapon's death is deliberately separate. Hand plays
    // retire it after payment and the commit event, automatic equips do so immediately.
    pub(super) fn install_weapon(&mut self, i: Seat, id: Id) -> Id {
        let old = std::mem::replace(&mut self.p[i].weapon, id);
        self.p[i].weapons_equipped += 1;
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "AT_029" && !e.silent && e.hp > 0 && e.dormant == 0 {
                self.e[id].atk += 1;
            }
        }
        self.order += 1;
        self.e[id].order = self.order;
        self.event(16, i, 0);
        old
    }
    pub(super) fn spend_durability(&mut self, i: Seat, w: Id) {
        if self.e[w].name() == "AV_146"
            || (self.active == i && self.aura_active(i, Aura::ProtectWeapon))
        {
            return;
        }
        self.e[w].dur -= 1;
        if self.e[w].dur <= 0 {
            self.break_weapon(i);
        }
    }
    pub(super) fn break_weapon(&mut self, i: Seat) {
        let w = std::mem::take(&mut self.p[i].weapon);
        self.retire_weapon(i, w);
    }
    pub(super) fn retire_weapon(&mut self, i: Seat, w: Id) {
        if w != 0 {
            self.p[i].bury_destroyed(w);
            self.p[i].extra_mut().broken_weapons.push(self.e[w].name());
            self.observe(i, |w, _| w == Window::WeaponDestroyed);
            self.event(17, i, 0);
            self.equipment_rattles(i, w);
        }
    }
    pub(super) fn check_end(&mut self) {
        if self.winner != 0 {
            return;
        }
        let dead = |i: usize| self.e[self.p[i].hero].hp <= 0;
        let winner = match (dead(0), dead(1)) {
            (true, true) => 3,
            (true, false) => 2,
            (false, true) => 1,
            _ => return,
        };
        self.finish(winner);
    }
    pub(super) fn finish(&mut self, winner: i32) {
        self.wait = None;
        self.winner = winner;
        self.events.push([12, i64::from(winner % 3), 0])
    }
}
