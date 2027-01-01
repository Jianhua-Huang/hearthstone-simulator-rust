use super::*;

impl Duel {
    fn swap_board_deck(&mut self, i: Seat, owner: Seat, x: Id) -> Checked {
        if !self.living(i, x) {
            return Ok(());
        }
        let rows: Vec<_> = self.p[owner]
            .deck
            .iter()
            .enumerate()
            .filter_map(|(k, &y)| (self.e[y].f.kind == "minion").then_some(k))
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        let pos = rows[self.rng.below(rows.len())];
        let y = std::mem::replace(&mut self.p[owner].deck[pos], x);
        let slot = self.p[i].board.iter().position(|&z| z == x).ok_or(5)?;
        self.p[i].board.remove(slot);
        self.reset_deck_minion(x);
        if self.p[owner].crystal_core {
            self.e[x].apply_crystal_base();
        }
        self.refresh_team(i);
        self.recruit(i, i, y, slot)
    }

    pub(in crate::standard) fn return_borrowed(&mut self, i: Seat) {
        if self.p[i].extra().borrowed.is_empty() {
            return;
        }
        for (x, entry) in std::mem::take(&mut self.p[i].extra_mut().borrowed) {
            if self.e[x].residence != entry || !self.p[i].hand.contains(&x) {
                continue;
            }
            self.p[i].hand.retain(|&y| x != y);
            self.retire_hand_entry(i, x);
            if self.p[1 - i].deck.len() == 99 {
                self.p[1 - i].bury_destroyed(x);
            } else {
                self.e[x].known = false;
                self.p[1 - i].deck.insert(0, x);
            }
        }
    }

    pub(in crate::standard) fn singleton_opening(&self, i: Seat) -> bool {
        let mut seen = std::collections::HashSet::new();
        self.p[i].original_deck.iter().all(|&c| {
            seen.insert(
                book()
                    .deck_ids
                    .get(c)
                    .copied()
                    .filter(|&k| k != "-")
                    .unwrap_or(c),
            )
        })
    }
}

fn redistribution(g: &mut Duel, _: Play) -> Checked {
    let mut rows = g.all();
    rows.retain(|&x| g.e[x].hp > 0);
    if rows.len() < 2 {
        return Ok(());
    }
    let rows: Vec<_> = rows
        .into_iter()
        .map(|x| (x, g.attack(g.side(x), x)))
        .collect();
    let low = rows.iter().map(|r| r.1).min().unwrap();
    let high = rows.iter().map(|r| r.1).max().unwrap();
    if low == high {
        return Ok(());
    }
    for (old, new) in [(low, high), (high, low)] {
        let ids: Vec<_> = rows
            .iter()
            .filter_map(|&(x, a)| (a == old).then_some(x))
            .collect();
        let x = ids[if ids.len() == 1 {
            0
        } else {
            g.rng.below(ids.len())
        }];
        g.e[x].turn_bonus = 0;
        g.e[x].penalty = 0;
        if g.e[x].extra().until_start_attack != [0; 2] {
            g.e[x].extra_mut().until_start_attack = [0; 2];
        }
        g.e[x].atk = new;
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "BT_323" => Card::script(|g, Play { i, id, .. }| {
            let deck = g.p[i].deck.clone();
            if !deck.is_empty() {
                let rows = g
                    .sample(&deck, 3)
                    .into_iter()
                    .map(|x| (g.e[x].name(), x))
                    .collect();
                g.offer_for(i, Choice::DeckTop(i), id, rows);
            }
            Ok(())
        }),
        "MAW_004" => Card::script(|g, Play { i, id, .. }| g.swap_board_deck(i, 1 - i, id)),
        "RLK_950" => Card::script(|g, Play { i, t, .. }| g.swap_board_deck(1 - i, 1 - i, t))
            .target(Target::EnemyIfAny),
        "GDB_129" => Card::script(|g, Play { i, .. }| {
            if !g.p[1 - i].deck.is_empty() {
                let x = g.p[1 - i].deck.remove(0);
                g.draw_id(i, x);
                if g.p[i].hand.contains(&x) {
                    g.p[i].extra_mut().borrowed.push((x, g.e[x].residence));
                }
            }
            Ok(())
        }),
        "DRG_084" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 2, draws::Reward::Exchange)
        }),
        "TOY_524" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = g.tutor(i, Some("demon"), false) {
                if g.living(i, id) {
                    g.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(Effect::SwapHeld(x));
                }
            }
            Ok(())
        })
        .on(Window::Death, Effect::None),
        "DAL_799" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].restored_health >= 5 && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "VAC_529" => Card::script(|g, Play { i, .. }| {
            let rows: Vec<_> = g.p[i]
                .board
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "location" && g.e[x].dur > 0)
                .collect();
            if !rows.is_empty() && g.p[i].board.len() < 7 {
                let x = rows[g.rng.below(rows.len())];
                let y = g.alloc(g.e[x].name())?;
                g.e[y] = Piece {
                    copied: true,
                    ..g.e[x].physical_copy()
                };
                g.summon(i, y, usize::MAX)?;
            }
            Ok(())
        }),
        "WW_401" => Card::script(|g, Play { i, .. }| {
            if g.singleton_opening(i) {
                for _ in 0..6 {
                    let Some(x) = g.random_hand_minion(1 - i) else {
                        break;
                    };
                    g.e[x].hp -= 2;
                    if g.e[x].hp <= 0 {
                        g.p[1 - i].hand.retain(|&y| x != y);
                        g.retire_hand_entry(1 - i, x);
                        g.p[1 - i].bury_destroyed(x);
                    }
                }
            }
            Ok(())
        }),
        "DED_500" => Card::script(redistribution),
        _ => return None,
    })
}
