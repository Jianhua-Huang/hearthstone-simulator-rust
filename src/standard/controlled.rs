//! Yogg uses the same action executor as a player. Ranking only sees legal
//! commands, public characters and the acting seat's own prices.
use super::*;

#[derive(Clone, Default)]
pub(super) struct Pilot {
    source: Id,
    plan: Option<Vec<i32>>,
    // Stable visible-slot order during this interval. Never use an internal
    // entity number for breaking a tie between visible characters or cards.
    refs: HashMap<Id, String>,
    serial: usize,
}
impl Pilot {
    fn sync(&mut self, game: &Duel) {
        for p in &game.p {
            for x in [p.hero, p.power]
                .into_iter()
                .chain(p.extra_power)
                .chain([p.weapon])
                .chain(p.board.iter().chain(&p.quests).chain(&p.hand).copied())
                .chain(p.secrets.iter().map(|s| s.0))
                .filter(|&x| x != 0)
            {
                self.refs.entry(x).or_insert_with(|| {
                    self.serial += 1;
                    format!("e{}", self.serial)
                });
            }
        }
    }
    fn select(&mut self, g: &mut Duel) -> Checked<Action> {
        use std::cmp::Reverse;
        let i = g.active;
        let p = &g.p[i];
        let actions = g.legal(i);
        let actor_slot = p
            .board
            .iter()
            .position(|&x| x == self.source)
            .map(|k| slot(i, k));
        let from_actor = |a: &Action| a[0] == 8 && Some(a[1]) == actor_slot;
        if self.plan.is_none() && g.wait.is_none() {
            let options: Vec<_> = gods::YOGG
                .into_iter()
                .map(code)
                .filter(|&c| actions.iter().any(|a| from_actor(a) && a[3] == c))
                .collect();
            let limit = if g.e[self.source].wingman {
                5
            } else if g.e[self.source].has(WIND) {
                3
            } else {
                2
            };
            let mut plan = g.sample(&options, limit);
            if let (Some(a), Some(b)) = (
                plan.iter().position(|&x| x == code("BE_009t3")),
                plan.iter().position(|&x| x == code("BE_009t4")),
            ) {
                if a < b {
                    plan.swap(a, b);
                }
            }
            self.plan = Some(plan);
        }
        let p = &g.p[i];
        let planned = self
            .plan
            .iter()
            .flatten()
            .find(|&&c| actions.iter().any(|a| from_actor(a) && a[3] == c));
        let label = |x| self.refs.get(&x).map_or("", String::as_str);
        actions
            .into_iter()
            .filter(|a| a[0] != 0 && planned.is_none_or(|&c| from_actor(a) && a[3] == c))
            .max_by_key(|&[op, s, t, arg]| {
                let enemy = t > 0 && t < 30 && owner(t) != i;
                let target = g.at(t);
                let hero = matches!(t, 1 | 2);
                let source = match op {
                    2 | 6 => p.hand[s as usize - 1],
                    4 | 7 | 8 | 9 => g.at(s),
                    _ => 0,
                };
                let bonus = if enemy { 5 } else { 0 };
                let score = match op {
                    1 => -1000,
                    2 => 400 + 10 * i64::from(g.cost(i, source)) + bonus,
                    3 => 100 + bonus,
                    4 => {
                        let attack = g.attack(i, source);
                        let hp = g.e[target].hp;
                        let survive = g.e[source].hp > g.attack(1 - i, target);
                        if enemy && hero && attack >= hp + i64::from(g.p[1 - i].armor) {
                            100000
                        } else {
                            200 + 50 * i64::from(enemy && attack >= hp)
                                + 20 * i64::from(survive)
                                + 5 * i64::from(hero && enemy)
                        }
                    }
                    5 => 10000,
                    6 => 50,
                    7 => 300 + bonus,
                    8 => {
                        700 + 10 * bonus
                            + 20 * i64::from(enemy && (1..=10).contains(&g.e[target].hp))
                    }
                    9 => 30,
                    10 => 250,
                    _ => unreachable!(),
                };
                let ability = if op == 8 {
                    g.e[source]
                        .skills()
                        .ok()
                        .and_then(|v| v.iter().find(|&&c| code(c) == arg))
                        .copied()
                        .unwrap_or("")
                } else {
                    ""
                };
                (
                    score,
                    Reverse((ability, label(source), arg, label(target), s, t)),
                )
            })
            .ok_or(5)
    }
}

impl Duel {
    pub(super) fn schedule_turn(&mut self, i: Seat, control: Option<Box<Pilot>>) {
        let resume = self
            .turn_slots
            .pop_back()
            .unwrap_or((1 - self.active, None));
        self.turn_slots.extend([(i, control), resume]);
    }

    pub(super) fn drive_controlled(&mut self) -> Checked {
        for _ in 0..512 {
            if self.winner != 0 || self.turn_stopped() {
                return Ok(());
            }
            if self.wait.is_none() {
                if let Some((i, source, turn)) = self.request_control.take() {
                    let mut pilot = Box::new(Pilot {
                        source,
                        ..Default::default()
                    });
                    pilot.sync(self);
                    self.schedule_turn(i, Some(pilot));
                    // Only close the originating interval, after all outer
                    // play reactions, deaths and choices have completed.
                    if self.active == i && self.turn == turn {
                        self.resolve([1, 0, 0, 0], 0)?;
                        continue;
                    }
                }
            }
            if self.wait.is_none() && self.request_end.take() == Some(self.turn) {
                self.resolve([1, 0, 0, 0], 0)?;
                continue;
            }
            if self.actor() != self.active {
                return Ok(());
            }
            let Some(mut pilot) = self.controlled.take() else {
                return Ok(());
            };
            let p = &self.p[self.active];
            if self.wait.is_none() && p.hand.iter().any(|&x| !self.e[x].f.card.playable()) {
                return Err(5);
            }
            pilot.sync(self);
            let action = pilot.select(self)?;
            self.controlled = Some(pilot);
            self.resolve(action, 0)?;
        }
        Err(4)
    }
}
