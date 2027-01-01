use super::*;

impl Duel {
    pub(in crate::standard) fn lure_enemy(&mut self, i: Seat) -> Checked {
        let mut pairs = vec![];
        for x in self.minions(1 - i) {
            if self.e[x].hp <= 0 {
                continue;
            }
            for y in self.minions(i) {
                if self.e[y].name() == "TSC_216" && self.e[y].hp > 0 {
                    pairs.push((x, y));
                }
            }
        }
        if !pairs.is_empty() {
            pairs.sort_unstable();
            let (x, y) = pairs[self.rng.below(pairs.len())];
            self.combat(1 - i, x, y)?;
        }
        Ok(())
    }
    pub(in crate::standard) fn frozen_prey(&mut self, t: Id) {
        let i = 1 - self.side(t);
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "AV_251" && !e.silent && e.hp > 0 && e.dormant == 0 {
                self.reactions
                    .push_back(Reaction::FrozenHit(i, x, t, self.e[t].residence));
            }
        }
        if self.e[t].f.kind != "minion" || self.e[t].hp <= 0 {
            return;
        }
        let owner = 1 - self.side(t);
        for seat in [self.active, 1 - self.active] {
            for &listener in &self.p[seat].board {
                let e = &self.e[listener];
                if listener != t && e.name() == "ICC_289" && !e.silent && e.hp > 0 && e.dormant == 0
                {
                    let mut copy = self.e[t].physical_copy();
                    if seat == owner {
                        copy.extra_mut().copied_from = Some(t);
                    }
                    self.reactions
                        .push_back(Reaction::DrawnCopy(seat, Box::new(copy)));
                }
            }
        }
        if let Some(&source) = self.p[owner].board.iter().find(|&&id| {
            let e = &self.e[id];
            e.name() == "NX2_037" && !e.silent && e.dormant == 0 && e.hp > 0
        }) {
            self.destroy_by(source, t);
        }
    }
    pub(in crate::standard) fn crew_choice(
        &mut self,
        i: Seat,
        id: Id,
        ship: Id,
        order: i32,
        left: usize,
    ) -> Checked {
        let key = self.class_pool(i, "pirate")?;
        let names = self.pick(key, 3, false)?;
        self.offer_for(
            i,
            Choice::Crew(ship, order, left),
            id,
            names.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(in crate::standard) fn digest_parent(&mut self, id: Id) {
        let parent = self.e[id].limb_of;
        if parent == 0 {
            return;
        }
        for p in &self.p {
            for &x in &p.board {
                if self.e[x].order == parent && self.e[x].name() == "TSC_962" && self.e[x].hp > 0 {
                    self.e[x]
                        .extra_mut()
                        .granted_rattles
                        .retain(|e| !matches!(e, Effect::SpitOut(_)));
                }
            }
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "TSC_216" => Card {
            limbs: &[(0, "TSC_216t")],
            ..Card::default()
        },
        "TSC_216t" => Card::default().on(End, LureEnemy),
        "TSC_219" => Card {
            limbs: &[
                (0, "TSC_219t"),
                (1, "TSC_219t2"),
                (3, "TSC_219t3"),
                (4, "TSC_219t4"),
            ],
            ..Card::default().on(Start, GrowStalks)
        },
        "TSC_219t" | "TSC_219t2" | "TSC_219t3" | "TSC_219t4" => Card::default().on(End, StalkShot),
        "TSC_639" => Card {
            limbs: &[(1, "TSC_639t"), (2, "TSC_639t2"), (3, "TSC_639t3")],
            ..Card::default().on(FriendlyDeath, FeedOnDeath)
        },
        "TSC_639t" | "TSC_639t2" | "TSC_639t3" => Card::default(),
        "NX2_037" => Card {
            limbs: &[(0, "NX2_037t"), (2, "NX2_037t2")],
            ..Card::default()
        },
        "NX2_037t" | "NX2_037t2" => Card::default(), // combat damage freezes
        "TSC_950" => Card {
            limbs: &[(0, "TSC_950t"), (2, "TSC_950t2")],
            ..Card::script(|g, Play { i, .. }| {
                for x in g.minions(i) {
                    if matches!(g.e[x].name(), "TSC_950t" | "TSC_950t2") {
                        g.e[x].flags |= RUSH;
                    }
                }
                Ok(())
            })
        },
        "TSC_950t" | "TSC_950t2" => Card::default().on(Death, RegrowHeads),
        "TSC_660" => Card {
            limbs: &[(1, "TSC_660t")],
            ..Card::script(|g, Play { i, id, .. }| {
                let ship = g.p[i]
                    .board
                    .iter()
                    .copied()
                    .find(|&x| g.e[x].name() == "TSC_660t" && g.e[x].limb_of == g.e[id].order)
                    .unwrap_or(0);
                g.crew_choice(i, id, ship, g.e[ship].order, 3)
            })
        },
        "TSC_660t" => Card::default().on(Death, None),
        "TSC_962" => Card {
            limbs: &[(1, "TSC_962t")],
            ..Card::script(|g, Play { i, id, .. }| {
                for x in g.minions(1 - i) {
                    if g.e[x].hp > 0 {
                        let c = g.e[x].name();
                        g.destroy_by(id, x);
                        if g.living(i, id) {
                            g.e[id].extra_mut().granted_rattles.push(SpitOut(c));
                        }
                    }
                }
                Ok(())
            })
            .on(Death, None)
        },
        "TSC_962t" => Card::default().on(Death, DigestParent),
        _ => return Option::None,
    })
}
