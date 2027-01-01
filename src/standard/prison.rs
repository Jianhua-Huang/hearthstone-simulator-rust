//! A location's final discard can arrive after its deathrattle has created
//! the recipients. Keep occurrences on the duel, never on the visible face.
use super::*;
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Discard {
    source: (Id, i32),
    face: Name,
    spell: Option<Arc<Piece>>,
}

// Physical copies inherit the already used occurrences by value.
#[derive(Clone)]
pub(super) struct Playback {
    source: (Id, i32),
    used: Vec<usize>,
}

pub(super) fn discard(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if !g.p[i].hand.contains(&t) {
        return Ok(());
    }
    g.discard_hand_card(i, t);
    let e = &g.e[t];
    let spell = (e.f.kind == "spell").then(|| {
        let mut material = e.physical_copy();
        material.mirror = false;
        material.spell_mirror = false;
        material.temporary = false;
        if material.extra().corrupt_source.is_some() {
            material.extra_mut().corrupt_source = None;
        }
        Arc::new(material)
    });
    g.prison_discards.push(Discard {
        source: (id, g.e[id].order),
        face: e.name(),
        spell,
    });
    // The reward follows ordinary discard reactions, including summoned copies.
    g.summon_then(i, "JAIL_887t3", 1, reactions::GroupReward::None);
    Ok(())
}

impl Duel {
    pub(super) fn release_prison(&mut self, i: Seat, id: Id) -> Checked {
        let source = (id, self.e[id].order);
        self.spawn_group(i, i, "JAIL_887t2", usize::MAX, |g, x| {
            g.e[x].extra_mut().playback = Some(Box::new(Playback {
                source,
                used: vec![],
            }));
            Ok(())
        })
    }

    // Both invocations belong to the original end-turn trigger. A bounce
    // during the first one clears the live card, but not the queued work.
    pub(super) fn queue_playback(&mut self, i: Seat, id: Id, repeat: bool) {
        if let Some(binding) = self.e[id].extra().playback.clone() {
            self.reactions
                .push_back(Reaction::Prison(i, id, self.e[id].order, binding, repeat));
        }
    }
    pub(super) fn play_discard(
        &mut self,
        i: Seat,
        id: Id,
        order: i32,
        mut binding: Box<Playback>,
        repeat: bool,
    ) -> Checked {
        let current = &mut self.e[id];
        let live = if current.order == order
            && current
                .extra()
                .playback
                .as_ref()
                .is_some_and(|p| p.source == binding.source)
        {
            current.extra_mut().playback.as_mut()
        } else {
            None
        };
        if let Some(p) = &live {
            binding.used.clone_from(&p.used);
        }
        let options: Vec<_> = self
            .prison_discards
            .iter()
            .enumerate()
            .filter_map(|(k, d)| {
                (d.source == binding.source && !binding.used.contains(&k)).then_some(k)
            })
            .collect();
        let index = match options.as_slice() {
            [] => return Ok(()),
            [only] => *only,
            _ => options[self.rng.below(options.len())],
        };
        // An accepted attempt consumes its occurrence even when there is no
        // room. Failure rolls the whole candidate state back via apply().
        binding.used.push(index);
        if let Some(p) = live {
            p.used.push(index);
        }
        let discarded = &self.prison_discards[index];
        let spell = discarded.spell.as_deref().map(Piece::physical_copy);
        self.play_generated(i, id, discarded.face, spell)?;
        if repeat {
            self.reactions
                .push_back(Reaction::Prison(i, id, order, binding, false));
        }
        Ok(())
    }
}
