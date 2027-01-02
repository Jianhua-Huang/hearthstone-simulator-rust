//! Numeric costs: local changes first, then player effects and live auras
//! in attachment order. A quote never consumes a one-use modifier.
use super::*;
// Only cards carrying removable set-cost effects allocate a layer.
// The counter at installation separates earlier and later discounts.
// Removing a middle layer leaves the newest assignment in force.
#[derive(Clone)]
pub(super) struct CostLock {
    key: i32,
    discount: i32,
    previous: Option<Box<CostLock>>,
}
impl Piece {
    pub(super) fn stored_price(&self, base: i32) -> i64 {
        let base = if self.jade_size > 0 {
            self.jade_size.min(10)
        } else if self.name() == "TOY_504t" {
            self.extra().printed_growth.map_or(base, |(a, _)| a as i32)
        } else if self.name() == "BE_055t" {
            self.extra().carved.map_or(base, |c| book().faces[c].cost)
        } else {
            base
        };
        let amount = if let Some(layer) = &self.cost_lock {
            i64::from(i32::MAX) + i64::from(layer.discount)
        } else {
            i64::from(self.fixed.unwrap_or(base))
        };
        (amount - i64::from(self.discount)).max(0)
    }
    pub(super) fn set_cost(&mut self, amount: i32) {
        self.fixed = Some(amount);
        self.discount = 0;
        self.cost_lock = None;
    }
    pub(super) fn lock_cost(&mut self, key: i32) {
        self.cost_lock = Some(Box::new(CostLock {
            key,
            discount: self.discount,
            previous: self.cost_lock.take(),
        }));
    }
    pub(super) fn release_cost(&mut self, key: i32) {
        let mut current = &mut self.cost_lock;
        while let Some(mut lock) = current.take() {
            if lock.key == key {
                *current = lock.previous.take();
                return;
            }
            current = &mut current.insert(lock).previous;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Price {
    MinionsFive,
    Librams(i32),
    NextConcoction,
    FrostPlague,
    CardsOne,
    NextMinionOne,
    FreePower,
    PowerOne,
    NextPower(i32),
    TurnFreePower,
    Portal,
    PowerTax,
    NextDemon,
    NextWeapon,
    NextBeast,
    NextDragon,
    NextTribe(Name, i32),
    PowerZero,
    FirstCardZero,
    OverloadDiscount,
    TurnBattlecries(i32),
    NextElemental,
    TwoMurlocs,
    NextHoly,
    NextForeign(usize),
    GeneratedDemon(Seat),
    NextFire,
    NextProtoss,
    NextProtossSpell,
    ProtossMinions,
    NextRafaam,
    TitanSpell,
    NextSpellDamageMinion,
    NextRattleDies,
    NextOutcast,
    NextMurloc { shield: bool },
    FreeDemon,
    Combo,
    NextCombo,
    Temporary,
    NextSpell(i32),
    Radiant,
    OutsideDiscount,
    NextCard(i32),
    NextLocation(i32),
    NextCardThisTurn(i32),
    TurnCards(i32),
    TurnMinions(i32),
    TurnSpells(i32),
    TurnSpellSet(i32),
    NextSpellFree,
    NextChoose,
    NextSecret(i32, bool),
    NextTwoDiscount,
    SpellFiveUntil(Seat, i32),
    TurnNature(i32),
}

impl Price {
    fn matches(self, f: &Face, physical: Option<&Piece>) -> bool {
        use Price::*;
        let power = matches!(f.kind, "hero_power" | "power");
        match self {
            PowerZero | FreePower | PowerTax | PowerOne | NextPower(_) | TurnFreePower => power,
            Portal => f.kind == "minion",
            Librams(_) => f.libram(),
            NextConcoction => f.concoction(),
            FrostPlague => !power,
            NextLocation(_) => f.kind == "location",
            OverloadDiscount => book().overload_ids.contains(f.name),
            TurnBattlecries(_) => f.kind == "minion" && f.cry,
            NextTwoDiscount | FirstCardZero | CardsOne | NextCard(_) | NextCardThisTurn(_)
            | TurnCards(_) => !power,
            MinionsFive | NextMinionOne | TurnMinions(_) => f.kind == "minion",
            TurnNature(_) => f.kind == "spell" && f.school == "nature",
            OutsideDiscount => !power, // filtered by starting owner before layering
            NextSpellFree | TurnSpellSet(_) | SpellFiveUntil(..) | Radiant | TitanSpell
            | NextSpell(_) | TurnSpells(_) => f.kind == "spell",
            NextSecret(..) => matches!(f.card.play, Effect::Secret(_)),
            NextFire => f.kind == "spell" && f.school == "fire",
            NextHoly => f.kind == "spell" && f.school == "holy",
            NextForeign(role) => {
                !power
                    && book()
                        .card_roles
                        .get(f.name)
                        .is_some_and(|m| m & (1 << role) == 0)
            }
            GeneratedDemon(i) => {
                physical.is_none_or(|e| !e.original_for(i)) && NextDemon.matches(f, physical)
            }
            TwoMurlocs => NextTribe("murloc", 2).matches(f, physical),
            NextWeapon => f.kind == "weapon",
            NextProtoss => protoss::member(f.name),
            NextProtossSpell => f.kind == "spell" && protoss::member(f.name),
            ProtossMinions => f.kind == "minion" && protoss::member(f.name),
            Combo | NextCombo => f.combo,
            NextRafaam => fabled::rafaam(f.name),
            NextOutcast => f.outcast,
            NextRattleDies => {
                f.kind == "minion"
                    && (f.printed_death
                        || physical.is_some_and(|e| !e.extra().granted_rattles.is_empty()))
            }
            NextSpellDamageMinion => {
                f.kind == "minion" && f.spell > 0 && physical.is_none_or(|e| !e.silent)
            }
            Temporary => physical.is_some_and(|e| e.temporary),
            NextChoose => {
                physical.is_some_and(|e| e.f.kind != "hero_power" && e.combined_branch().is_some())
            }
            NextTribe(..)
            | NextDragon
            | NextElemental
            | NextDemon
            | FreeDemon
            | NextMurloc { .. }
            | NextBeast => {
                let tribe = match self {
                    NextMurloc { .. } => "murloc",
                    NextBeast => "beast",
                    NextDragon => "dragon",
                    NextTribe(tribe, _) => tribe,
                    NextElemental => "elemental",
                    _ => "demon",
                };
                f.kind == "minion"
                    && physical.map_or_else(
                        || f.tribes.split(',').any(|t| t == "all" || t == tribe),
                        |e| e.tribe(tribe),
                    )
            }
        }
    }

    fn apply(self, n: i64) -> i64 {
        use Price::*;
        match self {
            MinionsFive | SpellFiveUntil(..) => 5,
            TurnSpellSet(value) | NextSecret(value, _) => i64::from(value),
            NextSpellFree | NextConcoction => 0,
            FrostPlague => {
                if n < 10 {
                    n + 1
                } else {
                    n
                }
            }
            NextTwoDiscount | TwoMurlocs | NextHoly | NextForeign(_) => (n - 2).max(0),
            OutsideDiscount => (n - 4).max(1).min(n),
            Portal => (n - 2).max(1).min(n),
            PowerOne => 1,
            TurnFreePower => 0,
            NextPower(nudge) => (n - i64::from(nudge)).max(0),
            Radiant => {
                if n > 1 {
                    n - 1
                } else {
                    n
                }
            }
            CardsOne | NextMinionOne => 1,
            FirstCardZero | PowerZero | FreePower | FreeDemon => 0,
            PowerTax => n + 2,
            NextRafaam | TitanSpell => (n - 3).max(0),
            NextChoose | NextProtoss | NextProtossSpell | NextFire | NextElemental | NextDemon
            | NextBeast | NextDragon | Combo | Temporary => (n - 2).max(0),
            NextCombo
            | NextWeapon
            | ProtossMinions
            | NextOutcast
            | OverloadDiscount
            | NextSpellDamageMinion
            | NextRattleDies
            | NextMurloc { .. }
            | GeneratedDemon(_) => (n - 1).max(0),
            NextTribe(_, amount)
            | Librams(amount)
            | NextSpell(amount)
            | NextLocation(amount)
            | NextCard(amount)
            | NextCardThisTurn(amount) => (n - i64::from(amount)).max(0),
            TurnNature(nature) => (n - i64::from(nature)).max(0),
            TurnBattlecries(tax) | TurnCards(tax) | TurnMinions(tax) | TurnSpells(tax) => {
                n + i64::from(tax)
            }
        }
    }

    fn single_use(self) -> bool {
        !matches!(
            self,
            Self::CardsOne
                | Self::GeneratedDemon(_)
                | Self::Librams(_)
                | Self::PowerZero
                | Self::OverloadDiscount
                | Self::TurnBattlecries(_)
                | Self::MinionsFive
                | Self::ProtossMinions
                | Self::TurnCards(_)
                | Self::TurnMinions(_)
                | Self::TurnSpells(_)
                | Self::TurnSpellSet(_)
                | Self::SpellFiveUntil(..)
                | Self::TurnNature(_)
        )
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Payment {
    pub flags: i32,
    pub destroy: bool,
}

impl Side {
    // The same matching modifiers pay for and grant keywords to this entity.
    pub(super) fn pay_modifiers(&mut self, e: &Piece) -> Payment {
        let mut grants = Payment::default();
        self.prices.retain_mut(|(_, pending)| {
            let rule = *pending;
            let used = rule.single_use() && rule.matches(e.f, Some(e));
            if used && rule == Price::TwoMurlocs {
                *pending = Price::NextTribe("murloc", 2);
                return true;
            }
            if used && rule == Price::NextTwoDiscount {
                *pending = Price::NextCardThisTurn(2);
                return true;
            }
            if used && matches!(rule, Price::NextMurloc { shield: true }) {
                grants.flags |= SHIELD;
            } else if used && rule == Price::NextRattleDies {
                grants.destroy = true;
            }
            !used
        });
        grants
    }

    pub(super) fn expire_prices(&mut self) {
        use Price::*;
        self.prices.retain(|&(_, rule)| {
            !matches!(
                rule,
                TurnFreePower
                    | NextBeast
                    | NextElemental
                    | NextFire
                    | NextProtoss
                    | FreeDemon
                    | Combo
                    | NextSpell(_)
                    | NextCardThisTurn(_)
                    | NextTwoDiscount
                    | TurnSpellSet(_)
                    | NextSpellFree
                    | NextSecret(_, true)
                    | TurnCards(_)
                    | TurnBattlecries(_)
                    | TurnMinions(_)
                    | TurnSpells(_)
                    | TurnNature(_)
            )
        });
    }
}

impl Duel {
    pub(super) fn add_price(&mut self, i: Seat, rule: Price) {
        self.order += 1;
        let prices = &mut self.p[i].prices;
        // A repeated permanent set replaces the previous set at its NEW position.
        if matches!(rule, Price::MinionsFive | Price::CardsOne) {
            prices.retain(|&(_, r)| r != rule);
        }
        prices.push((self.order, rule));
    }

    // Only a change to this player's actual hand can trigger Genn. A change
    // in quotes alone is insufficient. Freeze both the quotes and recipients.
    pub(super) fn check_parity(&mut self) {
        if !self.has_genn {
            return;
        }
        for i in 0..2 {
            let hand = &self.p[i].hand;
            let eligible = |x: Id| self.e[x].name() == "CATA_615" && !self.e[x].silent;
            if !hand.iter().any(|&x| eligible(x)) {
                self.p[i].parity_hand.clear();
                continue;
            }
            let signature = hand
                .iter()
                .map(|&x| (x, self.e[x].name(), self.e[x].residence));
            if signature.eq(self.p[i].parity_hand.iter().copied()) {
                continue;
            }
            let prices: Vec<_> = hand
                .iter()
                .map(|&x| (x, self.quoted_cost(i, x) % 2))
                .collect();
            let upgrade: Vec<_> = hand
                .iter()
                .copied()
                .filter(|&x| {
                    if !eligible(x) {
                        return false;
                    }
                    let mut rest = prices.iter().filter(|&&(id, _)| id != x);
                    rest.next().is_none_or(|&(_, a)| rest.all(|&(_, b)| b == a))
                })
                .collect();
            for x in upgrade {
                let e = &mut self.e[x];
                let stats = (e.atk, e.hp, e.max);
                e.upgrade_hand("CATA_615t", 0);
                if e.crystal_base || e.fixed_body {
                    (e.atk, e.hp, e.max) = stats;
                }
            }
            self.p[i].parity_hand = hand
                .iter()
                .map(|&x| (x, self.e[x].name(), self.e[x].residence))
                .collect();
        }
    }

    pub(super) fn cost(&self, i: Seat, id: Id) -> i32 {
        // Resource counters are i32. Keep the full quote for comparisons and
        // player views, including taxes above the nominal infinite cost.
        self.quoted_cost(i, id).min(i64::from(i32::MAX)) as i32
    }
    pub(super) fn quoted_cost(&self, i: Seat, id: Id) -> i64 {
        let e = &self.e[id];
        self.external_cost(i, e.f, Some(id), self.local_quote(i, id))
    }
    // Swap effects read the intrinsic and stored amount before player auras.
    pub(super) fn local_quote(&self, i: Seat, id: Id) -> i64 {
        let p = &self.p[i];
        let e = &self.e[id];
        let amount = match e.name() {
            _ if e.extra().one_cost_turn == Some(self.turn) => 1,
            "TOY_400t8" if p.hand.first() == Some(&id) || p.hand.last() == Some(&id) => 0,
            "CORE_BT_801" if p.hand.first() == Some(&id) || p.hand.last() == Some(&id) => 1,
            "END_033"
                if p.hand.iter().any(|&x| {
                    x != id && self.e[x].f.kind == "minion" && self.e[x].tribe("dragon")
                }) =>
            {
                e.f.cost - 3
            }
            "WW_325" if e.hand_entry_turn == self.turn => 1,
            "JAIL_433" if e.progress > 0 => 1,
            "RLK_590" | "SW_062" | "EX1_105" | "WW_366" => {
                e.f.cost - p.hand.iter().filter(|&&x| x != id).count() as i32
            }
            _ => self.intrinsic_cost(i, e.f),
        };
        if e.zero_turn == self.turn {
            0
        } else {
            (e.stored_price(amount)
                - i64::from(p.leyline.reduction(e.name()))
                - i64::from(e.cheap_turn == self.turn)
                - 2 * i64::from(e.extra().discount_two_turn == Some(self.turn)))
            .max(0)
        }
    }

    pub(super) fn generated_cost(&self, i: Seat, f: &Face, discount: i32) -> i32 {
        self.external_cost(
            i,
            f,
            None,
            i64::from((self.intrinsic_cost(i, f) - discount).max(0)),
        )
        .min(i64::from(i32::MAX)) as i32
    }

    fn external_cost(&self, i: Seat, f: &Face, id: Option<Id>, mut amount: i64) -> i64 {
        let p = &self.p[i];
        if f.flags & GOD != 0 {
            amount = (amount - i64::from(p.extra().old_god_discount)).max(0);
        }
        let physical = id.map(|x| &self.e[x]);
        let power = matches!(f.kind, "hero_power" | "power");
        // Live providers can predate or follow the player's modifiers. Most
        // quotes have no such interaction and need no scratch allocation.
        let mut layers = Vec::new();
        let first_dragon = f.kind == "minion"
            && !p.played_dragon
            && physical.map_or_else(
                || f.tribes.split(',').any(|t| matches!(t, "all" | "dragon")),
                |e| e.tribe("dragon"),
            );
        let parity = amount % 2;
        let first_free = !power
            && p.played == 0
            && self.p.iter().any(|side| {
                side.board
                    .iter()
                    .any(|&x| self.e[x].provides(Aura::FirstFree))
            });
        let mut aura = |order: i32, rule: Price| {
            if p.prices.is_empty()
                && !first_dragon
                && !first_free
                && !p.board.iter().any(|&x| self.e[x].name() == "LOE_038")
            {
                amount = rule.apply(amount);
            } else {
                layers.push((order, rule));
            }
        };
        if power {
            let (due, tax) = p.extra().power_tax;
            if due == p.turns_started && tax > 0 {
                aura(0, Price::NextPower(-tax));
            }
            for &x in &p.board {
                if self.e[x].provides(Aura::PowerDiscount) {
                    aura(self.e[x].cost_origin, Price::NextPower(1));
                }
                if self.e[x].provides(Aura::PowerOne) {
                    aura(self.e[x].cost_origin, Price::PowerOne);
                }
                if self.e[x].provides(Aura::FreePower)
                    || (p.hand.len() <= 3 && self.e[x].provides(Aura::CheapPower))
                {
                    aura(self.e[x].cost_origin, Price::FreePower);
                }
            }
        } else {
            for &x in &p.board {
                let e = &self.e[x];
                if !e.silent && e.hp > 0 && e.dormant == 0 {
                    let rule = match e.name() {
                        "BAR_082"
                            if f.printed_death
                                || physical
                                    .is_some_and(|e| !e.extra().granted_rattles.is_empty()) =>
                        {
                            Some(Price::NextCard(1))
                        }
                        "BAR_537"
                            if f.kind == "minion"
                                && !p.played_taunt
                                && physical.map_or(f.flags & TAUNT != 0, |e| e.has(TAUNT)) =>
                        {
                            Some(Price::NextCard(2))
                        }
                        "BAR_545" if physical.is_none_or(|x| !x.original_for(i)) => {
                            Some(Price::Portal)
                        }
                        "DMF_217" if f.outcast => Some(Price::NextCard(1)),
                        "GVG_006"
                            if f.kind == "minion"
                                && physical.map_or_else(
                                    || f.tribes.split(',').any(|t| matches!(t, "mech" | "all")),
                                    |e| e.tribe("mech"),
                                ) =>
                        {
                            Some(Price::NextCard(1))
                        }
                        "LOE_038" => Some(Price::MinionsFive),
                        "ICC_706" if f.kind == "spell" => Some(Price::TurnSpells(2)),
                        _ => None,
                    };
                    if let Some(rule) = rule {
                        aura(e.cost_origin, rule);
                    }
                }
                if f.kind == "spell"
                    && e.provides(Aura::ThirdSpellOne)
                    && p.spells_from_hand.len() % 3 == 2
                {
                    aura(e.cost_origin, Price::CardsOne);
                }
                if f.kind == "minion" && e.provides(Aura::SummoningPortal) {
                    aura(e.cost_origin, Price::Portal);
                }
                if e.provides(Aura::Bounty) && history::quickdraw::wanted(f) {
                    aura(e.cost_origin, Price::NextCard(1));
                }
                if e.provides(Aura::ForeignDiscount)
                    && book()
                        .card_roles
                        .get(f.name)
                        .is_some_and(|mask| mask & (1 << self.role(i)) == 0)
                {
                    aura(e.cost_origin, Price::NextCard(1));
                }
                if e.provides(Aura::OutsideDiscount) && physical.is_none_or(|c| !c.original_for(i))
                {
                    aura(e.cost_origin, Price::OutsideDiscount);
                }
                if f.kind == "minion"
                    && p.minions_this_turn % 3 == 2
                    && e.provides(Aura::ThirdMinionFree)
                {
                    aura(e.cost_origin, Price::FirstCardZero);
                }
                if f.kind == "minion"
                    && (e.provides(Aura::MinionsOne) || (f.cry && e.provides(Aura::Murmur)))
                {
                    aura(e.cost_origin, Price::NextMinionOne);
                }
                if f.kind == "minion"
                    && e.provides(Aura::MurlocsOne)
                    && (Price::NextMurloc { shield: false }).matches(f, physical)
                {
                    aura(e.cost_origin, Price::NextMinionOne);
                }
                if f.kind == "minion"
                    && e.provides(Aura::Experimenter)
                    && (f.printed_death
                        || physical.is_some_and(|p| !p.extra().granted_rattles.is_empty()))
                {
                    aura(e.cost_origin, Price::NextCard(3));
                }
                if e.provides(Aura::DemonDiscount) && Price::NextDemon.matches(f, physical) {
                    aura(e.cost_origin, Price::NextCard(1));
                }
                if e.provides(Aura::CheaperRattles)
                    && (f.printed_death
                        || physical.is_some_and(|p| !p.extra().granted_rattles.is_empty()))
                {
                    aura(e.cost_origin, Price::NextCard(2));
                }
                if e.name() == "NX2_033"
                    && !e.silent
                    && e.dormant == 0
                    && e.hp > 0
                    && parity != i64::from(e.even_polarity)
                {
                    aura(e.cost_origin, Price::NextCard(2));
                }
            }
            if let Some(k) = id.and_then(|x| p.hand.iter().position(|&v| v == x)) {
                for j in [k.wrapping_sub(1), k + 1] {
                    if let Some(&x) = p.hand.get(j) {
                        if self.e[x].name() == "CATA_186t" {
                            aura(self.e[x].cost_origin, Price::TurnCards(1));
                        }
                    }
                }
            }
            for &x in &self.p[1 - i].board {
                let e = &self.e[x];
                if e.silent || e.dormant > 0 || e.hp <= 0 {
                    continue;
                }
                match e.name() {
                    "ULD_214" => aura(e.cost_origin, Price::NextCard(1)),
                    "VAC_440" if physical.is_none_or(|e| !e.original_for(i)) => {
                        aura(e.cost_origin, Price::TurnCards(2))
                    }
                    "ICC_083" if f.kind == "spell" => aura(e.cost_origin, Price::TurnSpells(1)),
                    "ICC_706" if f.kind == "spell" => aura(e.cost_origin, Price::TurnSpells(2)),
                    _ => {}
                }
            }
            if f.kind == "weapon" {
                for &x in &p.board {
                    if self.e[x].provides(Aura::CheapWeapons) {
                        aura(self.e[x].cost_origin, Price::NextCard(2));
                    }
                }
            } else if f.kind == "minion" {
                if first_dragon {
                    for &x in &p.board {
                        if self.e[x].provides(Aura::FirstDragon) {
                            aura(self.e[x].cost_origin, Price::NextMinionOne);
                        }
                    }
                }
                for &x in self.p.iter().flat_map(|s| &s.board) {
                    let src = &self.e[x];
                    if src.name() == "EX1_616" && !src.silent && src.hp > 0 && src.dormant == 0 {
                        aura(src.cost_origin, Price::TurnMinions(1));
                    }
                    if src.name() == "EX1_076"
                        && !p.played_minion
                        && p.board.contains(&x)
                        && !src.silent
                        && src.hp > 0
                        && src.dormant == 0
                    {
                        aura(src.cost_origin, Price::NextCard(1));
                    }
                    if let Aura::MinionTax(amount) = src.f.card.aura {
                        if p.board.contains(&x) && src.provides(src.f.card.aura) {
                            aura(src.cost_origin, Price::TurnMinions(amount));
                        }
                    }
                    if (src.name() == "JAIL_890" && !src.silent && src.dormant == 0)
                        || src.provides(Aura::GlobalMinionTax)
                        || (f.cry && src.provides(Aura::BattlecryTax))
                    {
                        aura(src.cost_origin, Price::TurnMinions(2));
                    }
                }
            } else if f.kind == "spell" {
                for &x in &p.board {
                    let src = &self.e[x];
                    if src.name() == "DAL_576" && !src.silent && src.hp > 0 && src.dormant == 0 {
                        aura(src.cost_origin, Price::TurnSpells(1));
                    }
                    if matches!(f.card.play, Effect::Secret(_)) {
                        if src.provides(Aura::FreeSecrets) {
                            aura(src.cost_origin, Price::TurnSpellSet(0));
                        }
                        if src.provides(Aura::FirstSecretOne)
                            && !p
                                .spells_from_hand
                                .iter()
                                .any(|r| matches!(r.face.card.play, Effect::Secret(_)))
                        {
                            aura(src.cost_origin, Price::TurnSpellSet(1));
                        }
                    }
                    if p.spells_from_hand.is_empty() {
                        let fields = src.component_count("GDB_103");
                        if fields > 0 {
                            aura(src.cost_origin, Price::NextSpell(fields as i32));
                        }
                        if src.provides(Aura::FreeFirstSpell) {
                            aura(src.cost_origin, Price::FirstCardZero);
                        } else if matches!(src.name(), "TTN_800" | "VAC_435")
                            && !src.silent
                            && src.hp > 0
                            && src.dormant == 0
                        {
                            aura(
                                src.cost_origin,
                                Price::NextSpell(if src.name() == "VAC_435" { 2 } else { 3 }),
                            );
                        }
                    }
                    if f.school == "fel" && src.provides(Aura::FelDiscountDrain) {
                        aura(src.cost_origin, Price::NextSpell(2));
                    }
                    if f.school == "nature" && src.provides(Aura::FireAndNature) {
                        aura(src.cost_origin, Price::NextSpell(1));
                    }
                    if f.school == "nature"
                        && src.name() == "WC_006"
                        && !src.silent
                        && src.hp > 0
                        && src.dormant == 0
                    {
                        aura(src.cost_origin, Price::NextSpell(2));
                    }
                    if matches!(src.name(), "UNG_034" | "EX1_608")
                        && !src.silent
                        && src.hp > 0
                        && src.dormant == 0
                    {
                        aura(src.cost_origin, Price::Radiant);
                    }
                    if src.name() == "DEEP_002t" && !src.silent && src.dormant == 0 && src.hp > 0 {
                        aura(src.cost_origin, Price::NextSpell(1));
                    }
                }
                if f.school == "arcane" {
                    for &x in &p.board {
                        if self.e[x].name() == "RLK_543"
                            && !self.e[x].silent
                            && self.e[x].hp > 0
                            && self.e[x].dormant == 0
                        {
                            aura(self.e[x].cost_origin, Price::NextSpell(1));
                        }
                        if self.azure_provider(i, x, "TIME_852") {
                            aura(self.e[x].cost_origin, Price::NextSpell(2));
                        }
                    }
                }
                for timer in &self.p[1 - i].timers {
                    if timer.kind == Ongoing::Resistance {
                        aura(timer.order, Price::TurnSpells(1));
                    }
                }
                for &x in &self.p[1 - i].board {
                    if self.e[x].provides(Aura::EnemySpellTax) {
                        aura(self.e[x].cost_origin, Price::TurnSpells(2));
                    }
                }
                for side in &self.p {
                    for &x in &side.board {
                        if self.e[x].provides(Aura::SpellTax) {
                            aura(self.e[x].cost_origin, Price::TurnSpells(1));
                        }
                    }
                }
            }
        }
        if !power && p.played == 0 {
            if let Some((at, _)) = p.extra().bonelord {
                aura(at, Price::FirstCardZero);
            }
        }
        if first_free {
            for &x in self.p.iter().flat_map(|s| &s.board) {
                if self.e[x].provides(Aura::FirstFree) {
                    aura(self.e[x].cost_origin, Price::FirstCardZero);
                }
            }
        }
        // Equal order means the printed aura was created just after the
        // modifier. Creation, not board entry, installs its printed ability.
        layers.sort_unstable_by_key(|&(order, _)| order);
        let mut pending = layers.into_iter().peekable();
        for &(order, rule) in &p.prices {
            if !rule.matches(f, physical) {
                continue;
            }
            while pending.peek().is_some_and(|&(at, _)| at < order) {
                amount = pending.next().unwrap().1.apply(amount);
            }
            amount = rule.apply(amount);
        }
        for (_, rule) in pending {
            amount = rule.apply(amount);
        }
        if physical.is_some_and(|e| e.temporary && (f.name == "LOOT_504" || e.extra().echo_copy)) {
            amount = amount.max(1);
        }
        if !power
            && amount < 2
            && (self.aura_active(0, Aura::MinimumTwo) || self.aura_active(1, Aura::MinimumTwo))
        {
            2
        } else {
            amount
        }
    }
}
