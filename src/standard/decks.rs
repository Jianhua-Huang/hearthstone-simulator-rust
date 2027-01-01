//! Validate complete deck lists once, before creating any games.
use super::*;
use std::sync::Arc;

pub(super) struct Class {
    pub name: Name,
    pub hero: Name,
    pub power: Name,
    pub soldier: Option<Name>,
    pub imbue: Option<Name>,
}

struct Deck {
    role: usize,
    cards: Arc<[Name]>,
    beatrix: Option<Name>,
    beasts: Option<[Name; 3]>,
}

impl Deck {
    fn parse(row: &str) -> Checked<Self> {
        let mut fields = row.split('\t');
        let hero = fields.next().ok_or(1)?;
        let b = book();
        let role = b.classes.iter().position(|c| c.hero == hero).ok_or(1)?;
        let resolve = |id: &str| -> Checked<Name> {
            let f = b.faces.get(id).ok_or(5)?;
            if !f.card.playable() {
                return Err(5);
            }
            Ok(f.name)
        };
        let pick = fields.next().ok_or(1)?;
        let beatrix = if pick.is_empty() {
            None
        } else {
            Some(resolve(pick)?)
        };
        let band = fields.next().ok_or(1)?;
        let beasts = if band.is_empty() {
            None
        } else {
            Some(
                band.split(',')
                    .map(resolve)
                    .collect::<Checked<Vec<_>>>()?
                    .try_into()
                    .map_err(|_| 1)?,
            )
        };
        let mut runes = None;
        let mut cards = Vec::new();
        for (n, field) in fields.enumerate() {
            if let Some(raw) = field.strip_prefix("runes=") {
                if n != 0 {
                    return Err(1);
                }
                let values: Vec<u8> = raw
                    .split(',')
                    .map(|s| s.parse().map_err(|_| 1))
                    .collect::<Checked<_>>()?;
                if values.len() != 3 || values.iter().map(|&v| u16::from(v)).sum::<u16>() != 3 {
                    return Err(1);
                }
                runes = Some([values[0], values[1], values[2]]);
            } else {
                cards.push(resolve(field)?);
            }
        }
        if (b.classes[role].name == "death_knight") != runes.is_some() {
            return Err(1);
        }
        let deck = Self {
            role,
            cards: cards.into(),
            beatrix,
            beasts,
        };
        deck.check(runes.unwrap_or_default())?;
        Ok(deck)
    }

    fn check(&self, runes: [u8; 3]) -> Checked {
        let cards = &self.cards;
        let b = book();
        let size = if cards.contains(&"TIME_005") { 40 } else { 30 };
        if cards.len() != size
            || cards.contains(&"JAIL_397") != self.beatrix.is_some()
            || cards.contains(&"JAIL_831") != self.beasts.is_some()
            || cards
                .iter()
                .filter(|&&c| b.faces[c].flags & GOD != 0)
                .count()
                > 1
        {
            return Err(1);
        }
        let mut companions = std::collections::HashSet::new();
        for &(root, group) in fabled::FAMILIES {
            if cards.contains(&root) {
                for &c in group {
                    if cards.iter().filter(|&&id| id == c).count() != 1 {
                        return Err(1);
                    }
                    companions.insert(c);
                }
            }
        }
        let mut counts = HashMap::<Name, (usize, usize)>::new();
        let mut add = |id: Name, band: bool, all_copies: bool| -> Checked {
            let f = &b.faces[id];
            if !companions.contains(id) && b.roots.binary_search(&id).is_err() {
                return Err(1);
            }
            if band
                && (companions.contains(id) || fabled::FAMILIES.iter().any(|&(root, _)| root == id))
            {
                return Err(1);
            }
            if band && !all_copies {
                if !b.pools["contraband"].contains(&id) {
                    return Err(1);
                }
            } else {
                if !f.neutral
                    && !b
                        .card_roles
                        .get(id)
                        .is_some_and(|m| m & (1 << self.role) != 0)
                {
                    return Err(1);
                }
                if let Some(need) = b.required_runes.get(id) {
                    if need.iter().zip(runes).any(|(&a, b)| a > b) {
                        return Err(1);
                    }
                }
            }
            let identity = b
                .deck_ids
                .get(id)
                .copied()
                .filter(|&d| d != "-")
                .unwrap_or(id);
            let limit = if f.legend || companions.contains(id) {
                1
            } else {
                2
            };
            let group = counts.entry(identity).or_insert((0, limit));
            group.0 += if all_copies { limit } else { 1 };
            group.1 = group.1.min(limit);
            if group.0 > group.1 {
                return Err(1);
            }
            Ok(())
        };
        for &c in cards.iter() {
            add(c, false, false)?;
        }
        if let Some(c) = self.beatrix {
            let f = &b.faces[c];
            if f.kind != "minion" || f.cost != 2 {
                return Err(1);
            }
            add(c, true, true)?;
        }
        if let Some(band) = self.beasts {
            for c in band {
                add(c, true, false)?;
            }
        }
        Ok(())
    }
}

pub struct Lineup([Deck; 2]);
impl Lineup {
    /// Two tab-delimited deck rows separated by a newline. See README.
    pub fn parse(text: &str) -> Checked<Self> {
        let mut lines = text.lines();
        let left = Deck::parse(lines.next().ok_or(1)?)?;
        let right = Deck::parse(lines.next().ok_or(1)?)?;
        if lines.next().is_some() {
            return Err(1);
        }
        Ok(Self([left, right]))
    }
    pub fn start(&self, seed: u32, first: u32) -> Checked<Duel> {
        self.start_with_pool(seed, first, HistoricalPool::Full)
    }
    pub fn start_with_pool(
        &self,
        seed: u32,
        first: u32,
        historical_pool: HistoricalPool,
    ) -> Checked<Duel> {
        if !(1..=2).contains(&first) {
            return Err(1);
        }
        let mut game = Duel::empty(4, seed, first)?;
        game.historical_pool = historical_pool;
        for (i, deck) in self.0.iter().enumerate() {
            game.starting_hero(i, deck.role)?;
            game.p[i].beatrix_pick = deck.beatrix;
            if let Some(beasts) = deck.beasts {
                game.p[i].extra_mut().contraband.extend(beasts);
            }
            game.deal_deck(i, deck.cards.clone())?;
        }
        game.finish_opening_decks()?;
        Ok(game)
    }
}

impl Duel {
    pub(super) fn starting_hero(&mut self, i: Seat, role: usize) -> Checked {
        let class = &book().classes[role];
        self.p[i].role = role;
        self.p[i].herald_soldier = class.soldier;
        self.p[i].hero = self.alloc(class.hero)?;
        self.p[i].power = self.alloc(class.power)?;
        Ok(())
    }
    pub(super) fn class_name(&self, i: Seat) -> Name {
        book().classes[self.role(i)].name
    }
    pub(super) fn class_picks(
        &mut self,
        i: Seat,
        key: &str,
        filter: impl Fn(&Face) -> bool,
    ) -> Checked<Vec<Name>> {
        let pool = self.class_pool(i, key)?;
        let mut eligible = Vec::new();
        for &c in &book().pools[pool] {
            if filter(book().face(c)?) {
                eligible.push(c);
            }
        }
        Ok(self.pick_from(eligible, 3))
    }

    pub(super) fn class_pool(&self, i: Seat, key: &str) -> Checked<Name> {
        let key = format!("{key}{}", self.role(i) + 1);
        book()
            .pools
            .get_key_value(key.as_str())
            .map(|(&k, _)| k)
            .ok_or(5)
    }
    // Selected Fabled roots expand before original identities and shuffling.
    // Existing, fully expanded deck specs go straight to opening_deck.
    pub(super) fn selected_deck(
        &mut self,
        i: Seat,
        selected: &[Name],
        beatrix_pick: Option<Name>,
        beasts: Option<[Name; 3]>,
    ) -> Checked {
        let cards = fabled::expand(selected)?;
        let size = if cards.contains(&"TIME_005") { 40 } else { 30 };
        if cards.len() != size || cards.contains(&"JAIL_397") != beatrix_pick.is_some() {
            return Err(5);
        }
        if cards.contains(&"JAIL_831") != beasts.is_some() {
            return Err(5);
        }
        if let Some(band) = beasts {
            for &c in &band {
                if !book().pools["contraband"].contains(&c) {
                    return Err(5);
                }
                let face = book().face(c)?;
                let identity = |name: Name| {
                    book()
                        .deck_ids
                        .get(name)
                        .copied()
                        .filter(|&d| d != "-")
                        .unwrap_or(name)
                };
                let count = cards
                    .iter()
                    .chain(&band)
                    .filter(|&&x| identity(x) == identity(c))
                    .count();
                if count > if face.legend { 1 } else { 2 } {
                    return Err(5);
                }
            }
            self.p[i].extra_mut().contraband.extend(band);
        }
        if let Some(c) = beatrix_pick {
            let f = book().face(c)?;
            if f.kind != "minion" || f.cost != 2 || !f.card.playable() {
                return Err(5);
            }
        }
        self.p[i].beatrix_pick = beatrix_pick;
        self.opening_deck(i, &cards)
    }
    pub(super) fn opening_deck(&mut self, i: Seat, cards: &[Name]) -> Checked {
        self.deal_deck(i, cards.into())
    }
    fn deal_deck(&mut self, i: Seat, cards: Arc<[Name]>) -> Checked {
        self.p[i].original_deck = cards.clone();
        // Each original Ysera raises both caps without filling any crystals.
        let bonus = 5 * cards.iter().filter(|&&c| c == "EDR_000").count() as i32;
        for p in &mut self.p {
            p.mana_cap += bonus;
        }
        let mut deck = cards
            .iter()
            .map(|&c| self.alloc(c))
            .collect::<Checked<Vec<_>>>()?;
        for &x in &deck {
            self.e[x].starting_owner = Some(i);
        }
        let mut costs = Vec::with_capacity(10);
        for &x in &deck {
            let n = self.e[x].f.cost;
            if !costs.contains(&n) {
                costs.push(n);
            }
            if costs.len() == 10 {
                break;
            }
        }
        self.p[i].diverse_costs = Some(costs.len() == 10);
        self.p[i].chef_pending =
            cards.contains(&"JAIL_860") && deck.iter().all(|&x| self.e[x].f.cost <= 3);
        self.p[i].outside_demons = Some(Vec::new());
        if cards.contains(&"EDR_845")
            && deck.iter().all(|&x| {
                let f = self.e[x].f;
                f.kind != "spell" || f.school == "nature"
            })
        {
            self.p[i].hamuul = Some((0, 0));
        }
        for _ in cards.iter().filter(|&&c| c == "GDB_234") {
            for _ in 0..7 {
                deck.push(self.alloc("GDB_234t")?);
            }
        }
        self.rng.shuffle(&mut deck);
        self.p[i].deck = deck;
        Ok(())
    }
}
