//! Post-draw rewards belong to the original draw attempts. Only casts when
//! drawn substitute a new hand receipt. Extra draws from listeners do not.
use super::*;

// Only the last replacement is consulted for a natural draw. Neither
// ordinary draws nor casts-when-drawn replacements re-enter this path.
#[derive(Clone, Copy)]
pub(super) enum TurnDraw {
    Discs(Id),
    Geddon(Id),
}

impl Duel {
    pub(super) fn scheduled_draw(&mut self, i: Seat) {
        if self.aura_active(i, Aura::SuppressDraw) {
            return;
        }
        let replacement = self.p[i].turn_draw.filter(|_| !self.p[i].deck.is_empty());
        match replacement {
            Some(TurnDraw::Discs(source)) => {
                self.names(Choice::ChooseEdge, source, vec!["BE_250t", "BE_250t2"]);
            }
            Some(TurnDraw::Geddon(source)) => {
                let deck = self.p[i].deck.clone();
                let options = self
                    .sample(&deck, 3)
                    .into_iter()
                    .map(|x| (self.e[x].name(), x))
                    .collect();
                self.offer_for(i, Choice::Geddon, source, options);
            }
            None => {
                self.draw(i);
            }
        }
    }
}

impl Piece {
    pub(super) fn original_for(&self, i: Seat) -> bool {
        self.starting_owner == Some(i) && !self.face_replaced
    }
}

pub(super) fn waygate(
    g: &mut Duel,
    Play {
        i, hand_neighbors, ..
    }: Play,
) -> Checked {
    let p = &g.p[i];
    p.starting_hand.as_ref().ok_or(5)?;
    for &x in &p.hand {
        if !g.e[x].original_for(i) {
            g.e[x].discount += 1;
            // Removing Waygate can close the gap before the spell body runs.
            // Both generated fragments were recipients in the archived play.
            if let Some((pair, joined)) = g.single_turn.as_ref().and_then(|t| t.joined) {
                if x == joined && Some(pair) == hand_neighbors {
                    g.e[x].discount += 1;
                }
            }
        }
    }
    Ok(())
}

pub(super) fn armaments(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    g.p[i].starting_hand.as_ref().ok_or(5)?;
    g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.original_for(i));
    // Draw listeners and replacement draws can change the next pool.
    g.reactions
        .push_back(Reaction::Effect(i, id, Effect::DrawAddedSpell));
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Reward {
    PerNonMinion(Effect),
    Exchange,
    SwapCosts,
    HighNoon,
    PhonyAmulet,
    Brochure(bool),
    ChooseBoth(bool),
    DistinctSecrets,
    OneCostMinion,
    SetCost(i32),
    FillCopies,
    Edwin(i32),
    Slimes,
    RelicDiscount(i32),
    GiveSpells,
    Guide,
    Solo,
    Expensive(bool),
    Melon,
    Added,
    Rattles,
    RefreshSpells,
    Burndown,
    Spells(bool),
    Protoss,
    Overload,
    DiscardSpells,
    DiscardMinions,
    DiscountKind(Name, i32),
    DragonCrystal,
    CopyOwn,
    SummonSpellCost,
    HighestSpellCost,
    DiscountThree,
    Discount,
    SetMinions,
    MinionsAtTwo,
    Security,
    Typed,
    Give,
    Lock,
    Copy,
}

#[derive(Clone)]
pub(super) struct Group {
    owner: Seat,
    source: Id,
    remaining: u8,
    reward: Reward,
    arrivals: Vec<(Id, i32)>,
    copies: Vec<Piece>,
    roots: Vec<(Id, i32)>,
}

impl Group {
    pub(super) fn start(
        g: &mut Duel,
        owner: Seat,
        source: Id,
        remaining: u8,
        reward: Reward,
    ) -> Checked {
        let group = Box::new(Self {
            owner,
            source,
            remaining,
            reward,
            arrivals: vec![],
            copies: vec![],
            roots: vec![],
        });
        g.reactions.push_back(Reaction::DrawGroup(group));
        Ok(())
    }
    pub(super) fn advance(mut self: Box<Self>, g: &mut Duel) -> Checked {
        let i = self.owner;
        if self.remaining > 0 {
            self.remaining -= 1;
            if matches!(self.reward, Reward::Copy | Reward::CopyOwn) {
                if let Some(&x) = g.p[i].deck.first() {
                    self.copies.push(g.e[x].physical_copy());
                }
            }
            self.draw(g);
            return Ok(());
        }
        if matches!(self.reward, Reward::Copy | Reward::CopyOwn) {
            let recipient = if matches!(self.reward, Reward::CopyOwn) {
                i
            } else {
                1 - i
            };
            for material in self.copies {
                g.reactions
                    .push_back(Reaction::DrawnCopy(recipient, Box::new(material)));
            }
            return Ok(());
        }
        if let Reward::PerNonMinion(body) = self.reward {
            for (x, _) in self.roots {
                if g.e[x].f.kind != "minion" {
                    g.reactions
                        .push_back(Reaction::Effect(i, self.source, body));
                }
            }
            return Ok(());
        }
        if matches!(self.reward, Reward::PhonyAmulet) {
            self.arrivals
                .retain(|&(x, entry)| g.p[i].hand.contains(&x) && g.e[x].residence == entry);
            for (x, _) in g.sample(&self.arrivals, 2) {
                g.discard_hand_card(i, x);
            }
            return Ok(());
        }
        if matches!(
            self.reward,
            Reward::Exchange | Reward::SwapCosts | Reward::HighNoon
        ) {
            let j = if matches!(self.reward, Reward::Exchange | Reward::HighNoon) {
                1 - i
            } else {
                i
            };
            if let [(x, a), (y, b)] = self.arrivals[..] {
                if g.p[i].hand.contains(&x)
                    && g.p[j].hand.contains(&y)
                    && g.e[x].residence == a
                    && g.e[y].residence == b
                {
                    let (first, second) = (g.e[x].local_cost(), g.e[y].local_cost());
                    if matches!(self.reward, Reward::HighNoon) {
                        if first != second {
                            let (seat, card) = if first < second { (i, x) } else { (j, y) };
                            g.destroy_stored_matching(seat, true, |id, _| id == card);
                            g.retire_hand_entry(seat, card);
                        }
                    } else {
                        g.e[x].set_cost(second);
                        g.e[y].set_cost(first);
                    }
                }
            }
            return Ok(());
        }
        if matches!(self.reward, Reward::DragonCrystal) {
            if g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
            {
                g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            }
            return Ok(());
        }
        if let Reward::Spells(finale) = self.reward {
            if finale {
                let opts = self.copies.iter().map(|e| (e.name(), 0)).collect();
                let originals = self
                    .roots
                    .into_iter()
                    .zip(self.copies)
                    .map(|((x, entry), copy)| (x, entry, copy))
                    .collect();
                g.offer_for(i, Choice::Volume(originals), self.source, opts);
            }
            return Ok(());
        }
        if matches!(self.reward, Reward::RefreshSpells) {
            for (x, _) in self.roots {
                if g.e[x].f.kind == "spell" {
                    g.p[i].refresh_mana(2);
                }
            }
            return Ok(());
        }
        let mut options = Vec::new();
        for (x, entry) in self.arrivals {
            if !g.p[i].hand.contains(&x) || g.e[x].residence != entry {
                continue;
            }
            match self.reward {
                Reward::Brochure(minion) => {
                    if minion {
                        g.buff(x, 2, 2);
                    } else if g.e[x].f.kind == "spell" {
                        g.e[x].discount += 1;
                    }
                    continue;
                }
                Reward::ChooseBoth(upgrade) => {
                    if upgrade {
                        g.e[x].both_choices = true;
                    }
                    continue;
                }
                Reward::GiveSpells => {
                    if g.e[x].f.kind == "spell" {
                        g.p[i].hand.retain(|&y| y != x);
                        g.retire_hand_entry(i, x);
                        g.e[x].known = true;
                        g.give(1 - i, x);
                    }
                    continue;
                }
                Reward::Expensive(finale) => {
                    if finale {
                        g.e[x].discount += 1;
                    }
                    continue;
                }
                Reward::Slimes => {
                    if g.e[x].f.kind == "spell" {
                        g.make_slime(i, x)?;
                    }
                    continue;
                }
                Reward::Edwin(entry) => {
                    let body = history::chronicle::edwin(self.source, entry);
                    g.p[i].follow.push((x, body));
                    continue;
                }
                Reward::FillCopies => {
                    for _ in 0..g.p[i].hand_space() {
                        g.copy_to_hand(i, x)?;
                    }
                    continue;
                }
                Reward::RelicDiscount(n) => {
                    g.e[x].discount += n;
                    continue;
                }
                Reward::SetCost(n) => {
                    g.e[x].set_cost(n);
                    continue;
                }
                Reward::OneCostMinion
                | Reward::Guide
                | Reward::Solo
                | Reward::Added
                | Reward::DistinctSecrets
                | Reward::Melon => continue,
                Reward::Burndown => {
                    g.p[i].burning.push((x, 3, false));
                    continue;
                }
                Reward::DiscardSpells | Reward::DiscardMinions => {
                    let kind = if matches!(self.reward, Reward::DiscardMinions) {
                        "minion"
                    } else {
                        "spell"
                    };
                    if g.e[x].f.kind == kind {
                        g.discard_hand_card(i, x)
                    }
                    continue;
                }
                Reward::DiscountKind(kind, n) => {
                    if g.e[x].f.kind == kind {
                        g.e[x].discount += n;
                    }
                    continue;
                }
                Reward::DiscountThree => {
                    g.e[x].discount += 3;
                    continue;
                }
                Reward::HighestSpellCost | Reward::SummonSpellCost => {
                    g.summon_from_tier(i, g.e[x].local_cost(), 1)?;
                    continue;
                }
                _ => {}
            }
            if matches!(self.reward, Reward::Rattles) {
                g.reactions.push_back(Reaction::DrawnRattle(i, x, entry));
                continue;
            }
            if matches!(
                self.reward,
                Reward::Typed | Reward::Protoss | Reward::Overload
            ) {
                continue;
            }
            if matches!(self.reward, Reward::Security) {
                g.set_stats(x, 5, 5);
                g.e[x].set_cost(5);
                continue;
            }
            if matches!(self.reward, Reward::SetMinions | Reward::MinionsAtTwo) {
                if g.e[x].f.kind == "minion" {
                    g.set_stats(x, 2, 2);
                    if matches!(self.reward, Reward::MinionsAtTwo) {
                        g.e[x].set_cost(2);
                    }
                }
                continue;
            }
            if matches!(self.reward, Reward::Lock) {
                let lock = &mut g.e[x].locked_until[i];
                *lock = (*lock).max(g.p[i].turns_started + 2);
            } else {
                options.push((g.e[x].name(), x));
            }
        }
        g.offer_for(i, Choice::DrawReward(self.reward), self.source, options);
        Ok(())
    }
    pub(super) fn draw(self: Box<Self>, g: &mut Duel) {
        self.attempt(g, false);
    }
    pub(super) fn replacement(self: Box<Self>, g: &mut Duel) {
        self.attempt(g, true);
    }
    fn attempt(mut self: Box<Self>, g: &mut Duel, replacement: bool) {
        let i = if matches!(self.reward, Reward::Exchange | Reward::HighNoon) && self.remaining == 0
        {
            1 - self.owner
        } else {
            self.owner
        };
        // The cast, if any, takes the continuation until its replacement arrives.
        let reward = self.reward;
        let remaining = self.remaining;
        if !replacement
            && (matches!(reward, Reward::PerNonMinion(_))
                || (matches!(reward, Reward::RefreshSpells) && g.p[i].hand_space() > 0))
        {
            if let Some(&x) = g.p[i].deck.first() {
                self.roots.push((x, 0));
            }
        }
        let mut pending = Some(self);
        let drawn = match reward {
            _ if replacement => g.draw_for(i, &mut pending),
            Reward::Slimes
            | Reward::Guide
            | Reward::ChooseBoth(_)
            | Reward::Brochure(_)
            | Reward::Solo
            | Reward::Added
            | Reward::DistinctSecrets
            | Reward::OneCostMinion
            | Reward::Melon
            | Reward::Expensive(_) => {
                let group = pending.as_mut().unwrap();
                let selected = g.select_tutor(i, None, |e| match reward {
                    Reward::Brochure(minion) => e.f.kind == if minion { "minion" } else { "spell" },
                    Reward::ChooseBoth(_) => e.combined_branch().is_some(),
                    Reward::Slimes => e.f.kind == "spell" && e.local_cost() >= 5,
                    Reward::Guide => {
                        e.f.kind == "spell"
                            && e.f.school == if remaining == 1 { "holy" } else { "shadow" }
                    }
                    Reward::Solo => e.f.kind == ["weapon", "minion", "spell"][remaining as usize],
                    Reward::Added => !e.original_for(i),
                    Reward::Expensive(_) => e.local_cost() >= 6,
                    Reward::DistinctSecrets => {
                        matches!(e.f.card.play, Effect::Secret(_))
                            && !group.copies.iter().any(|c| c.name() == e.name())
                    }
                    Reward::OneCostMinion => e.f.kind == "minion" && e.local_cost() == 1,
                    Reward::Melon => {
                        e.f.kind == "minion" && e.local_cost() == 10 - i32::from(remaining)
                    }
                    _ => unreachable!(),
                });
                if let Some(x) = selected {
                    if matches!(reward, Reward::DistinctSecrets) {
                        group.copies.push(g.e[x].physical_copy());
                    }
                    g.draw_card(i, x, &mut pending);
                }
                selected
            }
            Reward::Spells(finale) => {
                let selected = g.select_tutor(i, None, |e| e.f.kind == "spell");
                if let Some(x) = selected {
                    if finale {
                        let group = pending.as_mut().unwrap();
                        group.copies.push(g.e[x].physical_copy());
                        group.roots.push((x, 0));
                    }
                    g.draw_card(i, x, &mut pending);
                    if finale {
                        if let Some(group) = pending.as_mut() {
                            group.roots.last_mut().unwrap().1 = g.e[x].residence;
                        }
                    }
                }
                selected
            }
            Reward::HighestSpellCost => g.tutor_matching(i, true, |e| e.f.kind == "spell"),
            Reward::SummonSpellCost => {
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.name() != "VAC_431")
            }
            Reward::Overload => {
                g.tutor_matching(i, false, |e| book().overload_ids.contains(e.name()))
            }
            Reward::Protoss => g.tutor_matching(i, false, |e| protoss::member(e.name())),
            Reward::MinionsAtTwo => g.tutor_matching(i, false, |e| e.f.kind == "minion"),
            Reward::Security => {
                g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.name() != "YOG_510")
            }
            Reward::Typed => g.tutor(
                i,
                Some(mechs::TYPES[mechs::TYPES.len() - 1 - remaining as usize]),
                false,
            ),
            _ => g.draw_for(i, &mut pending),
        };
        if let Some(mut group) = pending {
            if let Some(x) = drawn.filter(|x| g.p[i].hand.contains(x)) {
                group.arrivals.push((x, g.e[x].residence));
            }
            g.reactions.push_back(Reaction::DrawGroup(group));
        }
    }
}

pub(super) fn smokescreen(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, i, id, 5, Reward::Rattles)
}
pub(super) fn judgment(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, i, id, 3, Reward::SetMinions)
}
pub(super) fn mimic(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, 1 - i, id, 2, Reward::Copy)
}
pub(super) fn forward(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, i, id, 2, Reward::Discount)
}
pub(super) fn bribe(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, i, id, 3, Reward::Give)
}
pub(super) fn lock(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    Group::start(g, i, id, 2, Reward::Lock)
}
