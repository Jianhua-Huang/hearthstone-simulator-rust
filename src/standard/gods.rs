//! Old God activations share an action budget but not target rules or effects.
//! The skill receipt is published after any required selection has resumed.
use super::*;
pub(super) const YOGG: [Name; 4] = ["BE_009t1", "BE_009t2", "BE_009t3", "BE_009t4"];
const NZOTH: [Name; 4] = ["BE_017t3", "BE_017t5", "BE_017t6", "BE_017t4"];
const YSHAARJ: [Name; 4] = ["BE_784t1", "BE_784t3", "BE_784t2", "BE_784t4"];

impl Piece {
    pub(super) fn skills(&self) -> Checked<&'static [Name]> {
        match self.name() {
            "BE_009" => Ok(&YOGG),
            "BE_013" => Ok(&SKILLS),
            "BE_017" => Ok(&NZOTH),
            "BE_784" => Ok(&YSHAARJ),
            c => titans::skills(c).ok_or(5),
        }
    }
}

impl Duel {
    pub(super) fn finish_skill(&mut self, i: Seat) {
        if self.p.iter().all(|p| self.e[p.hero].hp > 0) {
            self.event(21, i, 0);
        }
    }

    pub(super) fn use_skill(
        &mut self,
        i: Seat,
        id: Id,
        c: Name,
        target: Id,
        native: bool,
    ) -> Checked {
        let skills = if native {
            self.e[id].skills()?
        } else {
            &SKILLS
        };
        let k = skills.iter().position(|&s| s == c).ok_or(5)?;
        if native {
            // Payment and use are visible even while a discovery is pending.
            let e = &mut self.e[id];
            e.used |= 1 << k;
            if e.has(GOD) && e.free {
                e.free = false;
            } else {
                e.attacks += 1;
            }
        }
        if native && self.e[id].titan() {
            return self.activate_titan(i, id, c, target);
        }
        match c {
            "BE_009t1" => self.p[i].repeat_any = true,
            "BE_009t2" => {
                self.ability_damage(i, id, target, 10);
                self.deaths()?;
            }
            "BE_009t3" => {
                // Quote the whole hand before changing the first card.
                let spells: Vec<_> = self.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "spell")
                    .map(|x| (x, i64::from(self.cost(i, x)) + 3, self.e[x].local_cost()))
                    .collect();
                for (x, tier, retain) in spells {
                    self.upgrade_held_spell(i, x, tier, retain)?;
                }
            }
            "BE_009t4" => self
                .reactions
                .push_back(Reaction::Effect(i, id, Effect::DrawSpells(5))),
            "BE_017t3" => {
                let key = self.class_pool(i, "nzoth")?;
                let options = self.pick(key, 3, false)?;
                self.names(Choice::Nzoth, id, options);
            }
            "BE_017t5" => {
                let groups = self.distinct_deaths(i, |f| f.printed_death);
                self.raise_army(i, 4, groups)?;
            }
            "BE_017t6" => self.e[target]
                .extra_mut()
                .granted_rattles
                .push(Effect::EnemyDamage(2, false)),
            "BE_017t4" => {
                for _ in 0..2 {
                    self.reactions.push_back(Reaction::TriggerRattle(
                        i,
                        target,
                        self.e[target].order,
                    ));
                }
            }
            "BE_784t1" => {
                for x in self.minions(1 - i) {
                    self.reactions.push_back(Reaction::ForcedDuel(
                        1 - i,
                        x,
                        self.e[x].order,
                        id,
                        self.e[id].order,
                        false,
                    ));
                }
            }
            "BE_784t3" => {
                let k = self.p[i].board.iter().position(|&x| x == id).ok_or(5)?;
                let mut attack = 0;
                let mut health = 0;
                for x in self.neighbors(i, k) {
                    if x != 0
                        && self.e[x].f.kind == "minion"
                        && self.e[x].dormant == 0
                        && self.e[x].hp > 0
                    {
                        attack += self.attack(i, x);
                        health += self.e[x].hp;
                    }
                }
                self.buff(id, attack, health);
            }
            "BE_784t2" => self.summon_and_copy_pool(i, id, "yshaarj", false)?,
            "BE_784t4" => self.add_price(i, Price::NextCard(5)),
            _ => self.cthun_skill(
                i,
                id,
                k,
                target,
                if native {
                    presets::CthunSource::Native
                } else {
                    presets::CthunSource::Triggered
                },
            )?,
        }
        if native {
            self.reactions.push_back(Reaction::FinishSkill(i));
            self.flush()?;
        }
        Ok(())
    }

    // The copy belongs to each successfully summoned main body. Limbs are
    // produced by the normal entry path and do not receive a copy callback.
    pub(super) fn summon_and_copy_pool(
        &mut self,
        i: Seat,
        id: Id,
        key: Name,
        one: bool,
    ) -> Checked {
        let pool = &book().pools[key];
        if pool.is_empty() {
            return Err(5);
        }
        if self.p[i].board.len() < 7 {
            let name = pool[self.rng.below(pool.len())];
            self.spawn_group(i, i, name, usize::MAX, |g, _| {
                let effect = if one {
                    Effect::GainAtOne(name)
                } else {
                    Effect::Gain(name)
                };
                g.reactions.push_back(Reaction::Effect(i, id, effect));
                Ok(())
            })?;
        }
        Ok(())
    }
    pub(super) fn distinct_deaths(
        &self,
        i: Seat,
        qualifies: impl Fn(&Face) -> bool,
    ) -> Vec<(Name, usize)> {
        let mut groups: Vec<(Name, usize)> = Vec::new();
        for f in &self.p[i].deaths {
            if !qualifies(f) {
                continue;
            }
            if let Some((_, count)) = groups.iter_mut().find(|(name, _)| *name == f.name) {
                *count += 1;
            } else {
                groups.push((f.name, 1));
            }
        }
        groups
    }
    pub(super) fn raise_army(&mut self, i: Seat, n: u8, mut groups: Vec<(Name, usize)>) -> Checked {
        if self.p[i].board.len() == 7 || groups.is_empty() {
            return Ok(());
        }
        let (c, count) = groups.remove(self.rng.below(groups.len()));
        self.rng.below(count);
        self.spawn_by_card(i, i, c, usize::MAX)?;
        if n > 1 && !groups.is_empty() {
            self.reactions
                .push_back(Reaction::RaiseArmy(i, n - 1, groups));
        }
        Ok(())
    }
}
