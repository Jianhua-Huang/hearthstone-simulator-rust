use super::*;

impl Duel {
    pub(in crate::standard) fn swap_dancer(
        &mut self,
        i: Seat,
        id: Id,
        k: usize,
        linked: Option<Id>,
    ) -> Checked {
        let live = self.p[i].board.iter().position(|&x| x == id);
        if live.is_none() && (self.p[i].board.len() == 7 || !self.p[i].grave.contains(&id)) {
            return Ok(());
        }
        let x = match linked {
            Some(x) if self.p[i].hand.contains(&x) && self.e[x].f.kind == "minion" => x,
            Some(_) => return Ok(()),
            None => {
                let Some(x) = self.random_hand_minion(i) else {
                    return Ok(());
                };
                x
            }
        };
        self.p[i].hand.retain(|&y| y != x);
        self.retire_hand_entry(i, x);
        self.p[i].grave.retain(|&y| y != id);
        self.return_minion(i, id, i, 0)?;
        self.recruit_with(i, i, x, live.unwrap_or(k), |g, y| {
            if linked.is_none() {
                g.e[y].flags |= DRAIN
            }
        })
    }

    pub(in crate::standard) fn recall_discard(&mut self, i: Seat, k: usize) -> Checked {
        let rows: Vec<_> = self.p[i]
            .extra()
            .discarded_cards
            .iter()
            .filter(|r| r.face.kind == "minion")
            .map(|r| r.face.name)
            .collect();
        if self.p[i].board.len() < 7 && !rows.is_empty() {
            let name = rows[self.rng.below(rows.len())];
            self.spawn_by_card(i, i, name, k)?;
        }
        Ok(())
    }

    // Use the printed abilities of the donor. Never run its battlecry or
    // transfer an unrelated board attachment from an earlier incarnation.
    pub(in crate::standard) fn inherit_printed(
        &mut self,
        i: Seat,
        id: Id,
        f: &'static Face,
        fire: bool,
    ) -> Checked {
        if !self.living(i, id) {
            return Ok(());
        }
        if !f.has_printed_rattle() {
            return Err(5);
        }
        let mut effects = Vec::new();
        Piece::new(f).capture_rattles(id, &mut effects);
        if fire && !self.rattles_blocked() {
            let Some(pos) = self.p[i].board.iter().position(|&x| x == id) else {
                return Ok(());
            };
            for &body in &effects {
                self.reactions.push_back(Reaction::GrantedDeath(
                    i,
                    id,
                    pos + 1,
                    self.neighbors(i, pos),
                    self.order,
                    body,
                ));
            }
        }
        self.e[id].extra_mut().granted_rattles.extend(effects);
        Ok(())
    }

    fn rattle_donor(&mut self, i: Seat) -> Option<&'static Face> {
        let rows: Vec<_> = self.p[i]
            .deaths
            .iter()
            .copied()
            .filter(|f| f.printed_death)
            .collect();
        (!rows.is_empty()).then(|| rows[self.rng.below(rows.len())])
    }
}

fn consume(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t != 0 && g.living(i, t) {
        let name = g.e[t].name();
        g.destroy_by(id, t);
        if g.living(i, id) {
            if g.rule_name(id) == "LOOT_161" {
                g.e[id]
                    .extra_mut()
                    .granted_rattles
                    .push(Effect::SummonPair(name));
            } else {
                g.e[id].extra_mut().returns.push(name);
            }
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "ETC_071" => Card::default().on(Death, Orchestra),
        "ETC_329" => Card::default().on(Death, SwapDancer),
        "UNG_830" => Card::default().on(Death, RecallDiscard),
        "LOOT_161" => Card::script(consume)
            .target(Target::FriendlyIfAny)
            .on(Death, None),
        "WORK_042" => Card::script(consume)
            .target(Target::FriendlyIfAny)
            .on(End, SummonDiscoveries),
        "UNG_900" => Card::default().on(OtherSummoned, None),
        "ICC_098" => Card::script(|g, Play { i, .. }| {
            let rows: Vec<_> =
                g.p.iter()
                    .flat_map(|p| &p.deaths)
                    .filter(|f| f.printed_death)
                    .map(|f| f.name)
                    .collect();
            if !rows.is_empty() {
                let name = rows[g.rng.below(rows.len())];
                g.gain(i, name)?;
            }
            Ok(())
        }),
        "RLK_531" => Card::script(|g, Play { i, .. }| {
            let rows: Vec<_> = g.p[i]
                .deaths
                .iter()
                .filter(|f| f.tribes.split(',').any(|t| matches!(t, "undead" | "all")))
                .map(|f| f.name)
                .collect();
            if !rows.is_empty() && g.p[i].board.len() < 7 {
                let name = rows[g.rng.below(rows.len())];
                g.spawn_group(i, i, name, usize::MAX, |g, x| {
                    g.e[x].flags |= REBORN;
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "TOY_383" => Card::script(|g, Play { i, .. }| {
            let rows = g.sample(&g.p[i].deaths.clone(), 5);
            let before = g.p[i].deck.len();
            for f in rows {
                if g.p[i].deck.len() == 99 {
                    break;
                }
                let x = g.alloc(f.name)?;
                g.e[x].set_cost(0);
                g.e[x].copied = true;
                if g.p[i].crystal_core {
                    g.e[x].apply_crystal_base()
                }
                let pos = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(pos, x);
                g.shuffled_card(i, x);
            }
            if g.p[i].deck.len() > before {
                g.note_shuffle(i)
            }
            Ok(())
        }),
        "REV_310" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) =
                g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.f.printed_death)
            {
                g.inherit_printed(i, id, g.e[x].f, false)?;
            }
            Ok(())
        }),
        "ETC_428" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].corpses >= 5 {
                if let Some(f) = g.rattle_donor(i) {
                    g.spend_corpses(i, 5);
                    g.inherit_printed(i, id, f, true)?;
                }
            }
            Ok(())
        }),
        "SCH_162" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.spawn_group(i, i, "SCH_162t", usize::MAX, |g, x| {
                    if let Some(f) = g.rattle_donor(i) {
                        g.inherit_printed(i, x, f, false)?;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "SCH_162t" => Card::default(),
        _ => return Option::None,
    })
}
