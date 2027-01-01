use super::*;

impl Duel {
    pub(in crate::standard) fn return_rat(&mut self, i: Seat, id: Id, k: usize) -> Checked {
        let live = self.living(i, id);
        if !live && self.p[i].board.len() >= 7 {
            return Ok(());
        }
        let x = if live {
            id
        } else {
            self.alloc(self.e[id].name())?
        };
        self.e[x].dormant = INDEFINITE_DORMANCY;
        self.e[x].extra_mut().rat_sleep = Some(0);
        if !live {
            self.order += 1;
            self.e[x].order = self.order;
            self.e[x].residence = self.order;
            let pos = k.min(self.p[i].board.len());
            self.p[i].board.insert(pos, x);
        }
        self.refresh_team(i);
        Ok(())
    }
    pub(in crate::standard) fn advance_rats(&mut self, i: Seat) {
        for &x in &self.p[i].board {
            if self.e[x].dormant == INDEFINITE_DORMANCY && self.e[x].extra().rat_sleep.is_some() {
                let count = self.e[x].extra().rat_sleep.unwrap() + 1;
                self.e[x].extra_mut().rat_sleep = (count < 5).then_some(count);
                if count == 5 {
                    self.reactions
                        .push_back(Reaction::Effect(i, x, Effect::Wake));
                }
            }
        }
    }

    pub(in crate::standard) fn into_sand(&mut self, i: Seat, x: Id) -> Checked {
        if !self.living(i, x) || self.e[x].silent {
            return Ok(());
        }
        let (a, h) = (self.attack(i, x), self.e[x].hp);
        self.transform_into(x, "VAC_923t")?;
        let e = &mut self.e[x];
        e.dur = h.try_into().map_err(|_| 5)?;
        e.progress = a.try_into().map_err(|_| 5)?;
        Ok(())
    }

    pub(in crate::standard) fn replay_vista(&mut self, i: Seat) {
        if self.p[i].extra().vistas.is_empty() {
            return;
        }
        let p = &mut self.p[i];
        let turn = p.turns_started;
        for (due, source, first) in std::mem::take(&mut p.extra_mut().vistas) {
            if due > turn {
                p.extra_mut().vistas.push((due, source, first));
            } else {
                let mut spells: Vec<_> = p.cast_history[first..]
                    .iter()
                    .filter_map(|&(x, c, done)| done.then_some((x, c)))
                    .collect();
                self.rng.shuffle(&mut spells);
                for (x, c) in spells {
                    let body = self.e[x].recast_effect(x, c);
                    self.reactions.push_back(Reaction::Effect(i, source, body));
                }
            }
        }
    }

    pub(in crate::standard) fn rock_and_curses(&mut self, i: Seat, start: bool) {
        let p = &self.p[i];
        if !p.extra().turn_cards {
            return;
        }
        let held = p.hand.clone();
        for id in held {
            if start && self.e[id].name() == "TSC_955t" {
                let n = self.e[id].progress.max(1);
                let h = self.p[i].hero;
                let amount = self.source_damage(1 - i, id, h, n.into(), battle::DamageKind::Effect);
                if self.p[1 - i]
                    .board
                    .iter()
                    .any(|&x| self.e[x].provides(Aura::CurseDrain))
                {
                    self.heal(1 - i, self.p[1 - i].hero, amount);
                }
                self.e[id].completions += 1;
                if self.e[id].completions >= 2 {
                    self.p[i].hand.retain(|&x| x != id);
                    self.retire_hand_entry(i, id);
                    self.p[i].grave.push(id);
                }
            }
            if !start && self.e[id].name() == "JAM_037t" {
                self.p[i].hand.retain(|&x| x != id);
                self.retire_hand_entry(i, id);
                if self.p[i].mana == 0 {
                    self.e[id].progress += 2;
                    self.give(1 - i, id);
                } else {
                    self.p[i].grave.push(id);
                    self.damage(self.p[i].hero, self.e[id].progress);
                }
            }
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "SW_448" => Card::default(), // only checked on the unmodified starting deck
        "SW_323" => Card::default().on(Death, RatSleep),
        "BAR_919" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.is_empty() {
                g.spawn(i, "BAR_919t", usize::MAX)?;
            }
            Ok(())
        }),
        "BAR_919t" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::default().on(End, FirePortal)
        },
        "BAR_914t3" => Card::default(),
        "GDB_447" => Card::default().on(Death, OpenLens),
        "GDB_136t" => Card {
            spellburst: AbsorbSpell(0),
            ..Card::script(|g, Play { i, id, t, .. }| {
                let name = g.e[id].extra().stored.ok_or(5)?;
                let x = if let Some(src) =
                    g.e[id].extra().absorbed.filter(|&s| g.e[s].name() == name)
                {
                    g.fresh_spell_copy(src)?
                } else {
                    g.alloc(name)?
                };
                if t == 0 {
                    g.automatic_spell(i, x)
                } else {
                    g.cast_random_target(i, x, casting::Preference::Explicit(t))
                }
            })
        },
        "VAC_923" => Card::default().on(AfterAttack, IntoSand),
        "VAC_923t" => Card::script(|g, Play { i, id, t, .. }| {
            let (atk, hp) = (g.e[id].progress, g.e[id].dur);
            if g.living(i, t) {
                g.buff(t, atk, 0);
                g.e[t].flags |= RUSH;
            }
            if hp > 0 && g.p[i].board.contains(&id) {
                g.transform_into(id, "VAC_923")?;
                let e = &mut g.e[id];
                e.atk = atk.into();
                e.hp = hp.into();
                e.max = e.f.hp.max(e.hp);
                e.entered = g.turn;
                e.attacks = 1;
                g.refresh_team(i);
            }
            Ok(())
        }),
        "VAC_519" => Card::script(|g, Play { i, id, .. }| {
            let p = &mut g.p[i];
            let due = p.turns_started + 3;
            let first = p.cast_history.len();
            p.extra_mut().vistas.push((due, id, first));
            Ok(())
        }),
        "JAM_037" => Card::script(|g, Play { i, .. }| {
            if g.p[i].mana == 0 {
                let x = g.gain(1 - i, "JAM_037t")?;
                g.e[x].progress = 8;
            }
            Ok(())
        }),
        "JAM_037t" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "TSC_959" | "TSC_955" => Card {
            aura: if name == "TSC_959" {
                Aura::CurseDrain
            } else {
                Aura::None
            },
            ..Card::script(|g, Play { i, .. }| {
                g.p[i].extra_mut().curse_count += 1;
                let x = g.gain(1 - i, "TSC_955t")?;
                g.e[x].progress = g.p[i].extra().curse_count;
                Ok(())
            })
        },
        "TSC_955t" => Card::script(|_, _| Ok(())), // spending the mana removes the curse
        _ => return Option::None,
    })
}
