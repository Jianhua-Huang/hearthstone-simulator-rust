//! Permanent Leyline upgrades belong to the caster. An extra effect is a
//! new request in the same cast, never another spell start or payment.
use super::*;

#[derive(Clone, Default)]
pub(super) struct Upgrades {
    pub discount: i32,
    power: i32,
    extra: i32,
}

const FAMILY: [Name; 3] = ["MEND_500", "MEND_502", "MEND_504"];

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "MEND_500" | "MEND_502" | "MEND_504" => Card::script(cast),
        "MEND_501" => Card::script(|g, Play { i, .. }| {
            g.p[i].leyline.discount += 1;
            Ok(())
        })
        .on(Window::Death, Effect::GainLeyline),
        "MEND_503" => Card::script(|g, Play { i, .. }| {
            g.p[i].leyline.extra += 1;
            Ok(())
        }),
        "MEND_505" => Card::script(|g, Play { i, id, .. }| {
            for c in ["MEND_504", "MEND_500", "MEND_502"] {
                g.gain(i, c)?;
            }
            g.names(
                Choice::Leyline,
                id,
                vec!["MEND_505t", "MEND_505t2", "MEND_505t3"],
            );
            Ok(())
        }),
        "MEND_506" => Card::script(|g, Play { i, .. }| {
            g.p[i].leyline.power += 1;
            Ok(())
        }),
        _ => return None,
    })
}

impl Upgrades {
    pub(super) fn choose(&mut self, c: Name) -> Checked {
        match c {
            "MEND_505t" => self.extra += 1,
            "MEND_505t2" => self.discount += 2,
            "MEND_505t3" => self.power += 2,
            _ => return Err(5),
        }
        Ok(())
    }
    pub(super) fn reduction(&self, name: Name) -> i32 {
        if FAMILY.contains(&name) {
            self.discount
        } else {
            0
        }
    }
}

fn cast(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let upgrades = &g.p[i].leyline;
    let next = match g.e[id].name() {
        "MEND_500" => Reaction::Effect(i, id, Effect::ExcessDamage(4 + upgrades.power)),
        "MEND_502" => Reaction::Effect(i, id, Effect::SummonTier(6 + upgrades.power, 1)),
        "MEND_504" => Reaction::DrawReduced(i, 1 + upgrades.power),
        _ => return Err(5),
    };
    for _ in 0..=upgrades.extra {
        g.reactions.push_back(next.clone());
    }
    Ok(())
}

impl Duel {
    pub(super) fn gain_leyline(&mut self, i: Seat) -> Checked {
        let name = FAMILY[self.rng.below(FAMILY.len())];
        self.gain(i, name)?;
        Ok(())
    }
    pub(super) fn excess_damage(&mut self, i: Seat, id: Id, n: i32) {
        let j = 1 - i;
        if let Some(x) = self.random_minion(j, 0) {
            // Immune to Spell Damage, but source multipliers still apply.
            // Partition before either recipient's shield or damage modifiers.
            let budget = i64::from(n) * i64::from(self.spell_factor(i));
            let hit = budget.min(self.e[x].hp);
            self.ability_damage(i, id, x, hit);
            if hit < budget {
                self.ability_damage(i, id, self.p[j].hero, budget - hit);
            }
        }
    }

    pub(super) fn summon_from_tier(&mut self, i: Seat, tier: i32, count: usize) -> Checked {
        // The catalogue enumerates all printed tiers, including those above
        // ten. A tier with no candidates consumes no random draw.
        let Some(&key) = book().minion_tiers.get(&tier) else {
            return Ok(());
        };
        for name in self.pick(key, count, true)? {
            self.spawn_by_card(i, i, name, usize::MAX)?;
        }
        Ok(())
    }
}
