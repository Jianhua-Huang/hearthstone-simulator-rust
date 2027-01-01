use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "DMF_068" | "GVG_088" | "TRL_532" => Card::default(), // attack_redirect
        "TRL_535" | "VAC_501" => Card::default(),             // damage_recipient
        "TOY_511" => Card::default().on(Window::OtherSummoned, Effect::None),
        _ => return None,
    })
}

impl Duel {
    pub(in crate::standard) fn attack_redirect(
        &mut self,
        i: Seat,
        id: Id,
        mut t: Id,
    ) -> Checked<Id> {
        if self.side(t) == i {
            return Ok(t);
        }
        let ogre = (matches!(
            self.e[id].name(),
            "DMF_068" | "GVG_088" | "WW_418" | "AT_088" | "GVG_065" | "GVG_066"
        ) && !self.e[id].silent)
            || (self.e[id].f.kind == "minion"
                && (0..2).any(|owner| self.aura_active(owner, Aura::MisguidedMinions)));
        if ogre && self.rng.below(2) == 1 {
            let mut others = self.characters(1 - i);
            others.retain(|&x| x != t && self.e[x].hp > 0);
            if !others.is_empty() {
                t = self.random_target(others)?;
            }
        }
        if self.e[t].name() == "TRL_532" && !self.e[t].silent && self.rng.below(2) == 1 {
            let mut others = self.characters(1 - i);
            others.extend(self.characters(i));
            others.retain(|&x| x != t && x != id && self.e[x].hp > 0);
            if !others.is_empty() {
                t = self.random_target(others)?;
            }
        }
        Ok(t)
    }

    // Resolve once per packet before shields, poison, lethal credit and other
    // receipts. Adjacent protectors must not bounce a single hit in a cycle.
    pub(in crate::standard) fn damage_recipient(&mut self, mut x: Id, n: i64) -> Id {
        if !self.has_damage_redirect || n <= 0 || self.e[x].dormant > 0 {
            return x;
        }
        let mut i = self.side(x);
        if x == self.p[i].hero
            && i == self.active
            && self.p[i].board.iter().any(|&y| {
                let e = &self.e[y];
                e.name() == "VAC_501" && e.hp > 0 && !e.silent && e.dormant == 0
            })
        {
            let mut choices = self.characters(1 - i);
            choices.retain(|&y| self.e[y].hp > 0);
            choices.sort_unstable();
            if !choices.is_empty() {
                x = choices[self.rng.below(choices.len())];
                i = 1 - i;
            }
        }
        if x == self.p[i].hero {
            if let Some(&guard) = self.p[i]
                .board
                .iter()
                .filter(|&&y| {
                    let e = &self.e[y];
                    e.name() == "AT_124" && !e.silent && e.hp > 0 && e.dormant == 0
                })
                .min_by_key(|&&y| self.e[y].order)
            {
                return guard;
            }
        }
        if self.e[x].f.kind != "minion" {
            return x;
        }
        let Some(pos) = self.p[i].board.iter().position(|&y| y == x) else {
            return x;
        };
        self.neighbors(i, pos)
            .into_iter()
            .filter(|&y| {
                if y == 0 {
                    return false;
                }
                let e = &self.e[y];
                e.name() == "TRL_535" && !e.silent && e.dormant == 0 && e.hp > 0
            })
            .min_by_key(|&y| self.e[y].order)
            .unwrap_or(x)
    }

    pub(in crate::standard) fn pirate_raid(&mut self, i: Seat, id: Id, entry: i32) -> Checked {
        if !self.living(i, id) || self.e[id].residence != entry || self.e[id].dormant != 0 {
            return Ok(());
        }
        let copies = self.summon_quantity(i);
        for _ in 0..copies {
            if self.p[i].board.len() == 7 {
                break;
            }
            let y = self.alloc(self.e[id].name())?;
            self.e[y] = Piece {
                attacks: 0,
                end_copies: 0,
                copied: true,
                ..self.e[id].physical_copy()
            };
            let prev = self.pirate_copy.replace(y);
            let result = self.summon(i, y, usize::MAX);
            self.pirate_copy = prev;
            result?;
            self.reactions
                .push_back(Reaction::Effect(i, y, Effect::AttackRandom(false)));
            self.reactions
                .push_back(Reaction::DestroyCaptured(i, y, self.e[y].residence));
        }
        Ok(())
    }
}
