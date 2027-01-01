use super::*;

impl Duel {
    pub(in crate::standard) fn stitch_offer(
        &mut self,
        i: Seat,
        id: Id,
        entry: i32,
        selected: Vec<Name>,
    ) -> Checked {
        let tier = [5, 3, 1][selected.len()];
        let key = self.class_pool(i, "amalgam")?;
        let rows = book().pools[key]
            .iter()
            .copied()
            .filter(|&c| c != "TOY_830" && book().faces[c].cost == tier)
            .collect();
        let picks = self.pick_from(rows, 3);
        self.offer_for(
            i,
            Choice::Stitch(entry, selected),
            id,
            picks.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }

    pub(in crate::standard) fn collide_stars(&mut self, i: Seat) {
        while let Some(k) = self.p[i].hand.windows(2).position(|p| {
            matches!(
                (self.e[p[0]].name(), self.e[p[1]].name()),
                ("GDB_118t", "GDB_118t2") | ("GDB_118t2", "GDB_118t")
            )
        }) {
            let a = self.p[i].hand.remove(k);
            let b = self.p[i].hand.remove(k);
            for x in [a, b] {
                self.retire_hand_entry(i, x);
                self.p[i].grave.push(x);
            }
            self.reactions
                .push_back(Reaction::Effect(i, a, Effect::StarCollision));
        }
    }

    pub(in crate::standard) fn tide_spell(&mut self, i: Seat, id: Id) {
        let w = self.p[i].weapon;
        if w != 0 && self.e[w].name() == "TSC_641tc" {
            self.reactions
                .push_back(Reaction::Effect(i, w, Effect::TideBlade));
        }
        for &x in &self.p[i].hand {
            if self.e[x].name() == "TSC_641ta" || self.e[x].extra().tide_ring {
                self.order += 1;
                let mut e = self.e[id].physical_copy();
                e.spell_mirror = false;
                e.extra_mut().tide_ring = true;
                e.set_cost(1);
                e.known = false;
                e.face_replaced = true;
                e.hand_entry_turn = self.e[x].hand_entry_turn;
                e.cost_origin = self.order;
                e.residence = self.order;
                self.e[x] = e;
            }
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "TOY_830" => {
            Card::script(|g, Play { i, id, .. }| g.stitch_offer(i, id, g.e[id].residence, vec![]))
                .on(Window::Death, None)
        }
        "TOY_101" => Card::script(|g, Play { i, id, .. }| {
            let mut opts: Vec<_> = g
                .targets(i, false)
                .into_iter()
                .filter(|&t| owner(t) != i)
                .map(|t| g.at(t))
                .collect();
            let h = g.p[1 - i].hero;
            if !g.board_immune(1 - i, h) {
                opts.insert(0, h);
            }
            if opts.len() <= 3 {
                for x in opts {
                    g.ability_damage(i, id, x, 3);
                }
            } else {
                g.offer_for(
                    i,
                    Choice::Hunter(3),
                    id,
                    opts.into_iter().map(|x| (g.e[x].name(), x)).collect(),
                );
            }
            Ok(())
        }),
        "SCH_351" => Card::script(|g, Play { i, id, .. }| {
            let mut choices = vec![];
            for _ in 0..2 {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let name = g.pick("cycle5", 1, true)?[0];
                g.spawn_group(i, i, name, usize::MAX, |_, x| {
                    choices.push((name, x));
                    Ok(())
                })?;
            }
            if choices.len() == 1 {
                g.e[choices[0].1].fragile = true;
            } else if !choices.is_empty() {
                g.offer_for(i, Choice::Illusion, id, choices);
            }
            Ok(())
        }),
        "GDB_118" => Card::script(|g, Play { i, .. }| {
            let left = g.gain(i, "GDB_118t")?;
            if g.p[i].hand.last() == Some(&left) {
                g.p[i].hand.rotate_right(1);
            }
            g.gain(i, "GDB_118t2")?;
            Ok(())
        }),
        "GDB_118t" | "GDB_118t2" | "TSC_641ta" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "TSC_641" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].progress >= 3 {
                let relics = ["TSC_641ta", "TSC_641tb", "TSC_641tc", "TSC_641td"];
                g.offer_for(
                    i,
                    Choice::Relic,
                    id,
                    relics.into_iter().map(|c| (c, 0)).collect(),
                );
            }
            Ok(())
        }),
        "TSC_641tb" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("azshara_colossal", 1, true)?[0];
            let x = g.gain(i, c)?;
            g.e[x].set_cost(1);
            Ok(())
        }),
        "TSC_641tc" => Card::default(), // spell finish spends a charge
        "TSC_641td" => Card::script(|g, Play { i, .. }| {
            let before = g.p[i].deck.len();
            for name in g.pick("any_spell", 5, true)? {
                if g.p[i].deck.len() == 99 {
                    break;
                }
                let x = g.alloc(name)?;
                g.e[x].set_cost(1);
                let k = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(k, x);
                g.shuffled_card(i, x);
            }
            if g.p[i].deck.len() > before {
                g.note_shuffle(i);
            }
            g.draw_sequence(i, 2)
        }),
        "YOD_027" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            let mana = (g.p[j].max + 1).min(g.p[j].mana_cap) - g.p[j].owed;
            let rows = g.curse_candidates(j, mana.max(0));
            if !rows.is_empty() {
                let x = rows[g.rng.below(rows.len())];
                let due = g.p[j].turns_started + 1;
                g.p[j]
                    .extra_mut()
                    .hand_deadlines
                    .push((due, x, g.e[x].residence, g.e[x].name()));
            }
            Ok(())
        }),
        "BT_026" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::Librams(2));
            Ok(())
        }),
        "BT_025" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 1, 1);
            g.e[t].extra_mut().granted_rattles.push(Gain("BT_025"));
            Ok(())
        })
        .target(Target::SpellMinion),
        _ => return Option::None,
    })
}
