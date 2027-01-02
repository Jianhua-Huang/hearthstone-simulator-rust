//! A turn can suspend between listeners, including on the other player's turn.
use super::*;

impl Duel {
    pub(super) fn draw_sequence(&mut self, i: Seat, count: i64) -> Checked {
        for left in (0..count).rev() {
            if self.e[self.p[i].hero].hp <= 0 {
                break;
            }
            let pending = self.reactions.len();
            self.draw(i);
            if left > 0 && self.p[i].has_fragments {
                self.settle_fragments()?;
            }
            if left > 0 && self.reactions.len() > pending {
                self.reactions.push_back(Reaction::DrawMore(i, left));
                break;
            }
        }
        Ok(())
    }

    fn enqueue_printed(&mut self, i: Seat, id: Id, repeat: bool) -> Checked {
        if !self.qualifies(i, id, 0)? {
            return Ok(());
        }
        let (_, body) = self.e[id].f.card.trigger.ok_or(5)?;
        // The initial effects share the accepted boundary. Extra invocations
        // evaluate after their own first invocation, including any choices.
        match body {
            Effect::PlayPrisonDiscard => {
                self.queue_playback(i, id, repeat);
                return Ok(());
            }
            Effect::HealWounded(n) => self.capture_wounded(i, id, n),
            Effect::ShieldOrBuffAllies(n) => self.capture_shields(i, n),
            _ => self.reactions.push_back(Reaction::Effect(i, id, body)),
        }
        if repeat {
            self.reactions.push_back(Reaction::Effect(i, id, body));
        }
        Ok(())
    }

    // Roll once per carrier, before evaluating its trigger conditions. Only
    // that minion's listeners run, with no turn change or timer advancement.
    fn random_end(&mut self, i: Seat) -> Checked {
        let mut candidates = self.minions(i);
        let printed = |e: &Piece| {
            matches!(
                e.f.card.trigger,
                Some((
                    Window::End | Window::EitherEnd | Window::EitherStartAndEnd,
                    _
                ))
            ) && e.f.card.dormant_turns == 0
        };
        candidates.retain(|&x| {
            let e = &self.e[x];
            !e.silent && e.hp > 0 && (printed(e) || e.end_die || e.end_copies > 0)
        });
        if candidates.is_empty() {
            return Ok(());
        }
        candidates.sort_by_key(|&x| self.e[x].order);
        let x = candidates[self.rng.below(candidates.len())];
        if printed(&self.e[x]) {
            self.enqueue_printed(
                i,
                x,
                self.repeats(i, Aura::RepeatEnd) || self.p[i].aura_count(Ongoing::Sandfury) > 0,
            )?;
        }
        let e = &self.e[x];
        if e.end_copies > 0 {
            self.reactions
                .push_back(Reaction::Copy(i, x, e.order, e.end_copies));
        }
        if e.end_die {
            self.reactions
                .push_back(Reaction::DestroyAtEnd(i, x, e.order));
        }
        Ok(())
    }

    pub(super) fn turn_triggers(&mut self, window: Window) -> Checked {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum Listener {
            Armor,
            Rhythm(Name),
            Void,
            Printed,
            Magnet(usize),
            MawAndPaw,
            Copy(usize),
            Destroy,
            Delivery(usize),
            Mograine,
            Infection(Id),
            Bonelord,
            Aura,
        }
        let mut listeners = Vec::new();
        let mut deliveries = vec![];
        let mut countdowns = Vec::new();
        let mut ticks = Vec::new();
        for i in [self.active, 1 - self.active] {
            if i == self.active && window == Window::Start {
                let started = self.p[i].turns_started;
                if !self.p[i].extra().rhythms.is_empty() {
                    self.p[i]
                        .extra_mut()
                        .rhythms
                        .retain(|&(due, order, id, token)| {
                            if due == started {
                                listeners.push((order, i, id, Listener::Rhythm(token)));
                            }
                            due > started
                        });
                }
                if !self.p[i].extra().armor_deadlines.is_empty() {
                    self.p[i]
                        .extra_mut()
                        .armor_deadlines
                        .retain(|&(due, order, id)| {
                            if due == started {
                                listeners.push((order, i, id, Listener::Armor));
                            }
                            due > started
                        });
                }
                for &order in &self.p[i].extra().void_orders {
                    listeners.push((order, i, 0, Listener::Void));
                }
            }
            if i == self.active && window == Window::End {
                if let Some((order, due)) = self.p[i].extra().bonelord {
                    if due == self.p[i].turns_started {
                        listeners.push((order, i, 0, Listener::Bonelord));
                    }
                }
                for &order in &self.p[i].mograine {
                    listeners.push((order, i, 0, Listener::Mograine));
                }
            }
            for &timer in &self.p[i].timers {
                if timer.due(self, i, window) {
                    ticks.push((timer.order, i));
                    if timer.reward().is_some() {
                        listeners.push((timer.order, i, timer.source, Listener::Aura));
                    }
                }
            }
            let weapon = self.p[i].weapon;
            for id in self.p[i]
                .board
                .iter()
                .copied()
                .chain((weapon != 0).then_some(weapon))
                .chain(self.passive_power(i))
            {
                let e = &self.e[id];
                if window == Window::End && e.dormant == 0 && e.hp > 0 {
                    for &(owner, source, order) in &e.extra().infections {
                        if owner == self.active {
                            listeners.push((order, owner, id, Listener::Infection(source)));
                        }
                    }
                }
                // Capture who was dormant at turn start. A sleeper cannot react
                // to the same turn-start event that advances its countdown.
                if window == Window::Start
                    && i == self.active
                    && e.dormant > 0
                    && e.dormant != INDEFINITE_DORMANCY
                {
                    countdowns.push((e.order, id, e.name()));
                }
                if window == Window::End && i == self.active && e.dormant == 0 && e.hp > 0 {
                    for (index, &c) in e.extra().magnets.iter().enumerate() {
                        if matches!(book().faces[c].card.trigger, Some((Window::End, _))) {
                            listeners.push((e.order, i, id, Listener::Magnet(index)));
                        }
                    }
                }
                if e.silent
                    || (e.dormant > 0 && e.f.card.dormant_turns == 0)
                    || (e.f.card.dormant_turns > 0 && e.dormant == 0)
                {
                    continue;
                }
                if window == Window::End {
                    if e.end_copies > 0 {
                        listeners.push((e.order, i, id, Listener::Copy(e.end_copies)));
                    }
                    if e.end_die {
                        listeners.push((e.order, i, id, Listener::Destroy));
                    }
                }
                if window == Window::Start && i == self.active && e.name() == "WW_357" {
                    listeners.push((e.order, i, id, Listener::MawAndPaw));
                }
                let Some((when, _)) = e.f.card.trigger else {
                    continue;
                };
                if e.f.card.trigger == Some((Window::Start, Effect::SetMaxAttack))
                    && e.attack_due != self.turn
                {
                    continue;
                }
                if (i == self.active && when == window)
                    || matches!(
                        (window, when),
                        (Window::End, Window::EitherEnd | Window::EitherStartAndEnd)
                            | (
                                Window::Start,
                                Window::EitherStart | Window::EitherStartAndEnd
                            )
                    )
                {
                    listeners.push((e.order, i, id, Listener::Printed));
                }
            }
        }
        if window == Window::End {
            for i in [self.active, 1 - self.active] {
                for (id, body) in self.p[i].take_end_deliveries() {
                    listeners.push((i32::MAX, i, id, Listener::Delivery(deliveries.len())));
                    deliveries.push(body);
                }
            }
        }
        listeners.sort_unstable_by_key(|&(order, i, id, listener)| {
            (i != self.active, order, id, listener)
        });
        for (order, i, id, listener) in listeners {
            let repeat_all = window == Window::End && self.repeats(i, Aura::RepeatEnd);
            match listener {
                Listener::Rhythm(token) => {
                    self.summon_then(i, token, 3, reactions::GroupReward::None)
                }
                Listener::Armor => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::ConvertArmor))
                }
                Listener::Void => {
                    for _ in 0..2 {
                        self.reactions.push_back(Reaction::TakeVoid(i));
                    }
                }
                Listener::Bonelord => self.reactions.push_back(Reaction::Effect(
                    i,
                    0,
                    Effect::Historical(history::wave::Ability::FrostwhisperDeath),
                )),
                Listener::Infection(source) => {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        source,
                        Effect::BloodBoil(id, order),
                    ));
                }
                Listener::Mograine => {
                    for _ in 0..=u8::from(repeat_all) {
                        self.reactions.push_back(Reaction::HeroDamage(1 - i, 3));
                    }
                }
                Listener::Delivery(k) => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, deliveries[k]))
                }
                Listener::Copy(n) => self.reactions.push_back(Reaction::Copy(
                    i,
                    id,
                    order,
                    n * if repeat_all { 2 } else { 1 },
                )),
                Listener::Destroy => self
                    .reactions
                    .push_back(Reaction::DestroyAtEnd(i, id, order)),
                Listener::Aura => {
                    let timer = self.p[i]
                        .timers
                        .iter()
                        .find(|t| t.order == order)
                        .ok_or(5)?;
                    for _ in 0..=u8::from(repeat_all) {
                        self.reactions
                            .push_back(Reaction::Effect(i, id, timer.reward().ok_or(5)?));
                    }
                }
                Listener::MawAndPaw => {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Effect::MawAndPawHealth))
                }
                Listener::Magnet(index) => {
                    let c = self.e[id].extra().magnets[index];
                    let (_, body) = book().faces[c].card.trigger.ok_or(5)?;
                    let twice = repeat_all || self.p[i].aura_count(Ongoing::Sandfury) > 0;
                    for _ in 0..=u8::from(twice) {
                        self.reactions.push_back(Reaction::Effect(i, id, body));
                    }
                }
                Listener::Printed => {
                    let repeat = window == Window::End
                        && self.e[id].f.kind == "minion"
                        && self.p[i].aura_count(Ongoing::Sandfury) > 0;
                    self.enqueue_printed(i, id, repeat || repeat_all)?;
                }
            }
        }
        {
            let i = self.active;
            countdowns.sort_unstable();
            for (order, id, name) in countdowns {
                self.reactions
                    .push_back(Reaction::AdvanceDormancy(i, id, order, name));
            }
        }
        // Capture only instances present at the boundary. Their final rewards
        // (including choices) precede expiration and free the slot afterwards.
        ticks.sort_unstable();
        for (order, owner) in ticks {
            self.reactions.push_back(Reaction::TickTimer(owner, order));
        }
        if window == Window::Start {
            for owner in 0..2 {
                for _ in 0..self.p[owner].extra().dew_process {
                    self.reactions.push_back(Reaction::DrawMore(self.active, 1));
                }
            }
        }
        self.reactions.push_back(if window == Window::Start {
            Reaction::StartDraw
        } else {
            Reaction::FinishTurn
        });
        self.flush()
    }

    pub(super) fn end_copies(&mut self, i: Seat, id: Id, order: i32, count: usize) -> Checked {
        if self.e[id].order == order && self.living(i, id) && !self.e[id].silent {
            for _ in 0..count {
                let pos = self.p[i].board.iter().position(|&x| x == id).ok_or(5)?;
                if self.copy_current(i, id, pos + 1)? == 0 {
                    break;
                }
            }
        }
        Ok(())
    }

    // All listeners on the same end-turn boundary see the same shields.
    fn capture_shields(&mut self, i: Seat, n: i32) {
        for x in self.minions(i) {
            let e = &self.e[x];
            if e.hp <= 0 {
                continue;
            }
            self.reactions
                .push_back(if self.board_flags(i, x) & SHIELD == 0 {
                    Reaction::ShieldCaptured(i, x, e.residence)
                } else {
                    Reaction::BuffCaptured(i, x, e.residence, n.into(), n.into())
                });
        }
    }

    // Each limb captures the original wounded characters. Sample only when its
    // own choice resolves, after the previous heal and any forced attack.
    fn capture_wounded(&mut self, i: Seat, id: Id, n: i32) {
        let candidates: Vec<_> = self
            .characters(i)
            .into_iter()
            .filter(|&x| self.e[x].hp > 0 && self.e[x].hp < self.e[x].max)
            .map(|x| (x, self.e[x].order))
            .collect();
        if !candidates.is_empty() {
            self.reactions
                .push_back(Reaction::HealWounded(i, id, n, candidates));
        }
    }
    pub(super) fn perform(&mut self, i: Seat, id: Id, effect: Effect, k: usize) -> Checked {
        // A forced swing can emit the very same attack trigger. Keep the
        // guard on this board entry through nested strikes and pending choices.
        let forcing = matches!(
            effect,
            Effect::AttackRandom(_)
                | Effect::AttackLowest
                | Effect::AttackTwo
                | Effect::LureAttackers
        );
        if !forcing {
            return self.run_effect(i, id, effect, k);
        }
        if self.e[id].extra().forcing_attack {
            return Ok(());
        }
        let entry = self.e[id].residence;
        self.e[id].extra_mut().forcing_attack = true;
        self.run_effect(i, id, effect, k)?;
        if self.reactions.is_empty() && self.wait.is_none() {
            if self.e[id].residence == entry {
                self.e[id].extra_mut().forcing_attack = false;
            }
        } else {
            self.reactions
                .push_back(Reaction::EndForcedAttack(id, entry));
        }
        Ok(())
    }

    fn run_effect(&mut self, i: Seat, id: Id, effect: Effect, k: usize) -> Checked {
        let old = std::mem::replace(&mut self.effect_source, id);
        let result = self.execute(i, id, effect, k);
        #[cfg(test)]
        if result.is_err() && self.failure.effect.is_none() {
            self.failure.effect = Some(Box::new((id, effect)));
        }
        self.effect_source = old;
        result
    }
    pub(super) fn source_attack(&self, i: Seat, id: Id) -> i64 {
        if self.p[i].board.contains(&id) {
            self.attack(i, id)
        } else {
            // The death batch captured this before auras were removed.
            self.e[id].atk
        }
    }
    pub(super) fn living(&self, i: Seat, id: Id) -> bool {
        self.p[i].board.contains(&id) && self.e[id].hp > 0
    }

    pub(super) fn random_hand_minion(&mut self, i: Seat) -> Option<Id> {
        let targets: Vec<_> = self.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == "minion")
            .collect();
        (!targets.is_empty()).then(|| targets[self.rng.below(targets.len())])
    }
    pub(super) fn random_minion(&mut self, i: Seat, except: Id) -> Option<Id> {
        let mut v = self.minions(i);
        v.retain(|&x| x != except && self.e[x].hp > 0);
        v.sort_unstable();
        (!v.is_empty()).then(|| v[self.rng.below(v.len())])
    }

    pub(super) fn tutor(&mut self, i: Seat, tribe: Option<Name>, highest: bool) -> Option<Id> {
        self.tutor_matching(i, highest, |f| {
            f.f.kind == "minion" && tribe.is_none_or(|t| f.tribe(t))
        })
    }
    pub(super) fn tutor_matching(
        &mut self,
        i: Seat,
        highest: bool,
        accept: impl Fn(&Piece) -> bool,
    ) -> Option<Id> {
        self.tutor_extreme(i, highest.then_some(true), accept)
    }
    pub(super) fn tutor_extreme(
        &mut self,
        i: Seat,
        highest: Option<bool>,
        accept: impl Fn(&Piece) -> bool,
    ) -> Option<Id> {
        let id = self.select_tutor(i, highest, accept)?;
        self.draw_id(i, id);
        self.p[i].hand.contains(&id).then_some(id)
    }

    pub(super) fn select_tutor(
        &mut self,
        i: Seat,
        highest: Option<bool>,
        accept: impl Fn(&Piece) -> bool,
    ) -> Option<Id> {
        if let Some(t) = &mut self.single_turn {
            if self.p[i]
                .deck
                .iter()
                .any(|&id| self.e[id].f.kind == "hidden")
            {
                t.blocked = 7;
                return None;
            }
        }
        let mut v: Vec<_> = self.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&id| accept(&self.e[id]))
            .collect();
        if v.is_empty() {
            return None;
        }
        if let Some(highest) = highest {
            let price = |id: Id| self.e[id].local_cost();
            let prices = v.iter().map(|&id| price(id));
            let extreme = if highest { prices.max() } else { prices.min() }.unwrap();
            v.retain(|&id| price(id) == extreme);
        }
        let id = v[if highest.is_some() && v.len() == 1 {
            0
        } else {
            self.rng.below(v.len())
        }];
        self.p[i].deck.retain(|&x| x != id);
        Some(id)
    }

    pub(super) fn neighbors(&self, i: Seat, k: usize) -> [Id; 2] {
        let board = &self.p[i].board;
        [
            k.checked_sub(1)
                .and_then(|n| board.get(n))
                .copied()
                .unwrap_or(0),
            board.get(k + 1).copied().unwrap_or(0),
        ]
    }
    pub(super) fn buff_stored_minions(&mut self, i: Seat, attack: i64, health: i64) {
        for &x in self.p[i].hand.iter().chain(&self.p[i].deck) {
            let e = &mut self.e[x];
            if e.f.kind == "minion" {
                e.gain_stats(attack, health);
            }
        }
    }
    pub(super) fn buff_neighbors(&mut self, i: Seat, ids: [Id; 2]) {
        for x in ids {
            if x != 0 && self.living(i, x) && self.e[x].f.kind == "minion" {
                self.buff(x, 2, 2);
            }
        }
    }

    pub(super) fn split_hits(&mut self, i: Seat, id: Id, count: i32) -> Checked {
        self.split_damage(i, id, count, HitTargets::Enemies)
    }
    pub(super) fn split_damage(
        &mut self,
        i: Seat,
        id: Id,
        count: i32,
        mut domain: HitTargets,
    ) -> Checked {
        for left in (0..count).rev() {
            let mut targets = match domain {
                HitTargets::Others => {
                    let mut others = [self.characters(i), self.characters(1 - i)].concat();
                    others.retain(|&x| x != id);
                    others
                }
                HitTargets::OtherMinions => self.all().into_iter().filter(|&x| x != id).collect(),
                HitTargets::OtherAllies => {
                    self.minions(i).into_iter().filter(|&x| x != id).collect()
                }
                HitTargets::NonMechs => self
                    .all()
                    .into_iter()
                    .filter(|&x| !self.e[x].tribe("mech"))
                    .collect(),
                HitTargets::EnemyMinions => self.minions(1 - i),
                HitTargets::Elephant(_) | HitTargets::Enemies => self.characters(1 - i),
            };
            targets.retain(|&t| self.e[t].hp > 0);
            if targets.is_empty() {
                break;
            }
            targets.sort_unstable();
            let t = targets[self.rng.below(targets.len())];
            if self.e[id].f.kind == "location" {
                self.source_damage(i, id, t, 1, battle::DamageKind::Effect);
            } else {
                self.ability_damage(i, id, t, 1);
                if matches!(domain, HitTargets::Elephant(false))
                    && self.e[t].f.kind == "minion"
                    && self.e[t].hp <= 0
                {
                    domain = HitTargets::Elephant(true);
                }
            }
            self.deaths()?;
            if left == 0 && matches!(domain, HitTargets::Elephant(true)) {
                self.reactions
                    .push_back(Reaction::Hits(i, id, 3, HitTargets::Enemies));
            }
            if left > 0 && (!self.reactions.is_empty() || self.wait.is_some()) {
                self.reactions
                    .push_back(Reaction::Hits(i, id, left, domain));
                break;
            }
            if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
                break;
            }
        }
        Ok(())
    }

    // A maximum group may use each tribe once. Generate groups in board
    // order, not permutations of assignments (which would bias the draw).
    pub(super) fn buff_tribes(&mut self, i: Seat, limit: u32, amount: i32) {
        fn assign(cards: &[&Piece], used: &mut Vec<Name>) -> bool {
            let Some((e, rest)) = cards.split_first() else {
                return true;
            };
            if e.f.tribes == "all" {
                return assign(rest, used);
            }
            for t in e.tribes() {
                if used.contains(&t) {
                    continue;
                }
                used.push(t);
                if assign(rest, used) {
                    return true;
                }
                used.pop();
            }
            false
        }
        let board = self.minions(i);
        let mut groups = Vec::new();
        let mut best = 0;
        for mask in 1..1usize << board.len() {
            let n = mask.count_ones();
            if n > limit || n < best {
                continue;
            }
            let ix: Vec<_> = (0..board.len()).filter(|k| mask & (1 << k) != 0).collect();
            let cards: Vec<_> = ix.iter().map(|&k| &self.e[board[k]]).collect();
            if !assign(&cards, &mut vec![]) {
                continue;
            }
            if n > best {
                best = n;
                groups.clear()
            }
            groups.push(ix);
        }
        if groups.is_empty() {
            return;
        }
        groups.sort_unstable();
        for &k in &groups[self.rng.below(groups.len())] {
            self.buff(board[k], amount, amount)
        }
    }

    fn no_neutral(&self, i: Seat) -> Checked<bool> {
        let mut pure = true;
        for &x in &self.p[i].deck {
            let face = self.e[x].f;
            if book().deck_ids.get(face.name) == Some(&"-") {
                return Err(5);
            }
            pure &= !face.neutral;
        }
        Ok(pure)
    }

    // Keep only adjacent grants of the same kind together. A mixed
    // deathrattle list still fires in acquisition order after copying.
    pub(super) fn grant_passing(&mut self, x: Id, kind: Passing, n: usize) {
        let grants = &mut self.e[x].extra_mut().granted_rattles;
        match grants.last_mut() {
            Some(Effect::Pass(prev, total)) if *prev == kind => *total += n,
            _ => grants.push(Effect::Pass(kind, n)),
        }
        let per = match kind {
            Passing::Spirit | Passing::Mech => 2,
            Passing::Crowd => 1,
            Passing::Vine => return,
        };
        // The first champion proc is included in buff().
        let mut bonus = per * n as i64;
        if self.e[x].name() == "JAIL_330" && !self.e[x].silent {
            bonus += n as i64 - 1;
        }
        self.buff(x, bonus, bonus);
    }

    // A single queue entry may represent many random decisions. Reject the
    // whole action at the work limit instead of dropping grants or rerolling.
    pub(super) const MAX_PASS_GRANTS: usize = 1 << 27;
    pub(super) fn pass_grants(
        &mut self,
        i: Seat,
        id: Id,
        kind: Passing,
        mut count: usize,
    ) -> Checked {
        while count > 0 {
            let mut candidates = if kind == Passing::Crowd {
                self.all()
            } else {
                self.minions(i)
            };
            match kind {
                Passing::Crowd => {
                    candidates.retain(|&x| x != id && self.e[x].hp > 0);
                    candidates.sort_unstable();
                }
                Passing::Vine => candidates.retain(|&x| self.e[x].hp > 0),
                Passing::Mech => {
                    candidates.retain(|&x| self.e[x].hp > 0 && self.e[x].tribe("mech"))
                }
                Passing::Spirit => {}
            }
            if candidates.is_empty() {
                break;
            }
            // Only a death or a listener can change the board mid-run.
            let individual = self.p.iter().any(|p| {
                p.board
                    .iter()
                    .any(|&x| self.e[x].f.kind == "minion" && self.e[x].hp <= 0)
            }) || (kind != Passing::Vine
                && candidates.iter().any(|&x| self.e[x].shares_stat_gains())
                && candidates
                    .iter()
                    .any(|&x| self.e[x].name() == "CATA_139" && !self.e[x].silent));
            let batch = if individual { 1 } else { count };
            if batch > Self::MAX_PASS_GRANTS - self.pass_grants_used {
                #[cfg(test)]
                self.failure.at("pass_grants", self.e[id].name(), id);
                return Err(4);
            }
            self.pass_grants_used += batch;
            let mut hits = [0usize; 14];
            // Only the first few Vine hits can still roll keywords.
            // Once all targets are saturated every kind can use the same
            // stream of target rolls, with no change in RNG consumption.
            let mut left = batch;
            if kind == Passing::Vine {
                let mut complete = [false; 14];
                let mut pending = candidates.len();
                while left != 0 && pending != 0 {
                    let pos = self.rng.below(candidates.len());
                    hits[pos] += 1;
                    left -= 1;
                    if !complete[pos] {
                        let x = candidates[pos];
                        let before = self.e[x].flags;
                        self.grant_bonus(i, x);
                        if self.e[x].flags == before {
                            complete[pos] = true;
                            pending -= 1;
                        }
                    }
                }
            }
            self.rng.count_targets(&mut hits[..candidates.len()], left);
            for (x, n) in candidates.into_iter().zip(hits) {
                if n > 0 {
                    self.grant_passing(x, kind, n);
                }
            }
            count -= batch;
            self.deaths()?;
            if self.wait.is_some() || !self.reactions.is_empty() {
                if count > 0 {
                    self.reactions.push_back(Reaction::Pass(i, id, kind, count));
                }
                break;
            }
        }
        Ok(())
    }

    fn damage_wave(&mut self, i: Seat, id: Id, effect: Effect, n: i32) {
        use Effect::*;
        let j = 1 - i;
        let targets = match effect {
            AllCharacterDamage(_) => [self.characters(0), self.characters(1)].concat(),
            FriendlyFirstOtherCharactersDamage(_) => {
                [self.characters(i), self.characters(j)].concat()
            }
            EnemyDamage(_, true) | EnemyEffect(_, true) => self.characters(j),
            EnemyDamage(_, false) | EnemyEffect(_, false) => self.minions(j),
            FriendlyFirstOthersDamage(_) => [self.minions(i), self.minions(j)].concat(),
            _ => self.all(),
        };
        // DamageBatch resolves all hits first, then one heal per damaging packet.
        let kind = if matches!(effect, OtherMinionsEffect(_) | EnemyEffect(..)) {
            battle::DamageKind::Effect
        } else {
            battle::DamageKind::Ability
        };
        let mut drains = [0; 16];
        for (slot, x) in targets.into_iter().enumerate() {
            // Repeat casts can defer removal of a lethally hit target.
            // It is no longer eligible for the next damage batch.
            if self.e[x].hp <= 0 {
                continue;
            }
            if x != id
                || !matches!(
                    effect,
                    OtherMinionsEffect(_)
                        | OthersDamage(_)
                        | FriendlyFirstOthersDamage(_)
                        | FriendlyFirstOtherCharactersDamage(_)
                )
            {
                drains[slot] = self.source_damage(i, id, x, n.into(), kind);
            }
        }
        if self.board_flags(i, id) & DRAIN != 0 {
            self.drain_group(i, id, drains);
        }
    }

    fn buff_held_minions(&mut self, i: Seat, effect: Effect) {
        use Effect::*;
        let (a, h) = if let BuffHand(a, h) = effect {
            (i64::from(a), i64::from(h))
        } else if effect == UndeadHandBuff {
            (2, 2)
        } else {
            (1, 1)
        };
        for &x in &self.p[i].hand {
            let card = &mut self.e[x];
            if card.f.kind == "minion"
                && (effect != UndeadHandBuff || card.tribe("undead"))
                && (effect != DemonHandBuff || card.tribe("demon"))
            {
                card.gain_stats(a, h);
            }
        }
    }

    fn damage_endpoints(&mut self, i: Seat, id: Id, base: i32) {
        let j = 1 - i;
        // A dormant endpoint still occupies its physical position.
        let group: Vec<_> = self.p[j]
            .board
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == "minion")
            .collect();
        if let (Some(&left), Some(&right)) = (group.first(), group.last()) {
            let n = if self.e[id].f.kind == "spell" {
                self.spell(i, base)
            } else {
                base
            };
            for x in [left, right] {
                self.ability_damage(i, id, x, n);
            }
        }
    }

    fn recruit_murlocs(&mut self, i: Seat) -> Checked {
        for _ in 0..2 {
            if self.p[i].board.len() >= 7 {
                break;
            }
            let pool: Vec<_> = self.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("murloc"))
                .collect();
            if pool.is_empty() {
                break;
            }
            let x = pool[self.rng.below(pool.len())];
            self.p[i].deck.retain(|&y| x != y);
            self.recruit(i, i, x, self.p[i].board.len())?;
        }
        Ok(())
    }

    fn copy_hand_pair(&mut self, i: Seat) {
        let j = 1 - i;
        let hand = &self.p[j].hand;
        // ChooseRandomEffects samples one physical combination even
        // with only one possible outcome. Freeze both before delivery.
        let mut picks = Vec::new();
        if hand.len() == 1 {
            self.rng.below(1);
            picks.push(hand[0]);
        } else if hand.len() > 1 {
            let mut pair = self.rng.below(hand.len() * (hand.len() - 1) / 2);
            for (k, &x) in hand.iter().enumerate() {
                let width = hand.len() - k - 1;
                if pair < width {
                    picks.extend([x, hand[k + 1 + pair]]);
                    break;
                }
                pair -= width;
            }
        }
        for x in picks {
            self.reactions
                .push_back(Reaction::DrawnCopy(i, Box::new(self.e[x].physical_copy())));
        }
    }

    fn recruit_from_hand(&mut self, i: Seat, k: usize, strongest: bool) -> Checked {
        if self.p[i].board.len() < 7 {
            let selected = if strongest {
                let rows: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].atk >= 5)
                    .collect();
                (!rows.is_empty()).then(|| rows[self.rng.below(rows.len())])
            } else {
                self.random_hand_minion(i)
            };
            if let Some(x) = selected {
                self.p[i].hand.retain(|&y| y != x);
                self.recruit(i, i, x, k)?;
            }
        }
        Ok(())
    }

    fn steal_health(&mut self, i: Seat) -> Checked {
        let mut v = self.characters(1 - i);
        v.sort_unstable();
        let hp = v.iter().map(|&x| self.e[x].hp).min().ok_or(5)?;
        v.retain(|&x| self.e[x].hp == hp);
        let victim = v[if v.len() == 1 {
            0
        } else {
            self.rng.below(v.len())
        }];
        let bonus = self
            .minions(i)
            .into_iter()
            .filter(|&x| self.e[x].name() == "EDR_810" && !self.e[x].silent && self.e[x].hp > 0)
            .count() as i32;
        let n = i64::from(1 + bonus).min(self.e[victim].max.max(0));
        self.buff(self.p[i].hero, 0, n);
        self.buff(victim, 0, -n);
        self.deaths()?;
        Ok(())
    }

    fn execute(&mut self, i: Seat, id: Id, effect: Effect, k: usize) -> Checked {
        use Effect::*;
        let j = 1 - i;
        match effect {
            None => {}
            Historical(ability) => ability.run(self, i, id, k)?,
            BounceForOne => {
                if self.living(i, id) {
                    self.return_minion(i, id, i, 0)?;
                    if self.p[i].hand.contains(&id) {
                        self.e[id].set_cost(1);
                    }
                }
            }
            Samuro => {
                let attack = self.attack(i, id);
                for x in self.minions(j) {
                    self.ability_damage(i, id, x, attack);
                }
            }
            CopyFreeSpell(x) => {
                let copy = self.fresh_spell_copy(x)?;
                self.e[copy].set_cost(0);
                self.give(i, copy);
            }
            FailedStudent | FreeMinionCopy => return Err(5), // requires the played minion
            ReleaseCost(x, key) => self.e[x].release_cost(key),
            Trial(parts) => {
                for part in parts {
                    self.reactions.push_back(Reaction::TrialPart(i, id, part));
                }
            }
            TransformKiller => {
                if let Some((x, residence)) = self.e[id].killer {
                    if self.e[x].residence == residence
                        && self.e[x].dormant == 0
                        && self.living(self.side(x), x)
                    {
                        self.transform_into(x, "CATA_185")?;
                    }
                }
            }
            BuffHeldBeasts => {
                for &x in &self.p[i].hand {
                    let e = &mut self.e[x];
                    if e.f.kind == "minion" && e.tribe("beast") {
                        e.gain_stats(2, 2);
                    }
                }
            }
            EnhanceStoredSpells => {
                for &x in self.p[i].hand.iter().chain(&self.p[i].deck) {
                    if self.e[x].f.kind == "spell" {
                        self.e[x].spell_bonus += 1;
                    }
                }
            }
            GainAttackTwo => {
                if self.living(i, id) {
                    self.buff(id, 2, 0);
                }
            }
            CastThreeCost => {
                for c in self.pick("elemental3", 1, true)? {
                    self.cast_stored(i, c)?;
                }
            }
            Neighbors | RushNeighbors => {
                if let Some(pos) = self.p[i].board.iter().position(|&x| x == id) {
                    if effect == RushNeighbors {
                        self.rush_neighbors(i, self.neighbors(i, pos));
                    } else {
                        self.buff_neighbors(i, self.neighbors(i, pos));
                    }
                }
            }
            Tentacles => {
                let limbs = self.e[id].f.card.limbs;
                let count = self
                    .minions(i)
                    .into_iter()
                    .filter(|&x| {
                        self.e[x].hp > 0 && limbs.iter().any(|&(_, name)| name == self.e[x].name())
                    })
                    .count();
                for _ in 0..count {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, RandomDestroy));
                }
            }
            PortalWave(c) => self.portal_wave(i, id, c)?,
            OpenSack => {
                if let Some((x, entry)) = self.e[id].extra().captive {
                    if self.e[x].residence == entry {
                        self.e[x].known = false;
                        self.give(j, x);
                    }
                }
            }
            RecruitTopOrDraw => {
                if self.p[i].board.len() < 7
                    && self.p[i]
                        .deck
                        .first()
                        .is_some_and(|&x| self.e[x].f.kind == "minion")
                {
                    let x = self.p[i].deck.remove(0);
                    self.recruit(i, i, x, usize::MAX)?;
                } else {
                    self.draw(i);
                }
            }
            TakeRandomEnemy => {
                let group = self.minions(j);
                if !group.is_empty() {
                    let x = self.sample(&group, 1)[0];
                    self.take_control(i, x);
                }
            }
            RandomDestroy => {
                if let Some(x) = self.random_minion(j, 0) {
                    self.destroy_by(id, x);
                }
            }
            CastNamed(name) => self.cast_stored(i, name)?,
            ShuffleAtTwo(name) => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc(name)?;
                    self.e[x].fixed = Some(2);
                    self.e[x].copied = true;
                    let k = self.rng.below(self.p[i].deck.len() + 1);
                    self.p[i].deck.insert(k, x);
                    self.shuffled_card(i, x);
                    self.note_shuffle(i);
                }
            }
            CastOtherSpell => {
                let cost = self.p[i].last_play_cost;
                let pool = &book().pools[self.class_pool(i, "sinestra")?];
                let candidates: Vec<_> = pool
                    .iter()
                    .copied()
                    .filter(|c| book().faces[c].cost == cost)
                    .collect();
                if !candidates.is_empty() {
                    let c = candidates[self.rng.below(candidates.len())];
                    self.cast_stored(i, c)?;
                }
            }
            BarrageAgain => {
                // A perpetually respawning pair can never exhaust the target
                // list. Limit just this chain, not independent casts or RNG.
                let depth = self.e[id].extra().barrage_depth;
                if depth < 29 && self.minions(1 - i).iter().any(|&x| self.e[x].hp > 0) {
                    let next = self.alloc("JAIL_515")?;
                    self.e[next].extra_mut().barrage_depth = depth + 1;
                    self.automatic_spell(i, next)?;
                }
            }
            CopyAndAttackOriginal => {
                let enemies = self.minions(j);
                if !enemies.is_empty() && self.p[i].board.len() < 7 {
                    let original = enemies[self.rng.below(enemies.len())];
                    let copy = self.copy_current(i, original, usize::MAX)?;
                    if copy != 0 {
                        self.combat(i, copy, original)?;
                    }
                }
            }
            AttackLowest => {
                if self.living(i, id) {
                    if let Some(t) = self.lowest_enemy(i) {
                        self.combat(i, id, t)?;
                    }
                }
            }
            EquipOrBuff => {
                let w = self.p[i].weapon;
                if w == 0 {
                    let weapon = self.alloc("CS2_082")?;
                    self.install_weapon(i, weapon);
                } else {
                    self.e[w].atk += 2;
                }
            }
            SummonGroup(names) => {
                for &name in names {
                    self.spawn_by_card(i, i, name, usize::MAX)?;
                }
            }
            SummonAndBuff(name) => {
                self.spawn_by_card(i, i, name, usize::MAX)?;
                for x in self.minions(i) {
                    self.buff(x, 1, 1);
                }
            }
            DamagedAllies => {
                for x in self.minions(i) {
                    if self.e[x].hp < self.e[x].max {
                        self.buff(x, 1, 2);
                    }
                }
            }
            TutorCard(kind, low, school) => {
                self.tutor_matching(i, false, |e| {
                    e.f.kind == kind && e.f.cost >= low && (school == "-" || e.f.school == school)
                });
            }
            Countdown(turns) => self.install_timer(i, id, Ongoing::Delayed, turns),
            Fighter(name) => self.recruit_fighter(i, k, name)?,
            BuffDeckSister => {
                for &x in &self.p[i].deck {
                    if self.e[x].f.kind == "minion" {
                        self.e[x].gain_stats(1, 1);
                    }
                }
            }
            ReturnHammer(x) => {
                self.copy_to_hand(i, x)?;
            }
            ShuffleHammer => {
                if self.p[i].deck.len() < 99 {
                    if let Some(k) = self.p[i].grave.iter().position(|&x| x == id) {
                        self.p[i].grave.remove(k);
                        let growth = self.e[id].weapon_growth + 2;
                        self.insert_shuffled(i, i, id, true);
                        self.e[id].weapon_growth = growth;
                        self.e[id].atk += growth;
                    }
                }
            }
            DrawLegendaries => {
                for owner in [i, 1 - i] {
                    self.tutor_matching(owner, false, |e| e.f.legend);
                }
            }
            Famine(n) => {
                if self.p[1 - i].deck.is_empty() {
                    self.fatigue(i);
                } else {
                    let x = self.p[1 - i].deck.remove(0);
                    self.draw_id(i, x);
                }
                if n > 1 && self.e[self.p[i].hero].hp > 0 {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, Famine(n - 1)));
                }
            }
            Dominance => self.summon_and_copy_pool(i, id, "dominance", true)?,
            GainAtOne(name) => {
                let x = self.alloc(name)?;
                self.e[x].set_cost(1);
                self.give(i, x);
            }
            GnomishHeal => self.heal_group(i, self.characters(i), 4, true),
            MekkatorqueBuff => {
                let targets = self.minions(i);
                if !targets.is_empty() {
                    let x = targets[self.rng.below(targets.len())];
                    self.buff(x, 4, 4);
                    self.e[x].flags |= SHIELD;
                }
            }
            GuideSpells => draws::Group::start(self, i, id, 2, draws::Reward::Guide)?,
            FillWithSpells => {
                if self.p[i].hand_space() > 0 {
                    if let Some(x) = self.select_tutor(i, Option::None, |e| e.f.kind == "spell") {
                        self.draw_id(i, x);
                        self.reactions
                            .push_back(Reaction::Effect(i, id, FillWithSpells));
                    }
                }
            }
            Hullbreaker => {
                if let Some(x) = self.select_tutor(i, Option::None, |e| e.f.kind == "spell") {
                    let n = self.e[x].local_cost();
                    self.draw_id(i, x);
                    self.reactions
                        .push_back(Reaction::Effect(i, id, OwnHeroDamage(n)));
                }
            }
            DrawSpells(left) => {
                if let Some(x) = self.select_tutor(i, Option::None, |e| e.f.kind == "spell") {
                    self.draw_id(i, x);
                    if left > 1 {
                        self.reactions
                            .push_back(Reaction::Effect(i, id, DrawSpells(left - 1)));
                    }
                }
            }
            DrawRafaam => {
                self.tutor_matching(i, false, |e| fabled::rafaam(e.name()));
            }
            DrawPortal => {
                self.tutor_matching(i, false, |e| {
                    matches!(
                        e.name(),
                        "TIME_020t2" | "TIME_020t3" | "TIME_020t4" | "TIME_020t5"
                    )
                });
            }
            NextPortal(name) => {
                self.draw(1 - i);
                self.shuffle_generated(i, 1 - i, std::iter::once((name, Option::None)))?;
            }
            ReturnBroxigar => {
                if self.disappeared.len() > 1 {
                    return Err(5);
                }
                if let Some(x) = self.disappeared.pop() {
                    self.give(1 - i, x);
                }
            }
            OfferBoon => self.names(
                Choice::Boon,
                id,
                vec!["TIME_619t3", "TIME_619t4", "TIME_619t5"],
            ),
            BoonSummon => {
                let key = format!("boon{}", 4 + 2 * self.p[i].boon_count);
                if self.p[i].board.len() < 7 {
                    if let Some(pool) = book().pools.get(key.as_str()).filter(|v| !v.is_empty()) {
                        let c = pool[self.rng.below(pool.len())];
                        let x = self.alloc(c)?;
                        self.e[x].flags |= self.p[i].boons;
                        self.recruit(i, i, x, usize::MAX)?;
                    }
                }
            }
            ConvertArmor => {
                let n = std::mem::take(&mut self.p[i].armor);
                if self.p[i].board.len() < 7 {
                    let x = self.alloc("BE_561t")?;
                    let e = &mut self.e[x];
                    e.atk = i64::from(n);
                    e.hp = e.atk;
                    e.max = e.hp;
                    self.recruit(i, i, x, usize::MAX)?;
                    self.deaths()?;
                }
            }
            StormSummon(5) => {
                let c = self.pick("manastorm5", 1, true)?[0];
                self.spawn_by_card(i, i, c, usize::MAX)?;
            }
            StormSummon(tier) => self.summon_from_tier(i, tier, 1)?,
            TowerCast => self.cast_deck_spell(i, 0, Option::None)?,
            PyroLoop => {
                if self.winner == 0 && self.p.iter().all(|p| self.e[p.hero].hp > 0) {
                    self.cast_stored(i, "EX1_279")?;
                    self.reactions.push_back(Reaction::Effect(i, id, PyroLoop));
                }
            }
            CastAuraSpell => {
                let original = self.e[id]
                    .extra()
                    .stored_material
                    .as_ref()
                    .ok_or(5)?
                    .physical_copy();
                self.play_generated(i, id, original.name(), Some(original))?;
            }
            HolySoldier(n) => self.summon_then(i, "BE_142t", 1, reactions::GroupReward::Soldier(n)),
            InstallAura(kind, turns) => {
                self.install_timer(i, id, kind, turns + i32::from(self.e[id].extra_aura_turn))
            }
            TemporaryMana => {
                self.p[i].mana += 1;
                self.p[i].temp += 1;
            }
            RecruitCheap => self.pull_from_deck(i, |e| e.f.cost <= 2, 0)?,
            HeroReward => {
                self.e[self.p[i].hero].turn_bonus += 3;
                self.gain_armor(i, 6);
            }
            Broodlings => self.summon_then(i, "FIR_901t", 2, reactions::GroupReward::None),
            DrawDiscount(n) => {
                for _ in 0..2 {
                    if let Some(x) = self.draw(i) {
                        if self.p[i].hand.contains(&x) {
                            self.e[x].discount += n;
                        }
                    }
                }
            }
            LoseHead(flag) => {
                for x in self.minions(i) {
                    if self.e[x].name() == "CATA_432" {
                        self.e[x].flags &= !flag;
                    }
                }
            }
            Equip(name) => {
                let x = self.alloc(name)?;
                let old = self.install_weapon(i, x);
                self.retire_weapon(i, old);
            }
            BottomCopy => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc(self.e[id].name())?;
                    self.e[x].fixed = Some(1);
                    self.p[i].deck.push(x);
                }
            }
            BuffStored(n) => self.buff_stored_minions(i, n.into(), n.into()),
            DevolveMissile => self.devolve_missile(j)?,
            Nebula => {
                let options = self.pick(&format!("glaciate{}", self.role(i) + 1), 3, false)?;
                self.names(Choice::Nebula, id, options);
            }
            DragonBlast => {
                if self.p[i]
                    .hand
                    .iter()
                    .any(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("dragon"))
                {
                    self.perform(i, id, AllDamage(3), k)?;
                }
            }
            MawAndPawCorpses => {
                for _ in 0..5 {
                    self.gain_corpse(i);
                }
            }
            MawAndPawHealth => {
                if self.spend_corpses(i, 5) {
                    self.buff(self.p[i].hero, 0, 5);
                }
            }
            ReviveWithoutTaunt => return Err(5), // requires a captured death
            SummonWithoutTaunt(name) => {
                self.spawn_group(i, i, name, usize::MAX, |g, x| {
                    g.e[x].flags &= !TAUNT;
                    Ok(())
                })?;
            }
            DrawDiscountMinion(n) => {
                if let Some(x) = self.tutor(i, Option::None, false) {
                    if self.p[i].hand.contains(&x) {
                        self.e[x].discount += n;
                    }
                }
            }
            RecruitMechRattle => {
                let rows: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("mech"))
                    .collect();
                if !rows.is_empty() && self.p[i].board.len() < 7 {
                    let x = rows[self.rng.below(rows.len())];
                    self.p[i].hand.retain(|&y| y != x);
                    self.recruit(i, i, x, k)?;
                    self.reactions
                        .push_back(Reaction::TriggerRattle(i, x, self.e[x].order));
                }
            }
            DamageOtherAllies => {
                for x in self.minions(i) {
                    if x != id {
                        self.ability_damage(i, id, x, 1);
                    }
                }
                self.deaths()?;
            }
            SuffusionGift(auto) => {
                let prev = self.auto_source;
                if auto {
                    self.auto_source = Some((id, i));
                }
                self.discover_gift(i, id, "suffusion")?;
                if auto {
                    self.resolve_automatic_choices(i, id)?;
                }
                self.auto_source = prev;
            }
            BuffAnother(n) => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, n, n);
                }
            }
            ReviveTurnDeaths => {
                for k in self.p[i].deaths_at_start..self.p[i].deaths.len() {
                    let name = self.p[i].deaths[k].name;
                    self.spawn_by_card(i, i, name, usize::MAX)?;
                }
            }
            ConsumeDeckMinion | EatEnemyDeckMinion => {
                if self.living(i, id) {
                    let owner = if effect == EatEnemyDeckMinion {
                        1 - i
                    } else {
                        i
                    };
                    let cards: Vec<_> = self.p[owner]
                        .deck
                        .iter()
                        .copied()
                        .filter(|&x| self.e[x].f.kind == "minion")
                        .collect();
                    if !cards.is_empty() {
                        let x = cards[self.rng.below(cards.len())];
                        self.p[owner].deck.retain(|&v| v != x);
                        if owner == i {
                            let name = self.e[x].name();
                            self.buff(id, self.e[x].atk, self.e[x].max);
                            self.e[id].extra_mut().returns.push(name);
                        } else {
                            self.buff(id, 2, 2);
                        }
                    }
                }
            }
            ReviveTier(_) | HighestUndead => self.revive_matching(i, effect)?,
            RevivePair(high) => self.revive_pair(i, id, high)?,
            ArmorDraw(n) => {
                self.gain_armor(i, n);
                self.reactions.push_back(Reaction::Effect(i, id, Draw(1)));
            }
            ArmorAssault => {
                if self.living(i, id) {
                    self.buff(id, 2, 2);
                    self.reactions
                        .push_back(Reaction::AttackEnemyMinion(i, id, self.e[id].order));
                }
            }
            GainSpellAttack => {
                let n = self.p[i].last_play_cost;
                if n > 0 && self.living(i, id) {
                    self.buff(id, n, 0);
                }
            }
            ShadowAssault => {
                self.summon_then(i, "TIME_434t", 1, reactions::GroupReward::AttackEnemy)
            }
            DiscountBeast => {
                let targets: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("beast"))
                    .collect();
                if !targets.is_empty() {
                    let x = targets[self.rng.below(targets.len())];
                    self.e[x].discount += 1;
                }
            }
            FireHand => {
                let mut enemies = self.characters(j);
                enemies.retain(|&x| self.e[x].hp > 0);
                enemies.sort_unstable();
                if !enemies.is_empty() {
                    let x = enemies[self.rng.below(enemies.len())];
                    self.ability_damage(i, id, x, 2 * self.e[id].herald_scale);
                }
            }
            RecastHoly => {
                let pool = &self.p[i].holy_casts;
                if !pool.is_empty() {
                    // The host samples a cast group, then the occurrence in
                    // that group. Distinct-by-cast groups have a single member.
                    let c = pool[self.rng.below(pool.len())];
                    self.rng.below(1);
                    let spell = c.create(self)?;
                    self.cast_random_target(i, spell, casting::Preference::Minion(id))?;
                }
            }
            PhoenixReturn | DelayedHorse => {
                let body = if effect == PhoenixReturn {
                    Gain("FIR_919")
                } else {
                    Summon("AT_019")
                };
                self.p[i].extra_mut().end_deliveries.push((id, body));
            }
            RestoreSecret(c) => {
                let x = self.alloc(c)?;
                let Effect::Secret(s) = self.e[x].f.card.play else {
                    return Err(5);
                };
                if self.can_set(i, s) {
                    self.set_secret(i, x, s);
                } else {
                    self.p[i].grave.push(x);
                }
            }
            ReturnForHealth => {
                if self.p[i].grave.contains(&id) || self.living(i, id) {
                    if self.p[i].hand_space() > 0 {
                        self.p[i].grave.retain(|&x| x != id);
                        self.return_minion(i, id, i, 0)?;
                        self.e[id].pay_health = true;
                    }
                }
            }
            PackAttack => {
                for x in self.minions(i) {
                    if x != id && self.e[x].tribe("beast") {
                        self.buff(x, 2, 2);
                    }
                }
            }
            GainRattle => {
                let pool = if self.e[id].name() == "END_015" {
                    "rex_rattles"
                } else {
                    "composed_rattles"
                };
                let c = self.pick(pool, 1, true)?[0];
                let x = self.alloc(c)?;
                self.e[x].discount = 2;
                self.give(i, x);
            }
            FindOldGod => {
                // A burned draw still found its physical target.
                if let Some(x) = self.select_tutor(i, Option::None, |e| e.has(GOD)) {
                    self.draw_id(i, x);
                } else {
                    let names = ["BE_009", "BE_013", "BE_017", "BE_784"];
                    let name = names[self.rng.below(names.len())];
                    self.gain(i, name)?;
                }
            }
            CastDeckSpell(cap) => self.cast_deck_spell(i, id, cap)?,
            TriggerRattles => {
                for x in self.minions(i) {
                    self.reactions
                        .push_back(Reaction::TriggerRattle(i, x, self.e[x].order));
                }
            }
            SwapStats => {
                if self.living(i, id) {
                    let hp = self.attack(i, id);
                    let e = &mut self.e[id];
                    e.atk = e.hp;
                    e.max = hp;
                    e.hp = hp;
                    e.penalty = 0;
                }
            }
            BuffRandomHand(_, _) | DiscountHandMinion(_) => {
                if let Some(x) = self.random_hand_minion(i) {
                    if let BuffRandomHand(atk, hp) = effect {
                        self.buff(x, atk, hp);
                    } else if let DiscountHandMinion(amount) = effect {
                        self.e[x].discount += amount;
                    }
                }
            }
            Companions(mode) => self.companions(i, id, mode),
            SummonRandom(names) => {
                let k = self.p[i]
                    .board
                    .iter()
                    .position(|&x| x == id)
                    .map_or(k, |pos| pos + 1);
                if self.p[i].board.len() < 7 {
                    let name = names[self.rng.below(names.len())];
                    self.spawn_by_card(i, i, name, k)?;
                }
            }
            Karov => {
                for c in self.pick("karov", 3, true)? {
                    let x = self.alloc(c)?;
                    self.e[x].fixed = Some(1);
                    self.e[x].fixed_body = true;
                    self.e[x].atk = 1;
                    self.e[x].hp = 1;
                    self.e[x].max = 1;
                    self.give(i, x);
                }
            }
            Dagger => self.perform(i, id, RandomEnemy(self.spell(i, 2)), k)?,
            RandomHit(n) | RandomEnemy(n) => {
                let mut v = if matches!(effect, RandomEnemy(_)) {
                    self.characters(j)
                } else {
                    self.minions(j)
                };
                v.retain(|&x| self.e[x].hp > 0);
                v.sort_unstable();
                if !v.is_empty() {
                    // RandomDamage calls choice even for one legal victim.
                    let x = v[self.rng.below(v.len())];
                    self.ability_damage(i, id, x, n);
                }
            }
            SelfHit(n) => {
                if self.living(i, id) {
                    self.ability_damage(i, id, id, n);
                }
            }
            Imbue => self.imbue(i)?,
            WispArmor => {
                let wisps = self
                    .minions(i)
                    .into_iter()
                    .filter(|&x| self.e[x].is_wisp())
                    .count();
                self.gain_armor(i, 1 + wisps as i32);
            }

            ResummonBase => self.spawn_by_card(i, i, self.e[id].name(), k)?,
            Thaddius(other) => {
                if self
                    .p
                    .iter()
                    .any(|p| p.deaths.iter().any(|face| face.name == other))
                {
                    self.spawn_by_card(i, i, "FP1_014t", k)?;
                }
            }
            AllBasicTotems => {
                for (offset, card) in TOTEMS.into_iter().enumerate() {
                    self.spawn_by_card(i, i, card, k.saturating_add(offset))?;
                }
            }
            RiseFromAshes => {
                if self.living(i, id) {
                    self.transform_into(id, "BT_735")?;
                }
            }
            SkeletalFlayer => {
                if self.active != i {
                    self.spawn_by_card(i, i, "ICC_019t", k)?;
                }
            }
            BoomBot => {
                let n = self.rng.below(4) as i32 + 1;
                self.perform(i, id, RandomEnemy(n), k)?;
            }
            ReturnVillain => {
                let a = if self.living(i, id) {
                    self.attack(i, id)
                } else {
                    self.e[id].atk
                };
                if a >= 4 {
                    self.spawn_by_card(i, i, "DAL_749", k)?;
                }
            }
            Slitherspear => {
                if self.living(i, id) {
                    self.e[id].extra_mut().until_start_attack[i] += 1;
                }
            }
            AdditionalAttackOthers => {
                for x in self.minions(i) {
                    if self.e[x].name() != "GDB_235" {
                        self.e[x].extra_mut().additional_attacks += 1;
                    }
                }
            }
            DecreasingShot(step) => {
                let n = self.spell_base(i, id, 3) - step;
                if n > 0 {
                    if let Some(x) = self.random_minion(j, 0) {
                        self.ability_damage(i, id, x, n * self.spell_factor(i));
                        self.deaths()?;
                        self.reactions
                            .push_back(Reaction::Effect(i, id, DecreasingShot(step + 1)));
                    }
                }
            }
            DragonWave => {
                if self.p[i]
                    .hand
                    .iter()
                    .any(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("dragon"))
                {
                    self.perform(i, id, EnemyDamage(3, false), k)?;
                }
            }
            NextLocation => self.add_price(i, Price::NextLocation(2)),
            ReturnAcross(owner, name) => self.spawn_by_card(i, owner, name, usize::MAX)?,
            Curator(n) => {
                if let Some(&pool) = book().minion_tiers.get(&n) {
                    for c in self.pick(pool, 1, true)? {
                        let x = self.alloc(c)?;
                        self.e[x].set_cost(0);
                        self.give(i, x);
                    }
                }
            }
            ShipBurst => {
                for &c in &self.e[id].extra().ship_parts {
                    let body = book().faces[c].card.spellburst;
                    if body != Effect::None {
                        self.reactions.push_back(Reaction::Effect(i, id, body));
                    }
                }
            }
            Thrusters => {
                let n = self.source_attack(i, id);
                let mut targets = self.minions(j);
                targets.retain(|&x| self.e[x].hp > 0);
                targets.sort_unstable();
                self.rng.shuffle(&mut targets);
                for x in targets.into_iter().take(2) {
                    self.ability_damage(i, id, x, n);
                }
            }
            Figurehead => {
                let mut targets = self.minions(i);
                targets.retain(|&x| {
                    let e = &self.e[x];
                    e.hp > 0
                        && !e.silent
                        && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                });
                if !targets.is_empty() {
                    let x = targets[self.rng.below(targets.len())];
                    self.reactions
                        .push_back(Reaction::TriggerRattle(i, x, self.e[x].order));
                }
            }
            Silo => {
                let n = self.source_attack(i, id).max(0).try_into().map_err(|_| 5)?;
                self.perform(i, id, RandomEnemy(n), k)?;
            }
            Spire => self.summon_from_tier(i, self.source_attack(i, id).clamp(0, 10) as i32, 1)?,
            AttackAsArmor => self.gain_armor(
                i,
                self.source_attack(i, id).max(0).try_into().map_err(|_| 5)?,
            ),
            RefundCrystal => self.p[i].max = (self.p[i].max + 1).min(self.p[i].mana_cap),
            SpiritEcho => {
                if self.living(i, id) {
                    self.return_minion(i, id, i, 0)?;
                } else if self.p[i].grave.contains(&id) && self.p[i].hand_space() > 0 {
                    self.p[i].grave.retain(|&x| x != id);
                    let old = &self.e[id];
                    self.e[id] = Piece {
                        known: true,
                        starting_owner: old.starting_owner,
                        face_replaced: old.face_replaced,
                        cost_origin: self.order,
                        ..Piece::new(old.f)
                    };
                    self.give_from(i, id, training::RETURN);
                }
            }
            ShuffleIgnite(n) => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc("SW_110")?;
                    self.e[x].spell_base_value = Some(n);
                    self.insert_shuffled(i, i, x, false);
                }
            }
            Fatespinner(buff, damage) => {
                let targets = [self.minions(i), self.minions(j)].concat();
                if buff {
                    for &x in &targets {
                        self.buff(x, 2, 2);
                    }
                }
                if damage {
                    let mut hits = Vec::new();
                    for x in targets {
                        hits.push(self.deal_from(i, id, x, 3));
                    }
                    if self.board_flags(i, id) & DRAIN != 0 {
                        self.drain_group(i, id, hits);
                    }
                }
            }
            SpellPowerWave => {
                self.perform(i, id, EnemyDamage(self.spell_base(i, id, 1), true), k)?
            }
            Obelisk => {
                if self
                    .minions(i)
                    .iter()
                    .filter(|&&x| self.e[x].name() == "ULD_703")
                    .count()
                    >= 3
                {
                    self.perform(i, id, RandomEnemy(5), k)?;
                }
            }
            EnemyMinionWave(n) => self.perform(i, id, EnemyDamage(self.spell(i, n), false), k)?,
            EnemySpellWave(n) => self.perform(i, id, EnemyDamage(self.spell(i, n), true), k)?,
            DecliningWave(n) => {
                let multiplier = self.spell_factor(i);
                self.perform(i, id, AllDamage(n * multiplier), k)?;
            }
            AllSpellDamage(n) => self.perform(i, id, AllDamage(self.spell(i, n)), k)?,
            ControlWave => {
                // Snapshot positions once per wave. Each hit is a separate death checkpoint.
                for target in self.all() {
                    self.reactions
                        .push_back(Reaction::SpellHit(i, id, target, 2));
                }
            }
            HitPlayedMinion | ShuffleDeadForOne | RememberFallen => return Err(5),
            GainSmallCopy(name) => {
                let x = self.alloc(name)?;
                self.e[x].imprint_growth(Some((1, 1)));
                self.e[x].set_cost(1);
                self.e[x].copied = true;
                self.give(i, x);
            }
            ExtraArmor => self.armor_reward(i, 2, true),
            ShuffleOneCostCopy(name) => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc(name)?;
                    self.e[x].set_cost(1);
                    self.insert_shuffled(i, i, x, false);
                }
            }
            CopyEnemyDeckCard => {
                let deck = &self.p[j].deck;
                if !deck.is_empty() {
                    let x = deck[self.rng.below(deck.len())];
                    self.copy_to_hand(i, x)?;
                }
            }
            PassSummon(_) | ShieldAlly => {
                let mut candidates = self.minions(i);
                candidates.retain(|&x| x != id && self.e[x].hp > 0);
                if !candidates.is_empty() {
                    let x = candidates[self.rng.below(candidates.len())];
                    if let PassSummon(c) = effect {
                        self.e[x].extra_mut().granted_rattles.push(Summon(c));
                    } else {
                        self.e[x].flags |= SHIELD;
                    }
                }
            }
            Pass(kind, count) => self.pass_grants(i, id, kind, count)?,
            OtherMinionsEffect(n)
            | EnemyEffect(n, _)
            | OthersDamage(n)
            | FriendlyFirstOthersDamage(n)
            | AllDamage(n)
            | AllCharacterDamage(n)
            | FriendlyFirstOtherCharactersDamage(n)
            | EnemyDamage(n, _) => self.damage_wave(i, id, effect, n),
            SummonMany(c, n) => {
                for offset in (0..n).rev() {
                    // Archived captain battlecries flank the source.
                    let pos = if self.single_turn.is_some() && self.e[id].name() == "CAP_106" {
                        self.p[i]
                            .board
                            .iter()
                            .position(|&x| x == id)
                            .map_or(usize::MAX, |k| k + usize::from(offset))
                    } else {
                        usize::MAX
                    };
                    self.spawn_by_card(i, i, c, pos)?;
                }
            }
            Gain(c) => {
                self.gain(i, c)?;
            }
            GiveSpells => {
                for seat in [i, j] {
                    let c = self.pick("any_spell", 1, true)?[0];
                    self.gain(seat, c)?;
                }
            }
            SetMaxAttack => {
                if self.living(i, id) && !self.e[id].silent && self.e[id].attack_due == self.turn {
                    let e = &mut self.e[id];
                    e.attack_due = 0;
                    e.penalty = 0;
                    e.atk = i32::MAX.into();
                }
            }
            AttackAllOthers => {
                self.reactions
                    .push_back(Reaction::AttackNext(i, id, self.e[id].order, vec![]));
                self.flush()?;
            }
            SummonDiscoveries | ReviveVictims => {
                for (offset, c) in self.e[id].extra().returns.clone().into_iter().enumerate() {
                    self.spawn_by_card(i, i, c, k.saturating_add(offset))?;
                }
            }
            PoolPair(pool) => {
                for (offset, c) in self.pick(pool, 2, true)?.into_iter().enumerate() {
                    self.spawn_by_card(i, i, c, k.saturating_add(offset))?;
                }
            }
            CorpsePool(cost, pool) => {
                if self.p[i].board.len() < 7 && self.spend_corpses(i, cost) {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, PoolEnd(pool)));
                }
            }
            MechBudget => {
                self.reactions
                    .push_back(Reaction::SummonBudget(i, id, 4, true, k));
            }
            SwapEnemyHand => {
                if let Some(pos) = self.p[i].board.iter().position(|&x| x == id) {
                    if let Some(x) = self.random_hand_minion(j) {
                        self.p[j].hand.retain(|&v| v != x);
                        self.return_minion(i, id, j, 0)?;
                        self.recruit(i, i, x, pos)?;
                    }
                }
            }
            PoolEnd(pool) => {
                if self.p[i].board.len() < 7 {
                    let c = self.pick(pool, 1, true)?[0];
                    self.summon_then(i, c, 1, reactions::GroupReward::None);
                }
            }
            DualSchool => {
                for pool in ["holy", "shadow"] {
                    let c = self.pick(pool, 1, true)?[0];
                    self.gain(i, c)?;
                }
            }
            FindMech | PastNature => {
                let key = if effect == FindMech {
                    "discover_mech"
                } else {
                    "past_nature"
                };
                let options = self.pick(&format!("{key}{}", self.role(i) + 1), 3, false)?;
                if !options.is_empty() {
                    self.offer_for(
                        i,
                        Choice::Gain(0, false),
                        id,
                        options.into_iter().map(|c| (c, 0)).collect(),
                    );
                }
            }
            FindGift(pool) => self.discover_gift(i, id, &format!("{pool}{}", self.role(i) + 1))?,
            GiftPair => self.generated_gift(
                i,
                id,
                &format!("gift_demon{}", self.role(i) + 1),
                gifts::Delivery::Pair,
            )?,
            RefreshMana(n) => self.p[i].refresh_mana(n),
            RefreshAttack => {
                let amount = self
                    .source_attack(i, id)
                    .clamp(0, i64::from(self.p[i].mana_cap));
                self.p[i].refresh_mana(amount as i32);
            }
            NextPowerFree => self.add_price(i, Price::FreePower),
            MinionsFive => self.add_price(i, Price::MinionsFive),
            DrawToThree => {
                self.draw_sequence(i, 3usize.saturating_sub(self.p[i].hand.len()) as i64)?
            }
            AbsorbDemon => unreachable!("demon entry needs its original stats"),
            NagaAtOne => {
                let c = self.pick("nespirah", 1, true)?[0];
                let x = self.alloc(c)?;
                self.e[x].fixed = Some(1);
                self.give(i, x);
            }
            FelBurst => {
                if self.living(i, id) {
                    self.e[id].hp = 0;
                    self.deaths()?;
                }
                // An assembled deathrattle already lost the carrier. Its
                // second, independent damage instruction still runs.
                self.reactions
                    .push_back(Reaction::Effect(i, id, EnemyDamage(2, true)));
            }
            TransformSeven | TransformFive => {
                if self.living(i, id) {
                    self.transform_from(
                        id,
                        if effect == TransformSeven {
                            "cycle7"
                        } else {
                            "cycle5"
                        },
                    )?;
                }
            }
            HealWounded(n) => self.capture_wounded(i, id, n),
            DiscountAllHand => {
                for &x in &self.p[i].hand {
                    self.e[x].discount += 1;
                }
            }
            AddSpellPower(n) => {
                if self.living(i, id) {
                    self.e[id].spell_bonus += n;
                }
            }
            DrawSecret => {
                self.tutor_matching(i, false, |e| matches!(e.f.card.play, Secret(_)));
            }
            SetAttackSeven => {
                if self.living(i, id) {
                    self.e[id].atk = 7;
                    self.e[id].turn_bonus = 0;
                    self.e[id].penalty = 0;
                }
            }
            BuffIdle | Blacksmith => {
                for x in self.minions(i) {
                    if x != id
                        && (effect == Blacksmith || self.e[x].last_declaration_turn != self.turn)
                    {
                        self.buff(x, 2, 2);
                    }
                }
            }
            WoundedAttack => {
                if self.living(i, id) {
                    let n = [self.characters(0), self.characters(1)]
                        .concat()
                        .iter()
                        .filter(|&&x| self.e[x].hp < self.e[x].max && self.e[x].hp > 0)
                        .count();
                    self.buff(id, n as i32, 0);
                }
            }
            SacrificeArmor => {
                if self.living(i, id) {
                    self.destroy_by(id, id);
                }
                self.gain_armor(i, 8);
            }
            TwoDreams => {
                for _ in 0..2 {
                    let c = spells::DREAMS[self.rng.below(spells::DREAMS.len())];
                    self.gain(i, c)?;
                }
            }
            RandomAttackThree => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, 3, 0);
                }
            }
            DiscardOpponentSpell => {
                let spells: Vec<_> = self.p[j]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "spell")
                    .collect();
                if !spells.is_empty() {
                    let x = spells[self.rng.below(spells.len())];
                    self.discard_hand_card(j, x);
                }
            }
            SilenceSelf => {
                if self.living(i, id) && self.silence_minion(id) {
                    self.observe(i, |w, _| w == Window::FriendlyShieldLost);
                }
            }
            HitFrozen => {
                for x in self.characters(j) {
                    if self.e[x].freeze {
                        self.ability_damage(i, id, x, 3);
                    }
                }
            }
            DrawIfTwoAttack => {
                if self.source_attack(i, id) >= 2 {
                    self.draw(i);
                }
            }
            AttackRandom(only_minions) => {
                if self.living(i, id) {
                    let mut v = if only_minions {
                        self.minions(j)
                    } else {
                        self.characters(j)
                    };
                    v.retain(|&x| self.e[x].hp > 0);
                    v.sort_unstable();
                    if !v.is_empty() {
                        let t = v[self.rng.below(v.len())];
                        self.combat(i, id, t)?;
                    }
                }
            }
            HatchWhelp | HatchGrown(_) => {
                let n = if let HatchGrown(n) = effect {
                    n
                } else {
                    self.e[id].progress
                };
                self.spawn_group(i, i, "CATA_210t", usize::MAX, |g, x| {
                    g.buff(x, n, n);
                    Ok(())
                })?;
            }
            Flutterwing => {
                if self.p[i].board.len() < 7 {
                    let c = self.pick("flutter", 1, true)?[0];
                    self.summon_dormant_group(i, c, k, 2)?;
                }
            }
            Tindral => self.perform(
                i,
                id,
                EnemyDamage(if i == self.active { 1 } else { 4 }, true),
                k,
            )?,
            RandomBonus => self.grant_bonus(i, id),
            ShuffleSelf => self.shuffle_amalgam(i, id),
            Ironborn => {
                if self.living(i, id) {
                    self.buff(id, 2, 2);
                    self.grant_bonus(i, id);
                }
            }
            Mirror => {
                if self.living(i, id) {
                    let copy = self.copy_current(i, id, usize::MAX)?;
                    if copy != 0 {
                        let marked = [id, copy][self.rng.below(2)];
                        self.e[marked].fragile = true;
                    }
                }
            }
            DistinctTribes => self.buff_tribes(i, 7, 1),
            RepeatThree => self.p[i].repeat_plays = 3,
            RepeatSchools => self.p[i].repeat_school = [true; 7],
            TopThree => self.play_top(i, 3)?,
            DrawMinion => {
                self.tutor(i, Option::None, false);
            }
            HighestMinion => {
                self.tutor(i, Option::None, true);
            }
            DrawTribes => {
                for tribe in ["beast", "dragon", "murloc"] {
                    self.tutor(i, Some(tribe), false);
                }
            }
            DrawBoth => {
                self.draw(i);
                self.draw(j);
            }
            RemoveEnemyTop => {
                if !self.p[j].deck.is_empty() {
                    self.p[j].deck.remove(0);
                }
            }
            NextTemporary => self.add_price(i, Price::Temporary),
            TemporaryTwos => {
                for c in self.pick("cycle2", 2, true)? {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, TemporaryCard(c)));
                }
            }
            TemporaryCard(c) => {
                self.gain_temporary(i, c, 0)?;
            }
            Biome => {
                let options = self.pick(&format!("biome{}", self.role(i) + 1), 3, false)?;
                self.names(Choice::Temporary(0), id, options);
            }
            SpellCurve => {
                for cost in 1..=3 {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, DrawSpellAtCost(cost)));
                }
            }
            DrawSpellAtCost(cost) => {
                self.tutor_matching(i, false, |e| e.f.kind == "spell" && e.local_cost() == cost);
            }
            NextDemon => self.add_price(i, Price::NextDemon),
            ThawMammoth => {
                if self.living(i, id) && self.e[id].dormant == 0 {
                    let e = &mut self.e[id];
                    e.fire_locked = false;
                    e.freeze = false;
                    e.freeze_through = 0;
                }
            }
            DiscardEnemyHand => {
                for &x in &self.p[j].hand {
                    self.reactions
                        .push_back(Reaction::Effect(j, x, DiscardCaptured));
                }
            }
            ReturnConsumed(owner, x) => {
                self.copy_to_hand(owner, x)?;
            }
            DiscardSelected(owner, x, entry) => {
                if self.p[owner].hand.contains(&x) && self.e[x].residence == entry {
                    self.discard_hand_card(owner, x);
                }
            }
            DiscardCaptured => {
                if self.p[i].hand.contains(&id) {
                    self.discard_hand_card(i, id);
                }
            }
            StartQuest(_) => self.start_quest(i, id),
            SchoolQuest => self.advance_quest(i, id, self.e[id].order, 1, 0)?,
            MurlocCave => self.p[i].murloc_caves += 1,
            LivingSpores => {
                for offset in 0..2 {
                    self.spawn_by_card(i, i, "UNG_999t2t1", k.saturating_add(offset))?;
                }
            }
            RiftBeast => {
                if self.p[i].board.len() < 7 {
                    let token = ["TLC_446t2", "TLC_446t3", "TLC_446t4"][self.rng.below(3)];
                    self.summon_then(i, token, 1, reactions::GroupReward::None);
                }
            }
            InstallDusk => self.p[i].dusk = true,
            DrawAddedCard => {
                self.tutor_matching(i, false, |e| e.starting_owner != Some(i));
            }
            PlaceGrave => {
                self.spawn(i, "TLC_433t2", k)?;
            }
            GiveHeroSourceAttack => {
                self.e[self.p[i].hero].atk += self.attack(i, id);
            }
            SummonRedeemer => {
                if self.living(i, id) {
                    let stats = (self.attack(i, id), self.e[id].hp);
                    self.spawn_group(i, i, "CATA_478t", usize::MAX, |g, child| {
                        let e = &mut g.e[child];
                        e.atk = stats.0;
                        e.hp = stats.1;
                        e.max = stats.1;
                        Ok(())
                    })?;
                    self.refresh_team(i);
                }
            }
            HandAttack => {
                for &x in &self.p[i].hand {
                    if matches!(self.e[x].f.kind, "minion" | "weapon") {
                        self.e[x].gain_stats(2, 0);
                    }
                }
            }
            DragonBreath => {
                let atk = self.source_attack(i, id);
                let spell = self.alloc("CATA_464t")?;
                self.e[spell].spell_base_value = Some(atk.max(0).try_into().map_err(|_| 4)?);
                self.give(i, spell);
            }
            SleepPlayed => {
                if self.living(i, id) && self.e[id].dormant == 0 {
                    self.buff(id, 3, 3);
                    self.e[id].dormant = 1;
                    self.refresh_team(i);
                }
            }
            DiscountFel => {
                for &x in &self.p[i].hand {
                    let e = &mut self.e[x];
                    if e.f.kind == "spell" && e.f.school == "fel" {
                        e.discount += 1;
                    }
                }
            }
            BuffTaunts => {
                for &x in &self.p[i].hand {
                    let e = &mut self.e[x];
                    if e.f.kind == "minion" && e.has(TAUNT) {
                        e.gain_stats(2, 2);
                    }
                }
            }
            UndeadHandBuff | DemonHandBuff | BuffHand(_, _) => self.buff_held_minions(i, effect),
            BuffDeckTop => {
                let selected: Vec<_> = self.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion")
                    .take(3)
                    .collect();
                for x in selected {
                    self.buff(x, 4, 4)
                }
            }
            BuffSelf(a, h) => {
                if self.living(i, id) {
                    self.buff(id, a, h)
                }
            }
            BuffDraw => {
                if self.living(i, id) {
                    self.buff(id, 1, 1)
                }
                self.draw(i);
            }
            Survivor => {
                if self.living(i, id) {
                    self.buff(id, 0, 6);
                    self.e[id].flags |= TAUNT
                }
            }
            Grant(flags) => {
                if self.living(i, id) {
                    self.e[id].flags |= flags
                }
            }
            DoubleStats => {
                if self.living(i, id) && self.e[id].dormant == 0 {
                    self.buff(id, self.attack(i, id), self.e[id].hp);
                }
            }
            FelForHealth => {
                for c in self.pick("fel_stone", 2, true)? {
                    let x = self.gain(i, c)?;
                    self.e[x].pay_health = true;
                }
            }
            DoubleHealth => {
                if self.living(i, id) {
                    self.buff(id, 0, self.e[id].hp)
                }
            }
            DoubleAttack => {
                if self.living(i, id) {
                    self.buff(id, self.attack(i, id), 0)
                }
            }
            AttackPlayed(_) | SilenceAndDestroy | TinyOpponent | RebornOpponent | StoneSummon
            | FillSpellTier | ArmorFromSpellCost | StatsFromSpellCost | HitHeroFromSpellCost
            | FrogTutor => return Err(5),
            TutorSpellCost(n) => {
                self.tutor_matching(i, false, |e| e.f.kind == "spell" && e.local_cost() == n);
            }
            OgreGrant => {
                if self.living(i, id) {
                    self.e[id].flags |= if self.rng.below(2) == 0 {
                        SHIELD
                    } else {
                        DRAIN
                    };
                }
            }
            Reflexes(_) | Cactus => self.historical_discovery(i, id, effect)?,
            HoundTheft => {
                if self.living(i, id) {
                    for t in self.minions(j) {
                        self.stat_theft(id, t);
                    }
                }
            }
            DrawOriginal(x, residence) => {
                if self.e[x].residence == residence && self.p[i].deck.contains(&x) {
                    self.p[i].deck.retain(|&j| j != x);
                    self.draw_id(i, x);
                }
            }
            AdvanceWildseeds => self.advance_wildseeds(i),
            ShatterCrystals => {
                let p = &mut self.p[j];
                p.max = 0;
                p.mana = p.temp;
                p.locked = 0;
            }
            BoarSword => {
                if self.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.name == "SW_075")
                    .count()
                    >= 10
                {
                    self.perform(i, id, Equip("SW_075t"), k)?;
                }
            }
            SunkenSentry => {
                if self.p[i].deck.len() < 99 {
                    let x = self.alloc("TSC_919t")?;
                    self.p[i].deck.push(x);
                }
            }
            FanSpirit(n) => self.summon_sized(i, "ETC_522t", n, n)?,
            CopyEqualAttack => return Err(5),
            DiscountAndRepeat => {
                let key = self.class_pool(i, "key_spells")?;
                let cards = self.pick(key, 3, false)?;
                self.offer_for(
                    i,
                    Choice::DiscountAndRepeat,
                    id,
                    cards.into_iter().map(|c| (c, 0)).collect(),
                );
            }
            Excavate => self.excavate(i)?,
            PowerArmor => self.p[i].extra_mut().power_armor += 1,
            Sludge => self.sludge(i, id, false),
            ReturnSpells | RecoverSpells => {
                for record in self.e[id].extra().targeted.clone() {
                    if effect == ReturnSpells && self.p[i].deck.len() >= 99 {
                        break;
                    }
                    let x = record.create(self)?;
                    self.e[x].copied = true;
                    if effect == ReturnSpells {
                        self.insert_shuffled(i, i, x, false);
                    } else {
                        self.give(i, x);
                    }
                }
            }
            ShufflePrimes => {
                let mut picks = vec![];
                for _ in 0..3 {
                    picks.push((
                        history::primes::PRIMES[self.rng.below(history::primes::PRIMES.len())],
                        Option::None,
                    ));
                }
                self.shuffle_generated(i, i, picks.into_iter())?;
            }
            PrimeMurloc => {
                if self.p[i].board.len() < 7 {
                    let c = self.pick("prime_murlocs", 1, true)?[0];
                    self.spawn_group(i, i, c, usize::MAX, |g, x| {
                        g.e[x].flags |= SHIELD;
                        Ok(())
                    })?;
                }
            }
            PrimeDraw => {
                if let Some(x) = self.tutor_matching(i, false, |e| e.f.kind == "spell") {
                    self.e[x].discount += 3;
                }
            }
            TreasureFire => self.perform(i, id, RandomEnemy(self.spell(i, 8)), k)?,
            StarCollision => {
                self.perform(i, id, EnemyDamage(self.spell(i, 5), true), k)?;
            }
            TideBlade => {
                if self.p[i].weapon == id && self.e[id].dur > 0 {
                    self.ability_damage(i, id, self.p[1 - i].hero, 2);
                    self.spend_durability(i, id);
                }
            }
            StitchSummon(c, second, last) => {
                self.spawn_group(i, i, c, k, |g, x| {
                    if let Some(next) = second {
                        g.e[x].extra_mut().granted_rattles.push(StitchSummon(
                            next,
                            last,
                            Option::None,
                        ));
                    }
                    Ok(())
                })?;
            }
            RatSleep => self.return_rat(i, id, k)?,
            Seed => self.seed_flower(i, id, k)?,
            ReviveFlower => {
                if self.living(i, id) && self.e[id].name() == "UNG_065t" && self.e[id].dormant != 0
                {
                    self.transform_into(id, "UNG_065")?;
                    self.e[id].entered = self.turn;
                }
            }
            EvolveAttacker(entry) => {
                if self.living(i, id)
                    && self.e[id].residence == entry
                    && !self.e[id].silent
                    && self.e[id].dormant == 0
                {
                    self.adapt_offer(i, id, entry, 1, Option::None);
                }
            }
            IntoSand => self.into_sand(i, id)?,
            FirePortal => {
                for _ in self.p[i].board.len()..7 {
                    self.spawn(i, "BAR_914t3", usize::MAX)?;
                }
            }
            OpenLens => {
                self.spawn(i, "GDB_136t", k)?;
            }
            AbsorbSpell(source) => {
                self.e[id].extra_mut().stored = Some(self.e[source].name());
                self.e[id].extra_mut().absorbed = Some(source);
            }
            Aegwynn => self.p[i].extra_mut().aegwynn += 1,
            RaiseSpellKills(spell) => {
                for c in self.e[spell].extra().spell_kills.clone() {
                    self.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            BloodBoil(target, order) => {
                let e = &self.e[target];
                if e.dormant == 0
                    && self.p.iter().any(|p| p.board.contains(&target))
                    && e.hp > 0
                    && e.extra().infections.contains(&(i, id, order))
                {
                    self.ability_damage(i, id, target, 2);
                    self.deaths()?;
                }
            }
            ImpMaster => {
                let pos = self.p[i]
                    .board
                    .iter()
                    .position(|&x| x == id)
                    .map_or(usize::MAX, |k| k + 1);
                self.ability_damage(i, id, id, 1);
                self.spawn_by_card(i, i, "EX1_598", pos)?;
                self.deaths()?;
            }
            MirrorStrike(target, attacker_entry, copy_entry) => {
                if self.living(i, id)
                    && self.living(1 - i, target)
                    && self.e[id].residence == attacker_entry
                    && self.e[target].residence == copy_entry
                    && self.e[id].dormant == 0
                    && self.e[target].dormant == 0
                {
                    self.combat(i, id, target)?;
                }
            }
            UnspentBuff => {
                if self.living(i, id) && self.p[i].mana > 0 {
                    self.buff(id, 1, 2);
                }
            }
            NagaSwitch(spell) => {
                if self.living(i, id)
                    && !self.e[id].silent
                    && self.e[id].progress == i32::from(spell)
                {
                    self.e[id].progress = i32::from(!spell);
                    if self.e[id].name() == "TSC_620" {
                        self.p[i].refresh_mana(2);
                    } else {
                        self.perform(i, id, RandomEnemy(2), k)?;
                        if spell {
                            self.tutor(i, Some("naga"), false);
                        } else {
                            self.tutor_matching(i, false, |e| e.f.kind == "spell");
                        }
                    }
                }
            }
            ManaAddict => {
                if self.living(i, id) {
                    self.e[id].turn_bonus += 2;
                }
            }
            WindThisTurn => {
                if self.living(i, id) {
                    self.e[id].extra_mut().wind_turn = Some(self.turn);
                }
            }
            RandomStartSpell => {
                self.cast_pool_sequence(i, "any_spell", 1)?;
            }
            MageArcanePair => {
                let pool: Vec<_> = book().pools["sands9"]
                    .iter()
                    .copied()
                    .filter(|c| book().faces[c].school == "arcane")
                    .collect();
                for _ in 0..2 {
                    if !pool.is_empty() {
                        let c = pool[self.rng.below(pool.len())];
                        self.gain_temporary(i, c, 0)?;
                    }
                }
            }
            DiscountLargestShadow => {
                let mut rows: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "spell" && self.e[x].f.school == "shadow")
                    .collect();
                if let Some(max) = rows.iter().map(|&x| self.cost(i, x)).max() {
                    rows.retain(|&x| self.cost(i, x) == max);
                    let x = rows[self.rng.below(rows.len())];
                    self.e[x].discount += 3;
                }
            }
            CopyFrostSpells => {
                for x in self.p[i].hand.clone() {
                    let f = self.e[x].f;
                    if f.kind == "spell" && f.school == "frost" {
                        self.copy_to_hand(i, x)?;
                    }
                }
            }
            CopyDualSpell => {
                if let Some(c) = self.e[id].extra().stored {
                    self.gain(i, c)?;
                }
            }
            GrowingFrog => {
                self.e[id].progress += 1;
                let bonus = self.e[id].progress - 1;
                self.spawn_group(i, i, "WW_010hexfrog", usize::MAX, |g, y| {
                    g.buff(y, bonus, bonus);
                    Ok(())
                })?;
            }
            WishLegend => {
                let key = self.class_pool(i, "well_legend")?;
                let c = self.pick(key, 1, true)?[0];
                let x = self.gain(i, c)?;
                self.e[x].set_cost(1);
            }
            CombineMechs => self.combine_mechs(i, id)?,
            BeastByAttack => {
                if self.p[i].board.len() < 7 {
                    let n = self.source_attack(i, id);
                    let rows: Vec<_> = book().pools["old_beasts"]
                        .iter()
                        .copied()
                        .filter(|c| i64::from(book().faces[c].cost) == n)
                        .collect();
                    if !rows.is_empty() {
                        let c = rows[self.rng.below(rows.len())];
                        self.spawn_by_card(i, i, c, k)?;
                    }
                }
            }
            LureEnemy => self.lure_enemy(i)?,
            GrowStalks => {
                for x in self.minions(i) {
                    if self.e[x].f.card.trigger == Some((Window::End, StalkShot))
                        && !self.e[x].silent
                        && self.e[x].hp > 0
                    {
                        self.e[x].progress += 1;
                    }
                }
            }
            StalkShot => {
                if self.living(i, id) && !self.e[id].silent {
                    self.perform(i, id, RandomEnemy(2 + self.e[id].progress), k)?;
                }
            }
            FeedOnDeath => unreachable!("resolved with the original death"),
            RegrowHeads => {
                if self
                    .minions(i)
                    .into_iter()
                    .any(|x| self.e[x].name() == "TSC_950" && self.e[x].hp > 0)
                {
                    for offset in 0..2 {
                        self.spawn_by_card(i, i, "TSC_950t", k.saturating_add(offset))?;
                    }
                }
            }
            DigestParent => self.digest_parent(id),
            SpitOut(c) => self.spawn_by_card(i, j, c, usize::MAX)?,
            CrewMember(c) => {
                let x = self.gain(i, c)?;
                self.e[x].set_cost(1);
            }
            Orchestra => {
                for effect in [Draw(2), DiscardRandom, MillOne] {
                    for owner in [i, j] {
                        for _ in 0..if effect == Draw(2) { 1 } else { 2 } {
                            self.reactions
                                .push_back(Reaction::Effect(owner, id, effect));
                        }
                    }
                }
            }
            MillOne => self.mill(i, 1, false),
            SwapDancer => self.swap_dancer(i, id, k, Option::None)?,
            SwapHeld(x) => self.swap_dancer(i, id, k, Some(x))?,
            RecallDiscard => self.recall_discard(i, k)?,
            RestoreWeapon(x) => self.restore_weapon(i, x)?,
            SummonDiscard(x) => {
                if self.p[i].board.len() < 7 {
                    let y = self.alloc(self.e[x].name())?;
                    self.e[y] = Piece {
                        known: false,
                        copied: true,
                        ..self.e[x].physical_copy()
                    };
                    self.recruit(i, i, y, k)?;
                }
            }
            TinyFromHand => {
                if self.p[i].board.len() < 7 {
                    if let Some(x) = self.random_hand_minion(i) {
                        self.p[i].hand.retain(|&y| y != x);
                        self.set_stats(x, 1, 1);
                        self.recruit(i, i, x, k)?;
                    }
                }
            }
            ShuffleToOpponent => {
                if self.p[i].grave.contains(&id) && self.p[j].deck.len() < 99 {
                    self.p[i].grave.retain(|&x| x != id);
                    self.insert_shuffled(i, j, id, true);
                } else if self.living(i, id) {
                    self.shuffle_minion_into(i, id, j);
                }
            }
            JadeDisplay => {
                self.p[i].extra_mut().jade_displays += 1;
                self.refresh_team(i);
                self.perform(i, id, ShuffleCopies("TOY_803", 2, false), k)?;
            }
            GrowingCopy(bottom) => self.grow_into_deck(i, id, bottom)?,
            RepeatFlurry(damage, left) => self.flurry_wave(i, id, damage, left)?,
            TeamAttack(n) => {
                for x in self.minions(i) {
                    self.buff(x, n, 0);
                }
            }
            SummonOnes => {
                for _ in 0..2 {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, PoolEnd("amalgam_one")));
                }
            }
            TeamHealth => {
                for x in self.minions(i) {
                    if x != id {
                        self.buff(x, 0, 1)
                    }
                }
            }
            CopyPlayed => return Err(5),
            FreezeSelf => {
                if self.living(i, id) {
                    self.freeze_target(id);
                }
            }
            SentinelBuff => {
                let candidates: Vec<_> = self
                    .minions(i)
                    .into_iter()
                    .filter(|&x| self.e[x].hp > 0)
                    .collect();
                if let Some(x) = self.sample(&candidates, 1).first() {
                    self.buff(*x, 3, 3);
                }
            }
            ShuffleHeld => {
                if self.p[i].hand.len() > 1 {
                    self.rng.shuffle(&mut self.p[i].hand);
                    for &x in &self.p[i].hand {
                        self.e[x].known = false;
                    }
                }
            }
            DestroyWeaker => {
                if self.living(i, id) {
                    let attack = self.attack(i, id);
                    let mut targets: Vec<_> = self
                        .all()
                        .into_iter()
                        .filter(|&x| self.e[x].hp > 0 && self.attack(self.side(x), x) < attack)
                        .collect();
                    targets.sort_unstable();
                    if !targets.is_empty() {
                        let x = targets[self.rng.below(targets.len())];
                        self.destroy_by(id, x);
                    }
                }
            }
            BuffRandomAlly => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, 1, 1)
                }
            }
            Priestess => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, 0, 1);
                }
            }
            Banshee => {
                let mut choices = self.minions(i);
                choices.retain(|&x| x != id && self.e[x].hp > 0 && self.e[x].tribe("undead"));
                choices.sort_unstable();
                if !choices.is_empty() {
                    let x = choices[self.rng.below(choices.len())];
                    self.buff(x, 2, 1);
                }
            }
            GivePair(c, opponent) => {
                for _ in 0..2 {
                    self.gain(if opponent { j } else { i }, c)?;
                }
            }
            OpponentToken(c) => self.spawn_by_card(i, j, c, usize::MAX)?,
            ReturnCaster => {
                if self.living(i, id) {
                    self.return_minion(i, id, i, 0)?;
                }
            }
            DiscountDragons => {
                for &x in &self.p[i].hand {
                    if self.e[x].tribe("dragon") {
                        self.e[x].discount += 4;
                    }
                }
            }
            BuffHeldBeast | DiscountHeldBeast => {
                let cards: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("beast"))
                    .collect();
                if !cards.is_empty() {
                    let x = cards[self.rng.below(cards.len())];
                    if effect == DiscountHeldBeast {
                        self.e[x].discount += 1;
                    } else {
                        self.e[x].gain_stats(1, 1);
                    }
                }
            }
            DrawPerTreant => {
                let n = self
                    .minions(i)
                    .iter()
                    .filter(|&&x| book().treant_family.contains(self.e[x].name()))
                    .count();
                self.draw_sequence(i, n as i64)?;
            }
            BuffBeasts => {
                for x in self.minions(i) {
                    if self.e[x].tribe("beast") {
                        self.buff(x, 1, 1);
                    }
                }
            }
            DestroyOneEach => {
                for owner in [i, j] {
                    if let Some(x) = self.random_minion(owner, 0) {
                        self.destroy_by(id, x);
                    }
                }
            }
            SummonIfAlive(c) => {
                if self.living(i, id) {
                    self.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            DestroyBottom(n) => self.mill(i, n, true),
            SetEnemiesOne => {
                for x in self.minions(j) {
                    let e = &mut self.e[x];
                    e.atk = 1;
                    e.hp = 1;
                    e.max = 1;
                }
            }
            DrawIfManaLeft => {
                if self.p[i].mana > 0 {
                    self.draw(i);
                }
            }
            BuffOtherDamaged => {
                let mut candidates = self.minions(i);
                candidates.retain(|&x| x != id && self.e[x].hp > 0 && self.e[x].hp < self.e[x].max);
                candidates.sort_unstable();
                if !candidates.is_empty() {
                    let x = candidates[self.rng.below(candidates.len())];
                    self.buff(x, 2, 2);
                }
            }
            DiscountShadow => {
                let eligible: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "spell" && self.e[x].f.school == "shadow")
                    .collect();
                if let Some(&x) = self.sample(&eligible, 1).first() {
                    self.e[x].discount += 2;
                }
            }
            SacrificeRight => self.sacrifice_right(i, id)?,
            SoldierGift => self.soldier_reward(i, id)?,
            SplitEnemy(n) => self.split_hits(i, id, n)?,
            DiscountOpposingCopies => {
                for &x in &self.p[i].hand {
                    if self.e[x].copied {
                        self.e[x].discount += 1;
                    }
                }
            }
            HistoricalRattles(n) => self.historical_rattles(i, n)?,
            Secret(s) => self.set_secret(i, id, s),
            DrawCheaper => {
                if let Some(x) = self.draw(i) {
                    self.e[x].discount += 2;
                }
            }
            HatchThief => {
                self.spawn_group(i, i, "TLC_831t", usize::MAX, |g, child| {
                    let mut stolen = 0;
                    for x in g.all() {
                        if x != child && g.e[x].hp > 0 {
                            g.buff(x, 0, -1);
                            stolen += 1;
                        }
                    }
                    g.buff(child, 0, stolen);
                    Ok(())
                })?;
            }
            CopyHeldRattle => {
                let eligible: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| {
                        let e = &self.e[x];
                        e.name() != self.e[id].name()
                            && e.f.kind == "minion"
                            && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                    })
                    .collect();
                if let Some(&x) = self.sample(&eligible, 1).first() {
                    self.copy_to_hand(i, x)?;
                }
            }
            ArchmageFireball => {
                // Death history includes this carrier on death but not on an extra live trigger.
                let other_deaths = self.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.name == "JAIL_974")
                    .count();
                if other_deaths >= 4 + usize::from(self.p[i].grave.contains(&id)) {
                    let fireball = self.alloc("CS2_029")?;
                    self.cast_random_target(i, fireball, casting::Preference::Enemy)?;
                }
            }
            MummyAttack => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, 1, 0);
                }
            }
            ReturnMagnets => {
                for c in self.e[id].extra().magnets.clone() {
                    self.gain(i, c)?;
                }
            }
            Security => draws::Group::start(self, i, id, 1, draws::Reward::Security)?,
            AnnoyTrio => {
                for offset in 0..3 {
                    self.spawn_by_card(i, i, "CORE_GVG_085", k.saturating_add(offset))?;
                }
            }
            Dredge => {
                let owner = if self.rule_name(id) == "TID_700" {
                    1 - i
                } else {
                    i
                };
                let deck = &self.p[owner].deck;
                let mut bottom = deck[deck.len().saturating_sub(3)..].to_vec();
                if bottom.len() > 1 {
                    bottom = self.sample(&bottom, bottom.len());
                }
                if !bottom.is_empty() {
                    let options = bottom.into_iter().map(|x| (self.e[x].name(), x)).collect();
                    self.offer_for(i, Choice::DeckTop(owner), id, options);
                }
            }
            SummonAcolytes => {
                for c in self.pick("cycle1", 2, true)? {
                    self.summon_then(i, c, 1, reactions::GroupReward::None);
                }
            }
            BuffStealthAttacker => return Err(5), // Requires the original attacker's presence.
            DiscountHandThree => {
                let n = self.p[i].hand.len();
                if n != 0 {
                    let x = self.p[i].hand[self.rng.below(n)];
                    self.e[x].discount += 3;
                }
            }
            CopyAdjacentRattles => self.copy_adjacent_rattles(i, id),
            RecoverDiscards => {
                for &discarded in &self.e[id].extra().discarded_cards {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, RecoverBase(discarded)));
                }
            }
            RecoverBase(discarded) => self.recover_discard(i, discarded)?,
            ReleasePrison => self.release_prison(i, id)?,
            PlayPrisonDiscard => self.queue_playback(i, id, false),
            DiscardLinked | DiscardFrom(..) => {
                let link = Some(if let DiscardFrom(x, order) = effect {
                    (x, order)
                } else {
                    (id, self.e[id].order)
                });
                let linked: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].extra().discard_link == link)
                    .collect();
                for x in linked {
                    self.discard_hand_card(i, x);
                }
            }
            ArmorAndAttack => {
                self.gain_armor(i, 1);
                if self.living(i, id) {
                    self.buff(id, 1, 0);
                }
            }
            Armor(n) => self.gain_armor(
                i,
                n + if self.p[i].power == id {
                    self.p[i].extra().power_armor
                } else {
                    0
                },
            ),
            HealAllies(n) => self.heal_group(i, self.characters(i), n, false),
            EmptyCrystals => {
                for p in &mut self.p {
                    p.max = (p.max + 1).min(p.mana_cap)
                }
            }
            BreakWeapon => self.break_weapon(j),
            NextWeapon => self.add_price(i, Price::NextWeapon),
            ImproveWeapon => {
                let w = self.p[i].weapon;
                if w != 0 {
                    self.e[w].atk += 1;
                    self.e[w].dur += 1;
                }
            }
            DiscountSpell => self.add_price(i, Price::NextSpell(1)),
            TaxSpell => self.p[j].next_tax += 1,
            Draw(n) => self.draw_sequence(i, i64::from(n))?,
            OpponentDraw(n) => self.draw_sequence(j, i64::from(n))?,
            GrantRush => self.e[id].flags |= RUSH,
            BuffOtherAttack => {
                for x in self.minions(i) {
                    if x != id {
                        self.buff(x, 1, 0);
                    }
                }
            }
            ReleaseCaptive(x, link) => {
                let owner = self.side(x);
                if self.living(owner, x) && self.e[x].captivity == link && self.e[x].dormant > 0 {
                    self.e[x].dormant = 0;
                    self.e[x].captivity = 0;
                    self.e[x].entered = self.turn;
                    self.refresh_team(owner);
                    self.capture(owner, x, Window::Awaken);
                }
            }
            Wake => {
                if self.e[id].dormant != 0 {
                    if self.e[id].name() == "BT_850" {
                        if !self.living(i, id) {
                            return Ok(());
                        }
                        for x in self.all() {
                            self.destroy_by(id, x);
                        }
                    }
                    self.e[id].dormant = 0;
                    self.e[id].entered = self.turn;
                    self.refresh_team(i);
                }
            }
            ReleaseJar => {
                if let Some(material) = self.e[id].extra().stored_material.clone() {
                    for _ in 0..self.summon_quantity(i) {
                        if self.p[i].board.len() >= 7 {
                            break;
                        }
                        let x = self.alloc(material.name())?;
                        self.e[x] = material.physical_copy();
                        self.summon(i, x, usize::MAX)?;
                    }
                }
            }
            Summon(c) => {
                self.spawn_by_card(i, i, c, usize::MAX)?;
            }
            HatchStored(index) => {
                // Hatch on the right, even on manual activation. Freeze the
                // multiplier now and let each copy finish before its sibling.
                for _ in 0..self.summon_quantity(i) {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, SummonStoredCopy(index)));
                }
            }
            SummonStoredCopy(index) => {
                if self.p[i].board.len() < 7 {
                    let old = self.stored_minions[index].clone();
                    let copy = self.alloc(old.name())?;
                    self.e[copy] = Piece {
                        attacks: 0,
                        freeze: false,
                        end_copies: 0,
                        cost_origin: self.order,
                        ..old.physical_copy()
                    };
                    self.summon(i, copy, k)?;
                }
            }
            Frontier(a) => a.resolve(self, i, id, k)?,
            Coghammer => {
                if let Some(x) = self.random_minion(i, 0) {
                    self.e[x].flags |= SHIELD | TAUNT;
                }
            }
            SummonAtPosition(c, n) => {
                for _ in 0..n {
                    self.spawn_by_card(i, i, c, k)?;
                }
            }
            SummonAtSource(c) => {
                self.spawn_by_card(i, i, c, k)?;
            }
            SummonPair(c) => {
                for _ in 0..2 {
                    self.spawn_by_card(i, i, c, k)?;
                }
            }
            Dreadseed => {
                // Each request rolls once if space remains. Summon multipliers
                // duplicate the selected seed, not the random selection.
                const SEEDS: [Name; 3] = ["EDR_840t", "EDR_840t1", "EDR_840t2"];
                if self.p[i].board.len() < 7 {
                    let seed = SEEDS[self.rng.below(SEEDS.len())];
                    self.spawn_by_card(i, i, seed, k)?;
                }
            }
            FromPool(pool) => {
                if self.p[i].board.len() >= 7 && pool != "past_minion" {
                    return Ok(());
                }
                let c = self.pick(pool, 1, true)?[0];
                self.spawn_by_card(i, i, c, k)?;
            }
            FollowGhost | FollowFuse | FollowEvidence | FollowFootsteps => {
                self.follow_hand(i, id, effect)?
            }
            CoilSpell => {
                let opts = self.pick(&format!("coil{}", self.role(i) + 1), 3, false)?;
                self.offer_for(
                    i,
                    Choice::TopSpell,
                    id,
                    opts.into_iter().map(|c| (c, 0)).collect(),
                );
            }
            DiscoverMana => {
                let key = format!("scavenger{}.{}", self.role(i) + 1, self.p[i].mana);
                if book()
                    .pools
                    .get(key.as_str())
                    .is_some_and(|p| !p.is_empty())
                {
                    self.discover(i, id, &key)?;
                }
            }
            SummonForHand => {
                if self.p[i].board.len() < 7 {
                    if let Some(&c) = self
                        .pick(&format!("cycle{}", self.p[i].hand.len()), 1, true)?
                        .first()
                    {
                        self.spawn_by_card(i, i, c, usize::MAX)?;
                    }
                }
            }
            MageSpells => {
                for c in self.pick("mage_spells", 2, true)? {
                    self.gain(i, c)?;
                }
            }
            ElementalDiscount => {
                let c = self.pick("herald_elemental", 1, true)?[0];
                let x = self.gain(i, c)?;
                self.e[x].discount += 3;
            }
            RandomDamageBatch(count, n) | HitMinions(count, n) => {
                let mut targets = if matches!(effect, HitMinions(..)) {
                    self.minions(j)
                } else {
                    self.characters(j)
                };
                targets.retain(|&x| self.e[x].hp > 0);
                targets.sort_unstable();
                if targets.len() > count {
                    targets = self.sample(&targets, count);
                }
                for t in targets {
                    self.ability_damage(i, id, t, n);
                }
            }
            NoNeutralDeath(donor) => {
                if self.no_neutral(i)? {
                    self.perform(i, id, book().borrowed_death(donor), k)?;
                }
            }
            NoNeutralSentry | NoNeutralBruiser => {
                if self.no_neutral(i)? {
                    let follow = if effect == NoNeutralSentry {
                        SummonMany("JAIL_035", 2)
                    } else {
                        GainDiscounted("bruiser", 2)
                    };
                    self.perform(i, id, follow, k)?;
                }
            }
            GainDiscounted(key, n) => {
                let mut options = book().pools[key].clone();
                options.retain(|&name| name != self.e[id].name());
                let c = options[self.rng.below(options.len())];
                let x = self.gain(i, c)?;
                self.e[x].discount = n;
            }
            CoinForActive => {
                self.gain(self.active, "GAME_005")?;
            }
            TakeNewHandCards => {
                for &x in &self.p[j].hand {
                    if self.e[x].hand_entry_turn == self.turn {
                        self.reactions
                            .push_back(Reaction::TakeFromHand(i, x, self.e[x].residence));
                    }
                }
            }
            CastMageSecret => {
                let name = self.pick("mage_secrets", 1, true)?[0];
                self.cast_stored(i, name)?;
            }
            CoinsForOpponent => {
                for _ in 0..self.p[j].hand_space() {
                    self.gain(j, "GAME_005")?;
                }
            }
            DamageGrowth | DeathDamage(_) => unreachable!("requires the original death batch"),
            ImmunityUntilStart => self.e[self.p[i].hero].immune_until_start = true,
            HeroAttack(n) => self.e[self.p[i].hero].turn_bonus += n,
            DrawSpell => {
                self.tutor_matching(i, false, |e| e.f.kind == "spell");
            }
            TankCopies => {
                if self.living(i, id) {
                    for _ in 0..2 {
                        self.copy_current(i, id, usize::MAX)?;
                    }
                }
            }

            HealthPerHand => {
                if self.living(i, id) {
                    self.buff(id, 0, self.p[i].hand.len() as i64);
                }
            }
            GrowPerWounded => {
                if self.living(i, id) {
                    let n = self
                        .all()
                        .into_iter()
                        .filter(|&x| self.e[x].hp < self.e[x].max)
                        .count() as i32;
                    self.buff(id, 2 * n, 2 * n);
                }
            }
            ProtectSmall => {
                for x in self.minions(i) {
                    if x != id && self.attack(i, x) <= 2 {
                        self.buff(x, 1, 1);
                        self.e[x].flags |= TAUNT;
                    }
                }
            }
            CopyCheapestBeast => {
                let mut beasts: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("beast"))
                    .collect();
                if let Some(low) = beasts.iter().map(|&x| self.quoted_cost(i, x)).min() {
                    beasts.retain(|&x| self.quoted_cost(i, x) == low);
                    let index = if beasts.len() == 1 {
                        0
                    } else {
                        self.rng.below(beasts.len())
                    };
                    self.copy_to_hand(i, beasts[index])?;
                }
            }
            DiscardTwice => {
                for _ in 0..2 {
                    self.reactions
                        .push_back(Reaction::Effect(i, id, DiscardRandom));
                }
            }
            NextDemonFree => self.add_price(i, Price::FreeDemon),
            FillOpponent => {
                for name in self.pick("cycle1", 7 - self.p[j].board.len(), true)? {
                    self.spawn_by_card(i, j, name, usize::MAX)?;
                }
            }
            CopySelf => self.copy_self(i, id, k)?,
            DamageEndpoints(base) => self.damage_endpoints(i, id, base),
            RushOthers => {
                for x in self.minions(i) {
                    if x != id {
                        self.e[x].flags |= RUSH;
                    }
                }
            }
            Kodo(high) => {
                let mut targets = self.minions(j);
                let score = |x| {
                    if high {
                        self.attack(j, x)
                    } else {
                        -self.attack(j, x)
                    }
                };
                if let Some(best) = targets.iter().map(|&x| score(x)).max() {
                    targets.retain(|&x| score(x) == best);
                    targets.sort_unstable();
                    let t = targets[self.rng.below(targets.len())];
                    self.destroy_by(id, t);
                }
            }
            DrawPlayed => {
                for c in self.p[i].played_names.clone() {
                    self.tutor_matching(i, false, |e| e.name() == c);
                }
            }
            UnlockOverload => {
                let p = &mut self.p[i];
                p.mana += p.locked;
                p.locked = 0;
                p.owed = 0;
            }
            ExcessAttack => {
                if self.living(i, id) {
                    if let Some(t) = self.random_minion(j, 0) {
                        self.begin_attack(i, id, t, true)?;
                    }
                }
            }
            RecruitMurlocs => self.recruit_murlocs(i)?,
            Dinolocs => {
                let mut delivered = Vec::with_capacity(3);
                for offset in 0..3 {
                    self.spawn_group(i, i, "TLC_240t", k.saturating_add(offset), |_, x| {
                        delivered.push(x);
                        Ok(())
                    })?;
                }
                for x in delivered {
                    self.grant_bonus(i, x);
                }
            }
            SplitEnemyMinions(n) => self.split_damage(i, id, n, HitTargets::EnemyMinions)?,
            DiscountedFire => {
                for c in self.pick("plume", 1, true)? {
                    let x = self.gain(i, c)?;
                    self.e[x].discount = 3;
                }
            }
            DiscoverRepeatSpell => {
                let cards = self.pick(&format!("architect{}", self.role(i) + 1), 3, false)?;
                if !cards.is_empty() {
                    self.offer_for(
                        i,
                        Choice::RepeatSpell,
                        id,
                        cards.into_iter().map(|c| (c, 0)).collect(),
                    );
                }
            }
            OtherCharactersDamage(n) => {
                for j in 0..2 {
                    for x in self.characters(j) {
                        if x != id {
                            self.ability_damage(i, id, x, n);
                        }
                    }
                }
                self.deaths()?;
            }
            Beetles => {
                for n in 0..self.e[id].atk.clamp(0, 7) as usize {
                    self.spawn_by_card(i, i, "EDR_818t", k.saturating_add(n))?;
                }
            }
            Reform => self.reform_beetles(i, id)?,
            CorpseCopy => {
                if self.living(i, id) && self.p[i].board.len() < 7 && self.spend_corpses(i, 4) {
                    self.copy_current(i, id, usize::MAX)?;
                }
            }
            GrowOrWake => {
                if self.e[id].dormant == INDEFINITE_DORMANCY && self.living(i, id) {
                    if self.rng.below(2) == 0 {
                        self.buff(id, 2, 2);
                    } else {
                        self.e[id].dormant = 0;
                        self.e[id].entered = self.turn;
                    }
                }
            }
            GainForeign | GainOtherClass | GainOpponentClass => {
                let pool = match effect {
                    GainForeign => self.class_pool(i, "foreign_assembled")?,
                    GainOtherClass => self.class_pool(i, "shaku")?,
                    _ => self.class_pool(1 - i, "opponent_class")?,
                };
                for c in self.pick(pool, 1, true)? {
                    self.gain(i, c)?;
                }
            }
            RandomEnd => self.random_end(i)?,
            RecruitBonus(attack, health) => {
                self.p[i].recruit_bonus.0 += attack;
                self.p[i].recruit_bonus.1 += health;
                self.refresh_team(i);
            }
            ShadowFatigue => self.fatigue(if self.p[i].holy_shadow & 2 != 0 { j } else { i }),
            ReturnEnemy => {
                if let Some(x) = self.random_minion(j, 0) {
                    self.return_minion(j, x, j, 0)?;
                }
            }
            ReturnDiscounted => {
                if let Some(x) = self.random_minion(i, 0) {
                    self.return_minion(i, x, i, 2)?;
                }
            }
            SparkReward => {
                let candidates = self.minions(i);
                if let Some(&x) = self.sample(&candidates, 1).first() {
                    self.buff(x, 3, 3);
                }
            }
            DrawAddedSpell => {
                self.tutor_matching(i, false, |e| e.f.kind == "spell" && !e.original_for(i));
            }
            GainLeyline => self.gain_leyline(i)?,
            ExcessDamage(n) => self.excess_damage(i, id, n),
            SummonCarrierTier => {
                let face = self.e[id].f;
                if self.p[i].board.len() < 7 {
                    if let Some(&key) = book().minion_tiers.get(&face.cost) {
                        // The carrier is the source. Exclude only its reviewed editions.
                        let aliases = book().tier_aliases.get(face.name);
                        let mut pool = book().pools[key].clone();
                        pool.retain(|&c| {
                            c != face.name && !aliases.is_some_and(|names| names.contains(&c))
                        });
                        if !pool.is_empty() {
                            let c = pool[self.rng.below(pool.len())];
                            self.spawn_by_card(i, i, c, k)?;
                        }
                    }
                }
            }
            SummonEnemyOne => {
                if self.p[j].board.len() < 7 {
                    let c = self.pick("cycle1", 1, true)?[0];
                    self.spawn_by_card(i, j, c, usize::MAX)?;
                }
            }
            SummonTier(tier, count) => self.summon_from_tier(i, tier, count)?,
            FillLynxes => {
                for _ in 0..self.p[i].hand_space() {
                    self.gain(i, "TRL_348t")?;
                }
            }
            ClassSpellPair(other) => {
                let key = self.class_pool(if other { j } else { i }, "wizard")?;
                for c in self.pick(key, 2, true)? {
                    self.gain(i, c)?;
                }
            }
            CopyHandPair => self.copy_hand_pair(i),
            GainRandom(pool) => {
                let c = self.pick(pool, 1, true)?[0];
                self.gain(i, c)?;
            }
            Discover(key) => self.discover(i, id, key)?,
            ClassDiscover(key) => self.discover(i, id, &format!("{key}{}", self.role(i) + 1))?,
            DragonsForDeaths => {
                let n = self.p[i]
                    .deaths
                    .iter()
                    .filter(|f| f.name == self.e[id].name())
                    .count();
                for c in self.pick("ysondre", n, true)? {
                    self.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            AttackWithBeasts => {
                for (offset, c) in self.pick("small_beast", 2, true)?.into_iter().enumerate() {
                    self.spawn_group(i, i, c, k.saturating_add(offset), |g, x| {
                        g.reactions
                            .push_back(Reaction::RandomAttack(i, x, g.e[x].order));
                        Ok(())
                    })?;
                }
            }
            CannonShots => {
                let count = 1 + self.p[i]
                    .board
                    .iter()
                    .filter(|&&x| {
                        self.e[x].name() == "CAP_106" && !self.e[x].silent && self.e[x].hp > 0
                    })
                    .count();
                self.split_hits(i, id, count as i32)?;
            }
            TopSpellForOpponent => {
                let c = self.pick("any_spell", 1, true)?[0];
                if self.p[j].deck.len() < 99 {
                    let x = self.alloc(c)?;
                    self.p[j].deck.insert(0, x);
                }
            }
            EndCopy => {
                if self.living(i, id) {
                    self.e[id].end_copies += 1;
                }
            }
            Skill => self.offer_for(
                i,
                Choice::Skill(1, SKILLS.to_vec()),
                id,
                SKILLS.into_iter().map(|c| (c, 0)).collect(),
            ),
            NextMana => self.p[i].next_mana += 1,
            Reborn => {
                if self.p[i].board.contains(&id) {
                    self.e[id].flags |= REBORN;
                }
            }
            ShieldHero => self.e[self.p[i].hero].flags |= SHIELD,
            ShieldOrBuffAllies(n) => self.capture_shields(i, n),
            HealHero(n) => self.heal(i, self.p[i].hero, n),
            HealSpellHero(n) => self.heal_spell(i, self.p[i].hero, n),
            HealHeroes(n) => self.heal_group(i, [self.p[0].hero, self.p[1].hero], n, false),
            HealOpponent(n) => self.heal(i, self.p[j].hero, n),
            BothHeroesDamage(n) => {
                let dealt = [self.p[0].hero, self.p[1].hero].map(|x| self.deal_from(i, id, x, n));
                if self.board_flags(i, id) & DRAIN != 0 {
                    self.drain_group(i, id, dealt);
                }
            }
            TotemAttack => {
                for x in self.minions(i) {
                    if self.e[x].tribe("totem") {
                        self.buff(x, 2, 0);
                    }
                }
            }
            EmptyHandShot => {
                if self.p[i].hand.is_empty() {
                    self.ability_damage(i, id, self.p[j].hero, 2);
                }
            }
            JadeGolem => self.jade_golem(i, false)?,
            CommunionMana => {
                let p = &mut self.p[i];
                if p.max.max(p.mana) >= p.mana_cap {
                    self.gain(i, "CS2_013t")?;
                } else {
                    let growth = (p.mana_cap - p.max).min(10);
                    p.filled_crystals(growth);
                    p.refresh_mana(10 - growth);
                }
            }
            DamageHero(n) => self.ability_damage(i, id, self.p[j].hero, n),
            Escape => {
                let order = self.e[id].order;
                self.draw(i);
                self.reactions.push_back(Reaction::LeaveBoard(i, id, order));
            }
            OwnHeroDamage(n) => self.ability_damage(i, id, self.p[i].hero, n),
            HideAndGrow => {
                if self.living(i, id) {
                    self.e[id].atk += 2;
                    self.e[id].flags |= STEALTH;
                }
            }
            AttackTwo => {
                if self.living(i, id) {
                    let targets = self.minions(j);
                    for x in self.sample(&targets, 2) {
                        self.reactions.push_back(Reaction::ForcedDuel(
                            i,
                            id,
                            self.e[id].order,
                            x,
                            self.e[x].order,
                            false,
                        ));
                    }
                }
            }
            LureAttackers => self.lure_attackers(i, id)?,
            HeraldDeath => self.herald(i, id)?,
            Lakkari => {
                self.reactions
                    .push_back(Reaction::Effect(i, id, DiscardRandom));
                self.reactions
                    .push_back(Reaction::Effect(i, id, FillBoard("UNG_829t3")));
            }
            FillBoard(c) => {
                let n = 7 - self.p[i].board.len();
                if n > 0 {
                    self.summon_then(i, c, n as u8, reactions::GroupReward::None);
                }
            }
            DiscardHighest | DiscardLowest | DiscardRandom => self.discard_one(i, effect),
            RandomHealth(n) => {
                if let Some(x) = self.random_minion(i, id) {
                    self.buff(x, 0, n);
                }
            }
            GiveAttack => {
                let targets = self.minions(i);
                if !targets.is_empty() {
                    let slot = if targets.len() == 1 {
                        0
                    } else {
                        self.rng.below(targets.len())
                    };
                    self.buff(targets[slot], self.source_attack(i, id), 0);
                }
            }
            DrawSpender => {
                self.tutor_matching(i, false, |e| book().corpse_spenders.contains(e.name()));
            }
            GrantKiss => {
                let new = self.alloc("JAIL_446hp")?;
                if let Some(old) = self.p[i].extra_power.replace(new) {
                    self.p[i].grave.push(old);
                }
            }
            CorpseReborn => {
                if self.living(i, id)
                    && self.e[id].dormant == 0
                    && !self.e[id].has(REBORN)
                    && self.spend_corpses(i, 3)
                {
                    self.e[id].flags |= REBORN;
                }
            }
            CorpseFootman => {
                if self.p[i].board.len() < 7
                    && (k != usize::MAX || self.living(i, id))
                    && self.spend_corpses(i, 1)
                {
                    self.spawn_by_card(i, i, "RLK_061t", k)?;
                }
            }
            DrawAttack => self.draw_sequence(i, self.e[id].atk)?,
            SplitAttack => {
                self.split_hits(i, id, self.source_attack(i, id).try_into().map_err(|_| 5)?)?
            }
            DiscountRightmost(n) => {
                if let Some(&x) = self.p[i].hand.last() {
                    self.e[x].discount += n;
                }
            }
            BuffStoredBoth(a) => {
                for side in [i, j] {
                    if let Some(x) = self.random_hand_minion(side) {
                        self.buff(x, a, 0);
                    }
                }
            }
            DiscountOpposingMinion(n) => {
                if let Some(x) = self.random_hand_minion(j) {
                    self.e[x].discount += n;
                }
            }
            DrawDragons => {
                for _ in 0..2 {
                    if let Some(x) = self.tutor(i, Some("dragon"), false) {
                        self.e[x].discount += 1;
                    }
                }
            }
            RestoreAndSpill(n) => {
                let hero = self.p[i].hero;
                let missing = self.e[hero].max - self.e[hero].hp;
                let excess = if self.converts_healing(i) || self.prevents_healing(i, hero) {
                    0
                } else {
                    (i64::from(n + self.p[i].healing) - missing).max(0)
                };
                self.heal(i, hero, n);
                if excess > 0 {
                    self.perform(i, id, RandomEnemy(excess as i32), k)?;
                }
            }
            Larvae(n, free) => {
                for c in self.pick(&format!("larva{}", self.role(i) + 1), n, true)? {
                    let x = self.alloc(c)?;
                    if free {
                        self.e[x].set_cost(0);
                    }
                    self.give(i, x);
                }
            }
            SummonOwnTurn(c) => {
                if i == self.active {
                    self.spawn_by_card(i, i, c, k)?;
                }
            }
            RecruitBeast => self.pull_from_deck(i, |e| e.tribe("beast"), DRAIN)?,
            RecruitDemon => self.pull_from_deck(i, |e| e.tribe("demon"), 0)?,
            RecruitHandDemon => {
                if self.p[i].board.len() < 7 {
                    let choices: Vec<_> = self.p[i]
                        .hand
                        .iter()
                        .copied()
                        .filter(|&x| self.e[x].f.kind == "minion" && self.e[x].tribe("demon"))
                        .collect();
                    if !choices.is_empty() {
                        let x = choices[self.rng.below(choices.len())];
                        self.p[i].hand.retain(|&y| y != x);
                        self.recruit(i, i, x, k)?;
                    }
                }
            }
            RecruitDemonReturn => self.pull_with(
                i,
                |e| e.tribe("demon"),
                |g, x| {
                    g.e[x].extra_mut().granted_rattles.push(Summon("JAIL_906"));
                },
            )?,
            DiscountIfNoMinions => {
                if !self.p[i].deck.iter().any(|&x| self.e[x].f.kind == "minion") {
                    self.add_price(i, Price::NextMinionOne);
                }
            }

            RecruitHand | RecruitStrong => self.recruit_from_hand(i, k, effect == RecruitStrong)?,
            BottomCopies(c, n) => {
                for _ in 0..n {
                    if self.p[i].deck.len() >= 99 {
                        break;
                    }
                    let x = self.alloc(c)?;
                    self.p[i].deck.push(x);
                }
            }
            DiscardTop(n) => self.mill(i, n, false),
            DestroyEnemyTop(n) => self.mill(j, n, false),
            ShuffleCopies(c, count, opposing) => {
                self.shuffle_generated(
                    i,
                    if opposing { j } else { i },
                    (0..count).map(|_| (c, Option::None)),
                )?;
            }
            HealthToArmor => {
                let h = self.p[i].hero;
                let before = self.e[h].hp;
                self.lose_health(i, 5);
                self.gain_armor(i, (before - self.e[h].hp).max(0) as i32);
            }
            LimbBuff => {
                // A sampled choice uses the current board order, unlike
                // the weapon's random buff over sorted physical identities.
                let mut targets = self.minions(i);
                targets.retain(|&x| self.e[x].hp > 0);
                if !targets.is_empty() {
                    let target = targets[self.rng.below(targets.len())];
                    self.buff(target, 2, 0);
                }
            }
            BuffRandomAttack => {
                if let Some(x) = self.random_minion(i, 0) {
                    self.buff(x, 2, 0);
                }
            }
            BuffPaladins => {
                for x in self.minions(i) {
                    if book().paladin.contains(self.e[x].name()) {
                        self.buff(x, 2, 2);
                    }
                }
            }
            FireCannons => {
                for x in self.minions(i) {
                    if self.e[x].name() == "CAP_107t" {
                        self.reactions
                            .push_back(Reaction::Cannon(i, x, self.e[x].order));
                    }
                }
            }
            Lash => {
                self.p[i].god_discount += 1;
                self.perform(i, id, Skill, k)?;
            }
            Ammunition => self.ammunition(i, id),
            RecruitBottomDemons => {
                let deck = &self.p[i].deck;
                for &x in &deck[deck.len().saturating_sub(3)..] {
                    if self.e[x].f.kind == "minion" && self.e[x].tribe("demon") {
                        self.reactions.push_back(Reaction::SummonStored(i, x));
                    }
                }
            }
            DestroyAll => {
                for x in self.all() {
                    self.destroy_by(id, x);
                }
            }
            SpellBuff => {
                self.e[id].flags |= TAUNT;
                self.buff(id, 1, 0);
            }
            HealTeam => self.heal_group(i, self.minions(i), 1, false),
            StealHealth => self.steal_health(i)?,
            SplitDamage => self.split_hits(i, id, 2)?,
            CastStored => {
                if let Some(x) = self.e[id].extra().absorbed {
                    self.perform(i, id, CastAbsorbed(x), k)?;
                }
            }
            CastAbsorbed(x) => {
                let spell = self.fresh_spell_copy(x)?;
                self.automatic_spell(i, spell)?;
            }
            CopySpell(x) => {
                let copy = self.fresh_spell_copy(x)?;
                self.give(i, copy);
            }
            BuffAllied(n) => {
                for x in self.minions(i) {
                    self.buff(x, n, n);
                }
            }
            BuffAnotherDragon => {
                let mut options = self.minions(i);
                options.retain(|&x| x != id && self.e[x].tribe("dragon"));
                options.sort_unstable();
                if !options.is_empty() {
                    let x = options[self.rng.below(options.len())];
                    self.buff(x, 1, 1);
                }
            }
            GrowTreants => {
                for x in self.minions(i) {
                    if book().treant_family.contains(self.e[x].name()) {
                        self.transform_into(x, "TTN_903t4")?;
                    }
                }
            }
            LoseCrystal => {
                let p = &mut self.p[i];
                p.max = (p.max - 1).max(0);
                p.mana = p.mana.min(p.max + p.temp);
            }
            BuffOtherAllies(_) | BuffOthers => {
                let n = if let BuffOtherAllies(n) = effect {
                    n
                } else {
                    1
                };
                for x in self.minions(i) {
                    if x != id {
                        self.buff(x, n, n)
                    }
                }
            }
            PullOpponent => {
                let v: Vec<_> = self.p[j]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion")
                    .collect();
                if !v.is_empty() && self.p[j].board.len() < 7 {
                    let x = v[self.rng.below(v.len())];
                    self.p[j].hand.retain(|&id| id != x);
                    self.recruit(i, j, x, usize::MAX)?;
                }
            }
            Tower => {
                for _ in 0..2 {
                    if self.p[i].board.len() >= 7 {
                        break;
                    }
                    let c = self.pick("tower8", 1, true)?[0];
                    self.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            Missing | BoardOnly => return Err(5),
        }
        Ok(())
    }
}
