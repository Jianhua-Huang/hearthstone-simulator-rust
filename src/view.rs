use crate::state::*;
use Card::*;

impl Game {
    pub fn legal(&self, i: Seat) -> Vec<Action> {
        if self.winner != 0 {
            return vec![];
        }
        let mut a = vec![[0; 4]];
        if i != self.actor() {
            return a;
        }
        let p = &self.p[i];
        match self.wait {
            Wait::Mulligan(_) => {
                for m in 0..(1 << p.hand.len()) {
                    a.push([5, 0, 0, m])
                }
                return a;
            }
            Wait::Discover(_) => {
                for m in [1, 2, 4] {
                    a.push([5, 0, 0, m])
                }
                return a;
            }
            Wait::None => {}
        }
        a.push([1, 0, 0, 0]);
        let mut targets = vec![1, 2];
        for j in 0..2 {
            targets.extend((0..self.p[j].board.len()).map(|k| slot(j, k)))
        }
        for (k, &id) in p.hand.iter().enumerate() {
            let c = self.entities[id].card;
            let (cost, _, hp) = c.stats();
            if cost > p.mana || (hp > 0 && p.board.len() >= 7) {
                continue;
            }
            let source = k as i32 + 1;
            let mut play = |t, arg| a.push([2, source, t, arg]);
            match c {
                Fireball | Bolt => {
                    for &t in &targets {
                        play(t, -1)
                    }
                }
                Silence => {
                    for &t in &targets[2..] {
                        play(t, -1)
                    }
                }
                Nourish => {
                    play(0, -3);
                    play(0, -2)
                }
                Coin => play(0, -1),
                _ => {
                    for pos in 0..=p.board.len() as i32 {
                        match c {
                            Healer => {
                                for &t in &targets {
                                    play(t, pos)
                                }
                            }
                            Buff if !p.board.is_empty() => {
                                for j in 0..p.board.len() {
                                    play(slot(i, j), pos)
                                }
                            }
                            Sergeant if targets.len() > 2 => {
                                for &t in &targets[2..] {
                                    play(t, pos)
                                }
                            }
                            _ => play(0, pos),
                        }
                    }
                }
            }
        }
        if self.power && p.mana >= 2 && p.used == 0 {
            for &t in &targets {
                a.push([3, 0, t, 0])
            }
        }
        let enemy = &self.p[1 - i];
        let taunt = enemy.board.iter().any(|&id| self.entities[id].taunt);
        for (k, &id) in p.board.iter().enumerate() {
            let e = &self.entities[id];
            if e.entered == self.turn || e.attacks != 0 || self.attack(i, id) <= 0 {
                continue;
            }
            let t = slot(i, k);
            if !taunt {
                a.push([4, t, 2 - i as i32, 0])
            }
            for (j, &other) in enemy.board.iter().enumerate() {
                if !taunt || self.entities[other].taunt {
                    a.push([4, t, slot(1 - i, j), 0])
                }
            }
        }
        a.sort_unstable();
        a
    }
    pub fn view(&self, viewer: Seat) -> Vec<i32> {
        let mut v = Vec::with_capacity(210);
        let actor = if self.winner != 0 {
            0
        } else {
            self.actor() as i32 + 1
        };
        v.extend([
            1,
            self.turn,
            self.active as i32 + 1,
            actor,
            self.winner,
            if self.wait == Wait::None { 0 } else { actor },
            0,
        ]);
        if viewer == self.actor() {
            match self.wait {
                Wait::Mulligan(_) => v.extend(
                    self.p[viewer]
                        .hand
                        .iter()
                        .map(|&id| self.entities[id].card as i32),
                ),
                Wait::Discover(cards) => v.extend(cards.map(|c| c as i32)),
                Wait::None => {}
            }
            v[6] = v.len() as i32 - 7;
        }
        for (i, p) in self.p.iter().enumerate() {
            v.extend([
                p.hp,
                p.mana,
                p.max,
                p.temp,
                p.used,
                p.deck.len() as i32,
                p.hand.len() as i32,
            ]);
            for &id in &p.hand {
                let c = self.entities[id].card;
                v.extend(if viewer == i {
                    [c as i32, c.stats().0]
                } else if c == Coin {
                    [Coin as i32, -1]
                } else {
                    [0, -1]
                });
            }
            v.push(p.board.len() as i32);
            for &id in &p.board {
                let e = &self.entities[id];
                v.extend([
                    e.card as i32,
                    self.attack(i, id),
                    e.hp,
                    e.max,
                    e.taunt as i32,
                    e.reborn as i32,
                    e.silent as i32,
                    (e.entered == self.turn) as i32,
                    e.attacks,
                ]);
            }
        }
        v
    }
    pub fn audit(&self) -> Vec<i32> {
        let mut v = vec![self.rng.index as i32, self.entities.len() as i32];
        for p in &self.p {
            v.push(p.fatigue);
            for zone in [&p.deck, &p.hand, &p.board, &p.grave] {
                v.push(zone.len() as i32);
                for &id in zone {
                    v.extend([id as i32, self.entities[id].card as i32])
                }
            }
        }
        v
    }
}
