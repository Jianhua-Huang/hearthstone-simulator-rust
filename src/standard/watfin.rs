//! Only the acting player sees the presented faces. A coincidentally
//! unchanged name or tribe still awards the original marked selection.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Change {
    Cost,
    Attack,
    Health,
    Tribe(Name),
    Label(Name),
}

#[derive(Clone, Copy)]
pub(super) struct Offer {
    order: i32,
    answer: usize,
    change: Change,
}

pub(super) fn discover(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let pool = if g.e[id].f.parts.is_some() {
        "crafted_watfin"
    } else {
        "watfin"
    };
    let options = g.pick(&format!("{pool}{}", g.role(i) + 1), 3, false)?;
    if options.is_empty() {
        return Ok(());
    }
    let answer = g.rng.below(options.len());
    let change = match g.rng.below(5) {
        0 => Change::Cost,
        1 => Change::Attack,
        2 => Change::Health,
        3 => Change::Tribe(amalgam::TYPES[g.rng.below(amalgam::TYPES.len())]),
        _ => {
            let labels = &book().watfin_names;
            Change::Label(labels[g.rng.below(labels.len())])
        }
    };
    g.names(
        Choice::Watfin(Offer {
            order: g.e[id].order,
            answer,
            change,
        }),
        id,
        options,
    );
    Ok(())
}

impl Offer {
    pub(super) fn present(&self, index: usize, name: Name, v: &mut Vec<i64>) {
        let f = &book().faces[name];
        let (mut cost, mut attack, mut health) = (f.cost, f.atk, f.hp);
        let mut label = book().watfin_labels[name];
        let mut tribes: Vec<_> = f.tribes.split(',').filter(|&t| t != "-").collect();
        if index == self.answer {
            match self.change {
                Change::Cost => cost = (cost - 1).max(0),
                Change::Attack => attack += 1,
                Change::Health => health += 1,
                Change::Label(s) => label = s,
                Change::Tribe(t) => {
                    if !tribes.contains(&"all") && !tribes.contains(&t) {
                        tribes.push(t)
                    }
                }
            }
        }
        tribes.sort_unstable();
        v.extend([
            i64::from(cost),
            attack,
            health,
            i64::from(code(label)),
            i64::from(code(&tribes.join(","))),
        ]);
    }

    pub(super) fn deliver(
        &self,
        g: &mut Duel,
        i: Seat,
        source: Id,
        index: usize,
        name: Name,
    ) -> Checked<Id> {
        let x = g.alloc(name)?;
        if index == self.answer {
            match self.change {
                Change::Cost => g.e[x].discount += 1,
                Change::Attack => g.buff(x, 1, 0),
                Change::Health => g.buff(x, 0, 1),
                Change::Label(s) => g.e[x].extra_mut().display_name = Some(s),
                Change::Tribe(t) => {
                    if !g.e[x].tribe(t) {
                        g.e[x].added_tribe = Some(t);
                    }
                }
            }
        }
        g.give(i, x);
        if index == self.answer {
            g.reactions
                .push_back(Reaction::WatfinReward(source, self.order));
        }
        Ok(x)
    }
}
