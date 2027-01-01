//! Whole-card replays install a fresh body and resolve its payload without
//! charging mana, advancing the paid play history, or reusing a former target.
use super::*;
use casting::Preference;

#[derive(Clone, Copy)]
pub(super) struct Record {
    pub(super) face: &'static Face,
    payload_source: Option<Id>,
    base: Option<i32>,
    progress: i32,
}
impl Record {
    pub(super) fn capture(id: Id, piece: &Piece, face: &'static Face) -> Self {
        if face.kind != "spell" {
            let mut record = Self::printed(face);
            if piece.extra().carved.is_some() && piece.lesson().is_some() {
                record.payload_source = Some(id);
            }
            return record;
        }
        Self {
            face,
            payload_source: Some(id),
            base: piece.spell_base_value,
            progress: piece.progress,
        }
    }

    pub(super) fn create(self, g: &mut Duel) -> Checked<Id> {
        let x = if let Some(source) = self
            .payload_source
            .filter(|&id| g.e[id].name() == self.face.name)
        {
            if self.face.kind == "spell" {
                g.fresh_spell_copy(source)?
            } else {
                let x = g.alloc(self.face.name)?;
                let lesson = g.e[source].lesson();
                let printed = g.e[source].extra().printed_growth;
                g.e[x].restore_lesson(lesson);
                g.e[x].imprint_growth(printed);
                x
            }
        } else {
            g.alloc(self.face.name)?
        };
        g.e[x].spell_base_value = self.base;
        g.e[x].progress = self.progress;
        Ok(x)
    }

    pub(super) fn printed(face: &'static Face) -> Self {
        Self {
            face,
            payload_source: None,
            base: None,
            progress: 0,
        }
    }
}

pub(super) fn slice(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    for &record in &g.p[i].turn_cards {
        if record.face.name != "JAIL_500" {
            g.reactions
                .push_back(Reaction::Replay(i, record, Preference::Enemy));
        }
    }
    if i == g.active {
        g.request_end = Some(g.turn);
    }
    Ok(())
}

impl Duel {
    // A borrowed script may dispatch on its printed ID. Physical copy, bounce
    // and stat effects must still see the actual carrier.
    pub(super) fn rule_name(&self, id: Id) -> Name {
        match self.borrowed_rule {
            Some((x, c)) if x == id => c,
            _ => self.e[id].name(),
        }
    }
    pub(super) fn record_turn_card(&mut self, i: Seat, id: Id, f: &'static Face) {
        let record = Record::capture(id, &self.e[id], f);
        self.p[i].last_played = Some((id, f));
        self.p[i].turn_cards.push(record);
        std::sync::Arc::make_mut(&mut self.p[i].extra_mut().plays).push(record);
    }

    // Capture unselected physical offers before the chosen delivery moves
    // anything. A refresh button has no card body. A replacement weapon
    // cannot pay a charge owed by the original one.
    pub(super) fn stone_options(
        &self,
        i: Seat,
        options: &[(Name, Id)],
        mask: i32,
    ) -> Vec<(Name, Option<Box<Piece>>)> {
        let w = self.p[i].weapon;
        if w == 0 || self.e[w].name() != "TLC_460t" {
            return vec![];
        }
        options
            .iter()
            .enumerate()
            .filter(|(k, (c, _))| mask & (1 << k) == 0 && *c != "JAIL_319t")
            .map(|(_, &(c, x))| {
                let material = if x != 0 && self.e.get(x).is_some_and(|e| e.name() == c) {
                    let mut piece = self.e[x].physical_copy();
                    if self.p.iter().any(|p| p.board.contains(&x)) {
                        piece.hp = piece.max;
                    }
                    Some(Box::new(piece))
                } else {
                    None
                };
                (c, material)
            })
            .collect()
    }

    pub(super) fn discovery_rewards(
        &mut self,
        i: Seat,
        options: Vec<(Name, Option<Box<Piece>>)>,
    ) -> Checked {
        self.quest_event(i, "TLC_460", 1);
        let w = self.p[i].weapon;
        if w != 0 && self.e[w].name() == "TLC_460t" {
            for (name, material) in options {
                let face = book().face(name)?;
                if !matches!(
                    face.kind,
                    "weapon" | "minion" | "hero" | "location" | "spell"
                ) {
                    return Err(5);
                }
                self.reactions
                    .push_back(Reaction::Offered(i, Record::printed(face), material));
            }
            self.reactions
                .push_back(Reaction::StoneCharge(i, w, self.e[w].order));
        }
        Ok(())
    }
    pub(super) fn replay_card(
        &mut self,
        i: Seat,
        record: Record,
        pref: Preference,
        mut material: Option<Box<Piece>>,
    ) -> Checked {
        let f = record.face;
        if !f.card.playable() {
            return Err(5);
        }
        let id = match f.kind {
            "spell" => {
                if let Preference::Bound(t, entry) = pref {
                    if self.e[t].residence != entry || !self.living(i, t) || self.e[t].dormant != 0
                    {
                        return Ok(());
                    }
                }
                let x = record.create(self)?;
                if let Some(piece) = material.take() {
                    self.e[x] = *piece;
                }
                return self.cast_random_target(i, x, pref);
            }
            "minion" => {
                if self.p[i].board.len() >= 7 {
                    return Ok(());
                }
                if material.is_none() && record.payload_source.is_some() {
                    let x = record.create(self)?;
                    self.recruit(i, i, x, usize::MAX)?;
                    x
                } else if let Some(piece) = material.take() {
                    let x = self.alloc(f.name)?;
                    self.e[x] = *piece;
                    self.recruit(i, i, x, usize::MAX)?;
                    x
                } else {
                    let mut primary = 0;
                    self.spawn_group(i, i, f.name, usize::MAX, |_, x| {
                        if primary == 0 {
                            primary = x;
                        }
                        Ok(())
                    })?;
                    primary
                }
            }
            "location" | "weapon" => {
                if f.kind == "location" && self.p[i].board.len() >= 7 {
                    return Ok(());
                }
                let x = self.alloc(f.name)?;
                if let Some(piece) = material.take() {
                    self.e[x] = *piece;
                }
                if f.kind == "location" {
                    return self.summon(i, x, usize::MAX);
                }
                let old = self.install_weapon(i, x);
                self.retire_weapon(i, old);
                x
            }
            "hero" => {
                let x = self.alloc(f.name)?;
                self.replace_hero(i, x)?;
                x
            }
            _ => return Err(5),
        };
        if id != 0 {
            self.reactions
                .push_back(Reaction::ReplayBody(i, id, self.e[id].order, f, pref));
        }
        Ok(())
    }

    pub(super) fn replay_body(
        &mut self,
        i: Seat,
        id: Id,
        entry: i32,
        f: &'static Face,
        pref: Preference,
    ) -> Checked {
        if self.e[id].order != entry || self.e[id].name() != f.name || self.e[id].silent {
            return Ok(());
        }
        let pos = match f.kind {
            "minion" if self.living(i, id) => {
                self.p[i].board.iter().position(|&x| x == id).ok_or(5)?
            }
            "hero" if self.p[i].hero == id => 0,
            "weapon" if self.p[i].weapon == id => 0,
            _ => return Ok(()),
        };
        self.e[id].combo_active = f.combo && self.p[i].played > 0;
        self.replay_payload(i, id, pos, f, pref, false)
    }

    pub(super) fn repeat_first_cry(
        &mut self,
        i: Seat,
        id: Id,
        entry: i32,
        first: Record,
    ) -> Checked {
        if self.e[id].residence != entry || self.e[id].silent || !self.living(i, id) {
            return Ok(());
        }
        let pos = self.p[i].board.iter().position(|&x| x == id).ok_or(5)?;
        if let Some(x) = first
            .payload_source
            .filter(|&x| self.e[x].name() == first.face.name)
        {
            if let Some(lesson) = self.e[x].lesson() {
                let targets = self
                    .replay_actions(i, x, pos as i32)
                    .into_iter()
                    .filter(|a| a[2] != 0 && self.at(a[2]) != id)
                    .map(|a| self.at(a[2]))
                    .collect::<Vec<_>>();
                let target = if targets.is_empty() {
                    0
                } else {
                    self.random_target(targets)?
                };
                return self.queue_lesson(i, lesson, target);
            }
        }
        self.replay_payload(i, id, pos, first.face, Preference::Any, true)
    }

    pub(super) fn replay_payload(
        &mut self,
        i: Seat,
        id: Id,
        pos: usize,
        f: &'static Face,
        pref: Preference,
        cry_only: bool,
    ) -> Checked {
        // Borrow the target rules, but keep the actual caster for the effect.
        let original = std::mem::replace(&mut self.e[id].f, f);
        let actions = self.replay_actions(i, id, pos as i32);
        self.e[id].f = original;
        let mut branches = vec![];
        for a in &actions {
            if !branches.contains(&a[3]) {
                branches.push(a[3]);
            }
        }
        if branches.is_empty() {
            return Ok(());
        }
        let arg = if branches.len() == 1 {
            branches[0]
        } else {
            branches[self.rng.below(branches.len())]
        };
        let mut targets: Vec<_> = actions
            .iter()
            .filter(|a| a[3] == arg && a[2] != 0)
            .map(|a| self.at(a[2]))
            .collect();
        if matches!(pref, Preference::Enemy)
            && targets.iter().any(|&x| self.characters(1 - i).contains(&x))
        {
            let enemies = self.characters(1 - i);
            targets.retain(|x| enemies.contains(x));
        }
        let t = if targets.is_empty() {
            0
        } else {
            self.random_target(targets)?
        };
        if f.parts.is_none() && !self.qualifies_condition(i, id, t, f.card.condition)? {
            return Ok(());
        }
        let repeats = !cry_only && f.cry && self.repeats(i, Aura::RepeatBattlecry);
        let play = Play {
            i,
            id,
            t,
            arg,
            pos,
            first: f.card.target.first(f.name, arg, pos),
            both: self.e[id].selected_both(arg, pos),
            hand_neighbors: None,
            repeat_cry: cry_only,
            submitted_temporary: false,
            rewind_attempt: false,
            retained_retries: 0,
        };
        let previous = self.auto_source.replace((id, i));
        if !self.start_prefix(i, id, f.card)? {
            self.run_face(play, f)?;
        }
        self.resolve_automatic_choices(i, id)?;
        self.auto_source = previous;
        self.deaths()?;
        if repeats {
            self.reactions.push_back(Reaction::RepeatCry(play, f));
        }
        Ok(())
    }
}
