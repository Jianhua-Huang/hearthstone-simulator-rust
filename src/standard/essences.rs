//! Adjoining cards are captured at submission, before a draw can change the block.
use super::*;

pub(super) const NAMES: [Name; 6] = [
    "CATA_EVENT_110t2",
    "CATA_EVENT_110t3",
    "CATA_EVENT_110t4",
    "CATA_EVENT_110t5",
    "CATA_EVENT_110t6",
    "CATA_EVENT_110t7",
];

impl Duel {
    pub(super) fn capture_adjoining(&mut self, i: Seat, slot: usize, family: &[Name]) {
        let hand = &self.p[i].hand;
        let belongs = |x: Id| family.contains(&self.e[x].name());
        let start = hand[..slot]
            .iter()
            .rposition(|&x| !belongs(x))
            .map_or(0, |k| k + 1);
        let end = slot + 1 + hand[slot + 1..].iter().take_while(|&&x| belongs(x)).count();
        self.adjoining = hand[start..end]
            .iter()
            .copied()
            .filter(|&x| x != hand[slot])
            .map(|x| (x, self.e[x].residence, self.e[x].name()))
            .collect();
    }
    pub(super) fn cast_adjoining(&mut self, i: Seat, x: Id, entry: i32, face: Name) -> Checked {
        let Some(slot) = self.p[i].hand.iter().position(|&id| id == x) else {
            return Ok(());
        };
        if self.e[x].residence != entry || self.e[x].name() != face {
            return Ok(());
        }
        let crew = history::wave::CREW.contains(&face);
        if crew && self.p[i].board.len() == 7 {
            return Ok(());
        }
        self.p[i].hand.remove(slot);
        self.retire_hand_entry(i, x);
        self.check_area_quests(i);
        if crew {
            self.recruit(i, i, x, usize::MAX)
        } else {
            self.automatic_spell(i, x)
        }
    }
}

pub(super) fn cast(
    g: &mut Duel,
    Play {
        i,
        id,
        t,
        hand_neighbors,
        ..
    }: Play,
) -> Checked {
    match g.e[id].name() {
        "CATA_EVENT_110t2" => g.ability_damage(i, id, t, g.spell(i, 8)),
        "CATA_EVENT_110t3" => {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::DrawSpell));
            }
        }
        "CATA_EVENT_110t4" => g.p[i].refresh_mana(8),
        "CATA_EVENT_110t5" => g.gain_armor(i, 12),
        "CATA_EVENT_110t6" => g.perform(i, id, Effect::Summon("CATA_EVENT_110t6t"), usize::MAX)?,
        "CATA_EVENT_110t7" => {
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 4), false), usize::MAX)?
        }
        _ => return Err(5),
    }
    // Generated casts and children cannot adopt a new group. The first
    // resolution consumes the original references, including stale entries.
    if hand_neighbors.is_some() {
        for (x, entry, c) in g.adjoining.drain(..) {
            g.reactions.push_back(Reaction::Adjoining(i, x, entry, c));
        }
    }
    Ok(())
}
