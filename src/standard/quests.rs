//! Physical quest slots. Accepted progress belongs to one activation, including
//! repeatable cycles which reuse the same card. Rewards settle before release.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "TLC_EVENT_400" | "VAC_464t" => Card::play(StartQuest(3)),
        "DRG_323" => Card::play(StartQuest(8)),
        "DRG_324" => Card::play(StartQuest(2)),
        "DRG_323t" => Card::default(),
        "TLC_830" => Card::play(StartQuest(4)),
        "TLC_460" => Card::play(StartQuest(8)),
        "TLC_460t" => Card::default(),
        "TLC_229" => Card::play(StartQuest(6)),
        "TLC_229t14" | "UNG_954t1" => Card::script(|g, Play { i, id, .. }| {
            let count = if g.rule_name(id) == "TLC_229t14" {
                2
            } else {
                5
            };
            g.adapt_offer(i, id, g.e[id].residence, count, Option::None);
            Ok(())
        }),
        "TLC_602" => Card::play(StartQuest(10)),
        "TLC_602t" => Card::script(|g, Play { i, .. }| {
            // Sampling without replacement preserves the original order of the seven deck entries.
            let mut rest = vec![
                "UNG_116t",
                "UNG_920t1",
                "UNG_028t",
                "UNG_954t1",
                "UNG_940t8",
                "UNG_067t1",
                "UNG_942t",
                "UNG_829t1",
                "UNG_934t1",
            ];
            for _ in 0..2 {
                let c = rest.remove(g.rng.below(rest.len()));
                g.gain(i, c)?;
            }
            g.shuffle_generated(i, i, rest.into_iter().map(|c| (c, Option::None)))
        }),
        "UNG_116t" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.kind == "minion" {
                    g.e[x].set_cost(0);
                }
            }
            Ok(())
        }),
        "UNG_920t1" => Card::play(ShuffleCopies("UNG_920t2", 20, false)),
        "UNG_028t" => Card::script(|g, Play { i, .. }| {
            if !g.p[i].warp_used {
                g.p[i].warp_used = true;
                g.schedule_turn(i, Option::None);
            }
            Ok(())
        }),
        "UNG_067t1" => Card::script(|g, Play { i, .. }| {
            g.p[i].crystal_core = true;
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck).chain(&g.p[i].board) {
                g.e[x].apply_crystal_base();
            }
            for x in g.minions(i) {
                g.set_stats(x, 5, 5);
            }
            Ok(())
        }),
        "UNG_942t" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("megafin", g.p[i].hand_space(), true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "UNG_829t1" => Card::play(Summon("UNG_829t2")),
        "UNG_829t2" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::default()
        }
        .on(Window::End, SummonMany("UNG_829t3", 2)),
        "UNG_934t1" => Card::script(|g, Play { i, .. }| g.install(i, "UNG_934t2")),
        "UNG_934t2" => Card::play(RandomEnemy(8)),
        "TLC_446" => Card::play(StartQuest(6)),
        "TLC_446t" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.len() < 7 {
                // Installation occupies a slot without a summon, trigger or copy.
                let x = g.alloc("TLC_446t1")?;
                g.order += 1;
                g.e[x].order = g.order;
                g.e[x].residence = g.order;
                g.e[x].dormant = INDEFINITE_DORMANCY;
                g.p[i].board.push(x);
                g.check_area_quests(i);
                g.wake_on_full_board(i);
            }
            Ok(())
        }),
        "TLC_446t1" => Card::play(BoardOnly),
        "TLC_513" => Card::play(StartQuest(5)),
        "TLC_513t" => Card::script(|g, Play { i, id, .. }| {
            g.summon_then(i, "TLC_513t2", 2, reactions::GroupReward::None);
            g.reactions.push_back(Reaction::Effect(i, id, InstallDusk));
            Ok(())
        }),
        "TLC_513hp" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].starting_hand.as_ref().ok_or(5)?;
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, DrawAddedCard));
            }
            Ok(())
        }),
        "TLC_631" => Card::play(StartQuest(12)),
        "TLC_631t" => Card::script(|g, Play { i, .. }| {
            g.p[i].gorishi += 1;
            Ok(())
        }),
        "TLC_817" => Card::script(|g, Play { i, id, .. }| {
            if g.quest_allowed(i, g.e[id].f) {
                for c in ["TLC_817t", "TLC_817t2"] {
                    g.reactions.push_back(Reaction::BalanceChild(i, id, c));
                }
            }
            Ok(())
        }),
        "TLC_817t" | "TLC_817t2" => Card::play(StartQuest(4)),
        "TLC_817t3" => Card::play(CopySelf),
        "TLC_817t4" => Card::default().on(Window::Death, RandomEnemy(5)),
        "TLC_817t5" => Card::play(CopySelf).on(Window::Death, RandomEnemy(5)),
        "TLC_239" => Card::play(StartQuest(3)),
        "END_017" => Card::play(StartQuest(2)),
        "TLC_239t" => Card::default().on(Window::AfterAttack, BuffAllied(2)),
        "END_017t" => {
            Card::script(|g, Play { i, .. }| g.draw_sequence(i, g.p[i].hand_space() as i64))
                .on(Window::Death, DiscardEnemyHand)
        }
        "TLC_426" => Card::play(StartQuest(6)),
        "TLC_433" => Card::play(StartQuest(15)),
        "TLC_830t" => Card::script(|g, Play { i, id, .. }| g.shokk(i, id, 8)),
        "TLC_426t" => Card::play(MurlocCave),
        "TLC_433t" => Card::default().on(Window::Death, PlaceGrave),
        "TLC_433t2" => Card::script(|g, Play { i, id, t, .. }| {
            g.source_damage(i, id, t, 4, battle::DamageKind::Effect);
            g.deaths()
        })
        .on(Window::Death, Summon("TLC_433t")),
        _ => return Option::None,
    })
}

impl Face {
    pub(super) fn main_quest(&self) -> bool {
        self.quest
            && !matches!(
                self.name,
                "VAC_464t" | "TLC_EVENT_400" | "DRG_323" | "DRG_324"
            )
    }
    pub(super) fn quest_goal(&self) -> i32 {
        let Effect::StartQuest(goal) = self.card.play else {
            unreachable!("inactive quest")
        };
        goal
    }
}

impl Piece {
    // The base survives silence. Later buffs and damage stay above that layer.
    pub(super) fn apply_crystal_base(&mut self) {
        if !self.crystal_base && self.f.kind == "minion" && self.name() != "TLC_446t1" {
            self.crystal_base = true;
            if self.fixed_body {
                return;
            }
            self.atk += 5 - self.f.atk;
            self.hp += 5 - self.f.hp;
            self.max += 5 - self.f.hp;
        }
    }
}

impl Duel {
    pub(super) fn quest_allowed(&self, i: Seat, face: &Face) -> bool {
        let p = &self.p[i];
        let slots = if face.name == "TLC_817" { 2 } else { 1 };
        p.quests.len() + p.secrets.len() + p.timers.len() + slots <= 5
            && self.p[i].quests.iter().all(|&x| {
                let active = self.e[x].f;
                active.name != face.name && !(active.main_quest() && face.main_quest())
            })
    }

    pub(super) fn start_quest(&mut self, i: Seat, id: Id) {
        let face = self.e[id].f;
        let parent = self.e[id].quest_parent;
        if !self.quest_allowed(i, face) {
            if parent == 0
                || self.p[i].area_full()
                || self.p[i].quests.iter().any(|&x| {
                    let e = &self.e[x];
                    e.name() == face.name || (e.f.main_quest() && e.quest_parent != parent)
                })
            {
                return;
            }
        }

        self.p[i].grave.retain(|&x| x != id);
        self.order += 1;
        self.e[id].order = self.order;
        self.e[id].progress = 0;
        self.e[id].quest_keys = 0;
        self.e[id].quest_turn = 0;
        if face.name == "TLC_229" {
            self.p[i].mountain_start = self.p[i].completed_types.len();
        }
        self.p[i].quests.push(id);
        self.check_area_quests(i);
    }

    // Capture capacity at the zone transition. A later reaction may immediately
    // empty a full board or refill an empty hand before the quest resolves.
    pub(super) fn check_area_quests(&mut self, i: Seat) {
        let p = &self.p[i];
        for &id in &p.quests {
            let q = &mut self.e[id];
            match q.name() {
                "TLC_239"
                    if i == self.active && p.board.len() == 7 && q.quest_turn != self.turn =>
                {
                    q.quest_turn = self.turn;
                    self.reactions
                        .push_back(Reaction::QuestProgress(i, id, q.order, 1, 0));
                }
                "END_017"
                    if (q.progress == 0 && p.hand_space() == 0)
                        || (q.progress == 1 && p.hand.is_empty()) =>
                {
                    self.reactions.push_back(Reaction::QuestProgress(
                        i,
                        id,
                        q.order,
                        1,
                        1 << q.progress,
                    ));
                }
                _ => {}
            }
        }
    }

    pub(super) fn quest_progress(&self, i: Seat, id: Id, amount: i32, key: u16) -> Reaction {
        Reaction::QuestProgress(i, id, self.e[id].order, amount, key)
    }

    pub(super) fn advance_quest(
        &mut self,
        i: Seat,
        id: Id,
        entry: i32,
        amount: i32,
        key: u16,
    ) -> Checked {
        let quest = &mut self.e[id];
        if quest.order != entry || !self.p[i].quests.contains(&id) || quest.quest_keys & key != 0 {
            return Ok(());
        }
        if quest.name() == "DRG_324" {
            if quest.quest_turn == self.turn {
                return Ok(());
            }
            quest.quest_turn = self.turn;
        }
        let goal = quest.f.quest_goal();
        if quest.progress == goal {
            return Ok(());
        }
        quest.quest_keys |= key;
        quest.progress = (quest.progress + amount).min(goal);
        if quest.progress == goal {
            let reward = match quest.name() {
                "VAC_464t" => {
                    self.eudora_offer(i, id, true);
                    Effect::None
                }
                "DRG_323" => Effect::Summon("DRG_323t"),
                "DRG_324" => {
                    draws::Group::start(self, i, id, 3, draws::Reward::Spells(false))?;
                    Effect::None
                }
                "TLC_EVENT_400" => {
                    let options = self.pick("zombie_first", 3, false)?;
                    self.names(Choice::CraftFirst(craft::BEAST, 3), id, options);
                    Effect::None
                }
                "TLC_830" => Effect::Gain("TLC_830t"),
                "TLC_239" => Effect::Gain("TLC_239t"),
                "END_017" => Effect::Gain("END_017t"),
                "TLC_426" => Effect::MurlocCave,
                "TLC_433" => Effect::Gain("TLC_433t"),
                "TLC_229" => Effect::Gain("TLC_229t14"),
                "TLC_513" => Effect::Gain("TLC_513t"),
                "TLC_460" => Effect::Gain("TLC_460t"),
                "TLC_446" => Effect::Gain("TLC_446t"),
                "TLC_602" => Effect::Gain("TLC_602t"),
                "TLC_631" => Effect::Gain("TLC_631t"),
                "TLC_817t" => Effect::Gain("TLC_817t3"),
                "TLC_817t2" => Effect::Gain("TLC_817t4"),
                _ => return Err(5),
            };
            if let Effect::Gain(c) = reward {
                // A full hand defers a fixed quest reward without allocating a burned card.
                self.p[i].quest_rewards.push_back(c);
                self.refill_quest_rewards(i)?;
            } else if reward != Effect::None {
                self.reactions.push_back(Reaction::Effect(i, id, reward));
            }
            self.reactions
                .push_back(Reaction::FinishQuest(i, id, entry));
        }
        Ok(())
    }

    pub(super) fn finish_quest(&mut self, i: Seat, id: Id, entry: i32) {
        if self.e[id].order != entry || !self.p[i].quests.contains(&id) {
            return;
        }
        if self.e[id].name() == "TLC_426" {
            self.order += 1;
            self.e[id].order = self.order;
            self.e[id].progress = 0;
        } else {
            self.p[i].quests.retain(|&x| x != id);
            self.p[i].grave.push(id);
        }
    }
    pub(super) fn quest_event(&mut self, i: Seat, name: Name, amount: i32) {
        if amount > 0 {
            if let Some(&x) = self.p[i].quests.iter().find(|&&x| self.e[x].name() == name) {
                self.reactions
                    .push_back(self.quest_progress(i, x, amount, 0));
            }
        }
    }

    pub(super) fn quest_played(
        &self,
        i: Seat,
        source: Id,
        face: &Face,
        added: Option<Name>,
        before_cast: i32,
        listeners: &mut Vec<(i32, Reaction)>,
    ) {
        if self.p[i].quests.is_empty() {
            return;
        }
        for &id in &self.p[i].quests {
            let q = &self.e[id];
            if q.name() == "VAC_464t"
                && q.order <= before_cast
                && book()
                    .card_roles
                    .get(face.name)
                    .is_some_and(|mask| mask & (1 << self.role(i)) == 0)
            {
                listeners.push((q.order, self.quest_progress(i, id, 1, 0)));
            }
        }
        if face.kind != "minion" {
            return;
        }
        let submitted = |kind| {
            face.tribes
                .split(',')
                .chain(added)
                .any(|t| t == kind || t == "all")
        };
        for &id in &self.p[i].quests {
            let key = match self.e[id].name() {
                "TLC_EVENT_400" if submitted("beast") || submitted("undead") => 0,
                "DRG_324" if submitted("elemental") => 0,
                "TLC_229" => {
                    let p = &self.p[i];
                    let n = amalgam::distinct_types(&p.completed_types[p.mountain_start..]) as i32;
                    if n > self.e[id].progress {
                        listeners.push((
                            self.e[id].order,
                            self.quest_progress(i, id, n - self.e[id].progress, 0),
                        ));
                    }
                    continue;
                }
                "TLC_830" if submitted("beast") => {
                    // Printed tribes are fixed at play, attack is read after Battlecry.
                    match self.attack(i, source) {
                        1 => 1,
                        3 => 2,
                        5 => 4,
                        7 => 8,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            listeners.push((self.e[id].order, self.quest_progress(i, id, 1, key)));
        }
    }
    pub(super) fn refill_quest_rewards(&mut self, i: Seat) -> Checked {
        if self.p[i].hand_space() > 0 {
            if let Some(c) = self.p[i].quest_rewards.pop_front() {
                self.gain(i, c)?;
            }
        }
        Ok(())
    }
    pub(super) fn use_rift(&mut self, i: Seat, object: Id, card: Id) -> Checked {
        if self.e[object].name() != "TLC_446t1"
            || self.e[object].used != 0
            || !self.p[i].hand.contains(&card)
        {
            return Err(3);
        }
        self.e[object].used = 1;
        self.p[i].hand.retain(|&x| x != card);
        self.retire_hand_entry(i, card);
        self.e[card].known = true;
        for _ in 0..2 {
            self.reactions
                .push_back(Reaction::Effect(i, object, Effect::RiftBeast));
        }
        Ok(())
    }

    pub(super) fn note_shuffle(&mut self, i: Seat) {
        self.p[i].shuffles += 1;
        self.quest_event(i, "TLC_513", 1);
    }

    pub(super) fn damage_receipt(&mut self, i: Seat, target: Id, actual: i64, bonus: bool) {
        if actual != 2 || self.side(target) == i {
            return;
        }
        if self.active == i {
            self.quest_event(i, "TLC_631", 1);
        }
        if !bonus {
            for _ in 0..self.p[i].gorishi {
                self.reactions
                    .push_back(Reaction::Gorishi(i, target, self.e[target].residence));
            }
        }
    }

    pub(super) fn shokk(&mut self, i: Seat, id: Id, attack: u8) -> Checked {
        let options = self.pick(&format!("shokk{attack}"), 3, false)?;
        self.offer_for(
            i,
            Choice::Shokk(attack),
            id,
            options.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
}
