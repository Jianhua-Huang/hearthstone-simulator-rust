use super::*;

#[derive(Clone, Copy)]
pub(in crate::standard) enum Shifter {
    Scroll,
    Weapon,
    Minion,
    Chameleos,
    Zerus,
    Bandersmosh,
    Undercover(i32),
    Larva,
    Mirage,
    Fortune,
    Deck,
}
impl Shifter {
    pub(in crate::standard) fn printed(c: Name) -> Option<Self> {
        Some(match c {
            "TIME_876" => Self::Minion,
            "LOOT_104" => Self::Scroll,
            "UNG_929" => Self::Weapon,
            "GIL_142" => Self::Chameleos,
            "OG_123" => Self::Zerus,
            "DRG_096" => Self::Bandersmosh,
            "WON_039" => Self::Undercover(2),
            "WON_026" => Self::Undercover(3),
            "WON_077" => Self::Undercover(4),
            "SC_003t" => Self::Larva,
            "TTN_741" => Self::Deck,
            "WW_337t" => Self::Mirage,
            "VAC_420t" => Self::Fortune,
            _ => return None,
        })
    }
}

impl Duel {
    pub(in crate::standard) fn shift_held(&mut self, i: Seat, id: Id, kind: Shifter) {
        use Shifter::*;
        let mut next = match kind {
            Weapon | Scroll | Zerus | Bandersmosh => {
                let key = match kind {
                    Scroll => "toki_generate",
                    Weapon => "announcer",
                    Zerus => "toki_minions",
                    _ => "legend",
                };
                let pool = &book().pools[key];
                Piece::new(&book().faces[pool[self.rng.below(pool.len())]])
            }
            Larva => {
                let pool = super::epochs::LARVA;
                Piece::new(&book().faces[pool[self.rng.below(pool.len())]])
            }
            Undercover(tier) => {
                let faces = &book().pools[book().minion_tiers[&tier]];
                let mut card = Piece::new(&book().faces[faces[self.rng.below(faces.len())]]);
                match tier {
                    3 => card.flags |= POISON,
                    4 => card.flags |= STEALTH,
                    _ => card.spell_bonus += 1,
                }
                card
            }
            Fortune => return, // follows deck changes, not the turn clock
            Mirage => {
                let eligible: Vec<_> = self.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| self.e[x].f.kind == "minion")
                    .collect();
                if eligible.is_empty() {
                    return;
                }
                self.e[eligible[self.rng.below(eligible.len())]].physical_copy()
            }
            Chameleos | Deck => {
                let other = &self.p[1 - i];
                let zone = if matches!(kind, Deck) {
                    &other.deck
                } else {
                    &other.hand
                };
                if zone.is_empty() {
                    return;
                }
                let x = zone[self.rng.below(zone.len())];
                let mut material = self.e[x].physical_copy();
                material.extra_mut().copied_from = Some(x);
                material
            }
            Minion => {
                let Some(x) = self.random_hand_minion(1 - i) else {
                    return;
                };
                Piece::new(self.e[x].f)
            }
        };
        if matches!(kind, Bandersmosh) {
            next.atk = 5;
            next.max = 5;
            next.hp = 5;
            next.set_cost(5);
        }
        self.order += 1;
        next.shifter = Some(kind);
        next.starting_owner = self.e[id].starting_owner;
        next.face_replaced = true;
        next.known = false;
        next.cost_origin = self.order;
        next.residence = self.order;
        next.hand_entry_turn = self.e[id].hand_entry_turn;
        self.p[i].has_fragments |= next.f.card.family.is_some();
        self.e[id] = next;
    }

    pub(in crate::standard) fn remember_target_spell(&mut self, i: Seat, id: Id, target: Id) {
        if target != 0
            && self.living(i, target)
            && self.e[target].f.kind == "minion"
            && self.e[target].dormant == 0
            && (self.aura_active(i, Aura::Pelagos)
                || matches!(self.e[target].name(), "TID_098" | "ONY_020"))
        {
            let entry = self.e[target].residence;
            self.e[id]
                .extra_mut()
                .friendly_cast_targets
                .push((target, entry));
        }
        if target == 0
            || !self.living(i, target)
            || self.e[target].silent
            || self.e[target].dormant > 0
        {
            return;
        }
        if self.e[target].name() == "BOT_258" {
            self.e[target].progress = 1;
        }
        if matches!(self.e[target].name(), "BOT_558" | "UNG_953")
            || self.e[target]
                .extra()
                .granted_rattles
                .iter()
                .any(|r| matches!(r, Effect::ReturnSpells | Effect::RecoverSpells))
        {
            let source = &self.e[id];
            let memory = replay::Record::capture(id, source, source.f);
            self.e[target].extra_mut().targeted.push(memory);
        }
    }

    pub(in crate::standard) fn restore_weapon(&mut self, i: Seat, x: Id) -> Checked {
        let y = self.alloc(self.e[x].name())?;
        self.e[y] = self.e[x].physical_copy();
        self.e[y].copied = true;
        let old = self.install_weapon(i, y);
        self.retire_weapon(i, old);
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "WW_337t" | "VAC_420t" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "UNG_929" | "GIL_142" | "OG_123" | "DRG_096" | "TTN_741" => Card::default(), // native hand origin retained
        "BOT_558" => Card::default().on(Death, ReturnSpells),
        "UNG_953" => Card::default().on(Death, RecoverSpells),
        "DEEP_012" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.p[i].weapon != 0 {
                let x = std::mem::take(&mut g.p[i].weapon);
                let (a, h) = (g.e[x].atk, g.e[x].dur);
                g.buff(id, a, h);
                g.e[id].extra_mut().granted_rattles.push(RestoreWeapon(x));
            }
            Ok(())
        })
        .on(Death, None),
        "DRG_090" => Card::script(|g, Play { i, id, .. }| {
            for &record in g.p[1 - i].extra().last_cards.iter().rev() {
                g.reactions
                    .push_back(Reaction::PlayGenerated(i, id, record));
            }
            Ok(())
        }),
        "TRL_409" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                if let Some(x) = g.select_tutor(i, Option::None, |e| e.f.kind == "minion") {
                    let (a, h) = (g.e[x].atk, g.e[x].max);
                    g.buff(id, a, h);
                    let c = g.e[x].name();
                    g.e[id].extra_mut().granted_rattles.push(Gain(c));
                }
            }
            Ok(())
        })
        .on(Death, None),
        "CS3_003" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = g.random_hand_minion(1 - i) {
                g.discard_hand_card(1 - i, x);
                if g.living(i, id) {
                    g.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(ReturnConsumed(1 - i, x));
                }
            }
            Ok(())
        })
        .on(Death, None),
        "RLK_540" => Card::script(|g, Play { i, id, .. }| {
            let held = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].tribe("undead"))
                .collect::<Vec<_>>();
            if !held.is_empty() {
                let x = held[g.rng.below(held.len())];
                g.discard_hand_card(i, x);
                if g.living(i, id) {
                    g.e[id].extra_mut().granted_rattles.push(SummonDiscard(x));
                }
            }
            Ok(())
        })
        .on(Death, None),
        _ => return Option::None,
    })
}
