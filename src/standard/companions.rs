//! Animal Companions keep three independent positions. A replacement changes
//! future summons for this player only, including calls from borrowed effects.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Random,
    All,
    Choose,
}

#[derive(Clone)]
pub(super) struct Companions {
    tier: i32,
    members: [Name; 3],
    extra: usize,
}

impl Default for Companions {
    fn default() -> Self {
        Self {
            tier: 3,
            members: ["NEW1_034", "NEW1_033", "NEW1_032"],
            extra: 0,
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "MEND_300" => Card::script(|g, Play { i, .. }| {
            g.replace_companions(i, 1)?;
            g.draw(i);
            Ok(())
        }),
        "MEND_303" => Card::script(|g, Play { i, .. }| g.replace_companions(i, 1)),
        "MEND_307" => Card::script(|g, Play { i, id, .. }| {
            g.replace_companions(i, 2)?;
            g.companions(i, id, Mode::Choose);
            Ok(())
        }),
        "MEND_304" => Card::script(|g, Play { i, .. }| {
            g.p[i].companions.extra += 1;
            Ok(())
        }),
        "CORE_NEW1_031" => Card::play(Effect::Companions(Mode::Random)),
        "CORE_OG_211" => Card::play(Effect::Companions(Mode::All)),
        "MEND_301" => Card::play(Effect::Companions(Mode::Choose)),
        "EDR_853" => Card::default().on(Window::SpellFinish, Effect::Companions(Mode::Random)),
        _ => return None,
    })
}

impl Duel {
    fn replace_companions(&mut self, i: Seat, increment: i32) -> Checked {
        // Every role starts at three; an empty replacement retains its tier
        // for the next upgrade. Sources are cheaper than all possible tiers.
        let tier = self.p[i].companions.tier + increment;
        let mut members = [""; 3];
        let key = format!("cycle{tier}");
        if let Some(pool) = book().pools.get(key.as_str()) {
            let beasts: Vec<_> = pool
                .iter()
                .copied()
                .filter(|c| {
                    book().faces[c]
                        .tribes
                        .split(',')
                        .any(|t| matches!(t, "beast" | "all"))
                })
                .collect();
            if !beasts.is_empty() {
                for slot in &mut members {
                    *slot = beasts[self.rng.below(beasts.len())];
                }
            }
        } else if tier <= 10 {
            return Err(5);
        }
        let pack = &mut self.p[i].companions;
        pack.tier = tier;
        pack.members = members;
        Ok(())
    }

    pub(super) fn companions(&mut self, i: Seat, id: Id, mode: Mode) {
        let Companions { members, extra, .. } = self.p[i].companions;
        let mut count = extra;
        match mode {
            Mode::Choose => self.offer_for(
                i,
                Choice::Companion,
                id,
                members.into_iter().map(|name| (name, 0)).collect(),
            ),
            Mode::All => {
                for name in members {
                    if !name.is_empty() {
                        self.reactions
                            .push_back(Reaction::Effect(i, id, Effect::Summon(name)));
                    }
                }
            }
            Mode::Random => count += 1,
        }
        // Freeze the family now. Sample each extra only when it actually
        // resolves, after previous summons and their reactions.
        for _ in 0..count {
            self.reactions
                .push_back(Reaction::RandomCompanion(i, members));
        }
    }

    pub(super) fn summon_companion(&mut self, i: Seat, name: Name) -> Checked {
        if !name.is_empty() {
            self.spawn_by_card(i, i, name, usize::MAX)?;
        }
        Ok(())
    }
}
