//! Dark Gifts are bound to choices before selection. Generated copies use
//! separate entities, while a deck selection moves the original physical card.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Delivery {
    Create(i32),
    Pair,
    ShuffleRest,
    Deck,
    OpponentCopy,
}

#[derive(Clone, Copy)]
struct Candidate {
    flags: i32,
    attack: i64,
    cry: bool,
}

impl Candidate {
    fn accepts(self, gift: i32) -> bool {
        match gift {
            0 => self.flags & DRAIN == 0,
            1 => self.flags & ELUSIVE == 0,
            2 => self.attack >= 3,
            3 => self.flags & TAUNT == 0,
            5 => self.attack > 0 && self.flags & CHARGE == 0,
            6 => self.cry,
            8 => self.flags & REBORN == 0,
            9 => self.flags & (WIND | SHIELD) == 0,
            _ => true,
        }
    }
}

// Stable order by the original gift ID. Sample uniformly over eligible
// permutations of the actual number of cards, even for a one-card deck.
fn bindings(faces: &[Candidate], current: &mut [i32; 3], pos: usize, valid: &mut Vec<[i32; 3]>) {
    if pos == faces.len() {
        valid.push(*current);
        return;
    }
    for gift in [0, 1, 9, 2, 3, 4, 5, 6, 7, 8] {
        if !current[..pos].contains(&gift) && faces[pos].accepts(gift) {
            current[pos] = gift;
            bindings(faces, current, pos + 1, valid);
        }
    }
}

impl Piece {
    pub(super) fn has_gift(&self) -> bool {
        !self.extra().dark_gifts.is_empty()
    }
}
impl Duel {
    pub(super) fn discover_gift(&mut self, i: Seat, id: Id, key: &str) -> Checked {
        self.discover_discounted_gift(i, id, key, 0)
    }
    pub(super) fn discover_discounted_gift(
        &mut self,
        i: Seat,
        id: Id,
        key: &str,
        discount: i32,
    ) -> Checked {
        self.generated_gift(i, id, key, Delivery::Create(discount))
    }
    pub(super) fn generated_gift(
        &mut self,
        i: Seat,
        id: Id,
        key: &str,
        delivery: Delivery,
    ) -> Checked {
        let opts = self
            .pick(key, 3, false)?
            .into_iter()
            .map(|c| (c, 0))
            .collect();
        self.offer_gifts(i, id, opts, delivery)
    }
    pub(super) fn deck_gift(&mut self, i: Seat, id: Id) -> Checked {
        let pool: Vec<_> = self.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == "minion")
            .collect();
        let opts = self
            .sample(&pool, 3)
            .into_iter()
            .map(|x| (self.e[x].name(), x))
            .collect();
        self.offer_gifts(i, id, opts, Delivery::Deck)
    }
    pub(super) fn offer_gifts(
        &mut self,
        i: Seat,
        id: Id,
        opts: Vec<(Name, Id)>,
        delivery: Delivery,
    ) -> Checked {
        if opts.is_empty() {
            return Ok(());
        }
        let mut faces = Vec::with_capacity(opts.len());
        for &(name, x) in &opts {
            let f = book().face(name)?;
            let (flags, attack) = if x == 0 {
                (f.flags, f.atk)
            } else {
                (self.e[x].flags, self.e[x].atk)
            };
            faces.push(Candidate {
                flags,
                attack,
                cry: f.cry,
            });
        }
        let mut valid = Vec::new();
        bindings(&faces, &mut [0; 3], 0, &mut valid);
        if valid.is_empty() {
            return Err(5);
        }
        let gifts = valid[self.rng.below(valid.len())];
        self.offer_for(i, Choice::Gift(gifts, delivery), id, opts);
        Ok(())
    }

    pub(super) fn deliver_gift(
        &mut self,
        i: Seat,
        c: Name,
        stored: Id,
        gift: i32,
        delivery: Delivery,
    ) -> Checked<Id> {
        let id = match delivery {
            Delivery::OpponentCopy => {
                let x = self.alloc(c)?;
                self.e[x] = self.e[stored].physical_copy();
                self.e[x].cost_origin = self.order;
                self.e[x].copied = true;
                self.e[x].known = false;
                x
            }
            Delivery::Deck => {
                let Some(k) = self.p[i].deck.iter().position(|&x| x == stored) else {
                    return Ok(0);
                };
                self.p[i].deck.remove(k)
            }
            Delivery::Create(discount) => {
                let x = self.alloc(c)?;
                self.e[x].discount += discount;
                x
            }
            Delivery::Pair | Delivery::ShuffleRest => self.alloc(c)?,
        };
        self.grant_gift(id, gift)?;
        if gift == 7 {
            if self.p[i].deck.len() < 99 {
                self.p[i].deck.insert(0, id);
            } else {
                self.p[i].bury_destroyed(id);
            }
        } else {
            self.give(i, id);
        }
        self.notify_gift(i, gift);
        if matches!(delivery, Delivery::Pair) {
            self.reactions
                .push_back(Reaction::GiftCopy(i, c, gift, self.effect_source));
        }
        Ok(id)
    }

    // A received gift is a notification, not another discovery or grant.
    // Only Wallow needs a list of original layers for the trip back to deck.
    pub(super) fn notify_gift(&mut self, i: Seat, gift: i32) {
        for &x in self.p[i].hand.iter().chain(&self.p[i].deck) {
            if self.e[x].name() == "EDR_487" {
                self.reactions
                    .push_back(Reaction::GiftEcho(i, x, self.e[x].residence, gift));
            }
        }
    }

    pub(super) fn echo_gift(&mut self, i: Seat, x: Id, entry: i32, gift: i32) -> Checked {
        let held = self.p[i].hand.contains(&x);
        let e = &self.e[x];
        if e.name() != "EDR_487" || e.residence != entry || (!held && !self.p[i].deck.contains(&x))
        {
            return Ok(());
        }
        if gift == 7 && held {
            let saved = std::mem::take(&mut self.e[x].extra_mut().dark_gifts);
            let e = &self.e[x];
            self.e[x] = Piece {
                starting_owner: e.starting_owner,
                face_replaced: e.face_replaced,
                cost_origin: self.order,
                ..Piece::new(e.f)
            };
            for old in saved {
                self.grant_gift(x, i32::from(old))?;
            }
            self.p[i].hand.retain(|&id| id != x);
            self.retire_hand_entry(i, x);
            if self.p[i].deck.len() < 99 {
                self.p[i].deck.insert(0, x);
            } else {
                self.p[i].bury_destroyed(x);
            }
        }
        self.grant_gift(x, gift)
    }

    pub(super) fn grant_gift(&mut self, id: Id, g: i32) -> Checked {
        self.e[id].extra_mut().dark_gifts.push(g as u8);
        match g {
            0 => {
                self.buff(id, 3, 0);
                self.e[id].flags |= DRAIN
            }
            1 => {
                self.buff(id, 2, 2);
                self.e[id].flags |= ELUSIVE
            }
            2 => {
                self.buff(id, -2, 0);
                self.e[id].discount += 2
            }
            3 => {
                self.buff(id, 0, 4);
                self.e[id].flags |= TAUNT
            }
            4 => self.e[id].nightmare = true,
            6 => self.e[id].double_cry = true,
            7 => self.buff(id, 4, 5),
            5 => self.e[id].flags |= CHARGE,
            8 => {
                self.e[id].flags |= REBORN;
                self.e[id].reborn_full = true;
            }
            9 => self.e[id].flags |= SHIELD | WIND,
            _ => return Err(5),
        }
        Ok(())
    }
}
