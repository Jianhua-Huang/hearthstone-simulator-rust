//! Temporary secrets are tied to the physical cards actually installed.
//! Capture the physical secret IDs so an older secret with the same face
//! never inherits the lifetime of a failed duplicate deployment.
use super::*;
use Secret::*;
use SecretEvent as E;
impl Duel {
    pub(super) fn temporary_secret(&mut self, i: Seat, left: u8, pool: Name) -> Checked {
        let c = self.pick(pool, 1, true)?[0];
        let x = self.alloc(c)?;
        self.automatic_spell(i, x)?;
        if self.p[i].secrets.iter().any(|&(id, _)| id == x) {
            self.p[i].extra_mut().disco.push(x);
        }
        if left > 1 {
            self.reactions
                .push_back(Reaction::TemporarySecret(i, left - 1, pool));
        }
        Ok(())
    }
    pub(super) fn historical_secret(
        &mut self,
        i: Seat,
        id: Id,
        s: Secret,
        event: E,
    ) -> Checked<bool> {
        let j = 1 - i;
        let hero = self.p[i].hero;
        let full = self.p[i].hand_space() == 0;
        let damage = |g: &Self, n| g.spell_base(i, id, n) * g.spell_factor(i);
        match (s, event) {
            (Spirit, E::Start) | (Surrender, E::CastStart) if !self.minions(i).is_empty() => {
                self.reveal(i, id);
                for x in self.minions(i) {
                    if s == Spirit {
                        self.buff(x, 1, 1);
                    } else {
                        self.buff(x, 0, 2);
                    }
                }
            }
            (Cage, E::Start)
                if self.p[i]
                    .board
                    .iter()
                    .filter(|&&x| self.e[x].f.kind == "minion")
                    .count()
                    >= 2 =>
            {
                self.reveal(i, id);
                self.companions(i, id, companions::Mode::Random);
                if self.e[id].name() == "AV_113t8" {
                    self.companions(i, id, companions::Mode::Random);
                }
            }
            (Perjury, E::Start) => {
                self.reveal(i, id);
                let pool = match self.class_name(i) {
                    "mage" => "perjury_mage",
                    "hunter" => "mage_secrets",
                    _ => "secret_pair",
                };
                let opts = self.pick(pool, 3, false)?;
                self.names(Choice::Ring(false), id, opts);
            }
            (Plagiarize, E::End) if !full && !self.p[j].turn_cards.is_empty() => {
                self.reveal(i, id);
                for row in self.p[j].turn_cards.clone() {
                    let x = row.create(self)?;
                    self.e[x].copied = true;
                    self.give(i, x);
                }
            }
            (Meaning, E::End) if self.p[j].mana == 0 => {
                self.reveal(i, id);
                self.summon_from_tier(i, 3, 1)?;
            }
            (Eye, E::HeroDamage(amount)) => {
                self.reveal(i, id);
                self.ability_damage(i, id, self.p[j].hero, damage(self, amount as i32));
            }
            (Evade, E::HeroDamage(_)) => {
                self.reveal(i, id);
                self.e[hero].immune_turn = self.turn;
            }
            (Reckon, E::EnemyHit(x, entry)) if self.living(j, x) && self.e[x].order == entry => {
                self.reveal(i, id);
                self.destroy_by(id, x);
            }
            (Tricks, E::CompletedSpell) | (Cross, E::Exhausted) if !full => {
                self.reveal(i, id);
                self.draw_sequence(i, 2)?;
            }
            (Plate, E::CompletedSpell) if !self.minions(j).is_empty() => {
                self.reveal(i, id);
                self.perform(i, id, Effect::RandomDestroy, usize::MAX)?;
            }
            (Dart, E::ManualPower) => {
                self.reveal(i, id);
                self.perform(i, id, Effect::RandomEnemy(damage(self, 5)), usize::MAX)?;
            }
            (Bargain, E::Played(_, kind, _)) if matches!(kind, "minion" | "weapon" | "spell") => {
                self.reveal(i, id);
                for ty in ["minion", "spell", "weapon"] {
                    if ty != kind {
                        self.reactions.push_back(Reaction::TutorKind(i, ty));
                    }
                }
            }
            (Cache, E::Played(_, "minion", _)) => {
                if let Some(x) = self.random_hand_minion(i) {
                    self.reveal(i, id);
                    self.e[x].gain_stats(2, 2);
                }
            }
            (Motion | Wisdom | Steed, E::Played(..))
                if self.p[j].played >= 3 && !(s == Wisdom && full) =>
            {
                self.reveal(i, id);
                match s {
                    Wisdom => self.draw_sequence(i, 2)?,
                    Steed => self.spawn_by_card(i, i, "BAR_550t", usize::MAX)?,
                    _ => self.ability_damage(i, id, self.p[j].hero, damage(self, 6)),
                }
            }
            (Snipe | Repent | Kidnap | Zombees | Ambush | Trial, E::SummonedFromHand(x, _))
                if self.living(j, x) && self.e[x].dormant == 0 =>
            {
                if s == Repent && self.e[x].max == 1 || s == Trial && self.e[x].entry_others < 3 {
                    return Ok(true);
                }
                self.reveal(i, id);
                match s {
                    Snipe => self.ability_damage(i, id, x, damage(self, 6)),
                    Repent => {
                        self.e[x].max = 1;
                        self.e[x].hp = 1;
                    }
                    Ambush => self.spawn_by_card(i, i, "BT_707t", usize::MAX)?,
                    Trial => self.destroy_by(id, x),
                    Kidnap => {
                        self.p[j].board.retain(|&y| y != x);
                        self.refresh_team(j);
                        self.order += 1;
                        self.e[x].residence = self.order;
                        let entry = self.order;
                        self.spawn_group(i, i, "REV_828t", usize::MAX, |g, sack| {
                            g.e[sack].extra_mut().captive = Some((x, entry));
                            Ok(())
                        })?;
                    }
                    _ => {
                        let mut bees = vec![];
                        let order = self.e[x].order;
                        for _ in 0..4 {
                            self.spawn_group(i, i, "NX2_013t", usize::MAX, |g, y| {
                                bees.push((y, g.e[y].order));
                                Ok(())
                            })?;
                        }
                        for (y, entry) in bees {
                            self.reactions
                                .push_back(Reaction::ForcedDuel(i, y, entry, x, order, true));
                        }
                    }
                }
            }
            (Cat | Spider, E::CompletedSpell) => {
                self.reveal(i, id);
                self.spawn_by_card(
                    i,
                    i,
                    if s == Cat { "KAR_004a" } else { "REV_827t" },
                    usize::MAX,
                )?;
            }
            (Bear, E::HeroAttacked(..)) => {
                self.reveal(i, id);
                self.spawn_by_card(i, i, "CS2_125", usize::MAX)?;
            }
            (Shadow, E::HeroAttacked(x, entry))
                if self.living(j, x) && self.e[x].order == entry =>
            {
                self.reveal(i, id);
                self.copy_group(i, x, usize::MAX, |g, y| g.e[y].flags |= STEALTH)?;
            }
            (Avenge, E::FriendlyDeath(..)) => {
                if let Some(x) = self.random_minion(i, 0) {
                    self.reveal(i, id);
                    self.buff(x, 3, 2);
                }
            }
            (Kodo | Cheat, E::FriendlyDeath(x, _, _)) if !full && self.p[i].grave.contains(&x) => {
                self.reveal(i, id);
                self.p[i].grave.retain(|&y| y != x);
                self.return_minion(i, x, i, if s == Cheat { 2 } else { 0 })?;
            }
            (Redemption | Emergency, E::FriendlyDeath(_, c, k)) => {
                self.reveal(i, id);
                if s == Redemption {
                    self.spawn_group(i, i, c, k, |g, x| {
                        g.e[x].hp = 1;
                        Ok(())
                    })?;
                } else {
                    self.summon_dormant_group(i, c, k, 1)?;
                }
            }
            (Matrix | Venom | Snakes | Pack | Bait | Bamboozle, E::Attack(_, t))
                if t != hero && self.living(i, t) =>
            {
                self.reveal(i, id);
                match s {
                    Matrix => self.e[t].flags |= SHIELD,
                    Bait => self.buff(t, 3, 3),
                    Pack => {
                        for _ in 0..=usize::from(self.e[id].name() == "AV_113t7") {
                            self.copy_group(i, t, usize::MAX, |g, y| g.set_stats(y, 3, 3))?;
                        }
                    }
                    Snakes => self.summon_then(
                        i,
                        if self.e[id].name() == "AV_113t3" {
                            "AV_113t3t2"
                        } else {
                            "EX1_554t"
                        },
                        3,
                        reactions::GroupReward::None,
                    ),
                    Venom => self.spawn_by_card(i, i, "EX1_170", usize::MAX)?,
                    _ => self.change_tier(t, 3)?,
                }
            }
            (Judgment, E::Attack(a, _)) if self.e[a].f.kind == "minion" => {
                self.reveal(i, id);
                self.set_stats(a, 1, 1);
            }
            (Noble, E::Attack(a, _)) | (Monster, E::Attack(a, _))
                if s == Noble || matches!(event,E::Attack(_,x)if x==hero) =>
            {
                self.reveal(i, id);
                let c = if s == Noble {
                    "EX1_130a"
                } else {
                    self.pick("cycle3", 1, true)?[0]
                };
                let mut first = 0;
                self.spawn_group(i, i, c, usize::MAX, |_, x| {
                    if first == 0 {
                        first = x
                    }
                    Ok(())
                })?;
                if first != 0 {
                    self.redirect_attack(a, first);
                }
            }
            (Betrayal | Misdirect, E::Attack(a, t)) if t == hero => {
                let mut valid = if s == Misdirect {
                    [self.characters(0), self.characters(1)].concat()
                } else if let Some(k) = self.p[j].board.iter().position(|&x| x == a) {
                    self.neighbors(j, k).to_vec()
                } else {
                    vec![]
                };
                valid.retain(|&x| {
                    x != 0
                        && x != a
                        && x != t
                        && self.e[x].hp > 0
                        && self.e[x].dormant == 0
                        && self.e[x].f.kind != "location"
                });
                if !valid.is_empty() {
                    self.reveal(i, id);
                    let x = valid[if valid.len() == 1 {
                        0
                    } else {
                        self.rng.below(valid.len())
                    }];
                    self.redirect_attack(a, x);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn redirect_attack(&mut self, a: Id, t: Id) {
        self.e[a].extra_mut().redirected_to = Some(t);
    }
}
