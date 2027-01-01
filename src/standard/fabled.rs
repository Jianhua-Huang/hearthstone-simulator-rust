//! Fabled companions are deck entries, not generated battlecry rewards.
use super::*;
const SISTERS: [Name; 3] = ["TIME_609", "TIME_609t1", "TIME_609t2"];
const FIGHTERS: [Name; 3] = ["TIME_850", "TIME_850t", "TIME_850t1"];
const MEMBERS: [Name; 9] = [
    "TIME_005t1",
    "TIME_005t2",
    "TIME_005t8",
    "TIME_005t3",
    "TIME_005t4",
    "TIME_005t6",
    "TIME_005t5",
    "TIME_005t7",
    "TIME_005t9",
];
pub(super) fn rafaam(c: Name) -> bool {
    matches!(c, "TIME_005" | "TIME_005t9t") || MEMBERS.contains(&c)
}
fn play_rafaam(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let held = g.p[i]
        .hand
        .iter()
        .any(|&x| x != id && rafaam(g.e[x].name()));
    match g.rule_name(id) {
        "TIME_005" => {
            if MEMBERS.iter().all(|c| g.p[i].played_names.contains(c)) {
                // Destruction ends the game even at full health and armor.
                g.finish(i as i32 + 1);
            }
        }
        "TIME_005t2" => {
            let targets: Vec<_> = g.p[i]
                .hand
                .iter()
                .chain(&g.p[i].board)
                .copied()
                .filter(|&x| x != id && rafaam(g.e[x].name()))
                .collect();
            for x in targets {
                g.buff(x, 2, 2);
            }
        }
        "TIME_005t3" => {
            let cards: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| rafaam(g.e[x].name()))
                .collect();
            let picks = g
                .sample(&cards, 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect();
            g.offer_for(i, Choice::TakeFromDeck, id, picks);
        }
        "TIME_005t4" => {
            g.gain_armor(i, 5);
            if held {
                g.gain_armor(i, 5);
            }
        }
        "TIME_005t5" => {
            if held && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
        }
        "TIME_005t6" => {
            for x in g.all() {
                if !rafaam(g.e[x].name()) {
                    g.ability_damage(i, id, x, 6);
                }
            }
            g.deaths()?;
        }
        "TIME_005t8" => g.add_price(i, Price::NextRafaam),
        "TIME_005t9" => {
            for x in g.all() {
                if !rafaam(g.e[x].name()) {
                    g.transform_into(x, "TIME_005t9t")?;
                }
            }
        }
        _ => return Err(5),
    }
    Ok(())
}
pub(super) const FAMILIES: &[(Name, &[Name])] = &[
    ("TIME_005", &MEMBERS),
    ("TIME_890", &["TIME_890t", "TIME_890t2"]),
    ("TIME_852", &["TIME_852t1", "TIME_852t3"]),
    ("TIME_009", &["TIME_009t1", "TIME_009t2"]),
    ("TIME_020", &["TIME_020t2", "TIME_020t1"]),
    ("TIME_619", &["TIME_619t", "TIME_619t2"]),
    ("TIME_211", &["TIME_211t1", "TIME_211t2"]),
    ("TIME_209", &["TIME_209t", "TIME_209t2"]),
    ("TIME_609", &["TIME_609t1", "TIME_609t2"]),
    ("TIME_850", &["TIME_850t", "TIME_850t1"]),
    ("TIME_875", &["TIME_875t", "TIME_875t1"]),
];

pub(super) fn expand(selected: &[Name]) -> Checked<Vec<Name>> {
    // A complete original list can already contain every companion. Do not
    // expand it twice or reorder its physical entries.
    if FAMILIES
        .iter()
        .any(|(_, pair)| pair.iter().any(|c| selected.contains(c)))
    {
        for &(root, pair) in FAMILIES {
            let present = selected.contains(&root);
            if pair
                .iter()
                .any(|c| selected.iter().filter(|id| *id == c).count() != usize::from(present))
            {
                return Err(5);
            }
        }
        return Ok(selected.to_vec());
    }
    let mut result = Vec::with_capacity(30);
    for &c in selected {
        result.push(c);
        if let Some((_, pair)) = FAMILIES.iter().find(|(name, _)| *name == c) {
            result.extend_from_slice(pair);
        }
    }
    Ok(result)
}

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "TIME_005t1" => Card::play(Effect::DrawRafaam).on(Window::Death, Effect::DrawRafaam),
        "TIME_005t7" | "TIME_005t9t" => Card::default(),
        c if rafaam(c) => Card::script(play_rafaam),
        "TIME_009" => Card::script(gelbin),
        "TIME_009t1" => {
            Card::play(Effect::InstallAura(Ongoing::Gnomish, 3)).hand(HandAction::Trade)
        }
        "TIME_009t2" => {
            Card::play(Effect::InstallAura(Ongoing::Mekkatorque, 3)).hand(HandAction::Trade)
        }
        "TIME_020" | "TIME_020t1" => Card::default(),
        "TIME_020t2" | "TIME_020t3" | "TIME_020t4" | "TIME_020t5" => {
            Card::script(|g, Play { i, id, .. }| {
                let demon = match g.e[id].name() {
                    "TIME_020t2" => "TIME_020t2t",
                    "TIME_020t3" => "TIME_020t3t",
                    "TIME_020t4" => "TIME_020t4t",
                    _ => "TIME_020t5t",
                };
                g.spawn_by_card(i, 1 - i, demon, usize::MAX)
            })
        }
        "TIME_020t2t" => Card::default().on(Window::Death, Effect::NextPortal("TIME_020t3")),
        "TIME_020t3t" => Card::default().on(Window::Death, Effect::NextPortal("TIME_020t4")),
        "TIME_020t4t" => Card::default().on(Window::Death, Effect::NextPortal("TIME_020t5")),
        "TIME_020t5t" => Card::default().on(Window::Death, Effect::ReturnBroxigar),
        "TIME_619" | "TIME_619t2" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].name() == "TIME_619t2" {
                g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), true), usize::MAX)?;
            } else if g.p[i].deaths.iter().any(|f| f.name == "TIME_619t") {
                g.spawn_by_card(i, i, "TIME_619t", usize::MAX)?;
            } else {
                g.tutor_matching(i, false, |e| e.name() == "TIME_619t");
            }
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::OfferBoon));
            Ok(())
        }),
        "TIME_619t" => Card::default().on(Window::Death, Effect::BoonSummon),
        "TIME_209" => Card::script(muradin).on(Window::Death, Effect::None),
        "TIME_209t" => Card::default().on(Window::Death, Effect::ShuffleHammer),
        "TIME_209t2" => Card::script(|g, Play { t, .. }| {
            g.e[t].turn_bonus += 2;
            g.e[t].avatar_waves += 1;
            Ok(())
        })
        .target(Target::FriendlySpellCharacter),
        "TIME_609" | "TIME_609t1" | "TIME_609t2" => Card::script(sister),
        "TIME_850" | "TIME_850t" | "TIME_850t1" => {
            Card::default().on(Window::Death, Effect::Fighter(name))
        }
        "TIME_875" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            if let Some(k) = g.p[j]
                .hand
                .iter()
                .position(|&x| g.e[x].name() == "TIME_875t")
            {
                let x = g.p[j].hand.remove(k);
                g.retire_hand_entry(j, x);
                g.p[j].grave.push(x);
                let hero = g.p[j].hero;
                g.e[hero].hp /= 2;
                g.note_hero_health_change(j);
                g.deaths()?;
            }
            Ok(())
        }),
        "TIME_875t" => Card::script(|g, Play { i, id, .. }| {
            // A repeated battlecry still draws, but only the original
            // board presence can return to the deck.
            g.draw(i);
            g.reactions
                .push_back(Reaction::ReturnKing(i, id, g.e[id].residence));
            Ok(())
        }),
        "TIME_875t1" => Card::default().on(Window::AfterAttack, Effect::DrawLegendaries),
        _ => return None,
    })
}
impl Side {
    pub(super) fn note_sister(&mut self, c: Name) {
        if let Some(k) = SISTERS.iter().position(|&x| x == c) {
            self.sisters[k] += 1;
        }
    }
}

// Taking the hammer hides the existing weapon without a destruction event.
// The stat grant survives silence, while the return is a normal deathrattle.
fn muradin(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if !g.living(i, id) || g.e[id].dormant != 0 {
        return Ok(());
    }
    let p = &mut g.p[i];
    let weapon = "TIME_209t";
    let x = if p.weapon != 0 && g.e[p.weapon].name() == weapon && g.e[p.weapon].dur > 0 {
        std::mem::take(&mut p.weapon)
    } else if let Some(k) = p.hand.iter().position(|&x| g.e[x].name() == weapon) {
        let x = p.hand.remove(k);
        g.retire_hand_entry(i, x);
        x
    } else if let Some(k) = p.deck.iter().position(|&x| g.e[x].name() == weapon) {
        p.deck.remove(k)
    } else {
        return Ok(());
    };
    g.e[x].known = false;
    g.consumed.push((id, i, x));
    let (a, h) = (g.e[x].atk, i64::from(g.e[x].dur));
    g.buff(id, a, h);
    let (prior_a, prior_h) = g.e[id].extra().held_hammer.unwrap_or_default();
    g.e[id].extra_mut().held_hammer = Some((prior_a + a, prior_h + h));
    g.e[id].flags |= WIND;
    g.e[id]
        .extra_mut()
        .granted_rattles
        .push(Effect::ReturnHammer(x));
    g.refresh_team(i);
    Ok(())
}
fn gelbin(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let mut seen = Vec::new();
    for x in g.p[i].deck.clone() {
        if g.p[i].area_full() {
            break;
        }
        let e = &g.e[x];
        if seen.contains(&e.name()) {
            continue;
        }
        let (kind, turns) = match e.f.card.play {
            Effect::InstallAura(kind, n) => (kind, n),
            _ if e.name() == "EDR_259e1" && e.extra().stored_material.is_some() => {
                (Ongoing::Ursol, 3)
            }
            _ => continue,
        };
        seen.push(e.name());
        let duration = turns + i32::from(e.extra_aura_turn);
        g.p[i].deck.retain(|&y| y != x);
        g.p[i].grave.push(x);
        g.install_timer(i, x, kind, duration);
    }
    Ok(())
}
fn sister(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let name = g.rule_name(id);
    let repeats = 1 + SISTERS
        .iter()
        .zip(g.p[i].sisters)
        .filter(|(x, _)| **x != name)
        .map(|(_, n)| n)
        .sum::<usize>();
    for _ in 0..repeats {
        let body = match name {
            "TIME_609" => Effect::EnemyDamage(2, true),
            "TIME_609t1" => Effect::ClassDiscover("alleria"),
            _ => Effect::BuffDeckSister,
        };
        g.reactions.push_back(Reaction::Effect(i, id, body));
    }
    Ok(())
}

impl Duel {
    pub(super) fn recruit_fighter(&mut self, i: Seat, k: usize, name: Name) -> Checked {
        let candidates: Vec<_> = self.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| FIGHTERS.contains(&self.e[x].name()))
            .collect();
        if candidates.is_empty() {
            return Ok(());
        }
        let x = candidates[self.rng.below(candidates.len())];
        if self.p[i].board.len() >= 7 {
            return Ok(());
        }
        self.p[i].hand.retain(|&y| x != y);
        self.retire_hand_entry(i, x);
        let count = self.summon_quantity(i);
        let extra = (count > 1).then(|| std::sync::Arc::new(self.e[x].physical_copy()));
        self.summon(i, x, k)?;
        self.reactions
            .push_back(Reaction::FighterReward(i, x, self.e[x].order, name));
        if let Some(material) = extra {
            for offset in 1..count {
                self.reactions.push_back(Reaction::FighterCopy(
                    i,
                    k.saturating_add(offset),
                    name,
                    material.clone(),
                ));
            }
        }
        Ok(())
    }
}
