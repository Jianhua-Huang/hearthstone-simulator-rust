//! Each cast gets a distinct clock even when a replay reuses its source.
use super::*;

pub(super) fn ursol(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let hand = &g.p[i].hand;
    let mut highest = Vec::new();
    let mut price = -1;
    for &x in hand {
        if g.e[x].f.kind != "spell" {
            continue;
        }
        let value = g.quoted_cost(i, x);
        if value > price {
            highest.clear();
            price = value;
        }
        if value == price {
            highest.push(x);
        }
    }
    let x = match highest.as_slice() {
        [] => return Ok(()),
        [only] => *only,
        tied => tied[g.rng.below(tied.len())],
    };
    let material = g.e[x].physical_copy();
    g.p[i].hand.retain(|&id| id != x);
    g.retire_hand_entry(i, x);
    // The wrapper keeps its physical identity. Each timer tick casts a fresh
    // copy of the spell as it was when selected, including stored modifiers.
    g.e[x] = Piece {
        starting_owner: g.e[x].starting_owner,
        face_replaced: true,
        cost_origin: g.order,
        ..Piece::new(book().face("EDR_259e1")?)
    };
    g.e[x].extra_mut().stored_material = Some(std::sync::Arc::new(material));
    g.automatic_spell(i, x)
}

pub(super) fn install_ursol(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.e[id].extra().stored_material.is_none() {
        return Err(5);
    }
    g.install_timer(
        i,
        id,
        Ongoing::Ursol,
        3 + i32::from(g.e[id].extra_aura_turn),
    );
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ongoing {
    Delayed,
    Ritual(Name),
    Apple,
    Lakkari,
    Tower,
    Resistance,
    Oathbinder,
    Acceleration,
    Gnomish,
    Mekkatorque,
    Chronological,
    Reinforcement,
    Sandfury,
    Ursol,
}

#[derive(Clone, Copy)]
pub(super) struct Timer {
    pub source: Id,
    pub order: i32,
    pub remaining: i32,
    pub kind: Ongoing,
}
impl Side {
    pub(super) fn area_full(&self) -> bool {
        self.secrets.len() + self.quests.len() + self.timers.len() >= 5
    }
    pub(super) fn has_aura(&self) -> bool {
        self.timers.iter().any(|t| t.is_aura())
    }
    pub(super) fn aura_count(&self, kind: Ongoing) -> i32 {
        self.timers.iter().filter(|t| t.kind == kind).count() as i32
    }
}

impl Duel {
    pub(super) fn install_timer(&mut self, i: Seat, id: Id, kind: Ongoing, turns: i32) {
        if !self.p[i].area_full() {
            self.order += 1;
            self.p[i].timers.push(Timer {
                source: id,
                order: self.order,
                remaining: turns,
                kind,
            });
        }
    }

    pub(super) fn tick_timer(&mut self, i: Seat, order: i32) -> Checked {
        let timers = &mut self.p[i].timers;
        if let Some(index) = timers.iter().position(|t| t.order == order) {
            timers[index].remaining -= 1;
            if timers[index].remaining == 0 {
                let timer = timers.remove(index);
                if let Ongoing::Ritual(c) = timer.kind {
                    self.p[i].completed_ritual = true;
                    match c {
                        "BE_090t1" => self.reactions.push_back(Reaction::Effect(
                            i,
                            timer.source,
                            Effect::Famine(5),
                        )),
                        "BE_090t2" => {
                            for _ in 0..3 {
                                self.reactions.push_back(Reaction::Effect(
                                    i,
                                    timer.source,
                                    Effect::Dominance,
                                ));
                            }
                        }
                        "BE_090t3" => {
                            self.buff_stored_minions(i, 6, 6);
                            for x in self.minions(i) {
                                self.buff(x, 6, 6);
                            }
                        }
                        _ => return Err(5),
                    }
                }
                if timer.kind == Ongoing::Delayed {
                    if matches!(self.e[timer.source].name(), "BE_005" | "BE_085" | "BE_726") {
                        self.p[i].completed_ritual = true;
                    }
                    let (_, body) = self.e[timer.source].f.card.trigger.ok_or(5)?;
                    self.reactions
                        .push_back(Reaction::Effect(i, timer.source, body));
                }
            }
        }
        Ok(())
    }
}

impl Timer {
    pub(super) fn is_aura(self) -> bool {
        !matches!(
            self.kind,
            Ongoing::Ritual(_)
                | Ongoing::Delayed
                | Ongoing::Apple
                | Ongoing::Lakkari
                | Ongoing::Tower
        )
    }
    pub(super) fn due(self, g: &Duel, i: Seat, window: Window) -> bool {
        if self.kind == Ongoing::Resistance {
            return window == Window::End && i != g.active;
        }
        if i != g.active {
            return false;
        }
        match self.kind {
            Ongoing::Delayed => {
                matches!(g.e[self.source].f.card.trigger,Some((when,_)) if window==when)
            }
            Ongoing::Ritual(_) | Ongoing::Acceleration => window == Window::Start,
            _ => window == Window::End,
        }
    }
    pub(super) fn reward(self) -> Option<Effect> {
        match self.kind {
            Ongoing::Acceleration => Some(Effect::TemporaryMana),
            Ongoing::Gnomish => Some(Effect::GnomishHeal),
            Ongoing::Mekkatorque => Some(Effect::MekkatorqueBuff),
            Ongoing::Apple => Some(Effect::OwnHeroDamage(3)),
            Ongoing::Lakkari => Some(Effect::Lakkari),
            Ongoing::Chronological => Some(Effect::Summon("TIME_700t")),
            Ongoing::Reinforcement => Some(Effect::RecruitCheap),
            Ongoing::Ursol => Some(Effect::CastAuraSpell),
            Ongoing::Tower => Some(Effect::TowerCast),
            _ => None,
        }
    }
}
