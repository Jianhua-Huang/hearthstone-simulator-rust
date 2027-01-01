use super::*;

#[derive(Clone, Copy)]
pub(in crate::standard) struct ExtraTarget {
    target: Id,
    entry: i32,
    arg: i32,
    second_entry: i32,
    automatic: bool,
    recipient: Recipient,
}

#[derive(Clone, Copy)]
enum Recipient {
    Adjacent,
    Djinni,
    Voraxx,
    Kotori,
}

impl Duel {
    pub(in crate::standard) fn prepare_extra_targets(
        &mut self,
        i: Seat,
        id: Id,
        t: Id,
        arg: i32,
        manual: bool,
    ) {
        let adjacent = self.p[i].extra().conduct_turn == Some(self.turn);
        if adjacent {
            self.p[i].extra_mut().conduct_turn = None;
        }
        let second = if self.e[id].f.card.target.two_targets() && arg > 0 {
            arg as Id
        } else {
            0
        };
        if second != 0 {
            self.remember_target_spell(i, id, second);
        }
        if t == 0 || self.e[t].f.kind != "minion" {
            return;
        }
        let owner = self.side(t);
        let Some(k) = self.p[owner].board.iter().position(|&x| x == t) else {
            return;
        };
        let mut work = vec![];
        let second_entry = if second == 0 {
            0
        } else {
            self.e[second].residence
        };
        if adjacent || (manual && self.aura_active(i, Aura::AdjacentSpells)) {
            for x in self.neighbors(owner, k) {
                if x != 0 && self.e[x].f.kind == "minion" {
                    work.push(ExtraTarget {
                        target: x,
                        entry: self.e[x].residence,
                        arg,
                        second_entry,
                        automatic: !manual,
                        recipient: Recipient::Adjacent,
                    });
                }
            }
        }
        if i == owner {
            if manual
                && self.e[t].name() == "TSC_074"
                && !self.e[t].silent
                && self.e[id].f.school == "holy"
            {
                work.push(ExtraTarget {
                    target: t,
                    entry: self.e[t].residence,
                    arg,
                    second_entry,
                    automatic: true,
                    recipient: Recipient::Kotori,
                });
            }
            if self.e[t].name() == "UNG_843"
                && !self.e[t].silent
                && self.e[t].hp > 0
                && self.e[t].dormant == 0
            {
                work.push(ExtraTarget {
                    target: t,
                    entry: self.e[t].residence,
                    arg,
                    second_entry,
                    automatic: true,
                    recipient: Recipient::Voraxx,
                });
            }
            for &x in &self.p[i].board {
                let e = &self.e[x];
                if x != t && e.name() == "LOE_053" && !e.silent && e.dormant == 0 && e.hp > 0 {
                    work.push(ExtraTarget {
                        target: x,
                        entry: e.residence,
                        arg,
                        second_entry,
                        automatic: true,
                        recipient: Recipient::Djinni,
                    });
                }
            }
        }
        if !work.is_empty() {
            self.e[id].extra_mut().extra_targets = work;
        }
    }

    pub(in crate::standard) fn extra_spell_bodies(
        &mut self,
        i: Seat,
        id: Id,
        aimed: bool,
    ) -> Checked<bool> {
        if self.e[id].extra().extra_targets.is_empty() {
            return Ok(false);
        }
        for target in std::mem::take(&mut self.e[id].extra_mut().extra_targets) {
            self.reactions
                .push_back(Reaction::ExtraTarget(i, id, target));
        }
        self.reactions
            .push_back(Reaction::FinishRepeat(i, id, aimed));
        self.flush()?;
        Ok(true)
    }

    pub(in crate::standard) fn run_extra_target(
        &mut self,
        i: Seat,
        id: Id,
        extra: ExtraTarget,
    ) -> Checked {
        let ExtraTarget {
            target: mut t,
            entry,
            mut arg,
            second_entry,
            automatic,
            recipient,
        } = extra;
        let side = self.side(t);
        if self.e[t].residence != entry || !self.living(side, t) || self.e[t].dormant != 0 {
            return Ok(());
        }
        match recipient {
            Recipient::Adjacent if !self.can_receive_body(i, id, t, arg) => return Ok(()),
            Recipient::Djinni if side != i || self.e[t].silent || self.e[t].name() != "LOE_053" => {
                return Ok(())
            }
            Recipient::Kotori => {
                if side == i && !self.e[t].silent && self.e[t].name() == "TSC_074" {
                    let mut others = self.minions(i);
                    others.retain(|&x| x != t && self.e[x].hp > 0);
                    if !others.is_empty() {
                        let x = others[self.rng.below(others.len())];
                        let spell = self.fresh_spell_copy(id)?;
                        self.cast_random_target(i, spell, casting::Preference::Explicit(x))?;
                    }
                }
                return Ok(());
            }
            Recipient::Voraxx => {
                if side != i || self.e[t].silent || self.e[t].name() != "UNG_843" {
                    return Ok(());
                }
                let k = self.p[i].board.iter().position(|&x| x == t).ok_or(5)? + 1;
                let mut plant = 0;
                self.spawn_group(i, i, "UNG_999t2t1", k, |_, x| {
                    if plant == 0 {
                        plant = x;
                    }
                    Ok(())
                })?;
                if plant == 0 {
                    return Ok(());
                }
                t = plant;
            }
            _ => {}
        }
        if self.e[id].f.card.target.two_targets() && arg > 0 {
            let y = arg as Id;
            if y == t
                || self.e[y].residence != second_entry
                || self.e[y].hp <= 0
                || (y != self.p[1 - i].hero && !self.can_receive_body(i, id, y, arg))
            {
                arg = 0;
            }
        }
        self.remember_target_spell(i, id, t);
        if automatic {
            self.automatic_body(i, id, t, arg)?;
        } else if !self.start_prefix(i, id, self.e[id].f.card)? {
            self.run_with_neighbors(i, id, t, arg, 0, None)?;
        }
        self.deaths()
    }

    pub(in crate::standard) fn apply_draw_magic(&mut self, i: Seat, x: Id) {
        match self.e[x].f.kind {
            "spell" => {
                if self.p[i].extra().cast_next_draw > 0 {
                    self.p[i].extra_mut().cast_next_draw -= 1;
                    self.e[x].cast_when_drawn = true;
                }
                let p = self.p[i].extra();
                if p.jotun > 0 && p.jotun_turn != Some(self.turn) {
                    let count = p.jotun;
                    self.p[i].extra_mut().jotun_turn = Some(self.turn);
                    for _ in 0..count {
                        self.reactions
                            .push_back(Reaction::Jotun(i, Box::new(self.e[x].physical_copy())));
                    }
                }
            }
            "minion" if self.p[i].extra().aegwynn > 0 => {
                let n = std::mem::take(&mut self.p[i].extra_mut().aegwynn);
                self.e[x].spell_bonus += 2 * n;
                for _ in 0..n {
                    self.e[x].extra_mut().granted_rattles.push(Effect::Aegwynn);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "YOG_522" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().conduct_turn = Some(g.turn);
            Ok(())
        }),
        "LOE_053" => Card::default(), // spell acceptance captures the physical recipient
        "LEG_CS3_001" => Card::default().on(Window::Death, Effect::Aegwynn),
        "VAC_443" => Card::script(|g, Play { i, .. }| {
            let count = &mut g.p[i].extra_mut().cast_next_draw;
            *count = (*count).max(1);
            Ok(())
        }),
        "TTN_842" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().jotun += 1;
            Ok(())
        }),
        "SCH_224" => Card {
            spellburst: Effect::RaiseSpellKills(0),
            ..Card::default()
        },
        _ => return None,
    })
}
