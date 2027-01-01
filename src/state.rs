use crate::random::Random;
use Card::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(i32)]
pub enum Card {
    Scarab = 1,
    Loot,
    Egg,
    Fireball,
    Mummy,
    Bear,
    Coin,
    Healer,
    Leader,
    Buff,
    Nerubian,
    Bolt,
    Soldier,
    Shell,
    Token,
    Defender,
    Silence,
    Nourish,
    Yeti,
    Guard,
    Sergeant,
}
impl Card {
    // printed cost, attack, health
    pub fn stats(self) -> (i32, i32, i32) {
        match self {
            Scarab => (2, 1, 1),
            Loot => (2, 2, 1),
            Egg => (2, 0, 2),
            Fireball => (4, 0, 0),
            Mummy | Buff => (3, 3, 2),
            Bear | Healer => (3, 3, 3),
            Coin | Silence => (0, 0, 0),
            Leader => (3, 2, 3),
            Nerubian => (4, 4, 4),
            Bolt => (1, 0, 0),
            Soldier => (2, 2, 3),
            Shell => (1, 0, 2),
            Token => (0, 1, 1),
            Sergeant => (1, 1, 1),
            Defender => (6, 3, 4),
            Nourish => (5, 0, 0),
            Yeti => (4, 4, 5),
            Guard => (4, 3, 5),
        }
    }
}
pub const DECK: [Card; 6] = [Scarab, Loot, Egg, Fireball, Mummy, Bear];
pub const POOL: [Card; 3] = [Healer, Leader, Buff];
pub type Action = [i32; 4];
pub type Seat = usize; // internally zero-based
pub type Id = usize;
#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub card: Card,
    pub attack: i32,
    pub hp: i32,
    pub max: i32,
    pub taunt: bool,
    pub reborn: bool,
    pub silent: bool,
    pub entered: i32,
    pub attacks: i32,
    pub order: i32,
    pub bonus: i32,
}
impl Entity {
    pub fn new(card: Card) -> Self {
        let (_, attack, hp) = card.stats();
        Self {
            card,
            attack,
            hp,
            max: hp,
            taunt: matches!(card, Bear | Guard | Defender),
            reborn: matches!(card, Mummy | Defender),
            silent: false,
            entered: 0,
            attacks: 0,
            order: 0,
            bonus: 0,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Player {
    pub deck: Vec<Id>,
    pub hand: Vec<Id>,
    pub board: Vec<Id>,
    pub grave: Vec<Id>,
    pub hp: i32,
    pub mana: i32,
    pub max: i32,
    pub temp: i32,
    pub used: i32,
    pub fatigue: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Wait {
    None,
    Mulligan(Option<i32>),
    Discover([Card; 3]),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub rng: Random,
    pub p: [Player; 2],
    pub entities: Vec<Entity>,
    pub active: Seat,
    pub turn: i32,
    pub winner: i32,
    pub wait: Wait,
    pub order: i32,
    pub power: bool,
    pub events: Vec<[i32; 3]>,
}
impl Game {
    pub fn alloc(&mut self, c: Card) -> Id {
        let id = self.entities.len();
        self.entities.push(Entity::new(c));
        id
    }
    pub fn new(scene: u32, seed: u32, first: u32) -> Result<Self, i32> {
        if !(1..=2).contains(&first) || scene > 3 || (scene > 0 && first != 1) {
            return Err(1);
        }
        let mut g = Self {
            rng: Random::new(if scene == 0 {
                seed
            } else if scene == 3 {
                73
            } else {
                7
            }),
            p: Default::default(),
            entities: vec![],
            active: first as usize - 1,
            turn: 1,
            winner: 0,
            wait: Wait::None,
            order: 0,
            power: scene == 0,
            events: vec![],
        };
        // Hero and power slots are reserved in the same creation order as the oracle.
        g.alloc(Token);
        for i in 0..2 {
            g.p[i].hp = 30;
            g.alloc(Token);
            if scene == 0 {
                g.alloc(Token);
                let mut d: Vec<_> = DECK
                    .into_iter()
                    .cycle()
                    .take(12)
                    .map(|c| g.alloc(c))
                    .collect();
                g.rng.shuffle(&mut d);
                g.p[i].hand = d.drain(..if i == g.active { 3 } else { 4 }).collect();
                g.p[i].deck = d;
                continue;
            }
            let (mana, deck, hand, board): (_, &[Card], &[Card], &[Card]) = match (scene, i) {
                (1, 0) => (3, &[], &[Bolt, Soldier], &[]),
                (1, 1) => (0, &[Soldier], &[], &[Shell]),
                (2, 0) => (10, &[], &[Fireball, Silence, Fireball], &[]),
                (2, 1) => (10, &[], &[], &[Defender]),
                (3, 0) => (8, &[Yeti, Guard, Sergeant], &[Nourish, Nourish], &[]),
                _ => (0, &[], &[], &[]),
            };
            g.p[i].max = mana;
            g.p[i].mana = mana;
            g.p[i].deck = deck.iter().map(|&c| g.alloc(c)).collect();
            g.p[i].hand = hand.iter().map(|&c| g.alloc(c)).collect();
            g.p[i].board = board.iter().map(|&c| g.alloc(c)).collect();
        }
        if scene == 0 {
            g.wait = Wait::Mulligan(None);
            g.event(3, g.active, 0)
        }
        Ok(g)
    }
    pub fn actor(&self) -> Seat {
        if matches!(self.wait, Wait::Mulligan(Some(_))) {
            1 - self.active
        } else {
            self.active
        }
    }
    pub fn event(&mut self, kind: i32, i: Seat, amount: i32) {
        self.events.push([kind, i as i32 + 1, amount])
    }
    pub fn attack(&self, i: Seat, id: Id) -> i32 {
        let e = &self.entities[id];
        e.attack
            + e.bonus
            + self.p[i]
                .board
                .iter()
                .filter(|&&a| {
                    a != id && self.entities[a].card == Leader && !self.entities[a].silent
                })
                .count() as i32
    }
    pub fn at(&self, t: i32) -> Id {
        self.p[owner(t)].board[(t % 10) as usize]
    }
}
pub fn owner(t: i32) -> Seat {
    if t < 10 {
        t as usize - 1
    } else {
        (t / 10) as usize - 1
    }
}
pub fn slot(i: Seat, k: usize) -> i32 {
    10 * (i as i32 + 1) + k as i32
}
