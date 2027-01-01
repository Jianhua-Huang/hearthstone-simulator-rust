//! Secret checks run in activation order. A later check sees the result of
//! earlier reactions and the same physical attack, play or death.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Secret {
    Barrier,
    ImprovedExplosive,
    ImprovedFreezing,
    ImprovedSnakes,
    ImprovedPack,
    ImprovedCage,
    ImprovedIceTrap,
    Explosive,
    Freezing,
    Sheep,
    Oasis,
    Counter,
    Pressure,
    Runes,
    Rat,
    Renewal,
    Flames,
    Vaporize,
    FlameWard,
    SplittingImage,
    Mirror,
    FrozenClone,
    Polymorph,
    Duplicate,
    Effigy,
    Netherwind,
    Faire,
    IceWard,
    IceBlock,
    ManaBind,
    Visage,
    Spellbender,
    Objection,
    Vein,
    Bear,
    Spirit,
    IceTrap,
    Steed,
    Matrix,
    Bamboozle,
    Pack,
    Ambush,
    Tricks,
    Cache,
    Kodo,
    Reckon,
    Surrender,
    Cage,
    OhMyYogg,
    Shadow,
    Noble,
    Eye,
    Redemption,
    Repent,
    Misdirect,
    Snakes,
    Snipe,
    Avenge,
    Wisdom,
    Venom,
    Meaning,
    Cat,
    Dart,
    Trial,
    Monster,
    Cheat,
    Betrayal,
    Evade,
    Motion,
    Perjury,
    Bargain,
    Zombees,
    Cross,
    Spider,
    Kidnap,
    Plagiarize,
    Emergency,
    Bait,
    Plate,
    Judgment,
    Shenanigans,
}

#[derive(Clone, Copy)]
pub(super) enum SecretEvent {
    Attack(Id, Id),
    Played(Id, Name, bool),
    Death(Name, usize),
    FriendlyDeath(Id, Name, usize),
    HeroDamage(i64),
    EnemyHit(Id, i32),
    CastStart,
    ManualPower,
    Exhausted,
    HeroAttacked(Id, i32),
    CompletedSpell,
    SummonedFromHand(Id, Name),
    Start,
    End,
}

use Secret::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    let secret = match name {
        "WON_040" => {
            return Some(Card::script(|g, Play { i, .. }| {
                g.temporary_secret(i, 5, "disco_secrets")
            }))
        }
        "REV_828t" => return Some(Card::default().on(Window::Death, Effect::OpenSack)),
        "EX1_130a" | "BT_707t" | "EX1_554t" | "KAR_004a" | "BAR_550t" | "REV_827t" | "NX2_013t" => {
            return Some(Card::default())
        }
        "AT_060" => Bear,
        "AT_073" => Spirit,
        "AV_113t1" => ImprovedExplosive,
        "AV_113t2" => ImprovedFreezing,
        "AV_113t3" => ImprovedSnakes,
        "AV_113t7" => ImprovedPack,
        "AV_113t8" => ImprovedCage,
        "AV_113t9" => ImprovedIceTrap,
        "AV_226" => IceTrap,
        "BAR_550" => Steed,
        "BOT_908" => Matrix,
        "BT_042" => Bamboozle,
        "BT_203" => Pack,
        "BT_707" => Ambush,
        "BT_709" => Tricks,
        "CFM_026" => Cache,
        "CFM_800" => Kodo,
        "CS3_016" => Reckon,
        "DAL_570" => Surrender,
        "DMF_123" => Cage,
        "DMF_236" => OhMyYogg,
        "DMF_513" => Shadow,
        "EX1_130" => Noble,
        "EX1_132" => Eye,
        "EX1_136" => Redemption,
        "EX1_379" => Repent,
        "EX1_533" => Misdirect,
        "EX1_554" => Snakes,
        "EX1_609" => Snipe,
        "EX1_610" => Explosive,
        "EX1_611" => Freezing,
        "FP1_020" => Avenge,
        "GIL_577" => Rat,
        "GIL_903" => Wisdom,
        "ICC_200" => Venom,
        "JAM_003" => Meaning,
        "KAR_004" => Cat,
        "LOE_021" => Dart,
        "LOE_027" => Trial,
        "LOOT_079" => Monster,
        "LOOT_204" => Cheat,
        "LOOT_210" => Betrayal,
        "LOOT_214" => Evade,
        "MAW_010" => Motion,
        "MAW_018" => Perjury,
        "MIS_105" => Bargain,
        "NX2_013" => Zombees,
        "REV_825" => Cross,
        "REV_827" => Spider,
        "REV_828" => Kidnap,
        "SCH_706" => Plagiarize,
        "TSC_929" => Emergency,
        "TTN_504" => Bait,
        "ULD_152" => Plate,
        "WC_033" => Judgment,
        "WON_018" => Snipe,
        "YOP_017" => Shenanigans,
        "JAIL_321" => {
            return Some(
                Card::script(|g, Play { i, id, .. }| {
                    if g.p[i].spells_finished > 0 {
                        for _ in 0..2 {
                            g.reactions
                                .push_back(Reaction::Effect(i, id, Effect::CastMageSecret));
                        }
                    }
                    Ok(())
                })
                .hand(HandAction::Prepare),
            )
        }
        "TIME_860" => {
            return Some(Card::script(|g, Play { id, .. }| {
                let offers = g.pick("secret_pair", 2, false)?;
                g.names(Choice::SecretPair, id, offers);
                Ok(())
            }))
        }
        "CORE_EX1_289" | "EX1_289" => Barrier,
        "CORE_EX1_610" => Explosive,
        "CORE_EX1_611" => Freezing,
        "JAIL_315" => Sheep,
        "CORE_BAR_812" | "BAR_812" => Oasis,
        "CORE_EX1_287" | "EX1_287" => Counter,
        "CORE_ULD_152" => Pressure,
        "CORE_LOOT_101" | "LOOT_101" => Runes,
        "CORE_GIL_577" => Rat,
        "TIME_620" => Renewal,
        "END_024" => Flames,
        "EX1_594" => Vaporize,
        "ULD_239" => FlameWard,
        "TRL_400" => SplittingImage,
        "EX1_294" => Mirror,
        "ICC_082" => FrozenClone,
        "CFM_620" => Polymorph,
        "FP1_018" => Duplicate,
        "AT_002" => Effigy,
        "BT_003" => Netherwind,
        "DMF_107" => Faire,
        "DEEP_000" => IceWard,
        "EX1_295" => IceBlock,
        "UNG_024" => ManaBind,
        "REV_516" => Visage,
        "tt_010" => Spellbender,
        "tt_010a" => return Some(Card::default()),
        "MAW_006" => Objection,
        "WW_422" => Vein,
        "GIL_577t" | "CS2_tk1" | "CS2_033" => return Some(Card::default()),
        _ => return None,
    };
    Some(Card::play(Effect::Secret(secret)))
}

impl Secret {
    pub(super) fn class(self) -> Name {
        match self {
            ImprovedExplosive | ImprovedFreezing | ImprovedSnakes | ImprovedPack | ImprovedCage
            | ImprovedIceTrap | Bear | IceTrap | Pack | Cache | Cage | Misdirect | Snakes
            | Snipe | Explosive | Freezing | Rat | Venom | Meaning | Cat | Dart | Monster
            | Motion | Bargain | Zombees | Emergency | Bait | Plate | Pressure | Renewal => {
                "hunter"
            }
            Spirit | Steed | Matrix | Kodo | Reckon | Surrender | OhMyYogg | Noble | Eye
            | Redemption | Repent | Avenge | Wisdom | Trial | Judgment => "paladin",
            Bamboozle | Ambush | Tricks | Shadow | Cheat | Betrayal | Evade | Perjury | Cross
            | Spider | Kidnap | Plagiarize | Shenanigans => "rogue",
            _ => "mage",
        }
    }
    fn base(self) -> Self {
        match self {
            ImprovedExplosive => Explosive,
            ImprovedFreezing => Freezing,
            ImprovedSnakes => Snakes,
            ImprovedPack => Pack,
            ImprovedCage => Cage,
            ImprovedIceTrap => IceTrap,
            other => other,
        }
    }
    fn listens(self, event: SecretEvent) -> bool {
        matches!(
            (self.base(), event),
            (
                Matrix
                    | Snakes
                    | Venom
                    | Pack
                    | Bamboozle
                    | Bait
                    | Judgment
                    | Noble
                    | Monster
                    | Misdirect
                    | Betrayal
                    | Vaporize
                    | SplittingImage
                    | Barrier
                    | Explosive
                    | Freezing
                    | Sheep
                    | Oasis,
                SecretEvent::Attack(..)
            ) | (
                Pressure | Runes | Rat | Steed | Wisdom | Motion | Cache | Bargain,
                SecretEvent::Played(..)
            ) | (Renewal, SecretEvent::Death(..))
                | (Flames | Faire | Meaning | Plagiarize, SecretEvent::End)
                | (
                    FlameWard | Visage | Bear | Shadow,
                    SecretEvent::HeroAttacked(..)
                )
                | (
                    Mirror
                        | Polymorph
                        | FrozenClone
                        | Snipe
                        | Repent
                        | Ambush
                        | Kidnap
                        | Zombees
                        | Trial,
                    SecretEvent::SummonedFromHand(..)
                )
                | (
                    Effigy | Duplicate | Kodo | Cheat | Redemption | Avenge | Emergency,
                    SecretEvent::FriendlyDeath(..)
                )
                | (
                    Netherwind | Tricks | Plate | Cat | Spider,
                    SecretEvent::CompletedSpell
                )
                | (IceWard | Spirit | Perjury | Cage, SecretEvent::Start)
                | (Dart, SecretEvent::ManualPower)
                | (Surrender, SecretEvent::CastStart)
                | (Eye | Evade, SecretEvent::HeroDamage(_))
                | (Reckon, SecretEvent::EnemyHit(..))
                | (Cross, SecretEvent::Exhausted)
        )
    }
}

impl Duel {
    pub(super) fn can_set(&self, i: Seat, secret: Secret) -> bool {
        let p = &self.p[i];
        !p.area_full() && !p.secrets.iter().any(|&(_, s)| s == secret)
    }
    pub(super) fn set_secret(&mut self, i: Seat, id: Id, secret: Secret) {
        if self.can_set(i, secret) {
            self.p[i].grave.retain(|&x| x != id);
            self.p[i].secrets.push((id, secret));
            self.note(
                i,
                training::SET,
                self.effect_source,
                id,
                self.e[id].name(),
                code(secret.class()).into(),
                true,
            );
        }
    }
    pub(super) fn reveal(&mut self, i: Seat, id: Id) {
        // A repeated trigger has already revealed and removed the physical card.
        if !self.p[i].secrets.iter().any(|&(x, _)| x == id) {
            return;
        }
        self.note(i, training::REVEAL, id, 0, self.e[id].name(), 0, false);
        self.p[i]
            .extra_mut()
            .triggered_secrets
            .push(self.e[id].name());
        self.remove_secret(i, id);
        self.after_secret_revealed(i, id);
    }
    pub(super) fn remove_secret(&mut self, i: Seat, id: Id) {
        self.note(i, training::REMOVE, id, 0, "", 0, false);
        self.p[i].secrets.retain(|&(x, _)| x != id);
        self.p[i].grave.push(id);
    }
    pub(super) fn secret_triggers(&self, i: Seat) -> usize {
        1 + usize::from(self.aura_active(i, Aura::DoubleSecret))
    }
    pub(super) fn secrets_blocked(&self) -> bool {
        self.aura_active(0, Aura::BlockSecrets) || self.aura_active(1, Aura::BlockSecrets)
    }
    pub(super) fn consume_secret(&mut self, i: Seat, kind: Secret) -> bool {
        if self.p[i].secrets.is_empty() || self.secrets_blocked() {
            return false;
        }
        if let Some(&(id, _)) = self.p[i].secrets.iter().find(|&&(_, s)| s == kind) {
            self.reveal(i, id);
            true
        } else {
            false
        }
    }
    pub(super) fn check_secrets(&mut self, i: Seat, event: SecretEvent) {
        if (i == self.active) != matches!(event, SecretEvent::Start) {
            return;
        }
        if self.step_log.is_some() && !self.p[i].secrets.is_empty() {
            use SecretEvent::*;
            let window = match event {
                Attack(..) => 1,
                Played(..) => 2,
                Death(..) => 3,
                FriendlyDeath(..) => 4,
                HeroDamage(..) => 5,
                EnemyHit(..) => 6,
                CastStart => 7,
                ManualPower => 8,
                Exhausted => 9,
                HeroAttacked(..) => 10,
                CompletedSpell => 11,
                SummonedFromHand(..) => 12,
                Start => 13,
                End => 14,
            };
            self.note(i, training::WINDOW, 0, 0, "", window, false);
        }
        for &(id, s) in &self.p[i].secrets {
            if s.listens(event) {
                self.reactions.push_back(Reaction::Secret(i, id, event));
            }
        }
    }
    pub(super) fn resolve_secret(&mut self, i: Seat, id: Id, event: SecretEvent) -> Checked {
        let Some(&(_, s)) = self.p[i].secrets.iter().find(|&&(x, _)| x == id) else {
            return Ok(());
        };
        if self.secrets_blocked() {
            return Ok(());
        }
        let twice = self.secret_triggers(i) == 2;
        self.resolve_secret_body(i, id, s, event)?;
        if twice && !self.p[i].secrets.iter().any(|&(x, _)| x == id) {
            self.reactions
                .push_front(Reaction::RepeatSecret(i, id, s, event));
        }
        Ok(())
    }
    pub(super) fn resolve_secret_body(
        &mut self,
        i: Seat,
        id: Id,
        s: Secret,
        event: SecretEvent,
    ) -> Checked {
        let s = s.base();
        if (i == self.active) != matches!(event, SecretEvent::Start)
            || (matches!(
                s,
                Oasis
                    | Rat
                    | Renewal
                    | SplittingImage
                    | Mirror
                    | Effigy
                    | Netherwind
                    | IceWard
                    | Visage
                    | Bear
                    | Shadow
                    | Snakes
                    | Venom
                    | Pack
                    | Noble
                    | Monster
                    | Cat
                    | Spider
                    | Ambush
                    | Zombees
                    | Kidnap
                    | Steed
                    | Cage
                    | Meaning
                    | Redemption
                    | Emergency
            ) && self.p[i].board.len() >= 7)
        {
            return Ok(());
        }
        let j = 1 - i;
        let event = match event {
            SecretEvent::Attack(a, t) => {
                SecretEvent::Attack(a, self.e[a].extra().redirected_to.unwrap_or(t))
            }
            other => other,
        };
        if let SecretEvent::Attack(a, t) = event {
            if !(self.p[j].hero == a || self.p[j].board.contains(&a))
                || !(self.p[i].hero == t || self.p[i].board.contains(&t))
                || self.e[a].hp <= 0
                || self.e[t].hp <= 0
            {
                return Ok(());
            }
        }
        if self.historical_secret(i, id, s, event)? {
            return self.deaths();
        }
        match (s, event) {
            (Vaporize, SecretEvent::Attack(a, t))
                if self.e[a].f.kind == "minion" && t == self.p[i].hero =>
            {
                self.reveal(i, id);
                self.destroy_by(id, a);
            }
            (SplittingImage, SecretEvent::Attack(_, t)) if self.e[t].f.kind == "minion" => {
                self.reveal(i, id);
                self.copy_current(i, t, usize::MAX)?;
            }
            (Visage, SecretEvent::HeroAttacked(x, entry))
                if self.living(j, x) && self.e[x].order == entry && self.e[x].dormant == 0 =>
            {
                self.reveal(i, id);
                self.copy_group(i, x, usize::MAX, |g, y| {
                    g.reactions
                        .push_back(Reaction::VisageAttack(i, y, g.e[y].order))
                })?;
            }
            (FlameWard, SecretEvent::HeroAttacked(a, _)) if self.e[a].f.kind == "minion" => {
                self.reveal(i, id);
                let n = self.spell_base(i, id, 3) * self.spell_factor(i);
                self.perform(i, id, Effect::EnemyDamage(n, false), usize::MAX)?;
            }
            (Mirror | Polymorph, SecretEvent::SummonedFromHand(x, _))
                if self.living(j, x) && self.e[x].dormant == 0 =>
            {
                self.reveal(i, id);
                if s == Mirror {
                    self.copy_current(i, x, usize::MAX)?;
                } else {
                    self.transform_into(x, "CS2_tk1")?;
                }
            }
            (FrozenClone, SecretEvent::SummonedFromHand(_, c))
            | (Duplicate, SecretEvent::FriendlyDeath(_, c, _)) => {
                self.reveal(i, id);
                for _ in 0..2 {
                    let x = self.alloc(c)?;
                    self.e[x].copied = true;
                    self.give(i, x);
                }
            }
            (Effigy, SecretEvent::FriendlyDeath(_, c, _)) => {
                self.reveal(i, id);
                self.summon_from_tier(i, book().face(c)?.cost, 1)?;
            }
            (Netherwind, SecretEvent::CompletedSpell) => {
                self.reveal(i, id);
                self.summon_from_tier(i, 4, 1)?;
            }
            (Faire, SecretEvent::End) if self.p[i].hero_hit_turn != self.turn => {
                self.reveal(i, id);
                self.draw_sequence(i, 3)?;
            }
            (IceWard, SecretEvent::Start) => {
                let mut v = self.minions(i);
                let Some(max) = v.iter().map(|&x| self.e[x].local_cost()).max() else {
                    return Ok(());
                };
                v.retain(|&x| self.e[x].local_cost() == max);
                let x = v[if v.len() == 1 {
                    0
                } else {
                    self.rng.below(v.len())
                }];
                self.reveal(i, id);
                self.copy_current(i, x, usize::MAX)?;
            }
            (Barrier, SecretEvent::Attack(_, t)) if self.p[i].hero == t => {
                self.reveal(i, id);
                self.gain_armor(i, 8);
            }
            (Explosive, SecretEvent::Attack(_, t)) if self.p[i].hero == t => {
                self.reveal(i, id);
                let base = if self.e[id].name() == "AV_113t1" {
                    3
                } else {
                    2
                };
                let n = self.spell_base(i, id, base) * self.spell_factor(i);
                for x in self.characters(j) {
                    self.deal_from(i, id, x, n);
                }
            }
            (Freezing, SecretEvent::Attack(a, _)) if self.e[a].f.kind == "minion" => {
                self.reveal(i, id);
                self.return_minion(
                    j,
                    a,
                    j,
                    if self.e[id].name() == "AV_113t2" {
                        -4
                    } else {
                        -2
                    },
                )?;
            }
            (Sheep, SecretEvent::Attack(a, _)) if self.e[a].f.kind == "minion" => {
                self.reveal(i, id);
                self.transform_into(a, "CS2_tk1")?;
            }
            (Oasis, SecretEvent::Attack(_, t)) if self.e[t].f.kind == "minion" => {
                self.reveal(i, id);
                self.spawn_by_card(i, i, "CS2_033", usize::MAX)?;
            }
            (Pressure, SecretEvent::Played(_, "spell", false)) if !self.minions(j).is_empty() => {
                self.reveal(i, id);
                self.perform(i, id, Effect::RandomDestroy, usize::MAX)?;
            }
            (Rat, SecretEvent::Played(..)) if self.p[j].played >= 3 => {
                self.reveal(i, id);
                self.spawn_by_card(i, i, "GIL_577t", usize::MAX)?;
            }
            (Runes, SecretEvent::Played(x, "minion", _))
                if self.p[j].board.contains(&x) && self.e[x].hp > 0 =>
            {
                self.reveal(i, id);
                let total = i64::from(self.spell(i, 6));
                let amount = total.min(self.e[x].hp);
                self.deal_from(i, id, x, amount);
                self.deal_from(i, id, self.p[j].hero, total - amount);
            }
            (Renewal, SecretEvent::Death(c, k)) => {
                self.reveal(i, id);
                self.spawn_by_card(i, i, c, k)?;
            }
            (Flames, SecretEvent::End) => {
                let mut targets = self.minions(j);
                let Some(hp) = targets.iter().map(|&x| self.e[x].hp).max() else {
                    return Ok(());
                };
                self.reveal(i, id);
                targets.retain(|&x| self.e[x].hp == hp);
                targets.sort_unstable();
                let x = targets[if targets.len() == 1 {
                    0
                } else {
                    self.rng.below(targets.len())
                }];
                self.deal_from(i, id, x, i32::MAX);
            }
            _ => return Ok(()),
        }
        self.deaths()
    }
}
