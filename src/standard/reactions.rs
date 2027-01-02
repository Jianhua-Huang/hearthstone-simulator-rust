//! Capture the original event before nested work can change a card or a target.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Completion {
    PaidPlay(Play, Seat, prices::Payment),
    PaidPower(Id, Id, i32),
    ShrineCast(Id, i32),
    Power,
    Location {
        id: Id,
        private_target: bool,
    },
    Card {
        submitted_temporary: bool,
        before_cast: i32,
        draenei_copies: u8,
        echo: bool,
        copied_from: Option<Id>,
        paid_rattle: Option<i32>,
        destroy_paid: Option<(Seat, i32)>,
        source: Id,
        face: &'static Face,
        added_tribe: Option<Name>,
        aimed_at_minion: bool,
        twice: bool,
        extra: Option<Effect>,
    },
}

#[derive(Clone, Copy)]
pub(super) enum HitTargets {
    Elephant(bool),
    Enemies,
    EnemyMinions,
    OtherMinions,
    OtherAllies,
    NonMechs,
    Others,
}

#[derive(Clone, Copy)]
pub(super) enum GroupReward {
    Attack {
        friendly_allowed: bool,
        target: Id,
        order: i32,
    },
    Bonuses(u8),
    Soldier(i32),
    Spire(i32),
    AttackEnemy,
    RandomAttack,
    Treants,
    Forge(usize),
    TriggerFriendly(Name, u8),
    DiscoverOnly,
    TauntBuff,
    ArborUp,
    FullBoardBuff,
    Plague,
    Rush,
    Discovered {
        freeze: bool,
    },
    Scramble(Option<Name>),
    None,
    Budget {
        source: Id,
        rest: i32,
        mechs: bool,
        pos: usize,
    },
}

#[derive(Clone)]
pub(super) enum Reaction {
    Protocol(Seat, Id, Id, i32),
    RecastArcane(Seat, Id),
    HandPlant(Seat),
    ExtraTarget(Seat, Id, history::extra_targets::ExtraTarget),
    Jotun(Seat, Box<Piece>),
    FighterCopy(Seat, usize, Name, std::sync::Arc<Piece>),
    FighterReward(Seat, Id, i32, Name),
    ReturnKing(Seat, Id, i32),
    FinishSkill(Seat),
    AfterTitan(Seat, Id, i32, Name),
    EchoTitan(Seat, Id, Name),
    RaiseArmy(Seat, u8, Vec<(Name, usize)>),
    Templars(Seat, Id, i32, Id, i32),
    StealLowest(Seat, Id, i32, i32),
    PoolSequence(Seat, Name, u8),
    Teach(Seat, Id, Id, i32, Name),
    Lesson(Seat, Id, Id, i32),
    CarvedTree(Seat, Name),
    DrawnRattle(Seat, Id, i32),
    DiscardSummon(Seat, Id),
    Relaunch(Seat, usize),
    TakeVoid(Seat),
    LocationPart(Play, i32, u8),
    AnnouncerBonus(Seat, Id),
    ComboWeapon(Seat, Id, i32, i64),
    Uluu(Play, u8),
    Retained(Play, &'static Face),
    DestroyPresent(Seat, Id, i32),
    BalanceStats(Seat, Id, i32),
    FreeMinion(Seat, Name),
    EndForcedAttack(Id, i32),
    Pass(Seat, Id, Passing, usize),
    Effect(Seat, Id, Effect),
    Discovered(Seat, Id, Name, choices::Recipient),
    MoreArcane(Seat, Id, u8),
    PeddlerGuess(Seat, Id, Name, Vec<Name>),
    CostDiscovery(Seat, Id, i32),
    StrikeEnemy(Seat, Id, i32, Id, i32),
    Reload(Seat, Id, i32),
    Shokk(Seat, Id, u8),
    QuestProgress(Seat, Id, i32, i32, u16),
    FinishQuest(Seat, Id, i32),
    ReturnNinja(Seat, Id, i32),
    BalanceChild(Seat, Id, Name),
    Adjoining(Seat, Id, i32, Name),
    Gorishi(Seat, Id, i32),
    TrialPart(Seat, Id, Name),
    TakeFromHand(Seat, Id, i32),
    TrialCombat(Vec<(Id, i32)>),
    MoreCrew(Seat, Id, Id, i32, usize),
    CombineMechs(Seat, usize),
    PrimeMage(Seat, u8),
    Stitch(Seat, Id, i32, Vec<Name>),
    Treasure(Seat, Id, Vec<Name>),
    MoreBeasts(Seat, Id, usize),
    CopyOtherDeck(Seat, Id),
    SummonBudget(Seat, Id, i32, bool, usize),
    SummonForMana(Seat, i32),
    Overload(Seat, i32),
    TickTimer(Seat, i32),
    Ingredient(Play, &'static Face),
    RandomCompanion(Seat, [Name; 3]),
    FreezeCaptured(Seat, Id, i32),
    MoreTheft(Seat, Id, i32, u8),
    Refill(Seat, Id, i32, u8),

    GiftCopy(Seat, Name, i32, Id),
    GiftEcho(Seat, Id, i32, i32),
    ShuffleGifts(Seat, Vec<(Name, i32)>),
    MatriarchHit(Seat, Id, Id, i32),
    Spellburst(Seat, Id, i32, Effect, bool),
    HealWounded(Seat, Id, i32, Vec<(Id, i32)>),
    Prison(Seat, Id, i32, Box<prison::Playback>, bool),
    Death(Seat, Id, usize, [Id; 2], i32),
    Reborn(Seat, Id, usize, usize),
    ReturnReborn(Seat, Box<summons::Returns>),
    AttackEnemyMinion(Seat, Id, i32),
    TriggerRattle(Seat, Id, i32),
    SummonStored(Seat, Id),
    RecruitSecond(Seat, (Id, i32)),
    RecruitsFight(Seat, (Id, i32), (Id, i32)),
    Flower(Seat, Id, i32, Id, i32),
    DrawSummon(Seat, Seat, Id),
    DrawCopy(Seat, Id),
    DrawMini(Seat, Box<Piece>, bool),
    Bones(Seat, i64, i64),
    DrawMore(Seat, i64),
    DrawDifferentCosts(Seat, [i32; 2]),
    DrawReduced(Seat, i32),
    KindredPartner(Seat, &'static Face),
    Strike(Seat, Id, Id, bool),
    TemporarySecret(Seat, u8, Name),
    TutorKind(Seat, Name),
    AttackNext(Seat, Id, i32, Vec<(Id, i32)>),
    AfterStrike(Seat, Id, Id),
    DiscardCopy(Seat, Id),
    HeldStealth(Seat, Id),
    WeaponHit(Seat, Id, Id, i64),
    Cannon(Seat, Id, i32),
    LeaveBoard(Seat, Id, i32),
    FollowAttack(Seat, Id, Id, i32),
    SummonGroup {
        owner: Seat,
        reward: GroupReward,
        token: Name,
        remaining: u8,
        copies_left: usize,
        entries: Vec<(Id, i32)>,
    },
    RewardGroup(Seat, Vec<(Id, i32)>, GroupReward),
    DeathBody(Seat, Id, usize, [Id; 2], i32),
    GrantedDeath(Seat, Id, usize, [Id; 2], i32, Effect),
    ForcedDuel(Seat, Id, i32, Id, i32, bool),
    HuntEnemy(Seat, Id, i32, Id, i32),
    Infight(Seat, Id, i32),
    TitanInfight(Seat, Vec<(Id, i32)>),
    Challenge {
        i: Seat,
        id: Id,
        target: Id,
        orders: [i32; 2],
        names: [Name; 2],
        previous: Option<i32>,
        remaining: u8,
    },
    RandomAttack(Seat, Id, i32),
    VisageAttack(Seat, Id, i32),
    Played(
        Seat,
        Id,
        &'static Face,
        i32,
        Option<Name>,
        Option<i32>,
        bool,
    ),
    CopyPlayed(Seat, Id, i32),
    SetSummonHealth(Seat, Id, i32, i64),
    EchoCard(Seat, Name),
    Harvest(Seat, Id, Name),
    EnemyEntry(Seat, Id, i32, Id, Effect),
    Spore(Id, i32),
    WatfinReward(Id, i32),
    Hits(Seat, Id, i32, HitTargets),
    HeroDamage(Seat, i32),
    MirrorDamage(Seat, Id, i64),
    ReflectDamage(Seat, Id, i64),
    DealAttack(Seat, Id, i32),
    BuffCaptured(Seat, Id, i32, i64, i64),
    ShieldCaptured(Seat, Id, i32),
    Rain(Seat, Id, i32),
    Lava(Seat, Id, i32),
    Rift(Seat, Id, Id, i32, i32),
    Starfall(Seat, Id),
    Copy(Seat, Id, i32, usize),
    CopyToEnd(Seat, Id),
    DestroyAtEnd(Seat, Id, i32),
    DestroyCaptured(Seat, Id, i32),
    PirateRaid(Seat, Id, i32),
    Top(Seat, usize),
    CastTier(Seat, i32, u8),
    FinishTurn,
    ChangeTurn,
    AdvanceDormancy(Seat, Id, i32, Name),
    StartDraw,
    RepeatCry(Play, &'static Face),
    VelenCry(Seat, Id, usize, &'static Face),
    EndReplay(Name),
    FirstCry(Seat, Id, i32, replay::Record),
    FirePower(Seat, Id, i32),
    RepeatPower(Seat, Id, Id, i32),
    NeighborPower(Seat, Id, Id, i32, i32, bool),
    ResumePlay(Play, Completion),
    Secret(Seat, Id, SecretEvent),
    RepeatSecret(Seat, Id, Secret, SecretEvent),
    DrawCast(Seat, Id, Option<Box<draws::Group>>),
    ReturnPlague(Seat, Name),
    NeptulonHand(Seat, Id, i32, Id),
    DrawGroup(Box<draws::Group>),
    Mage(Seat, Id, mage_chains::Follow),
    MageOffer(Seat, Id, mage_offers::More),
    DrawLeaf(Box<draws::Group>),
    DrawnCopy(Seat, Box<Piece>),
    Courier(Seat, Id, Box<Piece>),
    Painting(Seat, Id, i32, Name),
    EndBonusCast(Id, i32),
    ShuffleExtra(Seat, Box<Piece>),
    FrozenHit(Seat, Id, Id, i32),
    RockEnd(Id, i32),
    Alabaster(Seat, Box<Piece>),
    PackSlot(Id, Name),
    Replay(Seat, replay::Record, casting::Preference),
    PlayGenerated(Seat, Id, replay::Record),
    Offered(Seat, replay::Record, Option<Box<Piece>>),
    StoneCharge(Seat, Id, i32),
    ReplayBody(Seat, Id, i32, &'static Face, casting::Preference),
    SpellHit(Seat, Id, Id, i32),
    RollSpellHit(Seat, Id, Id, i32),
    GrantTauntStats(Seat, Id, i32, i32, i32),
    HealTarget(Seat, Id, Id, i32, i32, bool),
    SleepTarget(Seat, Id, i32),
    Reincarnate(Seat, Seat, Name),
    HitPlayed(Seat, Id, Id, i32),
    CopyRattlePlayed(Seat, Id, i32, Id, i32),
    RepeatSpellHit(Seat, Id, Id, i32, i32),
    ReplacementDraw(Seat),
    Projection(Seat, Vec<Vec<(Id, Name)>>),
    RepeatBody(Seat, Id, Id, i32, bool, Option<[Id; 2]>, bool),
    RetainedRepeat(Seat, Id, Id, i32, Option<[Id; 2]>),
    CastBudget(Seat, Name, i32),
    DragonWaves(Seat, Id, usize),
    FinishRepeat(Seat, Id, bool),
    RepeatAgain(Seat, Id, Id, i32, bool, Option<[Id; 2]>),
    ReleaseDeaths,
}

impl Duel {
    // A listener joins this event only if it was present at emission. A damaged
    // minion can die in the damage batch and still have a captured reaction.
    pub(super) fn capture(&mut self, i: Seat, id: Id, window: Window) {
        let e = &self.e[id];
        if !e.silent {
            for (when, body) in e.f.card.trigger.into_iter().chain(e.f.second_trigger()) {
                if when == window {
                    self.reactions.push_back(Reaction::Effect(i, id, body))
                }
            }
        }
    }

    pub(super) fn passive_power(&self, i: Seat) -> Option<Id> {
        let x = self.p[i].power;
        (x != 0 && self.e[x].f.card.manual_locked && self.e[x].f.card.trigger.is_some())
            .then_some(x)
    }
    pub(super) fn listeners(
        &self,
        i: Seat,
        accept: impl Fn(Window, Id) -> bool,
    ) -> Vec<(i32, Id, Effect)> {
        let mut listeners = Vec::new();
        for id in self.p[i].board.iter().copied().chain(self.passive_power(i)) {
            let e = &self.e[id];
            if !e.silent && e.hp > 0 && e.dormant == 0 {
                for &part in &e.extra().ship_parts {
                    if let Some((when @ (Window::AfterAttack | Window::OpponentPlayed), body)) =
                        book().faces[part].card.trigger
                    {
                        if accept(when, id) {
                            listeners.push((e.order, id, body))
                        }
                    }
                }
            }
            for (when, body) in e.f.card.trigger.into_iter().chain(e.f.second_trigger()) {
                if !e.silent
                    && (id == self.p[i].power || e.hp > 0)
                    && (e.dormant == 0 || body == Effect::Wake)
                    && accept(when, id)
                {
                    listeners.push((e.order, id, body))
                }
            }
        }
        listeners.sort_by_key(|row| row.0);
        listeners
    }
    pub(super) fn observe(&mut self, i: Seat, accept: impl Fn(Window, Id) -> bool) {
        for (_, id, body) in self.listeners(i, accept) {
            self.reactions.push_back(Reaction::Effect(i, id, body))
        }
    }

    pub(super) fn flush(&mut self) -> Checked {
        self.refresh_fortunes();
        self.track_hero_attack();
        self.check_parity();
        self.settle_supplies()?;
        for i in 0..2 {
            if !self.p[i].quest_rewards.is_empty() {
                self.refill_quest_rewards(i)?;
            }
            if !self.p[i].quests.is_empty() {
                self.check_area_quests(i);
            }
        }
        if self.p[0].has_fragments || self.p[1].has_fragments {
            self.settle_fragments()?;
        }
        if !self.resolving_reactions && self.wait.is_none() {
            self.settle_portals()?;
        }
        if self.resolving_reactions
            || self.wait.is_some()
            || (!self.has_reserve && self.reactions.is_empty())
        {
            return Ok(());
        }
        self.resolving_reactions = true;
        self.queue_refill();
        while self.wait.is_none() {
            if self.winner != 0 {
                self.reactions.clear();
                break;
            }
            let Some(task) = self.reactions.pop_front() else {
                break;
            };
            self.reaction_count += 1;
            if self.reaction_count > 512 {
                #[cfg(test)]
                self.failure.at("reactions", "-", self.effect_source);
                return Err(4);
            }
            // Nested work precedes previously captured siblings.
            let mut siblings = std::mem::take(&mut self.reactions);
            let limb_entered = self.resolve_reaction(task)?;
            self.refresh_fortunes();
            self.track_hero_attack();
            self.check_parity();
            self.settle_supplies()?;
            if self.p[0].has_fragments || self.p[1].has_fragments {
                self.settle_fragments()?;
            }
            self.resolve_hero_deaths();
            for i in 0..2 {
                if !self.p[i].quest_rewards.is_empty() {
                    self.refill_quest_rewards(i)?;
                }
                if !self.p[i].quests.is_empty() {
                    self.check_area_quests(i);
                }
            }
            if self.p.iter().any(|p| self.e[p.hero].hp <= 0) && self.defer_deaths == 0 {
                self.reactions.clear();
                break;
            }
            if self.reactions.is_empty() {
                self.reactions = siblings
            } else {
                self.reactions.append(&mut siblings)
            }
            self.queue_refill();
            // Completing the summon is a separate checkpoint. The same body
            // cannot queue twice, so another eligible body may go first.
            if limb_entered {
                self.queue_refill();
            }
        }
        self.resolving_reactions = false;
        if self.wait.is_none() {
            self.death_copies.clear();
            self.settle_portals()?;
        }
        Ok(())
    }

    fn deliver_mini(&mut self, i: Seat, material: &Piece, board: bool) -> Checked {
        let n = if board {
            self.summon_quantity(i).min(7 - self.p[i].board.len())
        } else {
            1
        };
        for _ in 0..n {
            if board && self.p[i].board.len() >= 7 {
                break;
            }
            let x = self.alloc(material.name())?;
            self.e[x] = material.physical_copy();
            self.e[x].copied = true;
            self.e[x].cost_origin = self.order;
            self.set_stats(x, 1, 1);
            if board {
                self.summon(i, x, usize::MAX)?;
                self.deaths()?;
            } else {
                self.e[x].set_cost(1);
                self.give(i, x);
            }
        }
        Ok(())
    }

    fn repeat_battlecry(&mut self, play: Play, face: &'static Face) -> Checked {
        let Play { i, t, .. } = play;
        if t == 0
            || self.characters(i).contains(&t)
            || self.p[i].hand.contains(&t)
            || self.characters(1 - i).contains(&t)
        {
            if !self.start_prefix(i, play.id, face.card)? {
                self.run_face(
                    Play {
                        repeat_cry: true,
                        ..play
                    },
                    face,
                )?;
            }
            self.deaths()?;
        }
        Ok(())
    }

    // Only a refill that actually enters play opens another summon checkpoint.
    fn resolve_reaction(&mut self, task: Reaction) -> Checked<bool> {
        match task {
            Reaction::Discovered(i, x, name, recipient) => {
                self.finish_discovery(i, x, name, recipient)
            }
            Reaction::PeddlerGuess(i, source, real, cards) => {
                self.offer_for(
                    i,
                    Choice::Vault(history::vault::Menu::Guess(real)),
                    source,
                    cards.into_iter().map(|c| (c, 0)).collect(),
                );
            }
            Reaction::CostDiscovery(i, source, cost) => self.discover_cost(i, source, cost)?,
            Reaction::StrikeEnemy(i, id, order, x, entry) => {
                if self.living(i, id)
                    && self.e[id].order == order
                    && self.e[id].dormant == 0
                    && self.e[x].order == entry
                    && self.e[x].hp > 0
                    && self.e[x].dormant == 0
                    && (self.p[1 - i].hero == x || self.p[1 - i].board.contains(&x))
                {
                    self.combat(i, id, x)?;
                }
            }
            Reaction::MoreArcane(i, source, left) => self.past_arcane(i, source, left)?,
            Reaction::LocationPart(play, entry, part) => {
                self.location_component(play, entry, part)?
            }
            Reaction::ComboWeapon(i, x, entry, n) => {
                if self.p[i].hand.contains(&x) && self.e[x].residence == entry {
                    self.e[x].atk += n;
                }
            }
            Reaction::AnnouncerBonus(i, x) => {
                if self.p[i].weapon == x {
                    self.e[x].atk += 1;
                    self.e[x].dur += 1;
                }
            }
            Reaction::Uluu(play, part) => {
                uluu::resolve(self, play, part)?;
                self.deaths()?;
            }
            Reaction::Retained(play, face) => {
                self.run_face(play, face)?;
                self.deaths()?;
            }
            Reaction::Reload(i, source, budget) => self.reload(i, source, budget)?,
            Reaction::Shokk(i, source, attack) => self.shokk(i, source, attack)?,
            Reaction::QuestProgress(i, id, entry, amount, key) => {
                self.advance_quest(i, id, entry, amount, key)?
            }
            Reaction::FinishQuest(i, id, entry) => self.finish_quest(i, id, entry),
            Reaction::Adjoining(i, x, entry, c) => self.cast_adjoining(i, x, entry, c)?,
            Reaction::ReturnNinja(i, x, entry) => {
                if self.e[x].residence == entry
                    && self.e[x].name() == "TLC_513t2"
                    && self.p[i].grave.contains(&x)
                    && self.p[i].deck.len() < 99
                {
                    self.p[i].grave.retain(|&y| y != x);
                    self.insert_shuffled(i, i, x, true);
                }
            }
            Reaction::BalanceChild(i, parent, c) => {
                let x = self.alloc(c)?;
                self.e[x].quest_parent = parent;
                self.automatic_spell(i, x)?;
            }
            Reaction::Gorishi(i, x, entry) => {
                let other = &self.p[1 - i];
                if self.e[x].residence == entry
                    && self.e[x].hp > 0
                    && (other.hero == x || other.board.contains(&x))
                {
                    // The bonus has a player source, never the original spell or lifesteal.
                    let x = self.damage_recipient(x, 2);
                    let dealt = self.deal_to(x, 2);
                    self.damage_receipt(i, x, dealt, true);
                    self.deaths()?;
                }
            }
            Reaction::TrialPart(i, id, part) => self.trial_component(i, id, part)?,
            Reaction::TrialCombat(remaining) => self.trial_combat(remaining)?,
            Reaction::TakeFromHand(i, x, entry) => {
                if self.e[x].residence == entry && self.p[1 - i].hand.contains(&x) {
                    self.p[1 - i].hand.retain(|&t| t != x);
                    self.retire_hand_entry(1 - i, x);
                    self.e[x].known = true;
                    self.give(i, x);
                }
            }
            Reaction::Treasure(i, id, picks) => self.choose_treasure(i, id, picks)?,
            Reaction::Stitch(i, id, entry, cards) => self.stitch_offer(i, id, entry, cards)?,
            Reaction::PrimeMage(i, n) => self.prime_mage(i, n)?,
            Reaction::CombineMechs(i, pos) => self.spawn_by_card(i, i, "GVG_111t", pos)?,
            Reaction::MoreCrew(i, id, ship, order, left) => {
                self.crew_choice(i, id, ship, order, left)?
            }
            Reaction::MoreBeasts(i, source, left) => self.cultivate(i, source, left)?,
            Reaction::CopyOtherDeck(owner, source) => self.copy_choice(source, owner),
            Reaction::PirateRaid(i, x, entry) => self.pirate_raid(i, x, entry)?,
            Reaction::DestroyCaptured(i, x, entry) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.e[x].hp = 0;
                    self.deaths()?;
                }
            }
            Reaction::DestroyAtEnd(i, x, order) => {
                if self.e[x].order == order && self.e[x].end_die && self.p[i].board.contains(&x) {
                    self.e[x].hp = 0;
                    self.deaths()?;
                }
            }
            Reaction::Rift(i, source, x, order, n) => {
                if self.e[x].order == order
                    && self.e[x].hp > 0
                    && self.p.iter().any(|p| p.board.contains(&x))
                {
                    let multiplier = self.spell_factor(i);
                    self.ability_damage(i, source, x, n * multiplier);
                    self.deaths()?;
                }
            }
            Reaction::Starfall(i, id) => {
                let n = self.spell_base(i, id, 2) * self.spell_factor(i);
                self.perform(i, id, Effect::RandomHit(n), usize::MAX)?;
                self.deaths()?;
            }
            Reaction::Prison(i, id, order, binding, repeat) => {
                self.play_discard(i, id, order, binding, repeat)?;
                self.deaths()?;
            }
            Reaction::HealWounded(i, source, amount, candidates) => {
                let (x, order) = candidates[self.rng.below(candidates.len())];
                if self.e[x].hp > 0
                    && self.e[x].order == order
                    && (x == self.p[i].hero || self.p[i].board.contains(&x))
                {
                    self.heal_from(i, source, x, amount.into());
                    self.deaths()?;
                }
            }
            Reaction::Spellburst(i, x, order, body, consume) => {
                let e = &mut self.e[x];
                if e.order == order
                    && (e.hp > 0 || (e.f.kind == "location" && e.dur > 0))
                    && !e.burst_used
                    && !e.silent
                    && self.p[i].board.contains(&x)
                {
                    e.burst_used = consume;
                    let granted = e.extra().shaffar;
                    if granted {
                        e.extra_mut().shaffar = false;
                    }
                    if body != Effect::None {
                        self.perform(i, x, body, usize::MAX)?;
                    }
                    if granted {
                        self.pass_shaffar(i);
                    }
                    self.deaths()?;
                }
            }
            Reaction::MatriarchHit(i, id, t, order) => {
                if self.p[1 - i].board.contains(&t) && self.e[t].order == order && self.e[t].hp > 0
                {
                    self.ability_damage(i, id, t, self.attack(i, id));
                    self.deaths()?;
                }
            }
            Reaction::Refill(i, id, order, remaining) => {
                return self.refill(i, id, order, remaining)
            }
            Reaction::MoreTheft(i, source, order, left) => self.theft_offer(i, source, order, left),
            Reaction::ShuffleGifts(i, rest) => {
                self.shuffle_generated(
                    i,
                    i,
                    rest.into_iter().map(|(name, gift)| (name, Some(gift))),
                )?;
            }
            Reaction::GiftEcho(i, x, entry, gift) => self.echo_gift(i, x, entry, gift)?,
            Reaction::GiftCopy(i, c, gift, source) => {
                let x = self.alloc(c)?;
                self.grant_gift(x, gift)?;
                let previous = std::mem::replace(&mut self.effect_source, source);
                self.give(i, x);
                self.notify_gift(i, gift);
                self.effect_source = previous;
            }
            Reaction::FreezeCaptured(i, id, order) => {
                if self.e[id].order == order && self.e[id].hp > 0 && self.p[i].board.contains(&id) {
                    self.freeze_target(id);
                }
            }
            Reaction::RandomCompanion(i, members) => {
                if self.p[i].board.len() < 7 {
                    let name = members[self.rng.below(members.len())];
                    self.summon_companion(i, name)?;
                    self.deaths()?;
                }
            }
            Reaction::Ingredient(play, face) => {
                self.run_body(play, face)?;
                self.deaths()?;
            }
            Reaction::Overload(i, n) => self.overload(i, n),
            Reaction::TickTimer(i, order) => self.tick_timer(i, order)?,
            Reaction::SummonBudget(i, id, left, mechs, pos) => {
                self.summon_budget(i, id, left, mechs, pos)?;
                self.deaths()?;
            }
            Reaction::Effect(i, id, body) => {
                self.perform(i, id, body, usize::MAX)?;
                self.deaths()?;
            }
            Reaction::RecastArcane(i, spell) => {
                let copy = self.fresh_spell_copy(spell)?;
                self.automatic_spell(i, copy)?;
                self.deaths()?;
            }
            Reaction::Protocol(i, source, ship, entry) => {
                if self.living(i, ship) && self.e[ship].residence == entry {
                    self.names(
                        Choice::Protocol(ship, entry),
                        source,
                        vec!["GDB_100a", "GDB_100b", "GDB_100c"],
                    );
                }
            }
            Reaction::BalanceStats(i, x, entry) => {
                if self.living(i, x) && self.e[x].residence == entry && self.e[x].dormant == 0 {
                    let n = self.attack(i, x).max(self.e[x].hp);
                    self.mask_stats(x, n, n);
                }
            }
            Reaction::DestroyPresent(i, x, entry) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.e[x].hp = 0;
                    self.deaths()?;
                }
            }
            Reaction::FreeMinion(i, name) => {
                let x = self.alloc(name)?;
                self.e[x].set_cost(0);
                self.e[x].copied = true;
                self.give(i, x);
            }
            Reaction::EndForcedAttack(x, entry) => {
                if self.e[x].residence == entry {
                    self.e[x].extra_mut().forcing_attack = false;
                }
            }
            Reaction::Pass(i, id, kind, count) => self.pass_grants(i, id, kind, count)?,
            Reaction::GrantedDeath(i, id, k, adjacent, order, effect) => {
                match effect {
                    Effect::Neighbors => self.buff_neighbors(i, adjacent),
                    Effect::RushNeighbors => self.rush_neighbors(i, adjacent),
                    Effect::DeathDamage(n) => {
                        for t in self.characters(1 - i) {
                            if self.e[t].order <= order {
                                self.ability_damage(i, id, t, n);
                            }
                        }
                    }
                    _ => self.perform(i, id, effect, k)?,
                }
                self.deaths()?;
            }
            Reaction::DeathBody(i, id, k, near, order) => {
                self.printed_death(i, id, k, near, order)?;
                self.deaths()?
            }
            Reaction::Death(i, id, k, near, order) => self.death_effects(i, id, k, near, order)?,
            Reaction::DrawMore(i, n) => self.draw_sequence(i, n)?,
            Reaction::PoolSequence(i, pool, n) => self.cast_pool_sequence(i, pool, n)?,
            Reaction::FinishSkill(i) => self.finish_skill(i),
            Reaction::AfterTitan(i, id, entry, c) => self.after_titan(i, id, entry, c)?,
            Reaction::EchoTitan(i, id, form) => {
                let mut group = self.minions(i);
                group.retain(|&x| x != id);
                if !group.is_empty() {
                    let x = group[self.rng.below(group.len())];
                    osk::skill_body(self, i, x, 0, form)?;
                    self.deaths()?;
                }
            }
            Reaction::RaiseArmy(i, remaining, groups) => self.raise_army(i, remaining, groups)?,
            Reaction::ReturnKing(i, x, entry) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.p[i].board.retain(|&y| y != x);
                    self.refresh_team(i);
                    self.insert_shuffled(i, i, x, true);
                }
            }
            Reaction::FighterCopy(i, k, name, material) => {
                if self.p[i].board.len() < 7 {
                    let x = self.e.len();
                    self.e.push(Piece {
                        cost_origin: self.order,
                        ..(*material).clone()
                    });
                    self.summon(i, x, k)?;
                    self.reactions
                        .push_back(Reaction::FighterReward(i, x, self.e[x].order, name));
                }
            }
            Reaction::FighterReward(i, x, order, name) => {
                if self.living(i, x) && self.e[x].order == order {
                    self.buff(x, 5, 5);
                    match name {
                        "TIME_850t" => self.e[x].flags |= TAUNT,
                        "TIME_850t1" => self.e[x].flags |= ELUSIVE,
                        _ => self
                            .reactions
                            .push_back(Reaction::RandomAttack(i, x, order)),
                    }
                }
            }
            Reaction::HandPlant(i) => {
                let size = self.p[i].hand.len() as i64;
                self.spawn_group(i, i, "TSC_656t", usize::MAX, |g, x| {
                    g.set_stats(x, size, size);
                    Ok(())
                })?;
            }
            Reaction::DrawDifferentCosts(i, mut previous) => {
                if let Some(x) = self.select_tutor(i, None, |e| !previous.contains(&e.local_cost()))
                {
                    let price = self.e[x].local_cost();
                    self.draw_id(i, x);
                    if let Some(slot) = previous.iter_mut().find(|n| **n < 0) {
                        *slot = price;
                        self.reactions
                            .push_back(Reaction::DrawDifferentCosts(i, previous));
                    }
                }
            }
            Reaction::DrawReduced(i, amount) => {
                if let Some(x) = self.draw(i) {
                    if self.p[i].hand.contains(&x) {
                        self.e[x].discount += amount;
                    }
                }
            }
            Reaction::KindredPartner(i, first) => {
                self.tutor_matching(i, false, |e| {
                    if e.f.kind != first.kind {
                        return false;
                    }
                    match first.kind {
                        "spell" => first.school != "-" && first.school == e.f.school,
                        "minion" => {
                            first.tribes != "-"
                                && e.typed()
                                && (first.tribes == "all"
                                    || first.tribes.split(',').any(|t| e.tribe(t)))
                        }
                        _ => false,
                    }
                });
            }
            Reaction::Bones(i, attack, health) => {
                let x = self.alloc("TLC_829t")?;
                self.e[x].extra_mut().stat_bonus = Some((attack, health));
                self.give(i, x);
            }
            Reaction::DrawMini(i, material, board) => self.deliver_mini(i, &material, board)?,
            Reaction::DrawCopy(i, x) => {
                self.copy_group(i, x, usize::MAX, |g, copy| {
                    g.e[copy].flags |= RUSH;
                    g.e[copy].end_die = true;
                })?;
            }
            Reaction::DrawSummon(i, side, x) => {
                if self.p[i].hand.contains(&x) {
                    self.e[x].known = true;
                    if self.p[side].board.len() < 7 {
                        self.p[i].hand.retain(|&y| y != x);
                        self.recruit(i, side, x, usize::MAX)?;
                    }
                }
                self.reactions.push_back(Reaction::ReplacementDraw(i));
            }
            Reaction::Flower(i, source, order, target, summon_order) => {
                if self.e[source].order == order
                    && self.p[i].board.contains(&source)
                    && self.e[source].provides(Aura::CorpseFlower)
                    && self.e[target].order == summon_order
                    && self.p[1 - i].board.contains(&target)
                    && self.e[target].hp > 0
                    && self.e[target].dormant == 0
                    && self.spend_corpses(i, 2)
                {
                    self.ability_damage(i, source, target, 3);
                    self.deaths()?;
                }
            }
            Reaction::RecruitSecond(i, first) => self.recruit_fighters(i, Some(first))?,
            Reaction::RecruitsFight(i, first, second) => {
                if [first, second].into_iter().all(|(x, order)| {
                    let e = &self.e[x];
                    e.order == order && e.hp > 0 && e.dormant == 0 && self.p[i].board.contains(&x)
                }) {
                    self.combat(i, first.0, second.0)?;
                }
            }
            Reaction::SummonStored(i, x) => {
                let p = &mut self.p[i];
                if p.board.len() < 7 && (p.hand.contains(&x) || p.deck.contains(&x)) {
                    p.hand.retain(|&y| y != x);
                    p.deck.retain(|&y| y != x);
                    self.recruit(i, i, x, usize::MAX)?;
                }
            }
            Reaction::TriggerRattle(i, id, order) => {
                if self.e[id].order == order && !self.e[id].silent && self.e[id].hp > 0 {
                    if let Some(k) = self.p[i].board.iter().position(|&x| x == id) {
                        // A live carrier still occupies its slot. Summons go to its right.
                        self.death_effects(i, id, k + 1, self.neighbors(i, k), self.order)?;
                    }
                }
            }
            Reaction::Reborn(i, id, k, death) => self.reborn(i, id, k, death)?,
            Reaction::ReturnReborn(i, batch) => batch.advance(self, i)?,
            Reaction::AttackEnemyMinion(i, x, order) => {
                if self.e[x].order == order && self.e[x].dormant == 0 && self.living(i, x) {
                    self.perform(i, x, Effect::AttackRandom(true), usize::MAX)?;
                }
            }
            Reaction::SummonGroup {
                owner,
                reward,
                token,
                remaining,
                copies_left,
                entries,
            } => self.advance_group(owner, reward, token, remaining, copies_left, entries)?,
            Reaction::RewardGroup(owner, entries, reward) => {
                self.finish_group(owner, entries, reward)?
            }
            Reaction::Challenge {
                i,
                id,
                target,
                orders,
                names,
                previous,
                remaining,
            } => {
                // A cancelled declaration ends the sequence. A reborn or
                // transformed minion is never the original combatant.
                let completed = self.e[id].attacks_completed;
                if remaining > 0
                    && previous != Some(completed)
                    && [id, target].into_iter().enumerate().all(|(k, x)| {
                        self.living(i ^ k, x)
                            && self.e[x].dormant == 0
                            && self.e[x].order == orders[k]
                            && self.e[x].name() == names[k]
                    })
                {
                    self.combat(i, id, target)?;
                    self.reactions.push_back(Reaction::Challenge {
                        i,
                        id,
                        target,
                        orders,
                        names,
                        previous: Some(completed),
                        remaining: remaining - 1,
                    });
                }
            }
            Reaction::TitanInfight(i, mut remaining) => {
                remaining.retain(|&(x, entry)| {
                    self.living(i, x) && self.e[x].order == entry && self.e[x].dormant == 0
                });
                let mut targets = self.minions(i);
                if !remaining.is_empty() && targets.len() > 1 {
                    let (x, _) = remaining.remove(self.rng.below(remaining.len()));
                    targets.retain(|&y| x != y);
                    let t = targets[self.rng.below(targets.len())];
                    self.combat(i, x, t)?;
                    self.reactions
                        .push_back(Reaction::TitanInfight(i, remaining));
                }
            }
            Reaction::Infight(i, x, order) => {
                if self.living(i, x) && self.e[x].order == order {
                    let mut targets = self.minions(i);
                    targets.retain(|&t| t != x && self.e[t].hp > 0);
                    if !targets.is_empty() {
                        let t = targets[self.rng.below(targets.len())];
                        self.combat(i, x, t)?;
                    }
                }
            }
            Reaction::HuntEnemy(i, x, entry, t, target_entry) => {
                if self.living(i, x)
                    && self.e[x].residence == entry
                    && self.e[x].dormant == 0
                    && self.e[t].hp > 0
                    && (self.p[1 - i].hero == t
                        || (self.living(1 - i, t)
                            && self.e[t].residence == target_entry
                            && self.e[t].dormant == 0))
                {
                    self.combat(i, x, t)?;
                }
            }
            Reaction::ForcedDuel(i, x, x_order, t, t_order, friendly_allowed) => {
                if self.p[i].board.contains(&x)
                    && self.e[x].order == x_order
                    && self.e[x].hp > 0
                    && (friendly_allowed || self.side(t) != i)
                    && self.e[x].dormant == 0
                    && self.e[t].dormant == 0
                    && self.p[self.side(t)].board.contains(&t)
                    && self.e[t].order == t_order
                    && self.e[t].hp > 0
                {
                    self.combat(i, x, t)?;
                }
            }
            Reaction::FollowAttack(i, x, t, order) => {
                if self.p[i].board.contains(&x)
                    && !self.e[x].silent
                    && self.e[x].hp > 0
                    && self.e[t].order == order
                    && self.e[t].hp > 0
                    && (self.p[1 - i].hero == t || self.p[1 - i].board.contains(&t))
                {
                    self.combat(i, x, t)?;
                }
            }
            Reaction::VisageAttack(i, x, entry) => {
                if self.living(i, x) && self.e[x].order == entry && self.e[x].dormant == 0 {
                    self.combat(i, x, self.p[1 - i].hero)?;
                }
            }
            Reaction::RandomAttack(i, x, order) => self.beast_attack(i, x, order)?,
            Reaction::TemporarySecret(i, n, pool) => self.temporary_secret(i, n, pool)?,
            Reaction::TutorKind(i, kind) => {
                self.tutor_matching(i, false, |e| e.f.kind == kind);
            }
            Reaction::NeptulonHand(i, x, order, target) => {
                if self.living(i, x)
                    && self.e[x].order == order
                    && self.e[x].dormant == 0
                    && self.characters(1 - i).contains(&target)
                    && self.e[target].hp > 0
                {
                    self.combat(i, x, target)?;
                }
            }
            Reaction::Strike(i, id, t, excess) => {
                let target = if let Some(target) = self.e[id].extra().redirected_to {
                    self.e[id].extra_mut().redirected_to = None;
                    target
                } else {
                    t
                };
                if !self.substitute_hands(i, id, target) {
                    self.strike(i, id, target, excess)?;
                }
            }
            Reaction::AttackNext(i, id, order, visited) => {
                self.attack_unvisited(i, id, order, visited)?
            }
            Reaction::AfterStrike(i, id, t) => self.after_strike(i, id, t)?,
            Reaction::HeldStealth(i, x) => {
                if self.p[i].hand.contains(&x) && self.e[x].name() == "CAP_006" {
                    self.e[x].progress = 1;
                }
            }
            Reaction::DiscardCopy(i, x) => {
                self.copy_current(i, x, usize::MAX)?;
            }
            Reaction::WeaponHit(i, w, t, attack) => self.weapon_hit(i, w, t, attack)?,
            Reaction::Cannon(i, x, order) => {
                if self.e[x].order == order && self.p[i].board.contains(&x) && self.e[x].hp > 0 {
                    self.perform(i, x, Effect::CannonShots, usize::MAX)?;
                }
            }
            Reaction::LeaveBoard(i, x, order) => {
                if self.e[x].order == order {
                    self.p[i].board.retain(|&id| id != x);
                    self.refresh_team(i);
                }
            }
            Reaction::WatfinReward(id, order) => {
                let e = &self.e[id];
                if e.order == order
                    && e.dormant == 0
                    && e.hp > 0
                    && self.p.iter().any(|p| p.board.contains(&id))
                {
                    self.buff(id, 1, 1);
                }
            }
            Reaction::Played(i, source, face, order, added, rattle, temporary) => {
                if temporary {
                    self.quest_event(i, "TLC_446", 1);
                }
                self.played(i, source, face, order, added, rattle)?
            }
            Reaction::Spore(x, entry) => {
                if self.living(self.side(x), x) && self.e[x].residence == entry {
                    self.transform_into(x, "BT_731")?;
                }
            }
            Reaction::EnemyEntry(i, x, entry, source, body) => {
                self.resolve_enemy_entry(i, x, entry, source, body)?
            }
            Reaction::SetSummonHealth(i, x, entry, h) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.set_stats(x, self.e[x].atk, h + self.e[x].aura_health);
                }
            }
            Reaction::EchoCard(i, c) => {
                let x = self.alloc(c)?;
                self.e[x].temporary = true;
                self.e[x].extra_mut().echo_copy = true;
                self.give(i, x);
            }
            Reaction::Harvest(i, original, name) => self.harvest(i, original, name)?,
            Reaction::CopyPlayed(i, x, entry) => {
                if self.e[x].order == entry && self.living(self.side(x), x) {
                    self.copy_current(i, x, usize::MAX)?;
                }
            }
            Reaction::Rain(i, source, n) => self.rain(i, source, n)?,
            Reaction::Lava(i, id, n) => self.lava(i, id, n)?,
            Reaction::Templars(i, a, order, b, played) => {
                self.merge_templars(i, a, order, b, played)?
            }
            Reaction::StealLowest(i, id, entry, n) => self.steal_lowest(i, id, entry, n)?,
            Reaction::Hits(i, id, n, targets) => self.split_damage(i, id, n, targets)?,
            Reaction::HeroDamage(i, n) => self.damage(self.p[i].hero, n),
            Reaction::MirrorDamage(i, x, n) => self.ability_damage(i, x, self.p[i].hero, n),
            Reaction::ReflectDamage(i, x, n) => self.ability_damage(i, x, self.p[1 - i].hero, n),
            Reaction::SummonForMana(i, mana) => {
                if self.p[i].board.len() < 7 {
                    self.summon_from_tier(i, mana, 1)?;
                }
            }
            Reaction::ShieldCaptured(i, x, order) => {
                if self.living(i, x) && self.e[x].residence == order && self.e[x].dormant == 0 {
                    self.e[x].flags |= SHIELD;
                }
            }
            Reaction::BuffCaptured(i, x, order, a, h) => {
                if self.p[i].board.contains(&x) && self.e[x].residence == order && self.e[x].hp > 0
                {
                    self.buff(x, a, h);
                }
            }
            Reaction::DealAttack(i, x, order) => {
                if self.p[i].board.contains(&x) && self.e[x].order == order && self.e[x].hp > 0 {
                    let mut targets = self.characters(1 - i);
                    targets.retain(|&t| self.e[t].hp > 0);
                    targets.sort_unstable();
                    if !targets.is_empty() {
                        let t = targets[self.rng.below(targets.len())];
                        self.ability_damage(i, x, t, self.attack(i, x));
                        self.deaths()?;
                    }
                }
            }
            Reaction::CopyToEnd(i, x) => {
                if self.p[i].board.contains(&x) && self.e[x].hp > 0 {
                    self.copy_current(i, x, usize::MAX)?;
                }
            }
            Reaction::Copy(i, id, order, count) => self.end_copies(i, id, order, count)?,
            Reaction::Top(i, n) => self.play_top(i, n)?,
            Reaction::CastTier(i, tier, n) => self.cast_spell_tier(i, tier, n)?,
            Reaction::FinishTurn => self.finish_turn()?,
            Reaction::ChangeTurn => self.change_turn()?,
            Reaction::ExtraTarget(i, id, extra) => self.run_extra_target(i, id, extra)?,
            Reaction::Jotun(i, copy) => {
                let x = self.alloc(copy.name())?;
                self.e[x] = Piece {
                    copied: true,
                    known: false,
                    cost_origin: self.order,
                    ..*copy
                };
                self.cast_random_target(i, x, casting::Preference::Enemy)?;
            }
            Reaction::Projection(i, groups) => carved::resume_projection(self, i, groups)?,
            Reaction::RepeatBody(i, id, t, arg, aimed, neighbors, first) => {
                self.repeat_body(i, id, t, arg, aimed, neighbors, first)?
            }
            Reaction::RetainedRepeat(i, id, t, arg, neighbors) => {
                self.run_with_neighbors(i, id, t, arg, 0, neighbors)?
            }
            Reaction::CastBudget(i, key, remaining) => self.cast_budget(i, key, remaining)?,
            Reaction::DragonWaves(i, id, n) => self.dragon_waves(i, id, n)?,
            Reaction::FinishRepeat(i, id, aimed) => self.spell_finish(i, id, aimed)?,
            Reaction::RepeatAgain(i, id, t, arg, aimed, neighbors) => {
                self.repeat_iteration(i, id, t, arg, aimed, neighbors, false)?
            }
            Reaction::ReleaseDeaths => {
                self.defer_deaths -= 1;
                self.deaths()?;
            }
            Reaction::CopyRattlePlayed(i, id, entry, x, res) => {
                if self.living(i, id)
                    && self.e[id].residence == entry
                    && !self.e[id].silent
                    && self.living(i, x)
                    && self.e[x].residence == res
                {
                    self.sized_transform(id, x, 2, true)?;
                }
            }
            Reaction::HitPlayed(i, id, target, entry) => {
                if self.living(i, target) && self.e[target].order == entry {
                    self.ability_damage(i, id, target, 1);
                }
            }
            Reaction::Reincarnate(i, owner, name) => {
                self.spawn_by_card(i, owner, name, usize::MAX)?
            }
            Reaction::GrantTauntStats(i, x, entry, a, h) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.buff(x, a, h);
                    self.e[x].flags |= TAUNT;
                }
            }
            Reaction::HealTarget(i, id, x, entry, n, spell) => {
                if self.e[x].residence == entry
                    && self.e[x].hp > 0
                    && self.p.iter().any(|p| p.hero == x || p.board.contains(&x))
                {
                    let prev = std::mem::replace(&mut self.effect_source, id);
                    self.heal_group(i, [x], n, spell);
                    self.effect_source = prev;
                    self.deaths()?;
                }
            }
            Reaction::SleepTarget(i, x, entry) => {
                if self.living(i, x) && self.e[x].residence == entry {
                    self.e[x].dormant = 2;
                    self.refresh_team(i);
                }
            }
            Reaction::RollSpellHit(i, id, x, order) => {
                let base = 4 + self.rng.below(2) as i32;
                if self.e[x].order == order
                    && self.e[x].hp > 0
                    && self.p.iter().any(|p| p.board.contains(&x))
                {
                    self.ability_damage(
                        i,
                        id,
                        x,
                        self.spell_base(i, id, base) * self.spell_factor(i),
                    );
                    self.deaths()?;
                }
            }
            Reaction::SpellHit(i, id, target, base) => {
                if self.e[target].hp > 0 && self.p.iter().any(|p| p.board.contains(&target)) {
                    let n = self.spell_base(i, id, base) * self.spell_factor(i);
                    self.deal_from(i, id, target, n);
                    self.deaths()?;
                }
            }
            Reaction::RepeatSpellHit(i, id, t, entry, base) => {
                if self.e[t].hp > 0
                    && self.e[t].residence == entry
                    && (self.p[1 - i].hero == t || self.living(1 - i, t))
                {
                    let n = self.spell_base(i, id, base) * self.spell_factor(i);
                    self.ability_damage(i, id, t, n);
                    self.deaths()?;
                }
            }
            Reaction::Replay(i, record, pref) => self.replay_card(i, record, pref, None)?,
            Reaction::PlayGenerated(i, id, record) => {
                if record.face.kind == "spell" {
                    let x = record.create(self)?;
                    self.automatic_spell(i, x)?;
                } else {
                    self.play_generated(i, id, record.face.name, None)?;
                }
            }
            Reaction::Offered(i, record, material) => {
                self.replay_card(i, record, casting::Preference::Any, material)?
            }
            Reaction::StoneCharge(i, w, entry) => {
                if self.p[i].weapon == w && self.e[w].order == entry {
                    self.spend_durability(i, w);
                }
            }
            Reaction::ReplayBody(i, id, entry, f, pref) => {
                self.replay_body(i, id, entry, f, pref)?
            }
            Reaction::PackSlot(source, c) => {
                // Each slot follows its physical source, even after a control change or shuffle.
                let owner = self
                    .p
                    .iter()
                    .position(|p| {
                        p.board.contains(&source)
                            || p.grave.contains(&source)
                            || p.hand.contains(&source)
                            || p.deck.contains(&source)
                    })
                    .ok_or(5)?;
                self.play_generated(owner, source, c, None)?;
            }
            Reaction::Lesson(i, x, t, entry) => self.cast_lesson(i, x, t, entry)?,
            Reaction::Teach(i, id, x, entry, pool) => {
                let options = self.pick(pool, 3, false)?;
                self.offer_for(
                    i,
                    Choice::Teach(x, entry),
                    id,
                    options.into_iter().map(|c| (c, 0)).collect(),
                );
            }
            Reaction::CarvedTree(i, c) => {
                let x = self.alloc("MEND_046t")?;
                self.e[x].extra_mut().carved = Some(c);
                self.give(i, x);
            }
            Reaction::Relaunch(i, slot) => {
                if self.p[i].board.len() < 7 {
                    let (name, parts) = self.p[i].extra().launched_ships[slot].clone();
                    let x = self.alloc(name)?;
                    self.launch_material(i, x, usize::MAX, parts)?;
                }
            }
            Reaction::DiscardSummon(i, x) => {
                if self.p[i].board.len() < 7 && self.p[i].grave.contains(&x) {
                    self.p[i].grave.retain(|&y| x != y);
                    self.recruit(i, i, x, usize::MAX)?;
                }
            }
            Reaction::DrawnRattle(i, x, entry) => {
                if self.p[i].hand.contains(&x) && self.e[x].residence == entry && !self.e[x].silent
                {
                    self.death_effects(i, x, usize::MAX, [0, 0], self.order)?;
                }
            }
            Reaction::DrawGroup(group) => group.advance(self)?,
            Reaction::Mage(i, id, after) => after.run(self, i, id)?,
            Reaction::MageOffer(i, id, more) => more.resume(self, i, id)?,
            Reaction::DrawLeaf(group) => group.replacement(self),
            Reaction::ShuffleExtra(i, material) => {
                if self.p[i].deck.len() < 99 {
                    let x = self.e.len();
                    self.e.push(*material);
                    let k = self.rng.below(self.p[i].deck.len() + 1);
                    self.p[i].deck.insert(k, x);
                    self.note_plague(i, x);
                    self.note_shuffle(i);
                    self.copy_shuffled_to_hand(i, x);
                }
            }
            Reaction::FrozenHit(i, x, t, entry) => {
                if self.e[t].residence == entry
                    && self.e[t].hp > 0
                    && (self.living(1 - i, t) || self.p[1 - i].hero == t)
                {
                    self.ability_damage(i, x, t, 3);
                    self.deaths()?;
                }
            }
            Reaction::RockEnd(id, entry) => {
                if self.e[id].residence == entry {
                    self.e[id].extra_mut().rocking = 0;
                }
            }
            Reaction::Courier(i, x, material) => {
                let previous = std::mem::replace(&mut self.effect_source, x);
                self.deliver_copy(i, *material)?;
                self.effect_source = previous;
            }
            Reaction::Painting(i, x, entry, c) => {
                if self.living(i, x) && self.e[x].residence == entry && !self.e[x].silent {
                    self.transform_into(x, c)?;
                }
            }
            Reaction::EndBonusCast(x, entry) => {
                if self.e[x].residence == entry {
                    self.e[x].extra_mut().casting_after_spell = false;
                }
            }
            Reaction::DrawnCopy(i, material) => {
                self.deliver_copy(i, *material)?;
            }
            Reaction::Alabaster(i, material) => {
                let x = self.deliver_copy(i, *material)?;
                // A mirror may replace the printed face when it enters hand.
                self.e[x].set_cost(1);
                self.e[x].zero_turn = 0;
            }
            Reaction::DrawCast(i, id, pending) => {
                self.automatic_spell(i, id)?;
                self.reactions.push_back(match pending {
                    Some(group) => Reaction::DrawLeaf(group),
                    None => Reaction::ReplacementDraw(i),
                });
                // Resolve the entire replacement draw before reinserting the plague.
                if self.p[i].extra().endless_plagues && self.e[id].f.plague() {
                    self.reactions
                        .push_back(Reaction::ReturnPlague(i, self.e[id].name()));
                }
                if self.e[id].name() == "TRL_541t" {
                    self.reactions.push_back(Reaction::Effect(
                        i,
                        id,
                        Effect::Frontier(frontier::Action::BloodCopies),
                    ));
                }
            }
            Reaction::ReturnPlague(i, c) => {
                self.shuffle_generated(1 - i, i, std::iter::once((c, None)))?
            }
            Reaction::ReplacementDraw(i) => {
                self.draw(i);
            }
            Reaction::RepeatSecret(i, id, s, event) => self.resolve_secret_body(i, id, s, event)?,
            Reaction::Secret(i, id, event) => self.resolve_secret(i, id, event)?,
            Reaction::ResumePlay(play, done) => self.finish_play(play, done)?,
            Reaction::NeighborPower(i, id, t, entry, arg, freeze) => {
                if self.living(self.side(t), t)
                    && self.e[t].residence == entry
                    && self.e[t].dormant == 0
                {
                    self.run_card(i, id, t, arg, 0)?;
                    if freeze && self.e[t].hp > 0 {
                        self.freeze_target(t);
                    }
                    self.deaths()?;
                }
            }
            Reaction::FirePower(i, t, entry) => self.fire_power(i, t, entry)?,
            Reaction::RepeatPower(i, id, t, arg) => {
                if t == 0 || self.characters(i).contains(&t) || self.characters(1 - i).contains(&t)
                {
                    self.run_card(i, id, t, arg, 0)?;
                    self.deaths()?;
                }
            }
            Reaction::VelenCry(i, id, k, f) => {
                self.replay_payload(i, id, k, f, casting::Preference::Any, true)?
            }
            Reaction::EndReplay(c) => {
                if self.repeating.pop() != Some(c) {
                    return Err(5);
                }
            }
            Reaction::FirstCry(i, id, entry, face) => self.repeat_first_cry(i, id, entry, face)?,
            Reaction::RepeatCry(play, face) => self.repeat_battlecry(play, face)?,
            Reaction::AdvanceDormancy(i, id, order, name) => {
                let e = &mut self.e[id];
                if e.order == order
                    && e.name() == name
                    && e.dormant > 0
                    && self.p[i].board.contains(&id)
                {
                    e.tick_dormancy(self.turn);
                    if e.dormant == 0 {
                        self.refresh_team(i);
                        self.capture(i, id, Window::Awaken);
                    }
                }
            }
            Reaction::TakeVoid(i) => {
                let n = self.p[i].extra().void_cards.len();
                if n > 0 {
                    let k = if n == 1 { 0 } else { self.rng.below(n) };
                    let x = self.p[i].extra_mut().void_cards.remove(k);
                    self.give(i, x);
                }
            }
            Reaction::StartDraw => self.scheduled_draw(self.active),
        }
        Ok(false)
    }

    pub(super) fn spell_start(
        &mut self,
        i: Seat,
        id: Id,
        target: Id,
        arg: i32,
        from_hand: bool,
    ) -> Checked {
        if self.p[i].extra().next_spell_drain {
            self.p[i].extra_mut().next_spell_drain = false;
            self.e[id].extra_mut().drain_turn = Some(self.turn);
        }
        self.remember_other_choice(i, id, arg);
        self.prepare_extra_targets(i, id, target, arg, from_hand);
        self.remember_target_spell(i, id, target);
        let friendly =
            target != 0 && self.p[i].board.contains(&target) && self.e[target].f.kind == "minion";
        let enemy =
            target != 0 && (self.p[1 - i].board.contains(&target) || target == self.p[1 - i].hero);
        let big = self.e[id].cast_quote >= 6;
        if friendly || enemy || big {
            let r = replay::Record::capture(id, &self.e[id], self.e[id].f);
            let h = self.p[i].extra_mut();
            if friendly {
                h.last_friendly_spell = Some(r);
            }
            if enemy {
                h.last_enemy_spell = Some(r);
            }
            if big {
                h.last_big_spell = Some(r);
            }
        }
        if target == self.p[i].hero
            || (target != 0
                && self.e[target].f.kind == "minion"
                && self.p[i].board.contains(&target))
        {
            self.p[i].friendly_spell_casts += 1;
        }
        self.p[i].cast_history.push((id, self.e[id].name(), false));
        if self.e[id].cast_quote >= 5 {
            self.p[i].extra_mut().expensive_spell_turn = Some(self.turn);
        }
        if from_hand {
            self.remember_played_spell(id);
            self.note_spell_play(i, id, target, arg);
        }
        self.p[i].hand_cast_count += usize::from(from_hand);
        self.e[id].moonlight = std::mem::take(&mut self.p[i].moonlight);
        // Only held mirrors witness this accepted cast. A mirror drawn
        // by this spell will not retroactively copy its own draw source.
        for &x in &self.p[i].hand {
            if from_hand {
                if let Condition::SpellsHeld(n) = self.e[x].f.card.condition {
                    let school = self.e[id].f.school;
                    self.e[x].witness_held_spell(school, n);
                }
            }
            match self.e[x].name() {
                "TID_085" if self.e[id].f.school == "holy" => self.e[x].progress = 1,
                "TSC_087" | "VAC_304" if self.e[x].extra().returns.len() < 3 => {
                    let spell = self.e[id].name();
                    self.e[x].extra_mut().returns.push(spell);
                    self.e[x].progress += 1;
                }
                "TSC_658" => {
                    let cost = self.e[id].cast_quote;
                    self.e[x].extra_mut().held_spell_costs.push(cost);
                }
                _ => {}
            }
            if self.e[x].name() == "DEEP_004" {
                self.e[x].discount += 1;
            }
            if self.e[x].spell_mirror || self.e[x].name() == "CORE_RLK_567" {
                self.e[x] = Piece {
                    spell_mirror: true,
                    known: false,
                    starting_owner: self.e[x].starting_owner,
                    face_replaced: true,
                    cost_origin: self.order,
                    ..self.e[id].physical_copy()
                };
            }
        }
        if from_hand && self.e[id].f.school == "fel" {
            self.p[i].hand_fel_casts += 1;
        }
        self.p[i].holy_shadow |= match self.e[id].f.school {
            "holy" => 1,
            "shadow" => 2,
            _ => 0,
        };
        self.progress_cast(i, self.e[id].f.school);
        self.notify_spell_start(i, id, target, from_hand)
    }

    // Attempt listeners also see countered casts. Only accepted casts advance hand upgrades.
    pub(super) fn notify_spell_start(
        &mut self,
        i: Seat,
        id: Id,
        target: Id,
        from_hand: bool,
    ) -> Checked {
        if let Some((turn, x, entry)) = self.e[id].extra().cutter {
            if from_hand
                && turn == self.turn
                && self.living(i, x)
                && self.e[x].residence == entry
                && !self.e[x].silent
            {
                self.buff(x, 1, 2);
                self.e[x].flags |= TAUNT;
            }
        }
        self.check_secrets(1 - i, SecretEvent::CastStart);
        if i == self.active && self.consume_secret(1 - i, Secret::ManaBind) {
            for _ in 0..self.secret_triggers(1 - i) {
                let x = self.fresh_spell_copy(id)?;
                self.e[x].set_cost(0);
                self.give(1 - i, x);
            }
        }
        let mut listeners = Vec::new();
        for owner in [i, 1 - i] {
            for x in self.p[owner]
                .board
                .iter()
                .copied()
                .chain(self.passive_power(owner))
            {
                let e = &self.e[x];
                if e.silent || (x != self.p[owner].power && e.hp <= 0) || e.dormant != 0 {
                    continue;
                }
                if from_hand && e.f.card.aura == Aura::ShareHandSpell {
                    listeners.push((e.order, 1 - i, x, Effect::CopySpell(id)));
                }
                if owner != i && e.name() == "GVG_028" && self.e[id].name() != "GVG_028t" {
                    listeners.push((e.order, owner, x, Effect::CopySpell(id)));
                    listeners.push((e.order, i, x, Effect::Gain("GVG_028t")));
                }
                if owner == i
                    && e.name() == "BAR_918"
                    && self.e[id].f.school == "shadow"
                    && self.e[id].cast_quote >= 1
                {
                    listeners.push((e.order, i, x, Effect::CopyFreeSpell(id)));
                }
                if owner != i {
                    if let Some((Window::OpponentSpellStart, body)) = e.f.card.trigger {
                        let body = match body {
                            Effect::Historical(history::wave::Ability::OpponentTier(_)) => {
                                Effect::Historical(history::wave::Ability::OpponentTier(
                                    self.e[id].cast_quote,
                                ))
                            }
                            other => other,
                        };
                        listeners.push((e.order, owner, x, body));
                    }
                    continue;
                }
                if e.name() == "AV_127" && self.e[id].f.school == "frost" {
                    listeners.push((e.order, i, x, Effect::BuffSelf(2, 2)));
                }
                if matches!(e.name(), "TOY_340t1" | "TOY_340") && !e.burst_used {
                    listeners.push((e.order, i, x, Effect::BuffSelf(2, 2)));
                }
                if let Some((window, body)) = e.f.card.trigger {
                    if window == Window::SpellStart
                        || (window == Window::OneCostCast && self.e[id].cast_quote == 1)
                        || (from_hand && window == Window::HandCast)
                        || (window == Window::TargetedByOwnSpell && target == x)
                    {
                        let quote = self.e[id].cast_quote;
                        let body = match body {
                            Effect::StoneSummon => Effect::SummonTier(quote, 1),
                            Effect::FillSpellTier => {
                                Effect::SummonTier(quote, 7 - self.p[i].board.len())
                            }
                            Effect::ArmorFromSpellCost => Effect::Armor(quote),
                            Effect::FrogTutor => Effect::TutorSpellCost(quote.saturating_add(1)),
                            other => other,
                        };
                        listeners.push((e.order, i, x, body));
                    }
                }
            }
        }
        listeners.sort_by_key(|row| row.0);
        for (_, recipient, x, body) in listeners {
            if matches!(self.e[x].name(), "TOY_340t1" | "TOY_340") && body == Effect::BuffSelf(2, 2)
            {
                self.e[x].burst_used = true;
            }
            self.reactions
                .push_back(Reaction::Effect(recipient, x, body));
        }
        self.flush()
    }
    pub(super) fn spell_finish(&mut self, i: Seat, id: Id, aimed_at_minion: bool) -> Checked {
        if self.extra_spell_bodies(i, id, aimed_at_minion)? {
            return Ok(());
        }
        if let Some(row) = self.p[i]
            .cast_history
            .iter_mut()
            .rev()
            .find(|row| row.0 == id && !row.2)
        {
            row.2 = true;
        }
        self.reward_split(i, id);
        self.p[i].spells_finished += 1;
        self.p[i].expensive_casts += u32::from(self.e[id].cast_quote >= 5);
        self.tide_spell(i, id);
        self.count_sleepers(i, "TSC_657", self.e[id].cast_quote, 5);
        if self.e[id].f.school == "fire" {
            self.count_sleepers(i, "RLK_604", 1, 1);
        }
        if !self.e[id].extra().friendly_cast_targets.is_empty() {
            for (x, entry) in std::mem::take(&mut self.e[id].extra_mut().friendly_cast_targets) {
                if self.living(i, x)
                    && self.e[x].residence == entry
                    && !self.e[x].silent
                    && matches!(self.e[x].name(), "TID_098" | "ONY_020")
                {
                    let body = if self.e[x].name() == "ONY_020" {
                        Effect::BuffSelf(2, 0)
                    } else {
                        Effect::Draw(1)
                    };
                    self.reactions.push_back(Reaction::Effect(i, x, body));
                }
                for _ in self.p[i]
                    .board
                    .iter()
                    .filter(|&&y| self.e[y].provides(Aura::Pelagos))
                {
                    self.reactions
                        .push_back(Reaction::BalanceStats(i, x, entry));
                }
            }
        }
        self.p[i].nature_this_turn += i32::from(self.e[id].f.school == "nature");
        self.check_secrets(1 - i, SecretEvent::CompletedSpell);
        self.p[i].cast_schools |= casting::school_bit(self.e[id].f.school);
        if self.e[id].f.school == "nature" {
            for _ in 0..self.p[i].extra().nature_whelps.min(7) {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon("REV_314t")));
            }
        }
        if self.e[id].f.school == "holy" {
            self.p[i]
                .holy_casts
                .push(replay::Record::capture(id, &self.e[id], self.e[id].f));
            self.p[i].holy_total += 1;
        }
        let fel = self.e[id].f.school == "fel";
        if fel {
            self.p[i].fel_turn = self.turn;
            for &x in &self.p[i].board {
                if self.e[x].name() == "CATA_527" {
                    self.e[x].cooldown = 0;
                }
            }
        }
        let fire = self.e[id].f.school == "fire";
        let mut listeners = self.listeners(i, |w, _| {
            (fel && w == Window::FelFinished)
                || (fire && w == Window::FireFinished)
                || (self.e[id].f.school == "frost" && w == Window::FrostFinished)
                || (self.e[id].f.school == "nature" && w == Window::NatureFinished)
                || (self.e[id].f.school == "holy" && w == Window::HolyFinished)
                || (self.e[id].f.school == "shadow" && w == Window::ShadowFinished)
                || w == Window::SpellFinish
                || (aimed_at_minion && w == Window::SpellOnMinion)
        });
        if !self.p[i].quests.is_empty() {
            for &x in &self.p[i].quests {
                if matches!(
                    (self.e[x].name(), self.e[id].f.school),
                    ("TLC_817t", "holy") | ("TLC_817t2", "shadow")
                ) {
                    listeners.push((self.e[x].order, x, Effect::SchoolQuest));
                }
            }
            listeners.sort_by_key(|row| row.0);
        }
        let w = self.p[i].weapon;
        if w != 0 && self.e[w].name() == "KAR_097t" {
            listeners.push((
                self.e[w].order,
                w,
                Effect::Historical(history::wave::Ability::Artifact(
                    history::artifacts::Reward::Atiesh(self.e[id].cast_quote),
                )),
            ));
            listeners.sort_by_key(|row| row.0);
        }
        if !self.p[i].extra().manastorm.is_empty() {
            for &(order, x) in &self.p[i].extra().manastorm {
                listeners.push((order, x, Effect::StormSummon(self.e[id].f.cost)));
            }
            listeners.sort_by_key(|t| t.0);
        }
        if let Some((order, count)) = &mut self.p[i].hamuul {
            *count = (*count + 1) % 3;
            if *count == 0 {
                listeners.push((*order, id, Effect::Imbue));
                listeners.sort_by_key(|t| t.0);
            }
        }
        if self.e[id].f.school == "holy" {
            for timer in &self.p[i].timers {
                if timer.kind == Ongoing::Oathbinder {
                    listeners.push((
                        timer.order,
                        timer.source,
                        Effect::HolySoldier(self.e[id].cast_quote),
                    ));
                }
            }
            listeners.sort_by_key(|t| t.0);
        }
        for (_, source, body) in listeners {
            if body == Effect::NagaSwitch(true) && self.e[source].progress != 1 {
                continue;
            }
            if self.e[source].name() == "MIS_303" {
                if !self.e[source].extra().casting_after_spell {
                    self.e[source].extra_mut().casting_after_spell = true;
                    self.reactions.push_back(Reaction::CastTier(
                        i,
                        self.e[id].cast_quote.saturating_add(1),
                        1,
                    ));
                    self.reactions
                        .push_back(Reaction::EndBonusCast(source, self.e[source].residence));
                }
                continue;
            }
            let body = if self.e[source].name() == "TRL_309" {
                history::listeners::tiger(self.e[id].cast_quote)
            } else if body == Effect::HitHeroFromSpellCost {
                Effect::DamageHero(self.e[id].cast_quote)
            } else {
                body
            };
            self.reactions.push_back(Reaction::Effect(i, source, body));
        }
        self.observe(1 - i, |w, _| w == Window::OpponentSpellFinish);
        self.flush()
    }

    pub(super) fn complete(&mut self, i: Seat, completion: Completion) -> Checked {
        if self.winner != 0 {
            return Ok(());
        }
        if let Some(wait) = &mut self.wait {
            wait.completion = Some(completion);
            return Ok(());
        }
        match completion {
            Completion::PaidPlay(play, destination, keywords) => {
                return self.resume_paid_play(play, destination, keywords)
            }
            Completion::PaidPower(id, t, arg) => return self.resume_paid_power(i, id, t, arg),
            Completion::ShrineCast(id, mana) => return self.shrine_cast(i, id, mana),
            Completion::Power => {
                self.p[i].clear_power_damage_bonus();
                self.observe(i, |w, _| w == Window::ManualPower);
                self.check_secrets(1 - i, SecretEvent::ManualPower);
            }
            Completion::Location { id, private_target } => {
                self.advance_location(i, id)?;
                for &x in &self.p[i].board {
                    let e = &self.e[x];
                    if e.name() == "VAC_956" && !e.silent && e.dormant == 0 && e.hp > 0 {
                        self.reactions
                            .push_back(Reaction::Effect(i, x, Effect::Armor(3)));
                    }
                }
                if private_target {
                    self.owner_only_events.push(self.events.len());
                }
                self.event(18, i, 0)
            }
            Completion::Card {
                submitted_temporary,
                before_cast,
                draenei_copies,
                echo,
                copied_from,
                paid_rattle,
                destroy_paid,
                source,
                face,
                added_tribe,
                aimed_at_minion,
                twice,
                extra,
            } => {
                if let Some(body) = extra {
                    let effect = match body {
                        Effect::RandomEnemy(n) => Effect::RandomEnemy(self.spell(i, n)),
                        _ => body,
                    };
                    self.perform(i, source, effect, usize::MAX)?;
                    self.deaths()?;
                }
                if face.kind == "spell" && !twice {
                    self.spell_finish(i, source, aimed_at_minion)?;
                }
                if draenei_copies > 0
                    && self.e[source].order > before_cast
                    && self.living(i, source)
                {
                    let copies = usize::from(draenei_copies).min(7 - self.p[i].board.len());
                    for _ in 0..copies {
                        self.reactions.push_back(Reaction::CopyPlayed(
                            i,
                            source,
                            self.e[source].order,
                        ));
                    }
                }
                if let Some((owner, entry)) = destroy_paid {
                    self.reactions
                        .push_back(Reaction::DestroyPresent(owner, source, entry));
                }
                if echo {
                    for &x in &self.p[i].board {
                        let e = &self.e[x];
                        if x != source
                            && e.name() == "GIL_510"
                            && !e.silent
                            && e.dormant == 0
                            && e.hp > 0
                        {
                            self.reactions.push_back(Reaction::Effect(
                                i,
                                x,
                                Effect::BuffSelf(1, 1),
                            ));
                        }
                    }
                    self.reactions.push_back(Reaction::EchoCard(i, face.name));
                }
                if let Some(original) = copied_from {
                    if self.p[i]
                        .board
                        .iter()
                        .any(|&x| x != source && self.e[x].provides(Aura::Harvest))
                    {
                        self.reactions
                            .push_back(Reaction::Harvest(i, original, face.name));
                    }
                }
                self.reactions.push_back(Reaction::Played(
                    i,
                    source,
                    face,
                    before_cast,
                    added_tribe,
                    paid_rattle,
                    submitted_temporary,
                ));
            }
        }
        self.flush()
    }

    fn played(
        &mut self,
        i: Seat,
        source: Id,
        face: &'static Face,
        before_cast: i32,
        added_tribe: Option<Name>,
        paid_rattle: Option<i32>,
    ) -> Checked {
        if self.p.iter().any(|p| self.e[p.hero].hp <= 0) {
            return Ok(());
        }
        if self.e[source].extra().pacified_cry.is_some() {
            self.e[source].extra_mut().pacified_cry = None;
        }
        if self.e[self.p[i].power].name() == "ICC_830p" {
            self.e[self.p[i].power].used = 0;
        }
        self.event(9, i, 0);
        self.progress_stored_on_play(i, source);
        self.record_turn_card(i, source, face);
        if face.flags & GOD != 0 {
            self.p[i].extra_mut().played_old_god = true;
        }
        if let Some((other, entry)) = self.e[source].extra().loot_partner {
            self.e[source].extra_mut().loot_partner = None;
            if self.p[i].hand.contains(&other)
                && self.e[other].residence == entry
                && self.e[other]
                    .extra()
                    .loot_partner
                    .is_some_and(|(x, _)| x == source)
            {
                self.e[other].extra_mut().loot_partner = None;
                self.discard_hand_card(i, other);
            }
        }
        if let Some(group) = self.e[source].extra().manastorm {
            self.e[source].extra_mut().manastorm = None;
            for &x in &self.p[i].hand {
                if self.e[x].extra().manastorm == Some(group) {
                    self.e[x].discount -= 1;
                }
            }
        }
        if face.name == "DAL_432" {
            self.gain_temporary(i, face.name, 0)?;
        }
        if history::volleys::is_corrupted(face.name) {
            self.p[i].extra_mut().corrupted_plays.push(face.name);
        }
        for &c in history::derivatives::derivatives(face.name) {
            self.gain(i, c)?;
        }
        if face.name == "YOD_001" {
            self.gain(i, "YOD_001ts")?;
        }
        if face.name == "DAL_351" {
            self.gain(i, "DAL_351ts")?;
        }
        if face.name == "DAL_177" {
            self.gain(i, "DAL_177ts")?;
        }
        if face.name == "DAL_577" {
            self.gain(i, "DAL_577ts")?;
        }
        if face.name == "MIS_918" {
            self.gain(i, "MIS_918t")?;
        }
        if face.kind == "spell" {
            if let Some(k) = self.p[i]
                .extra()
                .issued_spells
                .iter()
                .position(|set| set.contains(&source))
            {
                let set = &mut self.p[i].extra_mut().issued_spells[k];
                for x in set.iter_mut() {
                    if *x == source {
                        *x = 0;
                    }
                }
                if *set == [0; 3] {
                    self.p[i].extra_mut().issued_spells.remove(k);
                    self.reactions
                        .push_back(Reaction::Effect(i, source, Effect::Gain("TIME_861")));
                }
            }
        }

        if face.name == "EDR_526" {
            self.p[i].renferal_plays += 1;
        }
        self.return_supplied(i, source)?;
        let form = book().devourer.get(face.name);
        self.p[i].blood_played += form.map_or(0, |(_, counts)| i32::from(counts[0]));
        if face.kind == "minion" && (face.tribes != "-" || added_tribe.is_some()) {
            self.p[i].completed_types.push((face.tribes, added_tribe));
        }
        for &x in &self.p[i].hand {
            let e = &mut self.e[x];
            if e.f.card.devourer {
                if let Some(&(to, _)) = form {
                    if e.name() != to {
                        e.upgrade_hand(to, 0);
                    }
                }
            }
            if e.extra().corrupt_source == Some(source) {
                e.extra_mut().corrupt_source = None;
                if matches!(
                    e.name(),
                    "EDR_846" | "TOY_341" | "TOY_341t" | "BE_EVENT_104"
                ) {
                    e.progress = 1;
                } else if let Some(form) = e.corrupt_form() {
                    if e.name() == "DMF_124t" {
                        e.gain_stats(1, 1);
                    } else if e.name() == "DMF_248" {
                        let dur = e.max;
                        e.upgrade_hand(form, 1);
                        e.dur = dur.clamp(1, i32::MAX as i64) as i32;
                    } else {
                        e.upgrade_hand(form, 1);
                    }
                }
            }
        }
        if face.kind == "minion"
            && face
                .tribes
                .split(',')
                // The deck pirate listens to the printed play record.
                .any(|t| matches!(t, "pirate" | "all"))
        {
            for &x in &self.p[i].hand {
                if self.e[x].name() == "DRG_056" && !self.e[x].silent {
                    self.reactions.push_back(Reaction::SummonStored(i, x));
                }
            }
            for &x in &self.p[i].deck {
                if self.e[x].name() == "CFM_637" {
                    self.reactions.push_back(Reaction::SummonStored(i, x));
                }
            }
        }
        if !self.p[i].extra().investigations.is_empty() {
            let key = *book().same_name.get(face.name).unwrap_or(&face.name);
            let before = self.p[i].extra().investigations.len();
            self.p[i].extra_mut().investigations.retain(|&c| c != key);
            for _ in self.p[i].extra().investigations.len()..before {
                for _ in 0..3 {
                    self.gain(1 - i, "GAME_005")?;
                }
            }
        }
        for &x in &self.p[i].board {
            if self.e[x].name() == "SW_077"
                && self.e[x].dormant == INDEFINITE_DORMANCY
                && x != source
                && self.e[x].order <= before_cast
            {
                self.e[x].extra_mut().sleep_progress += 1;
                if self.e[x].extra().sleep_progress >= 3 {
                    self.reactions
                        .push_back(Reaction::Effect(i, x, Effect::Wake));
                }
            }
            if self.e[x].dormant > 0 && self.e[x].name() == "TIME_063" {
                // Custom trials (CAP) and locations (TLC) are not Black Empire
                // cards. Unclassified content still requires an explicit ruling.
                if book().unclassified.contains(face.name)
                    && book().printing(face.name) == face.name
                {
                    return Err(5);
                }
                // Local rule: the assembled card belongs to the expansion
                // that introduced Assemble, not either donor's expansion.
                if book().latest.contains(face.name) || book().assembled.contains_key(face.name) {
                    self.e[x].tick_dormancy(self.turn);
                }
            }
        }
        self.check_secrets(1 - i, SecretEvent::Played(source, face.kind, false));
        if face.kind == "minion"
            && !self.p[1 - i].secrets.is_empty()
            && self.p[i]
                .played_entries
                .iter()
                .any(|&(x, order)| x == source && order > before_cast)
        {
            self.check_secrets(1 - i, SecretEvent::SummonedFromHand(source, face.name));
        }
        if self.p[1 - i].extra().copy_next_enemy > 0 {
            let copies = std::mem::take(&mut self.p[1 - i].extra_mut().copy_next_enemy);
            for _ in 0..copies {
                let x = self.alloc(face.name)?;
                self.e[x].copied = true;
                if face.kind == "spell" {
                    let (src, dst) = self.e.split_at_mut(x);
                    dst[0].inherit_spell(&src[source]);
                }
                self.give(1 - i, x);
            }
        }
        self.p[i].follow.retain(|&(x, body)| {
            if x == source {
                self.reactions.push_back(Reaction::Effect(i, source, body));
            }
            x != source
        });
        if let Some(k) = self.p[i]
            .trail_rewards
            .iter()
            .position(|reward| reward.card == source)
        {
            let reward = self.p[i].trail_rewards.remove(k);
            self.offer_for(
                i,
                Choice::RemainingOffer {
                    from_deck: reward.from_deck,
                },
                reward.source,
                reward.remaining,
            );
        }
        // A spell can summon a fresh Spellburst carrier. Only a surviving
        // board presence from the original cast window is eligible.
        let mut listeners = Vec::new();
        let (turn, copies) = self.p[i].extra().stampede;
        if turn == self.turn
            && copies > 0
            && face
                .tribes
                .split(',')
                .chain(added_tribe)
                .any(|t| matches!(t, "all" | "beast"))
        {
            for _ in 0..copies {
                listeners.push((
                    0,
                    Reaction::Effect(i, source, Effect::GainRandom("old_beasts")),
                ));
            }
        }
        for &x in &self.p[i].board {
            if self.e[x].dormant == INDEFINITE_DORMANCY && self.e[x].name() == "UNG_065t" {
                self.e[x].progress += 1;
                if self.e[x].progress == 4 {
                    listeners.push((
                        self.e[x].order,
                        Reaction::Effect(i, x, Effect::ReviveFlower),
                    ));
                }
            }
        }
        if let Some(entry) = paid_rattle {
            for &order in &self.p[i].ammunae {
                listeners.push((order, Reaction::CopyPlayed(i, source, entry)));
            }
        }
        if let Effect::Secret(secret) = face.card.play {
            self.p[i].extra_mut().secrets_played += 1;
            for (order, x, body) in self.listeners(i, |w, _| w == Window::OwnSecretPlayed) {
                let body = history::mysteries::for_secret(body, secret);
                listeners.push((order, Reaction::Effect(i, x, body)));
            }
            for owner in [i, 1 - i] {
                for (order, x, body) in self.listeners(owner, |w, _| w == Window::PlayedSecret) {
                    listeners.push((order, Reaction::Effect(owner, x, body)));
                }
            }
        }
        for id in self.p[i].board.iter().copied().chain(self.passive_power(i)) {
            let e = &self.e[id];
            if e.silent
                || (id != self.p[i].power
                    && e.hp <= 0
                    && !(e.f.kind == "location"
                        && e.dur > 0
                        && e.f.card.spellburst != Effect::None))
                || e.dormant != 0
            {
                continue;
            }
            if id != source {
                match e.name() {
                    "ETC_422" if self.p[i].last_play_cost == e.progress + 1 => {
                        let cost = e.progress + 2;
                        listeners.push((
                            e.order,
                            Reaction::Effect(i, id, history::responses::beat(cost)),
                        ));
                    }
                    "TSC_620" | "WW_402"
                        if e.order <= before_cast
                            && ((e.progress == 0
                                && face.kind == "minion"
                                && self.e[source].tribe("naga"))
                                || (e.name() == "TSC_620"
                                    && e.progress == 1
                                    && face.kind == "spell")) =>
                    {
                        listeners.push((
                            e.order,
                            Reaction::Effect(i, id, Effect::NagaSwitch(e.progress == 1)),
                        ))
                    }
                    "AV_321"
                        if face.kind == "minion"
                            && self.board_flags(i, source) & TAUNT != 0
                            && e.order <= before_cast =>
                    {
                        listeners.push((e.order, Reaction::Effect(i, id, Effect::Draw(1))))
                    }
                    "BAR_317" if (face.cry || face.combo) && e.order <= before_cast => {
                        listeners.push((e.order, Reaction::Effect(i, id, Effect::Draw(1))))
                    }
                    "TTN_920"
                        if face.kind == "minion"
                            && self.e[source].tribe("mech")
                            && e.order <= before_cast =>
                    {
                        listeners.push((
                            e.order,
                            Reaction::Effect(i, id, history::artifacts::gadget()),
                        ));
                    }
                    "SC_752" | "SC_765"
                        if matches!(face.name, "SC_752" | "SC_765") && e.order <= before_cast =>
                    {
                        listeners.push((
                            e.order,
                            Reaction::Templars(i, id, e.order, source, self.e[source].order),
                        ));
                    }
                    "CS3_019" if face.outcast => {
                        listeners.push((e.order, Reaction::Effect(i, id, Effect::ReturnCaster)))
                    }
                    "BOT_103" if self.e[source].extra().rightmost && e.order <= before_cast => {
                        listeners.push((e.order, Reaction::Effect(i, id, Effect::Draw(1))))
                    }
                    "SW_115" if face.cry && face.kind == "minion" => {
                        if let Some(first) = self.p[i]
                            .turn_cards
                            .iter()
                            .find(|c| c.face.kind == "minion" && c.face.cry)
                        {
                            listeners
                                .push((e.order, Reaction::FirstCry(i, id, e.residence, *first)));
                        }
                    }
                    "VAC_503"
                        if face.kind == "minion"
                            && (face.has_printed_rattle()
                                || !self.e[source].extra().granted_rattles.is_empty())
                            && self.living(i, source) =>
                    {
                        listeners.push((
                            e.order,
                            Reaction::DestroyPresent(i, source, self.e[source].residence),
                        ))
                    }
                    "YOP_028"
                        if face.kind == "minion"
                            && face
                                .tribes
                                .split(',')
                                .chain(added_tribe)
                                .any(|v| matches!(v, "beast" | "all")) =>
                    {
                        listeners.push((
                            e.order,
                            Reaction::Effect(i, id, Effect::GainRandom("old_beasts")),
                        ))
                    }
                    "TOY_943" | "ONY_036" if self.e[source].outcast_active => {
                        let body = if e.name() == "TOY_943" {
                            Effect::RandomEnemy(1)
                        } else {
                            Effect::Draw(1)
                        };
                        listeners.push((e.order, Reaction::Effect(i, id, body)));
                    }
                    "BT_937" | "TOY_401t2" if self.e[source].outcast_active => listeners.push((
                        e.order,
                        Reaction::Effect(i, id, Effect::EnemyDamage(1, true)),
                    )),
                    "YOD_035" if book().pools["lackey"].contains(&face.name) => listeners.push((
                        e.order,
                        Reaction::Effect(i, id, Effect::GainRandom("lackey")),
                    )),
                    "GDB_448" if face.kind == "minion" && face.cry => listeners.push((
                        e.order,
                        Reaction::DestroyPresent(i, source, self.e[source].residence),
                    )),
                    _ => {}
                }
            }
            for (when, body) in e.f.card.trigger.into_iter().chain(e.f.second_trigger()) {
                let eligible = match when {
                    Window::OtherMinion => face.kind == "minion" && source != id,
                    Window::PlayedOneCost => {
                        face.kind == "minion"
                            && source != id
                            && self.p[i].last_play_cost == 1
                            && self.living(i, source)
                            && self.p[i]
                                .played_entries
                                .contains(&(source, self.e[source].order))
                    }
                    Window::OtherPlayed => source != id,
                    Window::OneAttackPlayed => {
                        source != id
                            && face.kind == "minion"
                            && self.p[i]
                                .played_entries
                                .contains(&(source, self.e[source].order))
                            && self.attack(i, source) == 1
                    }
                    Window::OutcastPlayed => source != id && face.outcast,
                    Window::BattlecryCardPlayed => {
                        source != id && face.cry && (e.name() != "LOE_016" || face.kind == "minion")
                    }
                    Window::PlayedMinion => face.kind == "minion" && source != id,
                    Window::CoinPlayed => book().coins.contains(face.name),
                    Window::MurlocPlay => {
                        face.kind == "minion"
                            && source != id
                            && face
                                .tribes
                                .split(',')
                                .chain(added_tribe)
                                .any(|t| matches!(t, "all" | "murloc"))
                    }
                    Window::ElementalPlay => {
                        face.kind == "minion"
                            && source != id
                            && face
                                .tribes
                                .split(',')
                                .chain(added_tribe)
                                .any(|t| matches!(t, "elemental" | "all"))
                    }
                    Window::PlayedOverload => book().overload_ids.contains(face.name),
                    Window::PlayedBattlecry
                    | Window::PlayedBonus
                    | Window::PlayedRattle
                    | Window::PlayedRush => {
                        face.kind == "minion"
                            && source != id
                            && match when {
                                Window::PlayedBattlecry => {
                                    face.cry
                                        && self.p[i]
                                            .played_entries
                                            .contains(&(source, self.e[source].order))
                                }
                                Window::PlayedRush => self.board_flags(i, source) & RUSH != 0,
                                Window::PlayedRattle => {
                                    face.printed_death
                                        || !self.e[source].extra().granted_rattles.is_empty()
                                }
                                _ => true,
                            }
                            && self.p[i].board.contains(&source)
                            && self.e[source].hp > 0
                    }
                    Window::Neutral => face.neutral,
                    Window::ComboCardPlayed => face.combo,
                    Window::HolySpellPlayed => face.kind == "spell" && face.school == "holy",
                    Window::SpellPlayed => face.kind == "spell",
                    _ => false,
                };
                if eligible {
                    if e.name() == "AV_601" {
                        listeners.push((
                            e.order,
                            Reaction::CopyRattlePlayed(
                                i,
                                id,
                                e.residence,
                                source,
                                self.e[source].residence,
                            ),
                        ));
                        continue;
                    }
                    if body == Effect::FailedStudent {
                        listeners.push((
                            e.order,
                            Reaction::DestroyPresent(i, source, self.e[source].residence),
                        ));
                        listeners
                            .push((e.order, Reaction::Effect(i, id, Effect::Summon("SCH_126t"))));
                        continue;
                    }
                    if body == Effect::FreeMinionCopy {
                        if self.p[i].last_play_cost == 1 {
                            listeners.push((e.order, Reaction::FreeMinion(i, face.name)));
                        }
                        continue;
                    }
                    if e.name() == "SW_419" && self.p[i].last_play_cost > 2 {
                        continue;
                    }
                    if body == Effect::CopyEqualAttack
                        && self.attack(i, id) != self.attack(i, source)
                    {
                        continue;
                    }
                    if matches!(body, Effect::CopyPlayed | Effect::CopyEqualAttack) {
                        if self.p[i]
                            .played_entries
                            .contains(&(source, self.e[source].order))
                        {
                            listeners.push((
                                e.order,
                                Reaction::CopyPlayed(i, source, self.e[source].order),
                            ));
                        }
                        continue;
                    }
                    if body == Effect::HitPlayedMinion {
                        listeners.push((
                            e.order,
                            Reaction::HitPlayed(i, id, source, self.e[source].order),
                        ));
                        continue;
                    }
                    let recipient = if e.name() != "DAL_372"
                        && matches!(
                            when,
                            Window::OneAttackPlayed
                                | Window::PlayedBattlecry
                                | Window::PlayedOneCost
                                | Window::PlayedBonus
                                | Window::PlayedRattle
                                | Window::PlayedRush
                        ) {
                        source
                    } else {
                        id
                    };
                    listeners.push((e.order, Reaction::Effect(i, recipient, body)));
                }
            }
            if face.kind == "spell" && face.school == "arcane" && e.order <= before_cast {
                for _ in 0..e.component_count("GDB_108") {
                    listeners.push((e.order, Reaction::RecastArcane(i, source)));
                }
            }
            if face.kind == "spell" && e.order <= before_cast && !e.burst_used {
                let burst = if e
                    .extra()
                    .ship_parts
                    .iter()
                    .any(|c| book().faces[c].card.spellburst != Effect::None)
                {
                    Effect::ShipBurst
                } else {
                    e.f.card.spellburst
                };
                if burst == Effect::None && !e.extra().shaffar {
                    continue;
                }
                listeners.push((
                    e.order,
                    Reaction::Spellburst(
                        i,
                        id,
                        e.order,
                        match burst {
                            _ if e.name() == "SCH_157" => {
                                history::responses::cast(self.e[source].cast_quote)
                            }
                            Effect::CopySpell(0) => Effect::CopySpell(source),
                            Effect::Curator(_) => Effect::Curator(self.e[source].cast_quote),
                            Effect::StatsFromSpellCost => {
                                let n = self.e[source].cast_quote;
                                Effect::BuffSelf(n, n)
                            }
                            Effect::RaiseSpellKills(_) => Effect::RaiseSpellKills(source),
                            Effect::AbsorbSpell(_) => Effect::AbsorbSpell(source),
                            body => body,
                        },
                        e.f.card.keep_spellburst_on != Some(face.school),
                    ),
                ));
            }
        }
        self.opponent_played(i, source, face, &mut listeners);
        self.quest_played(i, source, face, added_tribe, before_cast, &mut listeners);
        listeners.sort_by_key(|row| row.0);
        self.reactions
            .extend(listeners.into_iter().map(|(_, task)| task));
        Ok(())
    }
    pub(super) fn qualifies_kindred(&self, i: Seat, id: Id) -> bool {
        let printed = self.e[id].f.tribes;
        printed != "-"
            && self.p[i]
                .previous_tribes
                .iter()
                .any(|&t| t == "all" || printed.split(',').any(|kind| kind == t || kind == "all"))
    }
    pub(super) fn qualifies(&mut self, i: Seat, id: Id, t: Id) -> Checked<bool> {
        self.qualifies_condition(i, id, t, self.e[id].f.card.condition)
    }
    pub(super) fn qualifies_condition(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        condition: Condition,
    ) -> Checked<bool> {
        let e = &self.e[id];
        let p = &self.p[i];
        Ok(match condition {
            Condition::Always | Condition::KillWithTwo => true,
            Condition::PaidAtMostThree => p.last_play_cost <= 3,
            Condition::FullHealth => e.hp == e.max,
            Condition::DidNotAttack => e.last_declaration_turn != self.turn,
            Condition::HeldGift => p
                .hand
                .iter()
                .any(|&x| self.e[x].f.kind == "minion" && self.e[x].has_gift()),
            Condition::HasAura => p.has_aura(),
            Condition::Healed => p.healed_turn == self.turn,
            Condition::HeroDamaged => p.hero_hit_turn == self.turn,
            Condition::HoldingBigSpell => self.holding_expensive_spell(i),
            Condition::HasMana => p.mana > 0,
            Condition::Combo => e.combo_active,
            Condition::Outcast => e.outcast_active,
            Condition::Dragon => p.hand.iter().any(|&x| self.e[x].tribe("dragon")),
            Condition::Shadow => p.hand.iter().any(|&x| self.e[x].f.school == "shadow"),
            Condition::SpellHit => p.spell_damage_this_turn > 0,
            Condition::SpellLastTurn => p.spell_last_turn,
            Condition::Mech => p.board.iter().any(|&x| {
                x != id && self.e[x].hp > 0 && self.e[x].dormant == 0 && self.e[x].tribe("mech")
            }),
            Condition::NatureHeld => e.progress > 0,
            Condition::SpellsHeld(n) => e.progress >= n,
            Condition::FiveSpells => p.hand_cast_count >= 5,
            Condition::Kindred => self.qualifies_kindred(i, id),
            Condition::RevealSpellAtLeast(min) => {
                // Sample physical spells in deck order, without drawing or applying hand taxes.
                let spells: Vec<_> = p
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "spell")
                    .collect();
                if spells.is_empty() {
                    return Ok(false);
                }
                let card = &self.e[spells[self.rng.below(spells.len())]];
                card.local_cost() >= min
            }
            Condition::PerNonMinionDraw => {
                draws::Group::start(self, i, id, 2, draws::Reward::PerNonMinion(e.f.card.play))?;
                self.flush()?;
                false
            }
            Condition::DrawTwoMinions => {
                let mut both = true;
                for _ in 0..2 {
                    both &= self.draw(i).is_some_and(|x| self.e[x].f.kind == "minion");
                }
                self.flush()?;
                both
            }
            Condition::SurvivesSix => {
                if t == 0 {
                    return Ok(false);
                }
                self.ability_damage(i, id, t, 6);
                self.deaths()?;
                self.p.iter().any(|p| p.board.contains(&t)) && self.e[t].hp > 0
            }
        })
    }
}
