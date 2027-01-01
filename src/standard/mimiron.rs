//! Local community policy. No hidden hands, decks or identities enter the scores.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Target::*;
    Some(match name {
        "BE_588" => Card::script(|g, Play { i, id, .. }| g.mimiron(i, id)),
        "FP1_017" => Card {
            aura: Aura::BattlecryTax,
            ..Card::default()
        },
        "DRG_068" => Card {
            aura: Aura::FreezeProtection,
            ..Card::default()
        },
        "AV_135" => Card::default(),
        "REV_378" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].next_play_tax[1] += 1;
            Ok(())
        }),
        "AV_138" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.destroy_by(g.effect_source, t);
            }
            Ok(())
        })
        .target(EnemyLegend),
        "DED_523" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.e[t].hp > 0 {
                g.destroy_by(g.effect_source, t);
                g.deaths()?;
                if g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                    g.buff(id, 1, 1);
                }
            }
            Ok(())
        })
        .target(AnyTribeIfAny("beast")),
        "REV_023" | "CORE_REV_023" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[1 - i].board.contains(&t) {
                g.destroy_location(1 - i, t)?;
            }
            Ok(())
        })
        .target(EnemyLocation)
        .hand(HandAction::Trade),
        "TSC_926" => Card::script(|g, Play { id, .. }| {
            let mut lost = [0, 0];
            for x in g.all() {
                if x != id && g.e[x].hp > 0 {
                    let owner = g.side(x);
                    lost[owner] += usize::from(g.silence_minion(x));
                }
            }
            for (i, n) in lost.into_iter().enumerate() {
                g.refresh_team(i);
                for _ in 0..n {
                    g.observe(i, |w, _| w == Window::FriendlyShieldLost);
                }
            }
            Ok(())
        }),
        "EX1_085" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.enemy_count(i) >= 4 {
                g.take_control(i, t);
            }
            Ok(())
        })
        .target(FourEnemies),
        "GIL_124" => Card::script(|g, Play { id, .. }| {
            let victims: Vec<_> = g
                .all()
                .into_iter()
                .filter(|&x| x != id && g.attack(g.side(x), x) <= 2)
                .collect();
            for x in victims {
                g.destroy_by(g.effect_source, x);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

impl Duel {
    pub(super) fn take_control(&mut self, i: Seat, t: Id) {
        if t != 0 && self.p[i].board.len() < 7 && self.p[1 - i].board.contains(&t) {
            self.p[1 - i].board.retain(|&x| x != t);
            self.p[i].board.push(t);
            self.control_changed(i, t);
            self.wake_on_full_board(i);
            self.refresh_team(1 - i);
            self.refresh_team(i);
        }
    }
    pub(super) fn control_changed(&mut self, i: Seat, t: Id) {
        if self.p[i].crystal_core {
            self.e[t].apply_crystal_base();
        }
        self.order += 1;
        self.e[t].order = self.order;
        self.e[t].residence = self.order;
        self.e[t].entered = self.turn;
        self.e[t].return_to = None;
        self.e[t].original_controller.get_or_insert(1 - i);
        if self.e[t].name() == "TIME_619t" {
            self.e[t].boons |= self.p[i].boons;
            self.e[t].flags |= self.p[i].boons;
        }
    }
    pub(super) fn enemy_count(&self, i: Seat) -> usize {
        self.p[1 - i]
            .board
            .iter()
            .filter(|&&x| self.e[x].f.kind == "minion")
            .count()
    }

    pub(super) fn restore_control(&mut self, t: Id, owner: Seat) {
        if self.p[owner].board.len() >= 7 {
            self.e[t].return_to = None;
            self.e[t].hp = 0;
        } else {
            self.take_control(owner, t);
        }
    }
    pub(super) fn silence_minion(&mut self, t: Id) -> bool {
        let old = &self.e[t];
        let return_to = old.return_to;
        let shield = old.has(SHIELD);
        let hammer = old.extra().held_hammer;
        let (held_atk, held_hp) = hammer.unwrap_or_default();
        let printed_growth = old.extra().printed_growth;
        let ship = old.extra().ship_parts.clone();
        let lesson = old.lesson();
        let lackey_base = old.extra().lackey_base;
        let (base_attack, base_health) = old.innate_stats();
        let max = base_health + old.aura_health + held_hp;
        self.e[t] = Piece {
            crystal_base: old.crystal_base,
            jade_size: old.jade_size,
            atk: base_attack + held_atk,
            silent: true,
            fire_locked: false,
            boons: old.boons,
            flags: if old.name() == "TIME_619t" {
                old.boons
            } else if hammer.is_some() {
                WIND
            } else {
                0
            },
            hp: max.min(old.hp),
            max,
            aura_health: old.aura_health,
            aura_attack: old.aura_attack,
            played_by: old.played_by,
            original_controller: old.original_controller,
            starting_owner: old.starting_owner,
            face_replaced: old.face_replaced,
            attacks: old.attacks,
            order: old.order,
            residence: old.residence,
            entered: old.entered,
            ..Piece::new(old.f)
        };
        self.e[t].restore_lesson(lesson);
        if hammer.is_some() {
            self.e[t].extra_mut().held_hammer = hammer;
        }
        if lackey_base {
            self.e[t].extra_mut().lackey_base = true;
        }
        if printed_growth.is_some() {
            self.e[t].extra_mut().printed_growth = printed_growth;
            self.e[t].extra_mut().ship_parts = ship;
        }
        if let Some(owner) = return_to {
            self.restore_control(t, owner);
        }
        shield
    }

    fn mimiron(&mut self, i: Seat, id: Id) -> Checked {
        let j = 1 - i;
        let living = |s| {
            self.minions(s)
                .into_iter()
                .filter(|&x| self.e[x].hp > 0)
                .collect::<Vec<_>>()
        };
        let own = living(i);
        if !own.iter().any(|&x| self.e[x].tribe("mech")) {
            return Ok(());
        }
        let enemy = living(j);
        let value = |x| (self.attack(self.side(x), x) + self.e[x].hp).max(1);
        let silence = |x: Id| {
            let e = &self.e[x];
            if e.silent {
                return 0;
            }
            let flags = self.board_flags(self.side(x), x);
            let keywords = (flags & (TAUNT | REBORN | DRAIN | WIND)).count_ones();
            let death = e.f.printed_death || !e.extra().granted_rattles.is_empty();
            (self.attack(self.side(x), x) - e.f.atk).max(0)
                + (e.max - e.f.hp).max(0)
                + 3 * i64::from(keywords)
                + 3 * i64::from(death)
                + 2 * i64::from(flags & SHIELD != 0)
        };
        let small = |s, group: &[Id]| {
            group
                .iter()
                .copied()
                .filter(|&x| self.attack(s, x) <= 2)
                .map(value)
                .sum::<i64>()
        };
        let mut ranked = vec![];
        for &c in &book().pools["mimiron"] {
            let utility = match c {
                "CS2_203" => 6 * enemy.iter().copied().map(silence).max().unwrap_or(0),
                "FP1_017" => 7,
                "REV_378" => 9,
                "AV_135" => {
                    10 + enemy
                        .iter()
                        .map(|&x| self.attack(j, x))
                        .sum::<i64>()
                        .min(20)
                }
                "AV_138" => {
                    6 * enemy
                        .iter()
                        .copied()
                        .filter(|&x| self.e[x].f.legend)
                        .map(value)
                        .max()
                        .unwrap_or(0)
                }
                "DED_523" => {
                    6 * enemy
                        .iter()
                        .copied()
                        .filter(|&x| self.e[x].tribe("beast"))
                        .map(value)
                        .max()
                        .unwrap_or(0)
                }
                "REV_023" => {
                    24 * self.p[j]
                        .board
                        .iter()
                        .filter(|&&x| self.e[x].f.kind == "location")
                        .count() as i64
                }
                "TSC_926" => {
                    6 * (enemy.iter().copied().map(silence).sum::<i64>()
                        - own.iter().copied().map(silence).sum::<i64>())
                }
                "EX1_085" => {
                    if self.enemy_count(i) >= 4 && self.p[i].board.len() < 7 {
                        10 * enemy.iter().copied().map(value).max().unwrap_or(0)
                    } else {
                        0
                    }
                }
                "GIL_124" => 6 * (small(j, &enemy) - small(i, &own)),
                "DRG_069" => 4 * i64::from(self.p[j].armor),
                "REV_946" => 3,
                "DRG_068" => {
                    8 * own
                        .iter()
                        .copied()
                        .filter(|&x| self.e[x].freeze)
                        .map(value)
                        .sum::<i64>()
                }
                _ => return Err(5),
            };
            let f = book().face(c)?;
            let cost = self.generated_cost(i, f, 0);
            let budget = if self.p[i].pay_with_enemy_health {
                self.e[self.p[j].hero].hp - 1
            } else {
                i64::from(self.p[i].mana)
            };
            ranked.push((
                c,
                utility + f.atk + f.hp - 2 * i64::from(cost),
                i64::from(cost) <= budget,
            ));
        }
        ranked.sort_by_key(|row| std::cmp::Reverse(row.1));
        let mut menu: Vec<_> = ranked.iter().filter(|r| r.2).take(2).map(|r| r.0).collect();
        for (c, _, _) in ranked {
            if !menu.contains(&c) {
                menu.push(c);
            }
            if menu.len() == 3 {
                break;
            }
        }
        self.names(Choice::Gain(0, false), id, menu);
        Ok(())
    }
}
