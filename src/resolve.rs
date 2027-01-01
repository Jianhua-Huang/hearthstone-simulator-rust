use crate::state::*;
use Card::*;

impl Game {
    // The caller indexes a cached legal table. Commit the copy only on success.
    pub(crate) fn apply(&mut self, a: Action, budget: usize) -> Result<(), i32> {
        let mut next = self.clone();
        next.events.clear();
        next.resolve(a);
        if next.events.len() > budget {
            return Err(4);
        }
        *self = next;
        Ok(())
    }
    fn finish(&mut self, winner: i32) {
        self.winner = winner;
        self.wait = Wait::None;
        self.events.push([12, winner % 3, 0])
    }
    fn check_end(&mut self) {
        match (self.p[0].hp <= 0, self.p[1].hp <= 0) {
            (true, true) => self.finish(3),
            (true, false) => self.finish(2),
            (false, true) => self.finish(1),
            _ => {}
        }
    }
    fn pay(&mut self, i: Seat, cost: i32) {
        let p = &mut self.p[i];
        p.mana -= cost;
        p.temp = (p.temp - cost).max(0);
        self.event(0, i, cost);
    }
    fn add(&mut self, i: Seat, id: Id) -> bool {
        let p = &mut self.p[i];
        if p.hand.len() >= 10 {
            p.grave.push(id);
            false
        } else {
            p.hand.push(id);
            true
        }
    }
    fn draw(&mut self, i: Seat) {
        if self.p[i].deck.is_empty() {
            self.p[i].fatigue += 1;
            self.damage(i as i32 + 1, self.p[i].fatigue);
        } else {
            let id = self.p[i].deck.remove(0);
            if self.add(i, id) {
                self.event(5, i, 0)
            }
        }
    }
    fn begin(&mut self) {
        let i = self.active;
        let p = &mut self.p[i];
        p.max = (p.max + 1).min(10);
        p.mana = p.max;
        self.event(10, i, 0);
        self.draw(i);
    }
    fn choose(&mut self, i: Seat, mask: i32) {
        self.event(4, i, 0);
        match std::mem::replace(&mut self.wait, Wait::None) {
            Wait::Mulligan(None) => {
                self.wait = Wait::Mulligan(Some(mask));
                self.event(3, 1 - i, 0)
            }
            Wait::Mulligan(Some(earlier)) => {
                for (j, m) in [(1 - i, earlier), (i, mask)] {
                    if m == 0 {
                        continue;
                    }
                    let p = &mut self.p[j];
                    for k in 0..p.hand.len() {
                        if m & (1 << k) != 0 {
                            p.deck.push(p.hand[k]);
                            p.hand[k] = p.deck.remove(0)
                        }
                    }
                    self.rng.shuffle(&mut p.deck);
                }
                let coin = self.alloc(Coin);
                self.add(i, coin);
                self.begin();
            }
            Wait::Discover(cards) => {
                let id = self.alloc(cards[mask.trailing_zeros() as usize]);
                self.add(i, id);
                self.event(9, i, 0)
            }
            Wait::None => unreachable!(),
        }
    }
    fn summon(&mut self, i: Seat, id: Id, pos: usize) {
        self.order += 1;
        self.entities[id].order = self.order;
        self.entities[id].entered = self.turn;
        self.p[i].board.insert(pos, id);
        self.event(2, i, 0)
    }
    fn damage(&mut self, t: i32, n: i32) {
        if n <= 0 {
            return;
        }
        let i = owner(t);
        if t < 10 {
            self.p[i].hp -= n
        } else {
            let id = self.at(t);
            self.entities[id].hp -= n
        }
        self.event(6, i, n)
    }
    fn deaths(&mut self) {
        // In this catalog deathrattles draw, summon or heal. None can damage a minion.
        let mut dead = vec![];
        for i in 0..2 {
            for (pos, &id) in self.p[i].board.iter().enumerate() {
                let e = &self.entities[id];
                if e.hp <= 0 {
                    dead.push((e.order, i, pos, id))
                }
            }
        }
        dead.sort_unstable_by_key(|&(order, i, _, id)| (i != self.active, order, id));
        for &(_, i, _, id) in &dead {
            self.p[i].board.retain(|&a| a != id);
            self.p[i].grave.push(id);
            self.event(7, i, 0)
        }
        for &(_, i, pos, id) in &dead {
            let e = &self.entities[id];
            if e.silent {
                continue;
            }
            match e.card {
                Egg | Shell => {
                    let token = self.alloc(if e.card == Egg { Nerubian } else { Token });
                    self.summon(i, token, pos)
                }
                Loot => self.draw(i),
                Defender => self.p[i].hp = (self.p[i].hp + 3).min(30),
                _ => {}
            }
        }
        for (_, i, pos, id) in dead {
            let e = &self.entities[id];
            if e.reborn {
                let other = self.alloc(e.card);
                self.entities[other].hp = 1;
                self.entities[other].reborn = false;
                self.summon(i, other, pos);
                self.event(8, i, 0)
            }
        }
    }
    fn play(&mut self, i: Seat, k: usize, t: i32, arg: i32) {
        let id = self.p[i].hand.remove(k);
        let c = self.entities[id].card;
        let (cost, _, hp) = c.stats();
        self.pay(i, cost);
        self.event(1, i, 0);
        // Insertion can change the numeric target slot.
        let target = if t >= 10 { self.at(t) } else { 0 };
        if hp > 0 {
            self.summon(i, id, arg as usize)
        }
        match c {
            Fireball | Bolt => self.damage(t, if c == Bolt { 3 } else { 6 }),
            Silence => {
                let e = &mut self.entities[target];
                let (_, atk, max) = e.card.stats();
                e.silent = true;
                e.reborn = false;
                e.taunt = false;
                e.bonus = 0;
                e.attack = atk;
                e.hp = e.hp.min(max);
                e.max = max;
            }
            Nourish if arg == -3 => {
                let p = &mut self.p[i];
                let gain = 2.min(10 - p.max);
                p.max += gain;
                p.mana += gain
            }
            Nourish => {
                for _ in 0..3 {
                    self.draw(i)
                }
            }
            Coin => {
                let p = &mut self.p[i];
                if p.mana < 10 {
                    p.mana += 1;
                    p.temp += 1
                }
            }
            Scarab => {
                let mut pool = POOL.to_vec();
                let cards = std::array::from_fn(|_| pool.remove(self.rng.below(pool.len())));
                self.wait = Wait::Discover(cards);
                self.event(3, i, 0);
                return;
            }
            Healer if t < 10 => {
                let j = owner(t);
                self.p[j].hp = (self.p[j].hp + 3).min(30)
            }
            Healer => {
                let e = &mut self.entities[target];
                e.hp = (e.hp + 3).min(e.max)
            }
            Buff if target != 0 => {
                let e = &mut self.entities[target];
                e.attack += 1;
                e.max += 1;
                e.hp += 1
            }
            Sergeant if target != 0 => self.entities[target].bonus += 2,
            _ => {}
        }
        // Spells leave the stack before their victims enter the graveyard.
        if hp == 0 {
            self.p[i].grave.push(id)
        }
        self.deaths();
        if self.p.iter().all(|p| p.hp > 0) {
            self.event(9, i, 0);
        }
    }
    fn resolve(&mut self, [op, s, t, arg]: Action) {
        let i = self.actor();
        match op {
            0 => {
                self.finish(2 - i as i32);
                return;
            }
            1 => {
                self.event(11, i, 0);
                let p = &mut self.p[i];
                p.mana -= p.temp;
                p.temp = 0;
                p.used = 0;
                for p in &self.p {
                    for &id in &p.board {
                        self.entities[id].attacks = 0;
                        self.entities[id].bonus = 0
                    }
                }
                self.active = 1 - i;
                self.turn += 1;
                self.begin();
            }
            2 => self.play(i, s as usize - 1, t, arg),
            3 => {
                self.pay(i, 2);
                self.p[i].used += 1;
                self.damage(t, 1);
                self.deaths()
            }
            4 => {
                let id = self.at(s);
                self.entities[id].attacks += 1;
                let back = if t >= 10 {
                    self.attack(1 - i, self.at(t))
                } else {
                    0
                };
                self.damage(t, self.attack(i, id));
                self.damage(s, back);
                self.deaths()
            }
            5 => self.choose(i, arg),
            _ => unreachable!(),
        }
        self.check_end()
    }
}
