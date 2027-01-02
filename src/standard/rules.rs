use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Resource {
    Mana,
    Armor,
    Health,
    EnemyHealth,
    Corpses,
}

impl Book {
    // Admission can be known before an effect is ported. Missing stays Missing.
    pub(super) fn prepare_spell_entries(&mut self, entries: Vec<(Name, Name)>) -> Checked {
        let pool = self.pools.get("any_spell").ok_or(1)?;
        if !entries.iter().map(|e| e.0).eq(pool.iter().copied()) {
            return Err(1);
        }
        for (name, rule) in entries {
            let f = self.faces.get_mut(name).ok_or(1)?;
            if f.kind != "spell" {
                return Err(1);
            }
            let card = &mut f.card;
            match rule {
                "area" => card.needs_area = true,
                "locked" => card.manual_locked = true,
                "native" if !card.playable() => return Err(1),
                "native" => (),
                _ => {
                    let target = match rule {
                        "free_target" => Target::None,
                        "minion" => Target::SpellMinion,
                        "ally" => Target::FriendlySpellMinion,
                        "enemy" | "transfer" => Target::EnemySpellMinion,
                        "wisp" => Target::Wisp,
                        "character" => Target::SpellCharacter,
                        "friendly_character" => Target::FriendlySpellCharacter,
                        "enemy_character" => Target::EnemySpellCharacter,
                        "location" => Target::SpellLocation,
                        _ => return Err(1),
                    };
                    if !card.playable() {
                        card.target = target;
                    }
                }
            }
        }
        Ok(())
    }
}

struct PlayTargets {
    mins: Vec<i32>,
    enemy_immune: bool,
    heroes: Vec<i32>,
    chars: Vec<i32>,
    targets: Vec<i32>,
    beasts: Vec<i32>,
    opp: Vec<i32>,
}
impl Piece {
    pub(super) fn selected_both(&self, arg: i32, pos: usize) -> bool {
        arg < -1
            && self
                .combined_branch()
                .is_some_and(|label| arg == branch(label, pos as i32))
    }
    pub(super) fn combined_branch(&self) -> Option<Name> {
        match self.name() {
            "BT_136t" | "EDR_813" | "TTN_940" | "SCH_607" | "ONY_018" => Some("both"),
            "ICC_832p" => Some("ICC_832p:combined"),
            "AV_205p" => Some("AV_205p:combined"),
            "CORE_REV_311" => Some("CORE_REV_311:combined"),
            "REV_311" => Some("REV_311_combined"),
            "EX1_154" | "EX1_164" | "EX1_178" | "EX1_573" => Some("both"),
            "ICC_047" => Some("ICC_047:combined"),
            "ETC_387" => Some("ETC_387:combined"),
            "AT_042" => Some("AT_042:combined"),
            "DED_001" => Some("DED_001:combined"),
            "EX1_165" => Some("EX1_165:combined"),
            "ICC_051" => Some("ICC_051:combined"),
            "UNG_101" => Some("UNG_101:combined"),
            "TRL_343" => Some("TRL_343:combined"),
            "OG_202" => Some("OG_202:combined"),
            "WON_302" => Some("WON_302:combined"),
            "BOT_422" => Some("BOT_422:combined"),
            "TTN_926" => Some("TTN_926:combined"),
            "GVG_032" => Some("GVG_032:combined"),
            "JAM_026" => Some("JAM_026:combined"),
            "JAM_027" => Some("JAM_027:combined"),
            "NEW1_008" => Some("NEW1_008:combined"),
            "EX1_166" => Some("EX1_166:combined"),
            "DEEP_027" => Some("DEEP_027:combined"),
            "WON_014" => Some("WON_014:combined"),
            "YOG_529" => Some("YOG_529:combined"),
            "RLK_654" => Some("RLK_654:combined"),
            "SCH_612" => Some("SCH_612:combined"),
            "DRG_311" => Some("DRG_311:combined"),
            "TRL_254" => Some("TRL_254:combined"),
            "EX1_155" => Some("EX1_155:combined"),
            "DAL_350" => Some("DAL_350:combined"),
            "ULD_135" => Some("ULD_135:combined"),
            "NEW1_007" => Some("NEW1_007:combined"),
            "GDB_851" => Some("GDB_851:combined"),
            "TSC_650" => Some("TSC_650:combined"),
            "ETC_373" => Some("ETC_373:combined"),
            "OG_195" => Some("OG_195:combined"),
            "GVG_030" => Some("GVG_030:combined"),
            "AV_295" => Some("AV_295:combined"),
            "DMF_061" => Some("DMF_061:combined"),
            "CFM_308" => Some("CFM_308:combined"),
            "TOY_801" => Some("TOY_801:combined"),
            "TOY_801t" => Some("TOY_801t:combined"),
            "OG_047" => Some("OG_047:combined"),
            "GVG_041" => Some("GVG_041:combined"),
            "SW_422" => Some("SW_422:combined"),
            "BRM_010" => Some("BRM_010:combined"),
            "GIL_188" => Some("GIL_188:combined"),
            "MAW_025" => Some("MAW_025:combined"),
            "ULD_292" => Some("ULD_292:combined"),
            "TTN_955" => Some("TTN_955:combined"),
            "ICC_832" => Some("ICC_832:combined"),
            "CFM_602" => Some("CFM_602:combined"),
            "TIME_211" => Some("TIME_211:combined"),
            "CORE_AT_037" | "CORE_EX1_160" | "CORE_EX1_154" | "CORE_OG_047" | "CORE_TSC_650"
            | "CORE_ONY_018" | "EDR_257" => Some("both"),
            "EDR_490" => Some("EDR_490:combined"),
            "EDR_263" => Some("EDR_263:combined"),
            "EDR_570" => Some("EDR_570:combined"),
            "EDR_872" => Some("EDR_872:combined"),
            "Core_LOE_115" => Some("Core_LOE_115:combined"),
            "LOE_115" => Some("LOE_115:combined"),
            "ETC_375" => Some("ETC_375:combined"),
            "WW_821" => Some("WW_821:combined"),
            "YOD_001" => Some("YOD_001:combined"),
            "YOD_001ts" => Some("YOD_001ts:combined"),
            "EX1_160" => Some("EX1_160:combined"),
            "AT_037" => Some("AT_037:combined"),
            "JAIL_201" => Some("JAIL_201:combined"),
            "EDR_820" => Some("EDR_820:combined"),
            "END_010" => Some("END_010:combined"),
            "EDR_843" => Some("EDR_843t1"),
            "EDR_233" => Some("EDR_233:combined"),
            "EDR_463" => Some("EDR_463:combined"),
            "EDR_525" => Some("EDR_525:combined"),
            "GDB_854" if self.extra().uluu.is_some() => Some("GDB_854:combined"),
            _ => None,
        }
    }
}
impl Duel {
    pub(super) fn combined_option(&self, i: Seat, e: &Piece) -> Option<Name> {
        let label = e.combined_branch()?;
        // Choose One locks at admission. A dying provider lasts through the
        // current death window and never changes the physical card itself.
        (e.both_choices
            || self.p[i].extra().next_both
            || self.p[i].board.iter().any(|&x| {
                let src = &self.e[x];
                src.f.card.aura == Aura::ChooseBoth && !src.silent && src.dormant == 0
            }))
        .then_some(label)
    }
    // All current sources set the count to two. Multiple matches never multiply.
    pub(super) fn repeats(&self, i: Seat, family: Aura) -> bool {
        (family == Aura::RepeatBattlecry && self.p[i].extra().double_battlecries)
            || self.p[i].board.iter().any(|&x| {
                let e = &self.e[x];
                e.provides(Aura::RepeatEffects)
                    || e.provides(family)
                    || (family == Aura::RepeatMinionDeath && e.provides(Aura::RepeatAllDeath))
            })
    }
    pub(super) fn aura_active(&self, i: Seat, aura: Aura) -> bool {
        self.p[i].board.iter().any(|&x| self.e[x].provides(aura))
    }
    // Dormant minions still occupy the edge. Locations do not.
    pub(super) fn protected_attacker(&self, i: Seat, id: Id) -> bool {
        let e = &self.e[id];
        (!e.silent
            && (e.immune_attack_turn == self.turn
                || matches!(
                    e.name(),
                    "TID_080" | "TSC_007" | "TSC_218" | "TID_712t" | "TID_712t2" | "GDB_230"
                )))
            || self.p[i].board.iter().enumerate().any(|(k, &x)| {
                x != id
                    && (self.e[x].provides(Aura::ProtectOtherAttackers)
                        || (self.e[x].provides(Aura::GuardAdjacent)
                            && self.neighbors(i, k).contains(&id)))
            })
            || (self.p[i].hero == id
                && self.p[i].weapon != 0
                && (self.e[self.p[i].weapon].immune_weapon
                    || matches!(self.e[self.p[i].weapon].name(), "ONY_005tb1" | "VAC_464t14")))
            || (e.f.kind == "minion"
                && self.aura_active(i, Aura::BoardEdges)
                && self.p[i]
                    .board
                    .iter()
                    .rev()
                    .find(|&&x| self.e[x].f.kind == "minion")
                    == Some(&id))
    }
    // An aura contributes to the visible and selectable keywords without
    // becoming a removable enchantment on its recipients.
    pub(super) fn board_flags(&self, i: Seat, id: Id) -> i32 {
        let mut flags = self.unconditional_flags(i, id);
        let e = &self.e[id];
        if e.name() == "GIL_685" && !e.silent && e.dormant == 0 && self.attack(i, id) >= 3 {
            flags |= TAUNT | DRAIN;
        }
        flags
    }
    fn unconditional_flags(&self, i: Seat, id: Id) -> i32 {
        let e = &self.e[id];
        if e.dormant > 0 {
            return 0;
        }
        let mut flags = e.flags;
        if e.name() == "VAC_447" && !e.silent && e.starting_owner != Some(i) {
            flags |= CHARGE;
        }
        if matches!(e.name(), "BT_197t" | "LOOT_193") && self.active != i && !e.silent {
            flags |= ELUSIVE;
        }
        if e.extra().poison_turn == Some(self.turn) && !e.silent {
            flags |= POISON;
        }
        if e.extra().drain_turn == Some(self.turn)
            || (self.p[i].extra().elemental_drain && e.f.kind == "minion" && e.tribe("elemental"))
        {
            flags |= DRAIN;
        }
        if e.f.kind != "minion" {
            if e.f.kind == "spell" && self.aura_active(i, Aura::SpellPoison) {
                flags |= POISON;
            }
            if e.f.kind == "spell"
                && (self.p[i].extra().spell_drain_turn == Some(self.turn)
                    || self.aura_active(i, Aura::SpellDrain)
                    || (e.f.school == "fel" && self.aura_active(i, Aura::FelDiscountDrain)))
            {
                flags |= DRAIN;
            }
            if id == self.p[i].hero
                && i == self.active
                && (self.p[i].extra().wind_turn == Some(self.turn)
                    || self.aura_active(i, Aura::HeroWindAttack))
            {
                flags |= WIND;
            }
            if id == self.p[i].hero && self.aura_active(i, Aura::HeroLifesteal) {
                flags |= DRAIN;
            }
            return flags;
        }
        if self.has_fan && self.fan_count(id, "ETC_108") > 0 {
            flags |= STEALTH;
        }
        if e.name() == "WC_015"
            && !e.silent
            && !self.p[i].board.iter().any(|&x| {
                x != id
                    && self.e[x].f.kind == "minion"
                    && self.e[x].hp > 0
                    && self.e[x].dormant == 0
            })
        {
            flags |= POISON;
        }
        if e.name() == "REV_930" && e.hp < e.max && !e.silent {
            flags |= CHARGE;
        }
        if e.extra().wind_turn == Some(self.turn)
            || (e.name() == "EX1_412" && !e.silent && e.hp < e.max)
        {
            flags |= WIND;
        }
        if self.p[i].extra().mech_rush && e.tribe("mech") {
            flags |= RUSH;
        }
        if self.p[i].dragon_rush && e.tribe("dragon") {
            flags |= RUSH;
        }
        if e.name() == "CS2_146" && !e.silent && self.p[i].weapon != 0 {
            flags |= CHARGE;
        }
        if self.p[1 - i].board.iter().any(|&x| {
            let p = &self.e[x];
            p.f.card.enemy_taunt && !p.silent && p.hp > 0 && p.dormant == 0
        }) {
            flags |= TAUNT;
        }
        for &x in &self.p[i].board {
            let src = &self.e[x];
            if !src.silent
                && src.hp > 0
                && src.dormant == 0
                && (src.name() == "SCH_146"
                    || (src.name() == "GVG_122"
                        && self.p[i]
                            .board
                            .iter()
                            .position(|&y| y == x)
                            .is_some_and(|k| self.neighbors(i, k).contains(&id))))
            {
                flags |= ELUSIVE;
            }
            if src.provides(Aura::AdjacentWind)
                && self.p[i]
                    .board
                    .iter()
                    .position(|&y| y == x)
                    .is_some_and(|k| self.neighbors(i, k).contains(&id))
            {
                flags |= WIND;
            }
            if id != x && src.name() == "TTN_862" && !src.silent && src.hp > 0 && src.dormant == 0 {
                if let Some(first) = self.p[i].board.iter().find(|&&v| v == id || v == x) {
                    flags |= if *first == id { RUSH } else { DRAIN };
                }
            }
            if id != x
                && (src.provides(Aura::OtherRush)
                    || (src.name() == "SC_412t" && !src.silent && src.hp > 0 && src.dormant == 0))
            {
                flags |= RUSH;
            }
            if src.provides(Aura::BeastRush) && e.tribe("beast") {
                flags |= RUSH;
            }
            if (src.provides(Aura::BeastCharge) && e.tribe("beast"))
                || (src.provides(Aura::PirateCharge) && e.tribe("pirate"))
            {
                flags |= CHARGE;
            }
            if src.provides(Aura::RecruitTraining) && e.recruit_body() {
                flags |= TAUNT;
            }
            if e.name() != "REV_014" && src.provides(Aura::HideOthers) {
                flags |= STEALTH;
            }
            if src.provides(Aura::Poisonous) {
                flags |= POISON;
            }
            if src.provides(Aura::BoardEdges)
                && self.p[i]
                    .board
                    .iter()
                    .find(|&&x| self.e[x].f.kind == "minion")
                    == Some(&id)
            {
                flags |= RUSH;
            }
        }
        if self.p[i].rush_has_charge && flags & RUSH != 0 {
            flags |= CHARGE;
        }
        flags
    }
    pub(super) fn random_targets(&self) -> bool {
        self.p.iter().flat_map(|p| &p.board).any(|&x| {
            let e = &self.e[x];
            e.f.card.random_targets && !e.silent && e.hp > 0 && e.dormant == 0
        })
    }
    pub(super) fn random_target(&mut self, mut candidates: Vec<Id>) -> Checked<Id> {
        candidates.sort_unstable();
        candidates.dedup();
        if candidates.is_empty() {
            return Err(5);
        }
        Ok(candidates[self.rng.below(candidates.len())])
    }
    // Preserve the submitted branch and position. Reuse the same restrictions
    // as the original action, and weight each physical target exactly once.
    pub(super) fn manual_target(&mut self, i: Seat, action: Action) -> Checked<Id> {
        let [op, s, t, arg] = action;
        if t == 0 || !self.random_targets() {
            return Ok(self.at(t));
        }
        let candidates = self
            .legal(i)
            .into_iter()
            .filter(|a| a[0] == op && a[1] == s && a[2] != 0 && a[3] == arg)
            .map(|a| self.at(a[2]))
            .collect();
        self.random_target(candidates)
    }
    pub(super) fn weapon_attack(&self, i: Seat) -> i64 {
        let p = &self.p[i];
        if p.weapon == 0 {
            return 0;
        }
        let w = &self.e[p.weapon];
        if w.name() == "END_012" && w.entered == self.turn {
            return i64::from(i32::MAX);
        }
        if w.name() == "CORE_LOOT_044" {
            return i64::from(p.armor);
        }
        let bonuses = p
            .board
            .iter()
            .filter(|&&x| {
                let e = &self.e[x];
                !e.silent
                    && e.dormant == 0
                    && e.hp > 0
                    && match e.name() {
                        "SCH_519" => true,
                        "CS2_221" => e.hp < e.max,
                        "TSC_937" => w.name() == "TSC_937t2",
                        _ => false,
                    }
            })
            .count();
        w.atk + 2 * bonuses as i64
    }
    pub(super) fn attack(&self, i: Seat, id: Id) -> i64 {
        let p = &self.p[i];
        let e = &self.e[id];
        let mut a =
            e.atk + i64::from(e.extra().until_start_attack.iter().sum::<i32>()) + e.turn_bonus
                - i64::from(e.penalty);
        if e.dormant > 0 || e.f.kind == "location" {
            return e.atk;
        }
        if e.name() == "EX1_335" && !e.silent {
            return e.hp.max(0);
        }
        if p.extra().zerg_attack > 0 && e.zerg() {
            a += i64::from(p.extra().zerg_attack);
        }
        if e.extra().amulet == Some((self.turn, true)) {
            return 1;
        }
        if self.has_fan {
            a += 4 * self.fan_count(id, "ETC_107");
        }
        if !e.silent {
            match e.name() {
                "TTN_713" if i == self.active => a += 4,
                "DRG_088" => {
                    a += 3 * p
                        .board
                        .iter()
                        .filter(|&&x| {
                            x != id
                                && self.e[x].name() == "DRG_088"
                                && self.e[x].dormant == 0
                                && self.e[x].hp > 0
                        })
                        .count() as i64
                }
                _ => {}
            }
            if e.name() == "DRG_058" {
                a += 2 * p
                    .hand
                    .iter()
                    .filter(|&&x| self.e[x].f.kind == "minion" && self.e[x].tribe("dragon"))
                    .count() as i64;
            }
            if matches!(e.name(), "GVG_046" | "WON_162") {
                a += p
                    .board
                    .iter()
                    .filter(|&&x| {
                        x != id
                            && self.e[x].f.kind == "minion"
                            && self.e[x].dormant == 0
                            && self.e[x].tribe("beast")
                    })
                    .count() as i64;
            }
            if e.name() == "DAL_551"
                && !p
                    .board
                    .iter()
                    .any(|&x| x != id && self.e[x].f.kind == "minion" && self.e[x].dormant == 0)
            {
                a += 2;
            }
            a += i64::from(match e.f.card.attack_bonus {
                cards::AttackBonus::WithLocation
                    if p.board.iter().any(|&x| self.e[x].f.kind == "location") =>
                {
                    3
                }
                cards::AttackBonus::EnemySixCards if self.p[1 - i].hand.len() >= 6 => 4,
                cards::AttackBonus::DrawsThisTurn => p.successful_draws as i32,
                cards::AttackBonus::OtherMurlocs => self
                    .p
                    .iter()
                    .flat_map(|s| &s.board)
                    .filter(|&&x| x != id && self.e[x].dormant == 0 && self.e[x].tribe("murloc"))
                    .count() as i32,
                cards::AttackBonus::FriendlyImps => {
                    let imps = &book().subtypes["IMP"];
                    p.board
                        .iter()
                        .filter(|&&x| self.e[x].dormant == 0 && imps.contains(self.e[x].name()))
                        .count() as i32
                }
                cards::AttackBonus::Damaged(n) if e.hp < e.max => n,
                cards::AttackBonus::Uninjured(n) if e.hp == e.max => n,
                cards::AttackBonus::Armed(n) if p.weapon != 0 => n,
                cards::AttackBonus::LargeDeck(n) if p.deck.len() >= 25 => n,
                cards::AttackBonus::Overloaded if p.owed > 0 || p.locked > 0 => 1,
                cards::AttackBonus::FriendlyMech
                    if p.board
                        .iter()
                        .any(|&x| self.e[x].tribe("mech") && self.e[x].dormant == 0) =>
                {
                    2
                }
                cards::AttackBonus::HeroAttack => self.attack(i, p.hero) as i32,
                cards::AttackBonus::EnemyTurn(n) if self.active != i => n,
                _ => 0,
            });
        }
        if id == p.hero {
            if self.active == i {
                a += p
                    .board
                    .iter()
                    .map(|&x| {
                        if self.e[x].provides(Aura::HeroWindAttack)
                            || self.e[x].provides(Aura::TeamSpirit)
                        {
                            2
                        } else {
                            i64::from(self.e[x].provides(Aura::HeroAttack))
                        }
                    })
                    .sum::<i64>();
            }
            if p.weapon != 0 && self.active == i {
                a += self.weapon_attack(i)
            }
        } else if let Some(pos) = p.board.iter().position(|&j| j == id) {
            for (k, &j) in p.board.iter().enumerate() {
                let src = &self.e[j];
                if src.silent || src.dormant > 0 {
                    continue;
                }
                if src.hp > 0
                    && ((src.name() == "ETC_337" && e.has(SHIELD))
                        || (src.name() == "GIL_119" && j != id && e.tribe("elemental")))
                {
                    a += 2;
                }
                if src.provides(Aura::TauntAttack) && self.unconditional_flags(i, id) & TAUNT != 0 {
                    a += 2;
                }
                if k.abs_diff(pos) == 1 {
                    // Simultaneous deaths still use the neighbors in this board snapshot.
                    a += i64::from(src.aura)
                        + i64::from(src.f.card.aura == Aura::AdjacentAttack)
                        + 2 * i64::from(src.provides(Aura::Flametongue))
                }
                if src.provides(Aura::RecruitTraining) && e.recruit_body() {
                    a += 2;
                }
                if src.name() == "TSC_937" && matches!(e.name(), "TSC_937t" | "TSC_937t3") {
                    a += 2;
                }
                if id != j && e.f.kind == "minion" {
                    a += i64::from(src.f.card.friendly_attack);
                    if (p.locked > 0 || p.owed > 0) && src.provides(Aura::OverloadedAttack) {
                        a += 2;
                    }
                    if let Aura::TribalAttack(tribe) = src.f.card.aura {
                        a += i64::from(e.tribe(tribe));
                    }
                }
                if id != j && src.f.card.murloc_aura && e.tribe("murloc") {
                    a += 2
                }
            }
        }
        let mut total = a + e.aura_attack;
        if e.name() == "GIL_685"
            && !e.silent
            && total >= 3
            && self.unconditional_flags(i, id) & TAUNT == 0
        {
            total += 2 * p
                .board
                .iter()
                .filter(|&&x| self.e[x].provides(Aura::TauntAttack))
                .count() as i64;
        }
        total.max(0)
    }

    pub(super) fn murloc_payment(&self, i: Seat, id: Id, cost: i32) -> bool {
        let e = &self.e[id];
        self.p[i].murloc_health && e.f.kind == "minion" && cost <= 3 && e.tribe("murloc")
    }
    pub(super) fn health_payment(&self, i: Seat, id: Id, cost: i32) -> bool {
        let e = &self.e[id];
        e.health_cost_turn == self.turn
            || (e.f.kind == "spell" && self.p[i].extra().bloodbloom == Some(self.turn))
            || e.pay_health
            || e.name() == "TIME_612"
            || e.name() == "JAM_028"
            || self.p[i].extra().health_turn == Some(self.p[i].turns_started)
            || self.murloc_payment(i, id, cost)
            || (matches!(e.name(), "ETC_523" | "CORE_ETC_523")
                && self.p[i].hero_healed_turn == self.turn)
            || (e.f.kind == "minion"
                && self.p[i].extra().murloc_turn == Some(self.turn)
                && e.tribe("murloc"))
            || (e.f.kind == "minion"
                && self.p[i].extra().crusader_turn == Some(self.turn)
                && book().paladin.contains(e.name()))
    }
    pub(super) fn resource(&self, i: Seat, id: Id, cost: i32) -> Resource {
        let p = &self.p[i];
        let e = &self.e[id];
        let (turn, left) = p.extra().armor_minions;
        if p.pay_with_enemy_health {
            Resource::EnemyHealth
        } else if self.health_payment(i, id, cost) {
            Resource::Health
        } else if e.name() == "TLC_436" || p.extra().corpse_turn == Some(self.turn) {
            Resource::Corpses
        } else if e.name() == "BE_042" || (e.f.kind == "minion" && turn == self.turn && left > 0) {
            Resource::Armor
        } else {
            Resource::Mana
        }
    }
    fn can_pay(&self, i: Seat, id: Id) -> bool {
        let p = &self.p[i];
        let cost = self.cost(i, id);
        match self.resource(i, id, cost) {
            Resource::EnemyHealth => cost <= 10,
            Resource::Health => {
                self.replace_loss(i) || self.e[p.hero].hp + i64::from(p.armor) > i64::from(cost)
            }
            Resource::Corpses => p.corpses >= cost,
            Resource::Armor => p.armor >= cost,
            Resource::Mana => p.mana >= cost,
        }
    }
    pub(super) fn spell_filter(&self, i: Seat, target: Target, id: Id) -> bool {
        let e = &self.e[id];
        match target {
            Target::SpellMinion => true,
            Target::FriendlySpellMinion => self.side(id) == i,
            Target::FriendlyMech => self.side(id) == i && e.tribe("mech"),
            Target::FriendlyProtoss => self.side(id) == i && protoss::member(e.name()),
            Target::Wisp => self.side(id) == i && e.is_wisp(),
            Target::EnemySpellMinion => self.side(id) != i,
            Target::LargeSpellMinion => self.attack(self.side(id), id) >= 5,
            Target::SmallSpellMinion => self.attack(self.side(id), id) <= 3,
            Target::SmallEnemySpell(limit) => self.side(id) != i && self.attack(1 - i, id) <= limit,
            Target::DamagedMinion => e.hp < e.max,
            Target::FrozenMinion => e.freeze,
            Target::UndamagedMinion => e.hp == e.max,
            Target::DamagedEnemy => self.side(id) != i && e.hp < e.max,
            Target::LegendaryMinion => e.f.legend,
            Target::NonLegendaryMinion { friendly } => {
                !e.f.legend && (!friendly || self.side(id) == i)
            }
            Target::FriendlyTribe(tribe) => self.side(id) == i && e.tribe(tribe),
            _ => false,
        }
    }
    pub(super) fn board_immune(&self, i: Seat, id: Id) -> bool {
        if id == self.p[i].hero {
            return self.e[id].immune_until_start
                || self.e[id].immune_turn == self.turn
                || self.aura_active(i, Aura::HeroImmune)
                || self.aura_active(i, Aura::DemonStats)
                || (self.active == i && self.aura_active(i, Aura::HeroImmuneOwnTurn));
        }
        let e = &self.e[id];
        e.immune_turn == self.turn
            || (e.entered == self.turn
                && self.aura_active(i, Aura::RushImmunity)
                && self.board_flags(i, id) & RUSH != 0)
            || e.extra()
                .immune_until_owner
                .is_some_and(|(owner, deadline)| self.p[owner].turns_started < deadline)
            || (!e.silent
                && match e.name() {
                    "TSC_026" => self.controlled(i, "TSC_026t"),
                    "CORE_MAW_034" | "MAW_034" => e.jailer_immune,
                    "ONY_004" => self.p[i].board.iter().any(|&x| {
                        self.e[x].hp > 0
                            && self.e[x].dormant == 0
                            && frontier::whelp(self.e[x].name())
                    }),
                    "CATA_613" => !self.p[i]
                        .board
                        .iter()
                        .any(|&x| x != id && self.e[x].f.kind == "minion"),
                    _ => false,
                })
    }
    pub(super) fn targets(&self, i: Seat, spells: bool) -> Vec<i32> {
        let mut result = vec![];
        for j in 0..2 {
            for (k, &id) in self.p[j].board.iter().enumerate() {
                let e = &self.e[id];
                if e.f.kind == "minion"
                    && e.dormant == 0
                    && !(i != j
                        && (self.board_flags(j, id) & STEALTH != 0 || self.board_immune(j, id)))
                    && !(spells && self.board_flags(j, id) & ELUSIVE != 0)
                {
                    result.push(slot(j, k))
                }
            }
        }
        result
    }
    pub(super) fn prep(&self, i: Seat, id: Id) -> i32 {
        let c = self.cost(i, id);
        if c == 0 || self.e[id].prepared > 0 {
            return 0;
        }
        self.p[i].mana.min((c - 1).max(1))
    }
    pub(super) fn temporary_spells(&self, i: Seat) -> Checked<Vec<Name>> {
        // One private slot reused for the whole ordered pool. No entry triggers,
        // payment, RNG, or capacity check until the selected card actually arrives.
        let mut preview = self.clone();
        let slot = preview.p[i].hand.len() as i32 + 1;
        let id = preview.e.len();
        preview.p[i].hand.push(id);
        let set = self.play_targets(i);
        let mut plays = Vec::new();
        let mut admitted = Vec::new();
        for &name in &book().pools["any_spell"] {
            let mut card = Piece::new(book().face(name)?);
            card.temporary = true;
            // Python tests a newly materialized face before hand synchronization.
            // March only adopts the remaining-mana number upon actual receipt.
            if name == "BE_142" {
                card.fixed = Some(card.f.cost);
            }
            preview.e.push(card);
            plays.clear();
            preview.play_actions(i, slot, id, &set, &mut plays);
            if !plays.is_empty() {
                admitted.push(name);
            }
            preview.e.pop();
        }
        Ok(admitted)
    }
    fn play_targets(&self, i: Seat) -> PlayTargets {
        // Spell targets are the same ordered slots minus elusive minions.
        let targets = self.targets(i, false);
        let mins: Vec<_> = targets
            .iter()
            .copied()
            .filter(|&t| self.board_flags(owner(t), self.at(t)) & ELUSIVE == 0)
            .collect();
        let enemy_immune =
            self.board_immune(1 - i, self.p[1 - i].hero) || self.e[self.p[1 - i].hero].has(STEALTH);
        let heroes: Vec<_> = [1, 2]
            .into_iter()
            .filter(|&t| owner(t) == i || !enemy_immune)
            .collect();
        let chars = heroes
            .iter()
            .copied()
            .filter(|&t| {
                !self.aura_active(owner(t), Aura::HeroElusive)
                    && !self.p[owner(t)].extra().elusive_until_start
            })
            .chain(mins.iter().copied())
            .collect();
        let beasts: Vec<_> = targets
            .iter()
            .copied()
            .filter(|&t| owner(t) == i && self.e[self.at(t)].tribe("beast"))
            .collect();
        let opp: Vec<_> = targets.iter().copied().filter(|&t| owner(t) != i).collect();
        PlayTargets {
            mins,
            enemy_immune,
            heroes,
            chars,
            targets,
            beasts,
            opp,
        }
    }
    // The same per-card admission is used for normal play and hypothetical receipt.
    pub(super) fn curse_candidates(&self, i: Seat, mana: i32) -> Vec<Id> {
        let mut next = self.clone();
        next.active = i;
        next.turn += 1;
        next.p[i].turns_started += 1;
        next.p[i].mana = mana;
        let targets = next.play_targets(i);
        let mut actions = vec![];
        self.p[i]
            .hand
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(k, x)| {
                actions.clear();
                next.play_actions(i, k as i32 + 1, x, &targets, &mut actions);
                (!actions.is_empty()).then_some(x)
            })
            .collect()
    }
    fn play_actions(&self, i: Seat, s: i32, id: Id, set: &PlayTargets, a: &mut Vec<Action>) {
        let p = &self.p[i];
        let e = &self.e[id];

        let board = matches!(e.f.kind, "minion" | "location");
        if (e.f.kind == "spell"
            && matches!(e.f.card.play, Effect::HistoricalRattles(_))
            && !p
                .deaths
                .iter()
                .any(|f| f.kind == "minion" && f.printed_death))
            || matches!(e.f.card.play,Effect::Secret(s) if !self.can_set(i,s))
            || (e.name() == "BE_258" && self.minions(1 - i).is_empty())
            || (e.name() == "EX1_407" && self.all().len() < 2)
            || (matches!(e.name(), "EX1_334" | "CS1_113") && p.board.len() >= 7)
            || e.f.card.manual_locked
            || (e.f.quest && !self.quest_allowed(i, e.f))
            || ((e.f.card.needs_area || matches!(e.f.card.play, Effect::Countdown(_)))
                && p.area_full())
            || (matches!(
                e.name(),
                "CS2_233"
                    | "CORE_CS2_074"
                    | "CS2_074"
                    | "BAR_318"
                    | "BAR_321"
                    | "ICC_221"
                    | "UNG_823"
            ) && p.weapon == 0)
            || (matches!(e.name(), "EX1_251" | "CS2_114" | "DS1_183" | "EX1_617")
                && self.minions(1 - i).is_empty())
            || (matches!(
                e.name(),
                "CATA_496" | "CFM_603" | "VAC_959t01" | "VAC_959t01t"
            ) && p.board.len() >= 7)
            || (matches!(e.name(), "GVG_001" | "ICC_836") && self.minions(1 - i).is_empty())
            || e.locked_until[0] > self.p[0].turns_started
            || e.locked_until[1] > self.p[1].turns_started
            || e.needs_other_play
            || (p.extra().edge_turn == Some(p.turns_started)
                && s > 1
                && (s as usize) < p.hand.len())
            || e.prepared == self.turn
            || !self.can_pay(i, id)
            || p.allowed_kind.is_some_and(|kind| kind != e.f.kind)
        {
            return;
        }
        if e.f.card.disguised {
            for (side, offset) in [(i, 0), (1 - i, 8)] {
                if self.p[side].board.len() < 7 {
                    for k in 0..=self.p[side].board.len() {
                        a.push([2, s, 0, offset + k as i32]);
                    }
                }
            }
            return;
        }
        let positions = if board {
            0..=p.board.len() as i32
        } else {
            -1..=-1
        };
        self.body_actions(i, s, id, set, positions, a)
    }
    fn body_actions(
        &self,
        i: Seat,
        s: i32,
        id: Id,
        set: &PlayTargets,
        positions: std::ops::RangeInclusive<i32>,
        a: &mut Vec<Action>,
    ) {
        let p = &self.p[i];
        let e = &self.e[id];
        let full = p.board.len() >= 7;
        let PlayTargets {
            mins,
            enemy_immune,
            heroes,
            chars,
            targets,
            beasts,
            opp,
        } = set;
        let blocked = |t| {
            if e.f.kind == "spell"
                && matches!(t, 1 | 2)
                && (p.extra().spells_no_heroes == Some(self.turn)
                    || self.p[owner(t)].extra().elusive_until_start)
            {
                return true;
            }
            e.f.kind == "spell"
                && e.f.school == "fire"
                && (10..=26).contains(&t)
                && owner(t) != i
                && self.fire_immune(self.at(t))
        };
        let mut play = |t, arg| {
            if !blocked(t) && !(e.f.card.target == Target::TwoEnemies && blocked(arg)) {
                a.push([2, s, t, arg]);
            }
        };
        let combined = self.combined_option(i, e);
        let other_dragon = || {
            p.hand
                .iter()
                .any(|&x| x != id && self.e[x].f.kind == "minion" && self.e[x].tribe("dragon"))
        };
        let lesson = e.lesson_target();
        for pos in positions {
            if s != 0 && full && pos >= 0 && self.magnetic_host(i, id, pos as usize).is_none() {
                continue;
            }
            if e.name() == "GDB_854" {
                if let Some(pair) = e.extra().uluu {
                    for (k, part) in pair.into_iter().enumerate() {
                        if combined.is_some()
                            && k != usize::from(uluu::aim(pair[1]) != Target::None)
                        {
                            continue;
                        }
                        let arg = branch(combined.unwrap_or(uluu::label(part)), pos.max(0));
                        let mut found = false;
                        let rule = uluu::aim(part);
                        if rule != Target::None {
                            for &t in heroes.iter().chain(targets) {
                                if t < 10 && rule != Target::Character {
                                    continue;
                                }
                                let x = self.at(t);
                                if match rule {
                                    Target::EnemyIfAny => owner(t) != i,
                                    Target::DamagedMinion => self.e[x].hp < self.e[x].max,
                                    Target::SmallOrSummon => self.attack(owner(t), x) <= 3,
                                    _ => true,
                                } {
                                    found = true;
                                    play(t, arg);
                                }
                            }
                        }
                        if !found {
                            play(0, arg);
                        }
                    }
                } else {
                    play(0, pos);
                }
                continue;
            }
            if let Some(rule) = lesson {
                let mut found = false;
                let mut emit = |t| {
                    found = true;
                    play(t, pos);
                };
                match rule {
                    Target::None => {}
                    Target::SpellLocation => {
                        for j in 0..2 {
                            for (k, &x) in self.p[j].board.iter().enumerate() {
                                if self.e[x].f.kind == "location" && self.e[x].dur > 0 {
                                    emit(slot(j, k));
                                }
                            }
                        }
                    }
                    Target::SpellCharacter
                    | Target::FriendlySpellCharacter
                    | Target::EnemySpellCharacter
                    | Target::TwoEnemies => {
                        for &t in targets.iter().chain(heroes) {
                            if rule == Target::SpellCharacter
                                || (owner(t) == i) == (rule == Target::FriendlySpellCharacter)
                            {
                                emit(t);
                            }
                        }
                    }
                    Target::TwoMinions if targets.len() < 2 => {}
                    _ => {
                        for &t in targets {
                            let x = self.at(t);
                            if match rule {
                                Target::TwoMinions => true,
                                Target::SmallOrSummon => self.attack(owner(t), x) <= 3,
                                _ => self.spell_filter(i, rule, x),
                            } {
                                emit(t);
                            }
                        }
                    }
                }
                if !found {
                    play(0, pos);
                }
                continue;
            }
            let target = match e.f.card.target {
                _ if e.extra().held_cry.is_some() => osk::target(e.extra().held_cry.unwrap()),
                _ if e.f.kind == "minion" && e.extra().carved.is_some() => {
                    carved::target(e.extra().carved.unwrap())
                }
                _ if e.name() == "BT_196" && e.extra().drawn_turn == Some(self.turn) => {
                    Target::None
                }
                _ if e.name() == "MAW_017" && p.deck.iter().any(|&x| self.e[x].f.neutral) => {
                    Target::None
                }
                _ if e.name() == "BT_711" && p.secrets.is_empty() => Target::None,
                _ if e.name() == "SCH_513" && p.hero_changed_turn != self.turn => Target::None,
                _ if e.name() == "VAC_957" && targets.len() < 2 => Target::None,
                _ if e.name() == "RLK_222" && p.max < 5 => Target::None,
                _ if e.name() == "ICC_852"
                    && p.deck.iter().any(|&x| self.e[x].local_cost() == 3) =>
                {
                    Target::None
                }
                _ if matches!(e.f.card.condition, Condition::SpellsHeld(n) if e.progress < n) => {
                    Target::None
                }
                _ if matches!(e.name(), "BRM_029" | "TRL_326") && !other_dragon() => Target::None,
                _ if e.name() == "BAR_916" && p.deck.len() > 10 => Target::None,
                _ if e.name() == "ETC_101"
                    && p.board.iter().any(|&x| {
                        x != id && self.e[x].f.kind == "minion" && self.e[x].dormant == 0
                    }) =>
                {
                    Target::None
                }
                _ if e.name() == "GIL_530"
                    && p.deck.iter().any(|&x| self.e[x].local_cost() % 2 != 0) =>
                {
                    Target::None
                }
                _ if e.name() == "WW_906"
                    && !p.hand.iter().any(|&x| x != id && self.cost(i, x) == 4) =>
                {
                    Target::None
                }
                _ if e.name() == "SCH_517"
                    && !p.deck.iter().any(|&x| self.e[x].name() == "SCH_307t") =>
                {
                    Target::None
                }
                _ if matches!(e.name(), "YOG_527" | "BAR_040")
                    && !p.board.iter().any(|&x| {
                        x != id
                            && self.e[x].dormant == 0
                            && self.e[x].tribe(if e.name() == "YOG_527" {
                                "mech"
                            } else {
                                "murloc"
                            })
                    }) =>
                {
                    Target::None
                }
                _ if e.name() == "GDB_456" && p.previous_elementals == 0 => Target::None,
                _ if e.name() == "WW_377" && e.hand_entry_turn == self.turn => Target::None,
                _ if e.name() == "CATA_557" && p.played_names.contains(&e.name()) => Target::None,
                Target::AfterFire if p.played_schools & casting::school_bit("fire") != 0 => {
                    Target::AnyMinionIfAvailable
                }
                Target::AfterFire => Target::None,
                Target::EnemyIfAny if e.name() == "DED_503" && p.hero_hit_turn != self.turn => {
                    Target::None
                }
                _ if matches!(e.name(), "RLK_123" | "RLK_529") && !p.undead_since_end => {
                    Target::None
                }
                _ if e.name() == "DAL_770" && p.max < 10 => Target::None,
                _ if e.name() == "ETC_209"
                    && p.mana == self.cost(i, id)
                    && self.resource(i, id, p.mana) == Resource::Mana =>
                {
                    Target::None
                }
                Target::DragonCharacter if other_dragon() => Target::Character,
                Target::ExcavatedEnemy if p.extra().digs >= 2 => Target::EnemyIfAny,
                Target::ExcavatedEnemy => Target::None,
                Target::LackeyCharacter => {
                    if p.board.iter().any(|&x| {
                        self.e[x].dormant == 0 && book().pools["lackey"].contains(&self.e[x].name())
                    }) {
                        Target::Character
                    } else {
                        Target::None
                    }
                }
                Target::DragonEnemy if other_dragon() => Target::EnemyIfAny,
                Target::DragonMinion if other_dragon() => Target::AnyMinionIfAvailable,
                Target::FinaleEnemy
                    if p.mana == self.cost(i, id)
                        && self.resource(i, id, p.mana) == Resource::Mana =>
                {
                    Target::EnemyIfAny
                }
                Target::FinaleEnemy => Target::None,
                Target::DragonSmallEnemy if !other_dragon() => Target::None,
                Target::AfterHeroAttack if p.hero_attack_turn == self.turn => Target::Character,
                Target::WhileOverloaded if p.owed > 0 || p.locked > 0 => Target::Character,
                Target::QuickdrawCharacter if e.hand_entry_turn == self.turn => Target::Character,
                Target::DragonCharacter
                | Target::DragonEnemy
                | Target::DragonMinion
                | Target::AfterHeroAttack
                | Target::WhileOverloaded
                | Target::QuickdrawCharacter => Target::None,
                Target::KindredEnemy if self.qualifies_kindred(i, id) => Target::EnemyIfAny,
                Target::KindredEnemy => Target::None,
                Target::EnemyAfterHealthChange if p.hero_changed_turn == self.turn => {
                    Target::EnemyIfAny
                }
                Target::EnemyAfterHealthChange => Target::None,
                Target::ComboFriendly if p.played > 0 => Target::FriendlyIfAny,
                Target::ComboFriendly => Target::None,
                Target::TwoSpellsCharacter if p.cast_history.len() >= p.casts_at_turn_start + 2 => {
                    Target::Character
                }
                Target::TwoSpellsCharacter => Target::None,
                Target::SecretCharacter if p.secrets.is_empty() => Target::None,
                Target::SecretCharacter => Target::Character,
                Target::OutcastMinion
                    if p.hand.first() == Some(&id) || p.hand.last() == Some(&id) =>
                {
                    Target::AnyMinionIfAvailable
                }
                Target::ComboEnemyMinion if p.played > 0 => Target::EnemyIfAny,
                Target::ComboEnemyMinion | Target::OutcastMinion => Target::None,
                Target::HeldCharacter if e.progress > 0 => Target::Character,
                Target::HeldCharacter => Target::None,
                Target::ElementalCharacter if p.previous_elementals > 0 => Target::Character,
                Target::ElementalCharacter => Target::None,
                Target::ElementalEnemy if p.previous_elementals > 0 => Target::EnemyIfAny,
                Target::ElementalEnemy => Target::None,
                Target::ComboMinion if p.played > 0 => Target::AnyMinionIfAvailable,
                Target::ComboMinion => Target::None,
                other => other,
            };
            if matches!(
                target,
                Target::ChooseSpellMinion
                    | Target::HitOrHeal
                    | Target::BuffOrSummon
                    | Target::HitOrWave
                    | Target::WaveOrSleep
                    | Target::SummonOrHeal
                    | Target::SummonOrDestroy
                    | Target::SummonOrBuff
                    | Target::DamageOrBuff
                    | Target::HealOrCharacter
            ) {
                for k in 0..2 {
                    if combined.is_some() {
                        let combined_branch = usize::from(!matches!(
                            target,
                            Target::BuffOrSummon | Target::HitOrWave
                        ));
                        if k != combined_branch {
                            continue;
                        }
                    } else if full
                        && ((k == 0
                            && matches!(target, Target::SummonOrBuff | Target::SummonOrHeal))
                            || (k == 1 && target == Target::BuffOrSummon))
                    {
                        continue;
                    }
                    let arg = match combined {
                        Some(label) => branch(label, pos),
                        None => target.option(e.name(), k, pos),
                    };
                    match target.choice_target(k) {
                        Target::None => play(0, arg),
                        Target::Character => {
                            for &t in targets.iter().chain(heroes.iter()) {
                                play(t, arg);
                            }
                        }
                        Target::SpellCharacter => {
                            for &t in chars {
                                play(t, arg);
                            }
                        }
                        rule => {
                            let mut found = false;
                            for &t in mins {
                                if self.spell_filter(i, rule, self.at(t)) {
                                    play(t, arg);
                                    found = true;
                                }
                            }
                            if !found
                                && combined.is_some()
                                && matches!(
                                    target,
                                    Target::BuffOrSummon | Target::HitOrWave | Target::WaveOrSleep
                                )
                            {
                                play(0, arg);
                            }
                        }
                    }
                }
                continue;
            }
            if matches!(target, Target::ChooseFriendly | Target::HitOrSilence) {
                for k in 0..2 {
                    if combined.is_some() && k == 0 {
                        continue;
                    }
                    let arg = combined.map_or_else(
                        || target.option(e.name(), k, pos),
                        |label| branch(label, pos),
                    );
                    let hit = target == Target::HitOrSilence;
                    let mut found = false;
                    for &t in targets.iter().chain(heroes.iter()) {
                        if (hit && (k == 0 || t >= 10)) || (!hit && t >= 10 && owner(t) == i) {
                            play(t, arg);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, arg);
                    }
                }
                continue;
            }
            if let Some(label) = combined {
                let arg = branch(label, pos);
                match target {
                    Target::ChooseMinion | Target::ChooseBeast => {
                        let list = if target == Target::ChooseBeast {
                            beasts
                        } else {
                            targets
                        };
                        if list.is_empty() {
                            play(0, arg)
                        } else {
                            for &t in list {
                                play(t, arg);
                            }
                        }
                    }
                    Target::CharacterOrSummon => {
                        for &t in chars {
                            play(t, arg);
                        }
                    }
                    Target::Swarm => {
                        for &t in mins {
                            play(t, arg)
                        }
                    }
                    Target::SmallOrSummon => {
                        let mut found = false;
                        for &t in mins {
                            if self.attack(owner(t), self.at(t)) <= 3 {
                                play(t, arg);
                                found = true;
                            }
                        }
                        if !found {
                            play(0, arg);
                        }
                    }
                    _ => play(0, arg),
                }
                continue;
            }

            match target {
                Target::LegendaryMinion if e.name() == "BRM_029" => {
                    let mut found = false;
                    for &t in targets {
                        if self.e[self.at(t)].f.legend {
                            play(t, pos);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, pos);
                    }
                }
                Target::ImbuedMinion if p.imbue < 2 => play(0, pos),
                Target::ImbuedMinion | Target::AnyMinionIfAvailable => {
                    if targets.is_empty() {
                        play(0, pos)
                    } else {
                        for &t in targets {
                            play(t, pos)
                        }
                    }
                }
                Target::QuestEnemy if !p.played_quest => play(0, pos),
                Target::DragonSmallEnemy
                | Target::SmallEnemy
                | Target::EnemyTypedIfAny
                | Target::EnemyIfAny
                | Target::QuestEnemy => {
                    let mut found = false;
                    for &t in opp {
                        if (target != Target::SmallEnemy || self.attack(1 - i, self.at(t)) <= 2)
                            && (target != Target::EnemyTypedIfAny || self.e[self.at(t)].typed())
                            && (target != Target::DragonSmallEnemy
                                || self.attack(1 - i, self.at(t)) <= 3)
                        {
                            play(t, pos);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, pos);
                    }
                }
                Target::FriendlyImp => {
                    let mut found = false;
                    for &t in targets {
                        if owner(t) == i
                            && book().subtypes["IMP"].contains(self.e[self.at(t)].name())
                        {
                            play(t, pos);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, pos);
                    }
                }
                Target::EnemyShip => {
                    let mut found = false;
                    for &t in targets {
                        let c = self.e[self.at(t)].name();
                        if owner(t) != i
                            && (book().subtypes["STARSHIP"].contains(c)
                                || book().subtypes["STARSHIP_PIECE"].contains(c))
                        {
                            play(t, pos);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, pos);
                    }
                }
                Target::FriendlyTribeIfAny(tribe) => {
                    let mut found = false;
                    for &t in targets {
                        if owner(t) == i && self.e[self.at(t)].tribe(tribe) {
                            play(t, pos);
                            found = true;
                        }
                    }
                    if !found {
                        play(0, pos);
                    }
                }
                Target::EnemySpellCharacter => {
                    for &t in chars {
                        if owner(t) != i {
                            play(t, pos);
                        }
                    }
                }
                Target::TwoMinions => {
                    for &a in mins {
                        for &b in mins {
                            if a != b {
                                play(a, b);
                            }
                        }
                    }
                }
                Target::TwoEnemies => {
                    for &first in chars.iter().filter(|&&x| owner(x) != i) {
                        for &second in chars.iter().filter(|&&x| owner(x) != i && x != first) {
                            play(first, second);
                        }
                    }
                }
                Target::Wisp
                | Target::FriendlySpellMinion
                | Target::FriendlyProtoss
                | Target::LargeSpellMinion
                | Target::SmallSpellMinion
                | Target::SmallEnemySpell(_)
                | Target::EnemySpellMinion
                | Target::DamagedMinion
                | Target::FrozenMinion
                | Target::UndamagedMinion
                | Target::DamagedEnemy
                | Target::LegendaryMinion
                | Target::NonLegendaryMinion { .. }
                | Target::FriendlyTribe(_) => {
                    for &t in mins {
                        if self.spell_filter(i, target, self.at(t)) {
                            play(t, pos);
                        }
                    }
                }
                Target::SpellMinion => {
                    for &t in mins {
                        play(t, pos)
                    }
                }
                Target::ComboCharacter if e.f.kind == "spell" && p.played > 0 => {
                    for &t in chars {
                        play(t, pos);
                    }
                }
                Target::ComboCharacter if p.played > 0 => {
                    for &t in targets.iter().chain(heroes.iter()) {
                        play(t, pos)
                    }
                }
                Target::CharacterOrSummon => {
                    for &t in chars {
                        play(t, target.option(e.name(), 0, pos));
                    }
                    if !full || e.name() != "AT_037" {
                        play(0, target.option(e.name(), 1, pos));
                    }
                }
                Target::SmallOrSummon => {
                    play(0, target.option(e.name(), 1, 0));
                    for &t in mins {
                        if self.attack(owner(t), self.at(t)) <= 3 {
                            play(t, target.option(e.name(), 0, 0))
                        }
                    }
                }
                Target::WeaponCharacter if p.weapon == 0 => play(0, pos),
                Target::Character
                    if e.name() == "AT_122"
                        && self.minions(i).into_iter().filter(|&x| x != id).count() < 4 =>
                {
                    play(0, pos)
                }
                Target::Character
                    if e.name() == "DED_513"
                        && !p.hand.iter().any(|&x| self.e[x].f.school == "shadow") =>
                {
                    play(0, pos)
                }
                Target::ExpensiveSpellCharacter if !self.holding_expensive_spell(i) => play(0, pos),
                Target::WeaponCharacter | Target::ExpensiveSpellCharacter | Target::Character => {
                    for &t in targets.iter().chain(heroes.iter()) {
                        play(t, pos)
                    }
                }
                Target::Hero => {
                    for &t in heroes {
                        play(t, pos);
                    }
                }
                Target::SpellLocation => {
                    for side in 0..2 {
                        for (k, &x) in self.p[side].board.iter().enumerate() {
                            if self.e[x].f.kind == "location" {
                                play(slot(side, k), pos)
                            }
                        }
                    }
                }
                Target::EnemyLocation => {
                    let mut any = false;
                    for (slot_index, &x) in self.p[1 - i].board.iter().enumerate() {
                        if self.e[x].f.kind == "location" {
                            play(slot(1 - i, slot_index), pos);
                            any = true;
                        }
                    }
                    if !any {
                        play(0, pos);
                    }
                }
                Target::FriendlyAfterPower if p.used == 0 => play(0, pos),
                Target::FriendlyAfterPower
                | Target::FriendlyIfAny
                | Target::WoundedAllyIfAny
                | Target::FriendlyTyped
                | Target::EnemyLegend
                | Target::AnyTribeIfAny(_)
                | Target::StealthIfAny
                | Target::TreantIfAny
                | Target::FriendlyRattleIfAny
                | Target::AnyRattleIfAny
                | Target::WeakIfAny
                | Target::WoundedIfAny
                | Target::WoundedEnemyIfAny
                | Target::EnemyAttackBound
                | Target::FriendlyLackey
                | Target::FourEnemies
                | Target::LargeIfAny
                | Target::EnemyTauntIfAny
                | Target::EnemyHealthBound => {
                    let mut found = false;
                    for &t in targets {
                        if match target {
                            Target::WoundedAllyIfAny => {
                                owner(t) == i && self.e[self.at(t)].hp < self.e[self.at(t)].max
                            }
                            Target::FriendlyIfAny | Target::FriendlyAfterPower => owner(t) == i,
                            Target::AnyTribeIfAny(tribe) => self.e[self.at(t)].tribe(tribe),
                            Target::StealthIfAny => {
                                self.board_flags(owner(t), self.at(t)) & STEALTH != 0
                            }
                            Target::TreantIfAny => {
                                owner(t) == i
                                    && book().treant_family.contains(self.e[self.at(t)].name())
                            }
                            Target::FriendlyRattleIfAny | Target::AnyRattleIfAny => {
                                let piece = &self.e[self.at(t)];
                                (target == Target::AnyRattleIfAny || owner(t) == i)
                                    && ((!piece.silent && piece.f.printed_death)
                                        || !piece.extra().granted_rattles.is_empty())
                            }
                            Target::WeakIfAny => self.attack(owner(t), self.at(t)) <= 1,
                            Target::EnemyAttackBound => {
                                owner(t) != i && self.attack(owner(t), self.at(t)) <= e.atk
                            }
                            Target::WoundedIfAny | Target::WoundedEnemyIfAny => {
                                (target == Target::WoundedIfAny || owner(t) != i)
                                    && self.e[self.at(t)].hp < self.e[self.at(t)].max
                            }
                            Target::FriendlyLackey => {
                                owner(t) == i
                                    && book().pools["lackey"].contains(&self.e[self.at(t)].name())
                            }
                            Target::EnemyLegend => owner(t) != i && self.e[self.at(t)].f.legend,
                            Target::FourEnemies => owner(t) != i && self.enemy_count(i) >= 4,
                            Target::FriendlyTyped => owner(t) == i && self.e[self.at(t)].typed(),
                            Target::EnemyHealthBound => {
                                owner(t) != i && self.e[self.at(t)].hp <= e.hp
                            }
                            Target::EnemyTauntIfAny => {
                                owner(t) != i && self.board_flags(1 - i, self.at(t)) & TAUNT != 0
                            }
                            _ => self.attack(owner(t), self.at(t)) >= 7,
                        } {
                            found = true;
                            play(t, pos)
                        }
                    }
                    if !found {
                        play(0, pos)
                    }
                }
                Target::EnemyCharacter => {
                    for &t in opp {
                        play(t, pos)
                    }
                    if !*enemy_immune {
                        play(2 - i as i32, pos)
                    }
                }
                Target::FriendlySpellCharacter => {
                    for &t in chars {
                        if owner(t) == i {
                            play(t, pos)
                        }
                    }
                }
                Target::SpellCharacter => {
                    for &t in chars {
                        play(t, pos)
                    }
                }
                Target::FriendlyMech => {
                    let mut found = false;
                    for &t in mins {
                        if owner(t) == i && self.e[self.at(t)].tribe("mech") {
                            found = true;
                            play(t, pos)
                        }
                    }
                    if !found && e.f.kind == "minion" {
                        play(0, pos);
                    }
                }
                Target::CheapSpell
                | Target::OtherHand
                | Target::HandMinion
                | Target::HandFel
                | Target::HandSpell
                | Target::FriendlyHandOrBoard => {
                    let mut any = false;
                    if target == Target::FriendlyHandOrBoard {
                        for &t in targets.iter().filter(|&&t| owner(t) == i) {
                            play(t, pos);
                            any = true;
                        }
                    }
                    for (k, &other) in p.hand.iter().enumerate() {
                        let f = self.e[other].f;
                        if other != id
                            && match target {
                                Target::HandMinion | Target::FriendlyHandOrBoard => {
                                    f.kind == "minion"
                                }
                                Target::HandFel => f.kind == "spell" && f.school == "fel",
                                Target::HandSpell => f.kind == "spell",
                                Target::CheapSpell => f.kind == "spell" && self.cost(i, other) <= 4,
                                _ => true,
                            }
                        {
                            play(hand_slot(i, k), pos);
                            any = true
                        }
                    }
                    if !any && e.f.kind != "spell" {
                        play(0, pos)
                    }
                }
                Target::Swarm => {
                    play(0, branch("ants", 0));
                    for &t in mins {
                        play(t, branch("bites", 0));
                    }
                }
                Target::Choose
                | Target::ChooseUpper
                | Target::FourForms
                | Target::ChooseSummon
                | Target::ChooseBeast
                | Target::ChooseMinion => {
                    for choice in 0..if target == Target::FourForms { 4 } else { 2 } {
                        let value = target.option(e.name(), choice, pos);
                        if full
                            && ((choice == 0 && target == Target::ChooseSummon)
                                || (choice == 1
                                    && matches!(e.name(), "RLK_654" | "YOD_001" | "YOD_001ts")))
                        {
                            continue;
                        }
                        let list = match (target, choice) {
                            (Target::ChooseMinion, _) => targets,
                            (Target::ChooseBeast, 0) => beasts,
                            _ => {
                                play(0, value);
                                continue;
                            }
                        };
                        if list.is_empty() {
                            play(0, value)
                        } else {
                            for &t in list {
                                play(t, value)
                            }
                        }
                    }
                }
                _ => play(0, pos),
            }
        }
    }

    // The primary body already occupies its slot. Reuse the same target rules
    // without checking hand payment or reserving another board slot.
    pub(super) fn can_receive_body(&self, i: Seat, id: Id, x: Id, arg: i32) -> bool {
        let targets = self.play_targets(i);
        if self.e[id].f.card.target == Target::TwoMinions {
            return targets.mins.iter().any(|&s| self.at(s) == x);
        }
        if self.e[id].f.card.target == Target::TwoEnemies {
            return self.side(x) != i
                && targets.chars.iter().any(|&t| self.at(t) == x)
                && !self.fire_immune(x);
        }
        let mut actions = vec![];
        self.body_actions(i, 0, id, &targets, -1..=-1, &mut actions);
        actions.into_iter().any(|[_, _, slot, option]| {
            (10..=26).contains(&slot) && self.at(slot) == x && (arg >= -1 || option == arg)
        })
    }
    pub(super) fn replay_actions(&self, i: Seat, id: Id, pos: i32) -> Vec<Action> {
        let mut targets = vec![];
        for j in 0..2 {
            for (k, &x) in self.p[j].board.iter().enumerate() {
                let e = &self.e[x];
                if x != id && e.f.kind == "minion" && e.hp > 0 && e.dormant == 0 {
                    targets.push(slot(j, k));
                }
            }
        }
        let set = PlayTargets {
            opp: targets.iter().copied().filter(|&s| owner(s) != i).collect(),
            beasts: targets
                .iter()
                .copied()
                .filter(|&s| owner(s) == i && self.e[self.at(s)].tribe("beast"))
                .collect(),
            mins: targets.clone(),
            heroes: vec![1, 2],
            enemy_immune: false,
            chars: [vec![1, 2], targets.clone()].concat(),
            targets,
        };
        let mut actions = vec![];
        self.body_actions(i, 0, id, &set, pos..=pos, &mut actions);
        actions
    }

    pub fn legal(&self, i: Seat) -> Vec<Action> {
        if self.winner != 0 || self.turn_stopped() {
            return vec![];
        }
        let p = &self.p[i];
        if self.actor() != i {
            return vec![[0; 4]];
        }
        let mut a = Vec::with_capacity(16);
        a.push([0; 4]);
        if let Some(w) = &self.wait {
            let required = match w.kind {
                Choice::ChooseTwoKeywords => Some(2),
                Choice::Hunter(n) | Choice::Exile(n) | Choice::DestroyMinions(n) => Some(n),
                _ => None,
            };
            if let Some(n) = required {
                for mask in 0i32..1 << w.options.len() {
                    if mask.count_ones() == n {
                        a.push([5, 0, 0, mask]);
                    }
                }
            } else if matches!(w.kind, Choice::Opening(_)) {
                for m in 0..1 << w.options.len() {
                    a.push([5, 0, 0, m])
                }
            } else {
                for k in 0..w.options.len() {
                    a.push([5, 0, 0, 1 << k])
                }
            }
            return a;
        }
        a.push([1, 0, 0, 0]);
        let set = self.play_targets(i);
        let full = p.board.len() >= 7;
        for (j, &id) in p.hand.iter().enumerate() {
            let e = &self.e[id];
            let s = j as i32 + 1;
            if (e.f.card.hand == HandAction::Prepare || e.granted_prepare) && self.prep(i, id) > 0 {
                a.push([6, s, 0, 0])
            }
            if matches!(e.f.card.hand, HandAction::Forge(_)) && p.mana >= 2 {
                a.push([6, s, 0, 2]);
            }
            if e.f.card.hand == HandAction::Trade && p.mana > 0 && !p.deck.is_empty() {
                a.push([6, s, 0, 1])
            }
            self.play_actions(i, s, id, &set, &mut a);
        }
        let PlayTargets {
            mins,
            chars,
            opp,
            targets,
            enemy_immune,
            ..
        } = set;
        let powers_open =
            !(self.aura_active(0, Aura::PowerOff) || self.aura_active(1, Aura::PowerOff));
        if powers_open
            && !self.e[p.power].f.card.manual_locked
            && (self.e[p.power].used == 0
                || self.aura_active(i, Aura::PowerUnlimited)
                || (self.e[p.power].used == 1 && self.aura_active(i, Aura::PowerTwice)))
            && self.cost(i, p.power) <= p.mana
        {
            let power = self.e[p.power].f;
            match power.card.target {
                _ if matches!(power.name, "HERO_05bp" | "HERO_05bp2")
                    && self.aura_active(i, Aura::AimedShot) =>
                {
                    for &t in &chars {
                        if self.at(t) != p.hero {
                            a.push([3, 0, t, 0]);
                        }
                    }
                }
                Target::AnyTribeIfAny(tribe) => {
                    for &t in &mins {
                        if self.e[self.at(t)].tribe(tribe) {
                            a.push([3, 0, t, 0]);
                        }
                    }
                }
                _ if power.card.needs_area && full => {}
                Target::FriendlyMinion => {
                    for &t in &mins {
                        if owner(t) == i {
                            a.push([3, 0, t, 0])
                        }
                    }
                }
                Target::SpellCharacter => {
                    for &t in &chars {
                        a.push([3, 0, t, 0])
                    }
                }
                Target::Totem if full || TOTEMS.iter().all(|&c| self.controlled(i, c)) => {}
                Target::PowerChoice if self.combined_option(i, &self.e[p.power]).is_some() => {
                    a.push([3, 0, 0, code(self.e[p.power].combined_branch().unwrap())])
                }
                Target::PowerChoice => {
                    for suffix in ["a", "b"] {
                        a.push([3, 0, 0, code(&format!("{}{suffix}", power.name))])
                    }
                }
                _ => a.push([3, 0, 0, 0]),
            }
        }
        if let Some(extra) = p.extra_power {
            if powers_open && self.e[extra].used == 0 && self.cost(i, extra) <= p.corpses {
                for &t in &mins {
                    a.push([3, 1, t, 0]);
                }
            }
        }
        let taunts = !self.aura_active(i, Aura::IgnoreTaunt)
            && opp
                .iter()
                .any(|&t| self.board_flags(1 - i, self.at(t)) & TAUNT != 0);
        for (s, id) in std::iter::once((i as i32 + 1, p.hero))
            .chain(p.board.iter().enumerate().map(|(k, &id)| (slot(i, k), id)))
        {
            let e = &self.e[id];
            if e.building() {
                if p.mana >= p.launch_fee() {
                    a.push([10, s, 0, 0]);
                }
                continue;
            }
            if e.f.kind == "location" {
                self.location_actions(i, id, s, &targets, &mut a);
                continue;
            }
            if e.name() == "TLC_446t1" && e.used == 0 {
                for k in 0..p.hand.len() {
                    a.push([9, s, hand_slot(i, k), 0]);
                }
                continue;
            }
            if e.dormant > 0
                || e.freeze
                || e.attack_lock != [0; 2]
                || (self.has_fan && self.fan_count(id, "ETC_109") > 0)
                || (e.f.card.cannot_attack
                    && !e.silent
                    && e.extra().inspired_turn != Some(self.turn))
                || e.extra().stationary
                || (!e.silent
                    && match e.name() {
                        "LOE_107" => self.all().len() != 1,
                        "LOOT_048" => p.armor < 3,
                        "LOOT_365" => p.armor < 5,
                        "OG_034" => p.hero_attack_turn != self.turn,
                        _ => false,
                    })
                || (e.name() == "SW_057" && !e.silent && p.hand.len() < 8)
                || (e.name() == "DAL_434"
                    && !e.silent
                    && self.board_spell_damage(i) == 0
                    && !self.p[i]
                        .extra()
                        .thoridal
                        .is_some_and(|(turn, _)| turn == self.turn))
                || (e.name() == "GIL_156" && !e.silent && e.hp < e.max)
                || (e.name() == "YOP_002" && !e.silent && p.hero_attack_turn != self.turn)
            {
                continue;
            }
            let remaining = e.attacks
                < e.extra().additional_attacks
                    + if e.wingman
                        || (matches!(e.name(), "GVG_111t" | "WW_382") && !e.silent)
                        || (e.f.kind == "minion"
                            && self.board_flags(i, id) & WIND != 0
                            && self.aura_active(i, Aura::MegaWind))
                    {
                        4
                    } else if self.board_flags(i, id) & WIND != 0
                        || (id == p.hero && p.weapon != 0 && self.e[p.weapon].has(WIND))
                        || (id == p.hero
                            && p.board
                                .iter()
                                .any(|&x| !self.e[x].silent && self.e[x].f.card.hero_wind))
                    {
                        2
                    } else {
                        1
                    };
            if (e.has(GOD) && (remaining || e.free)) || (e.titan() && remaining) {
                if let Ok(skills) = e.skills() {
                    for (j, &c) in skills.iter().enumerate() {
                        if e.used & (1 << j) != 0 {
                            continue;
                        }
                        match c {
                            "TTN_800t2" | "TTN_429t" => {
                                for &t in &targets {
                                    if t != s && (c != "TTN_429t" || !self.e[self.at(t)].titan()) {
                                        a.push([8, s, t, code(c)]);
                                    }
                                }
                            }
                            "TTN_075t" | "BE_009t2" => {
                                for &t in set.heroes.iter().chain(&targets) {
                                    if t != s {
                                        a.push([8, s, t, code(c)])
                                    }
                                }
                            }
                            "TTN_737t" | "YOG_516t" | "BE_013t3" => {
                                for &t in &opp {
                                    a.push([8, s, t, code(c)])
                                }
                            }
                            "BE_017t6" | "BE_017t4" => {
                                for &t in &targets {
                                    if owner(t) == i && t != s {
                                        a.push([8, s, t, code(c)])
                                    }
                                }
                            }
                            _ => a.push([8, s, 0, code(c)]),
                        }
                    }
                }
            }
            if (e.has(GOD) && e.used != 15) || (e.titan() && e.used != 7) {
                continue;
            }
            if e.name() == "BOT_098" && !e.silent && p.cast_history.len() == p.casts_at_turn_start {
                continue;
            }
            if !remaining || self.attack(i, id) == 0 {
                continue;
            }
            let entry_flags = if e.entered == self.turn {
                self.board_flags(i, id)
            } else {
                0
            };
            let tired = e.entered == self.turn && entry_flags & CHARGE == 0;
            if tired && entry_flags & RUSH == 0 {
                continue;
            }
            if !tired
                && !enemy_immune
                && !taunts
                && !e.wingman
                && e.cannot_hit_hero_turn != self.turn
                && (e.silent || !matches!(e.name(), "BT_734" | "AT_125"))
                && !(id == p.hero
                    && p.weapon != 0
                    && matches!(self.e[p.weapon].name(), "CORE_LOOT_044" | "END_012"))
            {
                a.push([4, s, 2 - i as i32, 0])
            }
            for &t in &opp {
                if !taunts || self.board_flags(1 - i, self.at(t)) & TAUNT != 0 {
                    a.push([4, s, t, 0])
                }
            }
        }
        a.sort_unstable();
        a
    }
}
impl Target {
    pub(super) fn two_targets(self) -> bool {
        matches!(self, Self::TwoEnemies | Self::TwoMinions)
    }
    pub(super) fn choice_target(self, choice: usize) -> Target {
        match (self, choice) {
            (Target::ChooseSpellMinion, _) => Target::SpellMinion,
            (Target::BuffOrSummon | Target::HitOrWave | Target::HitOrHeal, 0) => {
                Target::SpellMinion
            }
            (Target::HitOrHeal | Target::SummonOrHeal, 1) => Target::SpellCharacter,
            (Target::WaveOrSleep, 1) => Target::EnemySpellMinion,
            (Target::SummonOrDestroy, 1) => Target::EnemySpellMinion,
            (Target::SummonOrBuff, 1) => Target::SpellMinion,
            (Target::DamageOrBuff, 1) => Target::DamagedMinion,
            (Target::HealOrCharacter, 1) => Target::Character,
            (Target::SmallOrSummon, 0) => Target::SmallOrSummon,
            (Target::CharacterOrSummon, 0) => Target::SpellCharacter,
            _ => Target::None,
        }
    }
    pub(super) fn option(self, name: Name, choice: usize, pos: i32) -> i32 {
        if self == Target::FourForms {
            return branch(
                ["TRL_343at1", "TRL_343bt1", "TRL_343ct1", "TRL_343dt1"][choice],
                pos,
            );
        }
        if name == "EX1_178" {
            return branch(["attack", "health"][choice], pos);
        }
        if matches!(name, "YOD_001" | "YOD_001ts") {
            return branch(["YOD_001b", "YOD_001c"][choice], pos);
        }
        if name == "WW_821" {
            return branch(["WW_821t1", "WW_821t2"][choice], pos);
        }
        if name == "WON_302" {
            return branch(["OG_202a", "OG_202b"][choice], pos);
        }
        if name == "ETC_387" {
            return branch(["ETC_387b", "ETC_387c"][choice], pos);
        }
        if name == "EX1_164" {
            return branch(["mana", "draw"][choice], pos);
        }
        if name == "WON_014" {
            return branch(["WON_014s", "WON_014s2"][choice], pos);
        }
        if name == "EX1_154" {
            return branch(["damage", "draw"][choice], pos);
        }
        if name == "TSC_650" {
            return branch(["TSC_650a", "TSC_650d"][choice], pos);
        }
        if matches!(name, "CORE_REV_311" | "REV_311") {
            return branch(["REV_311t2", "REV_311t"][choice], pos);
        }
        if name == "ONY_018" {
            return branch(["first", "second"][choice], pos);
        }
        if matches!(name, "TTN_940" | "GVG_041") {
            return branch(&format!("{name}{}", ["b", "a"][choice]), pos);
        }
        if name == "TOY_801t" {
            return branch(["TOY_801a", "TOY_801b"][choice], pos);
        }
        if matches!(
            name,
            "CORE_AT_037"
                | "CORE_EX1_160"
                | "CORE_EX1_154"
                | "CORE_OG_047"
                | "CORE_TSC_650"
                | "CORE_ONY_018"
                | "EDR_257"
        ) {
            return branch(["first", "second"][choice], pos);
        }
        if name == "Core_LOE_115" {
            return branch(["LOE_115a", "LOE_115b"][choice], pos);
        }
        let suffix = if matches!(name, "EX1_160" | "DRG_311" | "NEW1_007") {
            ["b", "a"]
        } else if matches!(self, Target::ChooseUpper | Target::DamageOrBuff) {
            ["A", "B"]
        } else {
            ["a", "b"]
        };
        branch(&format!("{name}{}", suffix[choice]), pos)
    }
    pub(super) fn first(self, name: Name, arg: i32, pos: usize) -> bool {
        arg < -1 && arg == self.option(name, 0, pos as i32)
    }
}
