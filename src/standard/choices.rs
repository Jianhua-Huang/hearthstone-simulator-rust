use super::*;
#[derive(Clone, Copy)]
pub(super) enum Recipient {
    Hand(Seat, i32),
    Deck(Seat, i32),
    Board(Seat, i32),
}
impl Duel {
    pub(super) fn upgrade_held_spell(
        &mut self,
        i: Seat,
        target: Id,
        tier: i64,
        retain: i32,
    ) -> Checked {
        if let Some(pool) = book().spell_tier(tier) {
            let spell = pool[self.rng.below(pool.len())];
            let face = book().face(spell)?;
            if !face.card.playable() {
                return Err(5);
            }
            self.order += 1;
            self.e[target] = Piece {
                cost_origin: self.order,
                residence: self.order,
                hand_entry_turn: self.e[target].hand_entry_turn,
                starting_owner: self.e[target].starting_owner,
                face_replaced: true,
                ..Piece::new(face)
            };
            self.e[target].set_cost(retain);
            self.p[i].has_fragments |= face.card.family.is_some();
        }
        Ok(())
    }
    pub(super) fn reload(&mut self, i: Seat, source: Id, budget: i32) -> Checked {
        let pool = self.class_pool(i, "sands")?;
        let options = self.pick(pool, 3, false)?;
        self.names(Choice::Reload(budget), source, options);
        Ok(())
    }
    pub(super) fn note_discovery(&mut self, i: Seat, x: Id) {
        let owner = self.side(x);
        let recipient = if self.p[owner].board.contains(&x) {
            Recipient::Board(owner, self.e[x].residence)
        } else if self.p[i].hand.contains(&x) {
            Recipient::Hand(i, self.e[x].residence)
        } else if let Some(owner) = self.p.iter().position(|p| p.deck.contains(&x)) {
            Recipient::Deck(owner, self.e[x].residence)
        } else {
            return;
        };
        self.reactions
            .push_back(Reaction::Discovered(i, x, self.e[x].name(), recipient));
    }
    pub(super) fn finish_discovery(&mut self, i: Seat, x: Id, name: Name, recipient: Recipient) {
        for &listener in &self.p[i].board {
            if self.e[listener].provides(Aura::CopyDiscovery) {
                let card = if matches!(recipient, Recipient::Board(..)) {
                    Piece::new(self.e[x].f)
                } else {
                    self.e[x].physical_copy()
                };
                self.reactions
                    .push_back(Reaction::DrawnCopy(i, Box::new(card)));
            }
        }
        let current = match recipient {
            Recipient::Hand(owner, entry) => {
                self.e[x].residence == entry && self.p[owner].hand.contains(&x)
            }
            Recipient::Deck(owner, entry) => {
                self.e[x].residence == entry && self.p[owner].deck.contains(&x)
            }
            Recipient::Board(owner, order) => {
                self.p[owner].board.contains(&x) && self.e[x].residence == order
            }
        };
        if current && self.e[x].name() == name {
            let count = self.p[i]
                .board
                .iter()
                .filter(|&&id| self.e[id].provides(Aura::DiscountDiscovery))
                .count();
            self.e[x].discount += count as i32;
        }
    }
}
impl Duel {
    pub(super) fn offer(&mut self, kind: Choice, source: Id, options: Vec<(Name, Id)>) {
        let player = if let Some((_, caster)) = self.auto_source.filter(|&(id, _)| id == source) {
            caster
        } else if matches!(kind, Choice::Opening(Some(_))) {
            1 - self.active
        } else {
            self.active
        };
        self.offer_for(player, kind, source, options)
    }
    pub(super) fn offer_for(
        &mut self,
        player: Seat,
        kind: Choice,
        source: Id,
        options: Vec<(Name, Id)>,
    ) {
        if options.is_empty() {
            return;
        }
        self.wait = Some(Pending {
            rewind: None,
            player,
            completion: None,
            after: None,
            kind,
            source,
            options,
        });
        if self.auto_source != Some((source, player)) {
            self.event(3, self.actor(), 0);
        }
    }
    pub(super) fn names(&mut self, kind: Choice, source: Id, options: Vec<Name>) {
        self.offer(kind, source, options.into_iter().map(|c| (c, 0)).collect())
    }
    pub(super) fn mulligan(&mut self, previous: Option<i32>) {
        let i = if previous.is_some() {
            1 - self.active
        } else {
            self.active
        };
        let p = &self.p[i];
        self.offer(
            Choice::Opening(previous),
            p.hero,
            p.hand.iter().map(|&id| (self.e[id].name(), id)).collect(),
        )
    }
    pub(super) fn cultivate(&mut self, i: Seat, id: Id, n: usize) -> Checked {
        let options = self.pick(&format!("cultivator{}", self.role(i) + 1), 3, false)?;
        self.offer_for(
            i,
            Choice::BottomBeast(n),
            id,
            options.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(super) fn skeleton_key(&mut self, i: Seat, source: Id) -> Checked {
        let key = self.class_pool(i, "key_spells")?;
        let mut opts = self.pick(key, 3, false)?;
        if !opts.is_empty() {
            opts.push("JAIL_319t");
            self.names(Choice::SkeletonKey, source, opts);
        }
        Ok(())
    }
    pub(super) fn past_arcane(&mut self, i: Seat, source: Id, left: u8) -> Checked {
        let opts = self.pick(&format!("past_arcane{}", self.role(i) + 1), 3, false)?;
        self.names(Choice::PastArcane(left), source, opts);
        Ok(())
    }
    pub(super) fn copy_choice(&mut self, id: Id, i: Seat) {
        let picks = self.deck_copy_options(i, false);
        self.offer(Choice::Copy(i), id, picks)
    }
    pub(super) fn deck_copy_options(&mut self, i: Seat, minions_only: bool) -> Vec<(Name, Id)> {
        self.distinct_copies(&self.p[i].deck.clone(), minions_only)
    }
    pub(super) fn distinct_copies(&mut self, cards: &[Id], minions_only: bool) -> Vec<(Name, Id)> {
        let mut grouped = std::collections::BTreeMap::<Name, Vec<Id>>::new();
        for &j in cards {
            if minions_only && self.e[j].f.kind != "minion" {
                continue;
            }
            grouped.entry(self.e[j].name()).or_default().push(j)
        }
        let list: Vec<_> = grouped.keys().copied().collect();
        let mut picks = vec![];
        for c in self.sample(&list, 3) {
            let ids = &grouped[c];
            picks.push((c, ids[self.rng.below(ids.len())]))
        }
        picks
    }
    pub(super) fn assemble(&mut self, i: Seat, id: Id) -> Checked {
        let seat = self.role(i) + 1;
        let source = if self.e[id].f.has_rule("BE_044") {
            "BE_044"
        } else {
            self.e[id].name()
        };
        let (menu, seconds) = match source {
            "BE_004" => ("rajh".to_owned(), "rajh"),
            "BE_553" => (format!("mech{seat}"), "a"),
            "BE_045" => (format!("mismatch{seat}"), "heavy"),
            "BE_740" => (format!("chisel{seat}"), "a"),
            "BE_257" => (format!("mage{seat}"), "thaw"),
            "BE_702" => (format!("{source}.{seat}"), "other"),
            "BE_044" | "BE_262" | "BE_229" | "BE_851" | "BE_571" => {
                (format!("{source}.{seat}"), "a")
            }
            "BE_114" | "BE_087" => (format!("assemble{seat}"), "a"),
            _ => return Err(5),
        };
        let primary = *self.pick(&menu, 1, false)?.first().ok_or(5)?;
        let (key, recipes) = if source == "BE_004" {
            (format!("rajh.{primary}"), &book().power_recipes)
        } else {
            (format!("{seconds}{seat}.{primary}"), &book().recipes)
        };
        // A passive has no body cost. When the anchor is only a secondary
        // donor, use the existing pairs in their compiled orientation.
        let reverse =
            source == "BE_004" && book().pools.get(key.as_str()).is_some_and(Vec::is_empty);
        let donors = if reverse {
            let candidates = book().pools["rajh"]
                .iter()
                .copied()
                .filter(|&other| recipes.contains_key(&(other, primary)))
                .collect();
            self.pick_from(candidates, 2)
        } else {
            self.pick(&key, 2, false)?
        };
        if donors.len() != 2 {
            return Err(5);
        }
        let mut opts = vec![];
        for other in donors {
            let pair = if reverse {
                (other, primary)
            } else {
                (primary, other)
            };
            opts.extend_from_slice(recipes.get(&pair).ok_or(5)?);
        }
        self.offer_for(
            i,
            Choice::Assemble,
            id,
            opts.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(super) fn moon(&mut self, i: Seat, id: Id) -> Checked {
        let mut opts = vec![];
        for key in ["moon_minion", "moon_spell"] {
            let rows: Vec<_> = book().pools[key]
                .iter()
                .copied()
                .filter(|c| {
                    let p = &self.p[i];
                    self.generated_cost(i, &book().faces[c], p.imbue_applied.max(1)) <= p.mana
                })
                .collect();
            if !rows.is_empty() {
                opts.push(rows[self.rng.below(rows.len())])
            }
        }
        self.names(Choice::Temporary(self.p[i].imbue_applied.max(1)), id, opts);
        Ok(())
    }
    pub(super) fn guess(&mut self, i: Seat, id: Id) {
        let hand = &self.p[1 - i].hand;
        if hand.is_empty() {
            return;
        }
        let chosen = self.e[hand[self.rng.below(hand.len())]].name();
        let mut others = vec![];
        for &c in self.p[1 - i].original_deck.iter() {
            if !others.contains(&c) && !hand.iter().any(|&x| self.e[x].name() == c) {
                others.push(c)
            }
        }
        let mut opts = vec![chosen];
        opts.extend(self.sample(&others, 2));
        self.rng.shuffle(&mut opts);
        self.names(Choice::Guess(chosen), id, opts)
    }
    pub(super) fn theft_offer(&mut self, i: Seat, source: Id, order: i32, left: u8) {
        if left == 0
            || self.e[source].order != order
            || self.e[source].hp <= 0
            || !self.p[i].board.contains(&source)
        {
            return;
        }
        let mut enemies: Vec<_> = self
            .targets(i, false)
            .into_iter()
            .filter(|&t| owner(t) != i)
            .map(|t| self.at(t))
            .filter(|&x| self.e[x].hp > 0)
            .collect();
        enemies.sort_unstable();
        self.offer_for(
            i,
            Choice::Theft(order, left),
            source,
            enemies.into_iter().map(|x| (self.e[x].name(), x)).collect(),
        );
    }
    pub(super) fn choose(&mut self, i: Seat, mask: i32) -> Checked {
        self.event(4, i, 0);
        self.select(i, mask)
    }
    fn opening_choice(&mut self, i: Seat, mask: i32, previous: Option<i32>) -> Checked {
        if let Some(old) = previous {
            for (seat, m) in [(1 - i, old), (i, mask)] {
                if m == 0 {
                    continue;
                }
                let p = &mut self.p[seat];
                for k in 0..p.hand.len() {
                    if m & (1 << k) != 0 {
                        p.deck.push(p.hand[k]);
                        p.hand[k] = p.deck.remove(0)
                    }
                }
                self.rng.shuffle(&mut p.deck);
                self.check_parity();
            }
            let coin = self.gain(i, "GAME_005")?;
            self.e[coin].known = true;
            for p in &mut self.p {
                p.has_fragments = p.hand.iter().any(|&id| self.e[id].f.card.family.is_some());
            }
            self.settle_fragments()?;
            // The real Coin belongs to the second player's opening, the
            // first natural draw does not. Keep faces immutable across plays.
            for p in &mut self.p {
                p.starting_hand = Some(p.hand.iter().map(|&x| self.e[x].name()).collect());
            }
            self.begin()?
        } else {
            self.mulligan(Some(mask))
        }
        Ok(())
    }

    fn choose_hand_slot(
        &mut self,
        i: Seat,
        source: Id,
        kind: Choice,
        target: Id,
        options: &[(Name, Id)],
    ) -> Checked {
        let actual = if self.random_targets() {
            self.random_target(options.iter().map(|o| o.1).collect())?
        } else {
            target
        };
        if matches!(kind, Choice::SplitSpell) {
            // Price includes current auras, before removing the selected slot.
            let cost = self.cost(i, actual);
            self.retire_hand_entry(i, actual);
            self.p[i].hand.retain(|&x| x != actual);
            self.p[i].grave.push(actual);
            let spells: Vec<_> = book().pools["any_spell"]
                .iter()
                .copied()
                .filter(|&c| book().faces[c].cost == cost)
                .collect();
            if !spells.is_empty() {
                for _ in 0..2 {
                    let name = spells[self.rng.below(spells.len())];
                    self.reactions
                        .push_back(Reaction::Effect(i, source, Effect::Gain(name)));
                }
            }
        } else if matches!(kind, Choice::Ignite) {
            self.p[i].burning.push((actual, 3, true));
        } else {
            // Keep each physical slot, including duplicate names, from the offer.
            let center = options.iter().position(|&(_, x)| x == actual).ok_or(5)?;
            for (slot, &(_, x)) in options.iter().enumerate() {
                self.e[x].discount += 5usize.saturating_sub(center.abs_diff(slot)) as i32;
            }
        }
        Ok(())
    }

    fn take_offer(
        &mut self,
        i: Seat,
        source: Id,
        kind: Choice,
        options: Vec<(Name, Id)>,
        index: usize,
    ) -> Checked<Option<Id>> {
        let (c, target) = options[index];
        let from_deck = !matches!(
            kind,
            Choice::Trail | Choice::RemainingOffer { from_deck: false }
        );
        // Keep the offered entity even if another copy has the same name.
        let x = if !from_deck {
            self.gain(i, c)?
        } else if let Some(pos) = self.p[i]
            .deck
            .iter()
            .position(|&x| x == target && self.e[x].name() == c)
        {
            self.p[i].deck.remove(pos);
            if matches!(kind, Choice::TakeFromDeck) && self.e[source].name() == "GDB_443" {
                self.e[target].discount += 5;
            }
            if let Choice::DeckReward { quiver } = kind {
                if quiver && self.e[target].f.school == "arcane" {
                    self.e[target].spell_bonus += 1;
                }
                let copy = (!quiver && self.board_spell_damage(i) > 0)
                    .then(|| self.e[target].physical_copy());
                self.give(i, target);
                if let Some(material) = copy {
                    self.deliver_copy(i, material)?;
                }
                return Ok(Some(target));
            }
            self.give(i, target);
            target
        } else if matches!(kind, Choice::DeckReward { .. }) {
            return Ok(None);
        } else {
            0
        };
        let discovery =
            matches!(kind, Choice::Trail | Choice::DeckMap | Choice::TakeFromDeck).then_some(x);
        if matches!(kind, Choice::BottomUnchosen) {
            let deck = &mut self.p[i].deck;
            for &(name, option) in &options {
                if option != target && self.e[option].name() == name {
                    if let Some(pos) = deck.iter().position(|&x| x == option) {
                        deck.remove(pos);
                        deck.push(option);
                    }
                }
            }
        }
        if matches!(kind, Choice::TemporaryFromDeck) && self.p[i].hand.contains(&x) {
            self.e[x].temporary = true;
        }
        if matches!(kind, Choice::Trail | Choice::DeckMap)
            && self.p[i].hand.contains(&x)
            && options.len() > 1
        {
            let mut remaining = options;
            remaining.remove(index);
            self.p[i].trail_rewards.push(PlayReward {
                from_deck,
                card: x,
                source,
                remaining,
            });
        }
        Ok(discovery)
    }

    fn replay_rewind(&mut self, mut saved: Box<Duel>, action: Action, attempt: u8) -> Checked {
        saved.rng = self.rng.clone();
        saved.order = self.order;
        // Retain learned identities only for the same physical hand
        // card and face. Never transfer this to a replacement slot.
        for player in &saved.p {
            for &x in &player.hand {
                if self.e[x].known && self.e[x].name() == saved.e[x].name() {
                    saved.e[x].known = true;
                }
            }
        }
        saved.e.extend_from_slice(&self.e[saved.e.len()..]);
        saved.events = std::mem::take(&mut self.events);
        saved.owner_only_events = std::mem::take(&mut self.owner_only_events);
        saved.step_log = self.step_log.take();
        *self = *saved;
        self.resolve(action, attempt + 1)
    }

    pub(super) fn select(&mut self, i: Seat, mask: i32) -> Checked {
        let Pending {
            rewind,
            player: _,
            completion,
            mut after,
            kind,
            source,
            options,
        } = self.wait.take().ok_or(3)?;
        if let Choice::Opening(previous) = kind {
            return self.opening_choice(i, mask, previous);
        }
        if let Choice::Hunter(count) | Choice::Exile(count) | Choice::DestroyMinions(count) = kind {
            if mask.count_ones() != count || mask >> options.len() != 0 {
                return Err(3);
            }
        }
        let index = mask.trailing_zeros() as usize;
        let (c, target) = options[index];
        let mut unselected = self.stone_options(i, &options, mask);
        let mut siblings = std::mem::take(&mut self.reactions);
        self.effect_source = source;
        // Only an actual discovery sets this receipt. Extra copies, map rewards
        // and generic menus do not inherit the selected card's discount.
        let mut discovery = None;
        // A second offer cannot suspend entry and delivery of the first card.
        let mut next_offer = None;
        match kind {
            Choice::Artifact(menu) => {
                discovery = self.artifact_choice(i, source, menu, c, target, options)?;
            }
            Choice::Selection(menu) => {
                discovery = self.resolve_selection(i, source, menu, c, target)?;
            }
            Choice::Vault(menu) => {
                discovery = self.vault_choice(i, source, menu, c, target, options)?;
            }
            Choice::Volume(mut originals) => {
                let (x, entry, copy) = originals.swap_remove(index);
                let material = if self.p[i].hand.contains(&x)
                    && self.e[x].residence == entry
                    && self.e[x].name() == c
                {
                    self.e[x].physical_copy()
                } else {
                    copy
                };
                discovery = Some(self.deliver_copy(i, material)?);
            }
            Choice::Ring(again) => {
                self.cast_stored(i, c)?;
                discovery = Some(0);
                if again {
                    next_offer = Some(Reaction::MageOffer(
                        i,
                        source,
                        if self.e[source].name() == "AV_113" {
                            mage_offers::More::Tavish
                        } else {
                            mage_offers::More::Toss
                        },
                    ));
                }
            }
            Choice::Scripture => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                next_offer = Some(Reaction::MageOffer(
                    i,
                    source,
                    mage_offers::More::Scripture(x, self.e[x].residence, c),
                ));
            }
            Choice::SeenSpells(mut seen) => {
                discovery = Some(self.gain(i, c)?);
                if !options.iter().any(|(name, _)| seen.contains(name)) {
                    seen.extend(options.iter().map(|&(c, _)| c));
                    next_offer = Some(Reaction::MageOffer(
                        i,
                        source,
                        mage_offers::More::Seen(seen),
                    ));
                }
            }
            Choice::SwapSpells(None) => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                next_offer = Some(Reaction::MageOffer(
                    i,
                    source,
                    mage_offers::More::Pair(x, self.e[x].residence, c),
                ));
            }
            Choice::SwapSpells(Some((x, entry, first))) => {
                let y = self.alloc(c)?;
                let mut cost = self.intrinsic_cost(i, book().face(first)?);
                if self.p[i].hand.contains(&x) && self.e[x].residence == entry {
                    cost = self.local_quote(i, x).min(i64::from(i32::MAX)) as i32;
                    let other = self.intrinsic_cost(i, book().face(c)?);
                    self.e[x].set_cost(other);
                }
                self.e[y].set_cost(cost);
                self.give(i, y);
                discovery = Some(y);
            }
            Choice::Companion => self.summon_companion(i, c)?,
            Choice::Shard => {
                discovery = Some(0);
                self.summon_then(i, c, 1, reactions::GroupReward::DiscoverOnly);
                for (k, (name, _)) in options.into_iter().enumerate() {
                    if k != index {
                        self.reactions
                            .push_back(Reaction::Effect(i, source, Effect::Gain(name)));
                    }
                }
            }
            Choice::Champions => {
                let key = if c == "WON_113a" {
                    "champions_alliance"
                } else {
                    "champions_horde"
                };
                for name in self.pick(key, 2, true)? {
                    let x = self.alloc(name)?;
                    self.e[x].discount = 2;
                    self.give(i, x);
                }
            }
            Choice::ChooseTotem => {
                self.spawn_by_card(i, i, TOTEMS[index], usize::MAX)?;
            }
            Choice::Leyline => self.p[i].leyline.choose(c)?,
            Choice::CraftFirst(template, discount) => {
                self.craft_finish(source, template, c, discount)?
            }
            Choice::CraftFinish(discount) => {
                let id = self.alloc(c)?;
                self.e[id].discount = discount;
                self.give(i, id);
            }
            Choice::Alchemist(numbers) => {
                let (entry, quote, retain) = numbers[index];
                if self.p[i].hand.contains(&target)
                    && self.e[target].name() == c
                    && self.e[target].residence == entry
                {
                    self.upgrade_held_spell(i, target, i64::from(quote) + 5, retain)?;
                }
            }
            Choice::Counterfeit => self.install_coin(i, c)?,
            Choice::TravelTour => history::tours::deliver(self, i, c)?,
            Choice::RunedSize => {
                let picks = self.sample(&ignis::KEYS, 3);
                self.names(Choice::RunedKey(c), source, picks);
            }
            Choice::RunedKey(base) => {
                let picks = self.sample(ignis::powers(base)?, 3);
                self.names(Choice::RunedPower(base, c), source, picks);
            }
            Choice::RunedPower(base, key) => {
                let name = *book().runed.get(&(base, key, c)).ok_or(5)?;
                self.gain(i, name)?;
            }
            Choice::GolemSize => {
                let picks = self.sample(&golems::KEYWORDS, 3);
                self.names(Choice::GolemKeyword(c), source, picks);
            }
            Choice::GolemKeyword(base) => {
                let picks = self.sample(golems::abilities(base)?, 3);
                self.names(Choice::GolemBody(base, c), source, picks);
            }
            Choice::GolemBody(base, key) => {
                let name = *book().golems.get(&(base, key, c)).ok_or(5)?;
                self.gain(i, name)?;
            }
            Choice::PotionSize => self.offer_ingredients(i, source, c, None)?,
            Choice::PotionPart(size, None) => self.offer_ingredients(i, source, size, Some(c))?,
            Choice::PotionPart(size, Some(first)) => {
                let name = book().mix_potion(size, first, c)?;
                self.gain(i, name)?;
            }
            Choice::Nightshade(then_spell) => {
                discovery = Some(0);
                if let Some(k) = self.p[i].deck.iter().position(|&x| x == target) {
                    if self.e[target].f.kind == "spell" {
                        self.p[i].deck.remove(k);
                        self.automatic_spell(i, target)?;
                    } else if self.p[i].board.len() < 7 {
                        self.p[i].deck.remove(k);
                        self.recruit(i, i, target, usize::MAX)?;
                        discovery = Some(target);
                    }
                }
                if then_spell {
                    self.nightshade(i, source, false, false);
                }
            }
            Choice::Contraband => {
                if self.p[i].extra().contraband.get(index) != Some(&c) {
                    return Err(5);
                }
                self.p[i].extra_mut().contraband.remove(index);
                let x = self.alloc(c)?;
                self.e[x].discount = 3;
                self.give(i, x);
                discovery = Some(x);
            }
            Choice::Boon => {
                let p = &mut self.p[i];
                p.boon_count += 1;
                p.boons |= [TAUNT, DRAIN, RUSH][index];
                for &x in p.hand.iter().chain(&p.deck).chain(&p.board) {
                    if self.e[x].name() == "TIME_619t" {
                        self.e[x].flags |= p.boons;
                        self.e[x].boons |= p.boons;
                    }
                }
            }
            Choice::SinfulRitual => self.install_timer(i, source, Ongoing::Ritual(c), 2),
            Choice::Nzoth => {
                discovery = Some(0);
                self.summon_then(i, c, 1, reactions::GroupReward::DiscoverOnly);
            }
            Choice::Sixes => {
                discovery = Some(0);
                self.summon_then(i, c, 2, reactions::GroupReward::DiscoverOnly);
            }
            Choice::Spot(repeat) => {
                discovery = Some(0);
                self.summon_then(i, c, 1, reactions::GroupReward::DiscoverOnly);
                if repeat {
                    self.reactions
                        .push_back(Reaction::Mage(i, source, mage_chains::Follow::Spot));
                }
            }
            Choice::Dragons(None) => {
                let options = self.pick("lesson_mage_dragons", 3, false)?;
                self.names(Choice::Dragons(Some(c)), source, options);
            }
            Choice::Dragons(Some(first)) => {
                discovery = Some(0);
                for name in [first, c] {
                    self.summon_then(i, name, 1, reactions::GroupReward::DiscoverOnly);
                }
            }
            Choice::Horror(first) => {
                if let Some(first) = first {
                    let x = self.alloc("DAL_431t")?;
                    self.e[x].extra_mut().carved = Some(first);
                    self.e[x].extra_mut().second_carved = Some(c);
                    self.give(i, x);
                } else {
                    self.horror_offer(i, source, Some(c))?;
                }
            }
            Choice::SecondLessonTarget(x, t) => self.resolve_lesson_pair(i, x, t, target)?,
            Choice::SetSecret => {
                let Effect::Secret(secret) = book().face(c)?.card.play else {
                    return Err(5);
                };
                let x = self.alloc(c)?;
                if self.can_set(i, secret) {
                    self.set_secret(i, x, secret);
                } else {
                    self.p[i].grave.push(x);
                }
                discovery = Some(0);
            }
            Choice::Teach(x, entry) => {
                if self.p[i].hand.contains(&x)
                    && self.e[x].residence == entry
                    && matches!(self.e[x].name(), "TIME_704t" | "TSC_052t")
                {
                    if !book().face(c)?.card.playable() {
                        return Err(5);
                    }
                    self.e[x].extra_mut().carved = Some(c);
                }
                discovery = Some(0);
            }
            Choice::Hammer => {
                let x = self.alloc("BE_055t")?;
                self.e[x].extra_mut().carved = Some(c);
                self.give(i, x);
                discovery = Some(x);
            }
            Choice::Ammunition => {
                if self.p[i].weapon == source {
                    self.e[source].f = book().face(c)?;
                    self.e[source].starting_owner = None;
                }
            }
            Choice::Opening(_) => unreachable!(),
            Choice::Bribe | Choice::CombinedDiscovery => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                self.e[x].both_choices = true;
                if matches!(kind, Choice::Bribe) {
                    self.gain(1 - i, c)?;
                }
                if self.p[i].hand.contains(&x) && self.e[x].combined_branch().is_none() {
                    return Err(5);
                }
            }
            Choice::Augur(entry) => {
                if self.living(i, source)
                    && self.e[source].residence == entry
                    && !self.e[source].silent
                {
                    // The original hand entry may change face but cannot leave and re-enter.
                    let memory = Effect::DiscardSelected(1 - i, target, self.e[target].residence);
                    self.e[source].extra_mut().granted_rattles.push(memory);
                }
            }
            Choice::Investigate => self.p[1 - i]
                .extra_mut()
                .investigations
                .push(*book().same_name.get(c).unwrap_or(&c)),
            Choice::Elise(None, _) => self.elise_menu(source, c, None),
            Choice::Elise(Some(tier), None) => self.elise_menu(source, tier, Some(c)),
            Choice::Elise(Some(tier), Some(first)) => {
                let recipe = book().elise.recipes.get(&(tier, first, c)).ok_or(5)?;
                self.gain(i, *recipe)?;
            }
            Choice::TrialPart(None) => self.offer_component(i, source, Some(c)),
            Choice::TrialPart(Some(first)) => self.offer_tiers(i, source, first, c),
            Choice::TrialLength(a, b) => self.give_trial(i, c, a, b)?,
            Choice::DrawReward(draws::Reward::Discount) => self.e[target].discount += 2,
            Choice::DrawReward(draws::Reward::Give) => {
                self.retire_hand_entry(i, target);
                self.p[i].hand.retain(|&x| x != target);
                self.e[target].known = true;
                self.give(1 - i, target);
            }
            Choice::DrawReward(_) => return Err(5),
            Choice::ChooseSpellDestination => {
                // Selection satisfies "discovered this turn"; an actual
                // recipient exists only after the destination decision.
                self.p[i].discovered_turn = self.turn;
                self.names(
                    Choice::SpellDestination(c, std::mem::take(&mut unselected)),
                    source,
                    vec!["EDR_517A", "EDR_517B"],
                );
            }
            Choice::SpellDestination(spell, previous) => {
                unselected = previous;
                discovery = Some(if index == 0 {
                    self.gain(i, spell)?
                } else if self.p[1 - i].deck.len() < 99 {
                    let x = self.alloc(spell)?;
                    self.p[1 - i].deck.insert(0, x);
                    x
                } else {
                    0
                });
            }
            Choice::Informant(x) => {
                if index == 0 {
                    self.copy_to_hand(i, x)?;
                } else {
                    self.e[x].discount -= 2;
                }
            }
            Choice::Ignite | Choice::Mother | Choice::SplitSpell => {
                self.choose_hand_slot(i, source, kind, target, &options)?;
            }
            Choice::Pterrordax => {
                if self.p[i].board.contains(&source) {
                    let e = &mut self.e[source];
                    e.hide_until_start = index == 0 && !e.has(STEALTH);
                    e.flags |= [STEALTH, ELUSIVE, WIND][index];
                }
            }
            Choice::SpendForStats => {
                let amount = 10 * (index as i32 + 1);
                if self.p[i].board.contains(&source)
                    && self.e[source].hp > 0
                    && self.spend_corpses(i, amount)
                {
                    self.buff(source, amount, amount);
                }
            }
            Choice::TakeMinionAndHeal => {
                if let Some(pos) = self.p[i].deck.iter().position(|&x| x == target) {
                    let cost = self.e[target].local_cost();
                    self.p[i].deck.remove(pos);
                    self.give(i, target);
                    discovery = Some(target);
                    self.heal_spell(i, self.p[i].hero, cost);
                }
            }
            Choice::ChooseEdge => {
                if index == 0 {
                    self.draw(i);
                } else if let Some(x) = self.p[i].deck.pop() {
                    self.draw_id(i, x);
                }
            }
            Choice::Geddon => {
                let p = &mut self.p[i];
                let pos = p.deck.iter().position(|&x| x == target).ok_or(5)?;
                p.deck.remove(pos);
                self.e[target].discount += 3;
                self.give(i, target);
                discovery = Some(target);
                for (_, other) in options {
                    if other != target {
                        let p = &mut self.p[i];
                        if let Some(k) = p.deck.iter().position(|&x| x == other) {
                            p.deck.remove(k);
                            p.bury_destroyed(other);
                        }
                    }
                }
            }
            Choice::TopSpell => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc(c)?;
                    self.e[x].discount += 2;
                    self.p[i].deck.insert(0, x);
                    discovery = Some(x);
                }
            }
            Choice::DeckTop(owner) | Choice::DiscoverDeckTop(owner) => {
                if matches!(kind, Choice::DiscoverDeckTop(_)) {
                    discovery = Some(target);
                }
                let deck = &mut self.p[owner].deck;
                let pos = deck.iter().position(|&x| x == target).ok_or(5)?;
                deck.remove(pos);
                deck.insert(0, target);
                if self.e[source].name() == "TSC_942" {
                    match self.e[target].f.kind {
                        "weapon" => {
                            self.e[target].atk += 1;
                            self.e[target].dur += 1;
                        }
                        "minion" => self.buff(target, 1, 1),
                        _ => {}
                    }
                }
                if self.e[source].name() == "TSC_753" && self.e[target].tribe("murloc") {
                    self.e[target].pay_health = true;
                }
                if self.e[source].name() == "TSC_083" && self.e[target].f.kind == "minion" {
                    self.buff(target, self.attack(i, source), self.e[source].hp.max(0));
                }
                self.e[target].known = false;
                self.after_dredge(i, source, target)?;
                if self.e[source].name() == "TSC_642" && self.e[target].tribe("mech") {
                    self.draw(owner);
                }
            }
            Choice::DualSpell(entry) => {
                if self.e[source].residence == entry
                    && self.living(i, source)
                    && !self.e[source].silent
                {
                    self.e[source].extra_mut().stored = Some(c);
                }
                discovery = Some(self.gain(i, c)?);
            }
            Choice::Flight(entry) => {
                if self.living(i, source)
                    && self.e[source].residence == entry
                    && !self.e[source].silent
                {
                    self.e[source].extra_mut().stored = Some(c);
                    self.e[source].dormant = match c {
                        "SW_079t" => 1,
                        "SW_079t2" => 3,
                        _ => 5,
                    };
                    self.refresh_team(i);
                }
            }
            Choice::FireInherited(entry) => {
                if self.e[source].residence == entry {
                    self.inherit_printed(i, source, book().face(c)?, true)?;
                }
                discovery = Some(self.gain(i, c)?);
            }
            Choice::InheritDeath(entry) => {
                if self.e[source].residence == entry {
                    self.inherit_printed(i, source, book().face(c)?, false)?;
                }
                discovery = Some(self.gain(i, c)?);
            }
            Choice::Crew(ship, order, left) => {
                if ship != 0
                    && self.living(i, ship)
                    && self.e[ship].order == order
                    && !self.e[ship].silent
                    && self.e[ship].name() == "TSC_660t"
                {
                    self.e[ship]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::CrewMember(c));
                }
                discovery = Some(0);
                if left > 1 {
                    next_offer = Some(Reaction::MoreCrew(i, source, ship, order, left - 1));
                }
            }
            Choice::BottomBeast(n) => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc(c)?;
                    self.buff(x, 5, 5);
                    self.p[i].deck.push(x);
                    discovery = Some(x);
                }
                if n > 1 {
                    next_offer = Some(Reaction::MoreBeasts(i, source, n - 1));
                }
            }
            Choice::Reload(budget) => {
                let f = book().face(c)?;
                let spent = (self.generated_cost(i, f, 0) - self.generated_cost(i, f, budget))
                    .clamp(0, budget);
                let x = self.alloc(c)?;
                self.e[x].discount = budget;
                self.give(i, x);
                discovery = Some(x);
                // A fixed-price aura may leave the full discount unspent.
                // Stop when neither the budget nor hand space can progress.
                if spent < budget && (spent > 0 || self.p[i].hand_space() > 0) {
                    // Automatic casts must settle their own private offers before returning.
                    if self.auto_source == Some((source, i)) && self.resolving_reactions {
                        self.reload(i, source, budget - spent)?;
                    } else {
                        next_offer = Some(Reaction::Reload(i, source, budget - spent));
                    }
                }
            }
            Choice::Welcome | Choice::Glaciate => {
                discovery = Some(0);
                self.summon_then(
                    i,
                    c,
                    1,
                    reactions::GroupReward::Discovered {
                        freeze: matches!(kind, Choice::Glaciate),
                    },
                );
            }
            Choice::Shokk(_) | Choice::GainAtCost(_) => {
                let n = match kind {
                    Choice::Shokk(attack) => {
                        if attack > 4 {
                            if self.auto_source == Some((source, i)) && self.resolving_reactions {
                                self.shokk(i, source, attack - 2)?;
                            } else {
                                next_offer = Some(Reaction::Shokk(i, source, attack - 2));
                            }
                        }
                        2
                    }
                    Choice::GainAtCost(n) => n,
                    _ => unreachable!(),
                };
                let x = self.alloc(c)?;
                self.e[x].set_cost(n);
                self.give(i, x);
                discovery = Some(x);
            }
            Choice::RuneKeywords(order) => {
                discovery = Some(self.gain(i, c)?);
                if self.p[i].board.contains(&source)
                    && self.e[source].order == order
                    && self.e[source].hp > 0
                {
                    let b = book();
                    for (runes, keyword) in
                        [(&b.blood, DRAIN), (&b.frost, REBORN), (&b.unholy, RUSH)]
                    {
                        if runes.contains(c) {
                            self.e[source].flags |= keyword;
                        }
                    }
                }
            }
            Choice::SecretPair => {
                for (owner, name) in [(i, c), (1 - i, options[1 - index].0)] {
                    let x = self.alloc(name)?;
                    self.automatic_spell(owner, x)?;
                }
            }
            Choice::KeepUndead => {
                let keep = self.spend_corpses(i, 5);
                discovery = Some(self.gain(i, c)?);
                if keep {
                    for (other, _) in options {
                        if other != c {
                            self.gain(i, other)?;
                        }
                    }
                }
            }
            Choice::CloneMinion => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                if self.p[i].board.len() < 7 && self.spend_corpses(i, 5) {
                    if self.p[i].hand.contains(&x) {
                        self.copy_group(i, x, usize::MAX, |_, _| {})?;
                    } else {
                        self.spawn_by_card(i, i, c, usize::MAX)?;
                    }
                }
            }
            Choice::WindowShopper(cost, a, h) => {
                let x = self.gain(i, c)?;
                self.set_stats(x, a, h);
                self.e[x].set_cost(cost);
                discovery = Some(x);
            }
            Choice::DragonEgg(entry) => {
                if self.living(i, source)
                    && !self.e[source].silent
                    && self.e[source].residence == entry
                {
                    self.e[source].extra_mut().returns.push(c);
                }
                discovery = Some(0);
            }
            Choice::DiscountAndRepeat => {
                let x = self.gain(i, c)?;
                if self.p[i].hand.contains(&x) {
                    self.e[x].discount += 1;
                    self.p[i].follow.push((x, Effect::DiscountAndRepeat));
                }
                discovery = Some(x);
            }
            Choice::AzeriteOx(first) => {
                discovery = Some(0);
                if let Some(a) = first {
                    for chosen in [a, c] {
                        self.spawn_by_card(i, i, chosen, usize::MAX)?;
                    }
                } else {
                    self.ox_offer(i, source, Some(c))?;
                }
            }
            Choice::Invocation => self.perform(i, source, book().face(c)?.card.play, usize::MAX)?,
            Choice::Glimmer(real) => {
                if c == real {
                    let x = self.gain(i, c)?;
                    self.e[x].copied = true;
                }
            }
            Choice::DiscoverCast => {
                let x = self.alloc(c)?;
                self.automatic_spell(i, x)?;
                discovery = Some(0);
            }
            Choice::PainfulChoice => {
                let x = self.gain(i, c)?;
                self.ability_damage(i, source, self.p[i].hero, self.e[x].f.cost);
                discovery = Some(x);
            }
            Choice::ShadowVisions => discovery = Some(self.copy_to_hand(i, target)?),
            Choice::SummonSelection => {
                let mut first = 0;
                self.spawn_group(i, i, c, usize::MAX, |_, x| {
                    if first == 0 {
                        first = x;
                    }
                    Ok(())
                })?;
                discovery = Some(first);
            }
            Choice::Fireheart => {
                let x = self.gain(i, c)?;
                if self.p[i].hand.contains(&x) {
                    self.p[i].follow.push((x, history::chronicle::fireheart()));
                }
                discovery = Some(x);
            }
            Choice::Reflexes(first) => {
                let x = self.gain(i, c)?;
                if first && self.p[i].hand.contains(&x) {
                    self.p[i].follow.push((x, Effect::Reflexes(false)));
                }
                discovery = Some(x);
            }
            Choice::Cactus => {
                let x = self.gain(i, c)?;
                if self.p[i].board.len() < 7 {
                    let copy = self.alloc(c)?;
                    self.e[copy].copied = true;
                    self.set_stats(copy, 1, 2);
                    self.recruit(i, i, copy, usize::MAX)?;
                }
                discovery = Some(x);
            }
            Choice::Moonlit => {
                if self.p[i].deck.contains(&target) && self.e[target].name() == c {
                    let x = self.copy_to_hand(i, target)?;
                    if self.p[i].hand.contains(&x) {
                        self.p[i]
                            .follow
                            .push((x, Effect::DrawOriginal(target, self.e[target].residence)));
                    }
                    discovery = Some(x);
                }
            }
            Choice::FollowDiscovery => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                if self.p[i].hand.contains(&x) {
                    self.p[i].follow.push((x, Effect::FollowFootsteps));
                }
            }
            Choice::LionStats(entry, left) => {
                if self.living(i, source) && self.e[source].residence == entry {
                    let (a, h) = if c == "WORK_025a" { (2, 0) } else { (0, 2) };
                    self.buff(source, a, h);
                    if left > 1 {
                        self.lion_stats(source, left - 1);
                    }
                }
            }
            Choice::AdaptTeam(group) => {
                for (x, entry) in group {
                    if self.e[x].residence == entry && self.living(i, x) && self.e[x].dormant == 0 {
                        self.apply_adaptation(x, c)?;
                    }
                }
            }
            Choice::Adapt {
                entry,
                remaining,
                first,
            } => self.adapt(i, source, entry, remaining, first, c)?,
            Choice::Raptor => {
                if self.p[i].board.contains(&source) {
                    match index {
                        0 => self.buff(source, 3, 0),
                        1 => self.e[source].flags |= SHIELD,
                        _ => self.e[source]
                            .extra_mut()
                            .granted_rattles
                            .push(Effect::SummonMany("UNG_999t2t1", 2)),
                    }
                }
            }
            Choice::Stegodon => {
                if self.p[i].board.contains(&source) {
                    match index {
                        0 => self.e[source].flags |= TAUNT,
                        1 => self.e[source].flags |= POISON,
                        _ => self.buff(source, 1, 1),
                    }
                }
            }
            Choice::BuffOrSummon(remaining) => {
                if index == 0 {
                    for x in self.minions(i) {
                        if x != source {
                            self.buff(x, 1, 3);
                        }
                    }
                } else {
                    self.spawn_by_card(i, i, "EDR_209t5", usize::MAX)?;
                }
                if remaining > 1 {
                    self.offer(Choice::BuffOrSummon(remaining - 1), source, options);
                }
            }
            Choice::RepeatSpell => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                self.e[x].repeat_on_play = true;
            }
            Choice::Vendor => {
                let before = self.p[i].deck.len();
                discovery = Some(self.gain(i, c)?);
                for (other, _) in options {
                    if other != c && self.p[i].deck.len() < 99 {
                        let x = self.alloc(other)?;
                        let k = self.rng.below(self.p[i].deck.len() + 1);
                        self.p[i].deck.insert(k, x);
                        self.shuffled_card(i, x);
                    }
                }
                if self.p[i].deck.len() > before {
                    self.note_shuffle(i);
                }
            }
            Choice::WantedPoster => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                self.e[x].granted_prepare = true;
            }
            Choice::DragonWave => {
                discovery = Some(self.gain(i, c)?);
                after = Some(Effect::FriendlyFirstOthersDamage(book().face(c)?.cost));
            }
            Choice::TurnDiscount => {
                let id = self.gain(i, c)?;
                self.e[id].extra_mut().discount_two_turn = Some(self.turn);
                discovery = Some(id);
            }
            Choice::PastCast => {
                let x = if self.e[target].name() == c {
                    self.fresh_spell_copy(target)?
                } else {
                    self.alloc(c)?
                };
                self.give(i, x);
                discovery = Some(x);
            }
            Choice::InspectTop => {
                let deck = &mut self.p[1 - i].deck;
                if index == 1 && deck.first() == Some(&target) {
                    deck.rotate_left(1);
                }
            }
            Choice::DrawAllCopies => {
                let name = |c: Name| *book().same_name.get(c).unwrap_or(&c);
                let selected = name(c);
                let ids: Vec<_> = self.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| name(self.e[x].name()) == selected)
                    .collect();
                for x in ids {
                    if let Some(k) = self.p[i].deck.iter().position(|&y| y == x) {
                        self.p[i].deck.remove(k);
                        self.draw_id(i, x);
                        if x == target {
                            discovery = Some(x);
                        }
                    }
                }
            }
            Choice::TradeDraw => {
                if let Some(k) = self.p[i].deck.iter().position(|&x| x == target) {
                    self.p[i].deck.remove(k);
                    self.draw_id(i, target);
                    discovery = Some(target);
                }
            }
            Choice::BasicPower => {
                self.install(i, c)?;
                discovery = Some(0);
                self.order += 1;
                self.e[self.p[i].power].order = self.order;
            }
            Choice::CopyHeldSpell => {
                if self.p[i].hand.contains(&target) && self.e[target].name() == c {
                    self.copy_to_hand(i, target)?;
                }
            }
            Choice::Grunty(shooters, mut shots) => {
                shots.push(target);
                self.grunty_shots(i, source, shooters, shots);
            }
            Choice::Okani(entry) => {
                if self.living(i, source)
                    && self.e[source].residence == entry
                    && !self.e[source].silent
                {
                    self.e[source].extra_mut().okani =
                        Some(if c == "TSC_032t" { "minion" } else { "spell" });
                }
            }
            Choice::Challenge(first) => {
                let pick = index as u8;
                if let Some(old) = first {
                    if old != pick {
                        let winner = if (pick + 2) % 3 == old { i } else { 1 - i };
                        self.perform(winner, source, Effect::Draw(2), usize::MAX)?;
                    }
                } else if self.living(i, source) && !self.e[source].silent {
                    self.e[source].extra_mut().pro_gamer = Some(pick);
                }
            }
            Choice::Holmes(answer, mut solved) => {
                if c == answer {
                    solved.push(c);
                    self.holmes(i, source, solved)?;
                }
            }
            Choice::Griftah(first) => {
                if let Some(a) = first {
                    let (own, other) = if self.rng.below(2) == 0 {
                        (a, c)
                    } else {
                        (c, a)
                    };
                    discovery = Some(self.gain(i, own)?);
                    self.gain(1 - i, other)?;
                } else {
                    discovery = Some(0);
                    self.griftah(i, source, Some(c))?;
                }
            }
            Choice::Amulet => {
                let real = self.gain(i, c)?;
                discovery = Some(real);
                self.gain(1 - i, history::amulets::fake(c)?)?;
            }
            Choice::Epoch => {
                self.cast_stored(i, c)?;
                self.shuffle_generated(
                    i,
                    i,
                    history::epochs::EPOCHS
                        .into_iter()
                        .filter(|&x| x != c)
                        .map(|x| (x, None)),
                )?;
            }
            Choice::Plunder => self.plunder(i, c)?,
            Choice::Bartender => self.bartender(i, source, c)?,
            Choice::RecruitCopy => {
                self.copy_to_hand(i, target)?;
                for _ in 0..3 {
                    self.gain(1 - i, "GAME_005")?;
                }
            }
            Choice::Rotate => self.rotate_minions(i, c == "DMF_074a"),
            Choice::Wrap => {
                discovery = Some(0);
                self.perform(i, source, Effect::ShuffleCopies(c, 1, false), usize::MAX)?;
            }
            Choice::Volley(spell, mut shots) => {
                shots.push(target);
                self.volley(i, source, spell, shots)?;
            }
            Choice::Protocol(ship, entry) => self.protocol(i, source, ship, entry, c)?,
            Choice::Gain(discount, zero) => {
                let id = self.gain(i, c)?;
                discovery = Some(id);
                self.e[id].discount = discount;
                if zero {
                    self.e[id].zero_turn = self.turn
                }
            }
            Choice::SkeletonKey if c == "JAIL_319t" => {
                if self.rng.below(5) == 0 {
                    self.source_damage(i, source, self.p[i].hero, 5, battle::DamageKind::Effect);
                    self.deaths()?;
                }
                if self.e[self.p[i].hero].hp > 0 {
                    self.skeleton_key(i, source)?;
                }
            }
            Choice::SkeletonKey => {
                discovery = Some(self.gain(i, c)?);
            }
            Choice::PastArcane(left) => {
                let x = self.gain(i, c)?;
                discovery = Some(x);
                self.e[x].discount = 2;
                if left > 1 {
                    next_offer = Some(Reaction::MoreArcane(i, source, left - 1));
                }
            }
            Choice::Copy(owner) => {
                let id = self.gain(i, c)?;
                discovery = Some(id);
                let entry = self.e[id].residence;
                self.e[id] = self.e[target].physical_copy();
                self.e[id].residence = entry;
                self.e[id].known = false;
                self.e[id].cost_origin = self.order;
                if owner != i && self.p[i].hand.contains(&id) {
                    self.bind_mirror(i, id);
                }
                self.e[id].copied = owner != i;
                if owner != i {
                    self.e[id].extra_mut().copied_from = Some(target);
                }
                if owner == i {
                    next_offer = Some(Reaction::CopyOtherDeck(1 - i, source));
                }
            }
            Choice::Exile(_) => {
                let ids: Vec<_> = options
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &(_, x))| (mask & (1 << k) != 0).then_some(x))
                    .collect();
                self.exile_group(&ids);
                self.deaths()?;
            }
            Choice::Elements(first) => {
                self.perform(i, source, book().faces[c].card.play, usize::MAX)?;
                if first {
                    self.offer_for(
                        i,
                        Choice::Elements(false),
                        source,
                        options.into_iter().filter(|&(name, _)| name != c).collect(),
                    );
                }
            }
            Choice::Devastation => self.devastation(i, source, c)?,
            Choice::BranchingPaths(first) => {
                let body = book().faces[c].card.play;
                self.perform(i, source, body, usize::MAX)?;
                if first {
                    self.offer(Choice::BranchingPaths(false), source, options);
                }
            }
            Choice::Eudora(first) => {
                discovery = Some(self.gain(i, c)?);
                if first {
                    self.eudora_offer(i, source, false);
                }
            }
            Choice::Treasure(mut picks) => {
                picks.push(c);
                discovery = Some(0);
                next_offer = Some(Reaction::Treasure(i, source, picks));
            }
            Choice::Hunter(_) => {
                for (k, (_, x)) in options.into_iter().enumerate() {
                    if mask & (1 << k) != 0 {
                        self.ability_damage(i, source, x, 3);
                    }
                }
                self.deaths()?;
            }
            Choice::Illusion => {
                if self.living(i, target) {
                    self.e[target].fragile = true;
                }
            }
            Choice::Relic => {
                self.gain(i, c)?;
            }
            Choice::Stitch(entry, mut selected) => {
                discovery = Some(0);
                selected.push(c);
                if selected.len() < 3 {
                    next_offer = Some(Reaction::Stitch(i, source, entry, selected));
                } else if self.living(i, source) && self.e[source].residence == entry {
                    self.e[source]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::StitchSummon(
                            selected[0],
                            Some(selected[1]),
                            Some(selected[2]),
                        ));
                }
            }
            Choice::DestroyMinions(_) => {
                for (k, (_, x)) in options.into_iter().enumerate() {
                    if mask & (1 << k) != 0 {
                        self.e[x].hp = 0;
                    }
                }
                self.deaths()?;
            }
            Choice::ChooseTwoKeywords => {
                if self.p[i].board.contains(&source) {
                    for (k, flag) in [RUSH, TAUNT, SHIELD, WIND].into_iter().enumerate() {
                        if mask & (1 << k) != 0 {
                            self.e[source].flags |= flag;
                        }
                    }
                }
            }
            Choice::DiscoverForDeath(order) => {
                discovery = Some(0);
                if self.p[i].board.contains(&source)
                    && self.e[source].order == order
                    && self.e[source].hp > 0
                {
                    let chosen = book().face(c)?;
                    if !self.e[source].silent {
                        self.e[source].extra_mut().returns.push(c);
                    }
                    self.buff(source, chosen.atk, chosen.hp);
                }
            }
            Choice::Conflux => {
                discovery = Some(0);
                self.spawn_group(i, i, c, usize::MAX, |_, x| {
                    if discovery == Some(0) {
                        discovery = Some(x);
                    }
                    Ok(())
                })?;
                if self.e[source].name() == "TIME_436t2" {
                    self.reactions
                        .push_back(Reaction::Effect(i, source, Effect::Gain(c)));
                }
            }
            Choice::Studies => {
                discovery = Some(self.gain(i, c)?);
                self.add_price(i, Price::NextSpellDamageMinion);
            }
            Choice::Nebula => {
                discovery = Some(0);
                if self.p[i].board.len() < 7 {
                    let x = self.alloc(c)?;
                    self.e[x].flags |= TAUNT | ELUSIVE;
                    discovery = Some(x);
                    self.recruit(i, i, x, usize::MAX)?;
                }
            }
            Choice::IvoryKnight => {
                let cost = book().face(c)?.cost;
                discovery = Some(self.gain(i, c)?);
                self.heal_from(i, source, self.p[i].hero, i64::from(cost));
            }
            Choice::DragonReturn => {
                discovery = Some(0);
                self.spawn_group(i, i, c, usize::MAX, |_, x| {
                    if discovery == Some(0) {
                        discovery = Some(x);
                    }
                    Ok(())
                })?;
            }
            Choice::LifeSource(first) => {
                discovery = Some(self.gain(i, c)?);
                if first {
                    self.lifesource(i, source, false)?;
                } else if !self.p[i].deck.iter().any(|&x| self.e[x].f.kind == "minion") {
                    for &x in &self.p[i].hand {
                        if self.e[x].f.kind == "minion" {
                            self.e[x].discount += 2;
                        }
                    }
                }
            }
            Choice::TauntGrant | Choice::Neon => {
                let x = self.alloc(c)?;
                if matches!(kind, Choice::Neon) {
                    self.buff(x, 5, 5);
                } else {
                    self.buff(x, 1, 2);
                }
                self.give(i, x);
                discovery = Some(x);
            }
            Choice::Roar | Choice::CopyOnto(..) => {
                let actual = if self.random_targets() {
                    self.random_target(options.iter().map(|o| o.1).collect())?
                } else {
                    target
                };
                if let Choice::CopyOnto(x, entry) = kind {
                    if self.e[x].residence == entry && self.living(self.side(x), x) {
                        self.transform_material(x, self.e[actual].name(), Some(actual))?;
                    }
                } else {
                    self.set_stats(actual, self.e[actual].atk, 1);
                }
            }
            Choice::Umbra => {
                discovery = Some(0);
                let mut bodies = vec![];
                self.spawn_group(i, i, c, usize::MAX, |g, x| {
                    if discovery == Some(0) {
                        discovery = Some(x);
                    }
                    bodies.push((x, g.e[x].order));
                    Ok(())
                })?;
                for (x, entry) in bodies {
                    self.reactions
                        .push_back(Reaction::TriggerRattle(i, x, entry));
                }
            }

            Choice::DeckReward { .. }
            | Choice::Trail
            | Choice::DeckMap
            | Choice::TakeFromDeck
            | Choice::TemporaryFromDeck
            | Choice::BottomUnchosen
            | Choice::RemainingOffer { .. } => {
                discovery = self.take_offer(i, source, kind, options, index)?;
            }
            Choice::Temporary(discount) => discovery = Some(self.gain_temporary(i, c, discount)?),
            Choice::Guess(real) => {
                if c == real {
                    self.buff(source, 0, 4)
                }
            }
            Choice::Watfin(offer) => discovery = Some(offer.deliver(self, i, source, index, c)?),
            Choice::Gift(gifts, delivery) => {
                discovery = Some(self.deliver_gift(i, c, target, gifts[index], delivery)?);
                if matches!(delivery, gifts::Delivery::ShuffleRest) {
                    let rest = options
                        .into_iter()
                        .zip(gifts)
                        .enumerate()
                        .filter_map(|(k, ((name, _), gift))| (k != index).then_some((name, gift)))
                        .collect();
                    self.reactions.push_back(Reaction::ShuffleGifts(i, rest));
                }
            }
            Choice::Theft(order, left) => {
                let amount = self.e[target].hp.min(3);
                self.buff(target, 0, -amount);
                self.buff(source, 0, amount);
                self.deaths()?;
                if left > 1 {
                    self.reactions
                        .push_back(Reaction::MoreTheft(i, source, order, left - 1));
                }
            }
            Choice::SummonCopy(atk, hp) => {
                discovery = Some(self.gain(i, c)?);
                if self.p[i].board.len() < 7 {
                    let x = self.alloc(c)?;
                    self.e[x].atk = atk;
                    self.e[x].hp = hp;
                    self.e[x].max = hp;
                    self.recruit(i, i, x, usize::MAX)?;
                }
            }
            Choice::Assemble if book().passive_powers.contains_key(c) => {
                self.install(i, c)?;
                self.order += 1;
                self.e[self.p[i].power].order = self.order;
            }
            Choice::Assemble => {
                let id = self.gain(i, c)?;
                match self.e[source].name() {
                    "BE_553" => {
                        self.gain(i, "BE_553t")?;
                    }
                    "BE_114" => self.e[id].discount = 2,
                    "BE_571" => self.perform(i, source, Effect::BuffHand(2, 2), usize::MAX)?,
                    "BE_740" => self.buff(id, 2, 3),
                    "BE_257" => self.e[id].thaw = true,
                    _ => {}
                }
            }
            Choice::Remnant => {
                // The first menu has four named abilities, the second has physical targets.
                let k = if target == 0 { index } else { 2 };
                let mut targets = Vec::new();
                if k == 2 && target == 0 {
                    for slot in self
                        .targets(i, false)
                        .into_iter()
                        .filter(|&s| owner(s) != i)
                    {
                        let x = self.at(slot);
                        targets.push((self.e[x].name(), x));
                    }
                }
                if targets.is_empty() {
                    self.cthun_skill(i, source, k, target, presets::CthunSource::Remnant)?;
                } else {
                    self.offer_for(i, Choice::Remnant, source, targets);
                }
            }
            Choice::Skill(n, mut skills) => {
                skills.retain(|&s| s != c);
                let mut enemy = self.minions(1 - i);
                enemy.sort_unstable();
                if c == SKILLS[2] && !enemy.is_empty() {
                    let opts = enemy
                        .into_iter()
                        .map(|id| (self.e[id].name(), id))
                        .collect();
                    self.offer_for(i, Choice::Aim(n - 1, skills), source, opts)
                } else {
                    self.use_skill(i, source, c, 0, false)?;
                    if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                        return Ok(());
                    }
                    if n > 1 {
                        self.names(Choice::Skill(n - 1, skills.clone()), source, skills)
                    }
                }
            }
            Choice::Aim(n, skills) => {
                self.use_skill(i, source, SKILLS[2], target, false)?;
                if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                    return Ok(());
                }
                if n > 0 {
                    self.names(Choice::Skill(n, skills.clone()), source, skills)
                }
            }
            Choice::Cataclysm(n) => {
                self.cataclysm(i, c)?;
                if n > 1 {
                    self.offer(
                        Choice::Cataclysm(n - 1),
                        source,
                        options.into_iter().filter(|&(x, _)| x != c).collect(),
                    )
                }
            }
            Choice::Rewind(saved, action, attempt) => {
                if index == 1 {
                    self.replay_rewind(saved, action, attempt)?;
                }
                self.effect_source = 0;
                return Ok(());
            }
        }
        self.effect_source = 0;
        if let Some(x) = discovery {
            self.p[i].discovered_turn = self.turn;
            if x != 0 {
                self.note_discovery(i, x);
            }
            self.discovery_rewards(i, unselected)?;
        }
        if let Some(next) = next_offer {
            self.reactions.push_back(next);
        }
        if let Some(body) = after {
            self.reactions.push_back(Reaction::Effect(i, source, body));
        }
        self.reactions.append(&mut siblings);
        self.flush()?;
        if let Some(done) = completion {
            self.complete(self.active, done)?;
        }
        if let Some((saved, action, source, attempt)) = rewind {
            self.after_rewindable_play(saved, action, source, attempt)?;
        }
        Ok(())
    }
}
