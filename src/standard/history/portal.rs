use super::*;

const CHORDS: [Name; 3] = ["PRO_001a", "PRO_001b", "PRO_001c"];
const HORDE: [Name; 6] = [
    "CS2_121", "CS2_179", "EX1_021", "EX1_023", "EX1_110", "EX1_390",
];

impl Duel {
    // The portal is a real 30-card deck. Keep physical demons already inside
    // it, including their buffs. A draw group shares one refill checkpoint.
    pub(in crate::standard) fn settle_portals(&mut self) -> Checked {
        for i in 0..2 {
            let Some(bonus) = self.p[i].extra().portal_bonus else {
                continue;
            };
            let current = &self.p[i].deck;
            let originals = &self.p[i].extra().portal_members;
            if current.len() == 30 && current.iter().all(|x| originals.contains(x)) {
                continue;
            }
            let mut keep: Vec<_> = current
                .iter()
                .copied()
                .filter(|x| originals.contains(x))
                .collect();
            let add = 30 - keep.len();
            for name in self.pick("potion_demon", add, true)? {
                let x = self.alloc(name)?;
                self.buff(x, bonus, bonus);
                keep.push(x);
            }
            self.rng.shuffle(&mut keep);
            self.p[i].extra_mut().portal_members = keep.clone();
            self.p[i].deck = keep;
        }
        Ok(())
    }
    pub(in crate::standard) fn grow_portal(&mut self, i: Seat) {
        if let Some(n) = self.p[i].extra().portal_bonus {
            self.p[i].extra_mut().portal_bonus = Some(n + 2);
            for &x in &self.p[i].deck {
                self.e[x].gain_stats(2, 2);
            }
        }
    }
}
pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "GDB_145" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().portal_bonus.is_none() {
                g.p[i].deck.clear();
                g.p[i].extra_mut().portal_bonus = Some(0);
                g.settle_portals()?;
            }
            Ok(())
        }),
        "PRO_001" => Card::script(|g, Play { i, .. }| {
            for owner in [i, 1 - i] {
                let c = CHORDS[g.rng.below(CHORDS.len())];
                g.gain(owner, c)?;
            }
            Ok(())
        }),
        "PRO_001a" => Card::script(|g, Play { i, .. }| {
            let n = 3 + g.rng.below(3);
            for _ in 0..n {
                g.spawn_by_card(i, i, "PRO_001at", usize::MAX)?;
            }
            Ok(())
        }),
        "PRO_001b" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 4));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Draw(1)));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "PRO_001c" => Card::script(|g, Play { i, .. }| {
            let c = HORDE[g.rng.below(HORDE.len())];
            g.spawn_by_card(i, i, c, usize::MAX)
        }),
        "EX1_390" => Card {
            attack_bonus: cards::AttackBonus::Damaged(3),
            ..Card::default()
        },
        "CS2_121" | "CS2_179" | "EX1_021" | "EX1_023" | "PRO_001at" => Card::default(),
        _ => return None,
    })
}
