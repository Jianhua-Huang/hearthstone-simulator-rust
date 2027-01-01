//! Excavation uses the current class, including after a hero replacement.
use super::*;

impl Duel {
    pub(super) fn excavate(&mut self, i: Seat) -> Checked {
        self.excavate_with_price(i, false)
    }
    pub(super) fn excavate_with_price(&mut self, i: Seat, free: bool) -> Checked {
        let legendary = match self.class_name(i) {
            "death_knight" => Some("excavate_death_knight"),
            "mage" => Some("excavate_mage"),
            "rogue" => Some("excavate_rogue"),
            "shaman" => Some("excavate_shaman"),
            "warrior" => Some("excavate_warrior"),
            "paladin" => Some("excavate_paladin"),
            "warlock" => Some("excavate_warlock"),
            _ => None,
        };
        let max = if legendary.is_some() { 4 } else { 3 };
        let state = self.p[i].extra_mut();
        let depth = if state.dig_depth >= max || state.dig_depth >= state.dig_max {
            1
        } else {
            state.dig_depth + 1
        };
        state.dig_depth = depth;
        state.dig_max = max;
        state.digs += 1;
        let key = match depth {
            1 => "excavate_tier1",
            2 => "excavate_tier2",
            3 => "excavate_tier3",
            _ => legendary.ok_or(5)?,
        };
        let c = self.pick(key, 1, true)?[0];
        let x = self.gain(i, c)?;
        if free {
            self.e[x].set_cost(0);
        }
        if !self.p[i].extra().bone_piles.is_empty() {
            for c in std::mem::take(&mut self.p[i].extra_mut().bone_piles) {
                self.reactions
                    .push_back(Reaction::Effect(i, 0, Effect::Summon(c)));
            }
        }
        for &x in &self.p[i].board {
            let e = &self.e[x];
            if e.name() == "WW_375" && e.dormant > 0 && !e.silent {
                for _ in 0..2 {
                    self.reactions
                        .push_back(Reaction::AdvanceDormancy(i, x, e.order, e.name()));
                }
            }
        }
        Ok(())
    }

    pub(super) fn ox_offer(&mut self, i: Seat, id: Id, first: Option<Name>) -> Checked {
        let key = self.class_pool(i, "excavate_ox")?;
        let opts = self.pick(key, 3, false)?;
        self.offer_for(
            i,
            Choice::AzeriteOx(first),
            id,
            opts.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }

    fn evolve_inventory(&mut self, i: Seat, id: Id) -> Checked {
        let p = &self.p[i];
        let targets = p
            .hand
            .iter()
            .chain(&p.deck)
            .chain(&p.board)
            .copied()
            .filter(|&x| {
                x != id
                    && self.e[x].f.kind == "minion"
                    && self.e[x].dormant == 0
                    && self.e[x].hp > 0
            })
            .collect::<Vec<_>>();
        for x in targets {
            let cost = self.e[x].f.cost;
            let Some(key) = book().evolution_pool(cost, 3) else {
                continue;
            };
            let Some(&c) = self.pick(key, 1, true)?.first() else {
                continue;
            };
            if self.p[i].board.contains(&x) {
                self.transform_into(x, c)?;
            } else {
                let old = &self.e[x];
                self.e[x] = Piece {
                    face_replaced: true,
                    starting_owner: old.starting_owner,
                    hand_entry_turn: old.hand_entry_turn,
                    residence: old.residence,
                    cost_origin: self.order,
                    ..Piece::new(book().face(c)?)
                };
                if self.p[i].crystal_core {
                    self.e[x].apply_crystal_base();
                }
            }
            self.e[x].set_cost(cost);
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Target::*;
    Some(match name {
        "WW_009" => Card::script(|g, Play { i, t, .. }| {
            g.freeze_target(t);
            g.excavate(i)
        })
        .target(EnemySpellCharacter),
        "WW_002" => Card::play(Effect::Excavate),
        "WW_442" => Card::default().on(Window::Death, Effect::Excavate),
        "DEEP_009" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 8));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Excavate));
            Ok(())
        })
        .target(SpellMinion),
        "WW_001t23" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].extra().digs;
            for c in g.pick("excavate_scorpion", 4, true)? {
                let x = g.gain(i, c)?;
                g.e[x].discount += n.min(g.e[x].f.cost - 1);
            }
            Ok(())
        }),
        "WW_001t25" => Card::script(|g, Play { i, .. }| {
            let (own, enemy) = (g.p[i].hero, g.p[1 - i].hero);
            if g.e[own].hp > 0 && g.e[enemy].hp > 0 {
                let n = g.e[enemy].max.clamp(0, 10);
                g.buff(enemy, 0, -n);
                g.buff(own, 0, n);
                g.resolve_hero_deaths();
            }
            Ok(())
        }),
        "WW_001t26" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.len() >= 7 {
                return Ok(());
            }
            let rows = &g.p[i].deaths;
            let Some(high) = rows.iter().map(|f| f.cost).max() else {
                return Ok(());
            };
            let v = rows
                .iter()
                .filter(|f| f.cost == high)
                .map(|f| f.name)
                .collect::<Vec<_>>();
            let c = v[g.rng.below(v.len())];
            g.spawn_group(i, i, c, usize::MAX, |g, x| {
                g.buff(x, 2, 2);
                g.e[x].flags |= REBORN | DRAIN;
                Ok(())
            })
        }),
        "WW_001t27" => Card::script(|g, Play { i, id, .. }| g.ox_offer(i, id, Option::None)),
        "DEEP_999t4" => Card::script(|g, Play { i, id, .. }| {
            g.buff_stored_minions(i, 3, 3);
            for x in g.minions(i) {
                if x != id {
                    g.buff(x, 3, 3);
                }
            }
            Ok(())
        }),
        "DEEP_999t5" => Card::script(|g, Play { i, id, .. }| g.evolve_inventory(i, id)),
        "WW_001t4" | "WW_001t13" | "WW_001t17" => Card::default(),
        "WW_001t3" | "WW_001t9" | "WW_001t14" | "DEEP_999t3" => {
            Card::script(|g, Play { i, id, .. }| {
                let (prefix, mode) = match g.e[id].name() {
                    "WW_001t3" => ("excavate_2_", Choice::GainAtCost(0)),
                    "WW_001t9" => ("excavate_3_", Choice::GainAtCost(0)),
                    "WW_001t14" => ("excavate_5_", Choice::GainAtCost(0)),
                    _ => ("excavate_shard", Choice::Shard),
                };
                let pool = g.class_pool(i, prefix)?;
                let opts = g.pick(pool, 3, false)?;
                g.names(mode, id, opts);
                Ok(())
            })
        }
        "WW_001t24" => Card::script(|g, Play { i, id, .. }| {
            let c = g.pick("excavate_titans", 1, true)?[0];
            g.perform(i, id, Effect::GainAtOne(c), usize::MAX)
        }),
        "WW_001t" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            Ok(())
        })
        .target(SpellCharacter),
        "WW_001t2" => Card::script(|g, Play { i, id, t, .. }| {
            g.heal_spell(i, t, 3);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Draw(1)));
            Ok(())
        })
        .target(SpellCharacter),
        "WW_001t5" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.spell(i, 3);
            let drains = [
                g.deal_from(i, id, t, n),
                g.deal_from(i, id, g.p[1 - i].hero, n),
            ];
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, drains);
            }
            Ok(())
        })
        .target(SpellMinion),
        "WW_001t7" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(1 - i, t) {
                g.return_minion(1 - i, t, 1 - i, 0)?;
            }
            Ok(())
        })
        .target(EnemyIfAny),
        "WW_001t8" => Card::script(|g, Play { t, .. }| {
            let j = g.side(t);
            if let Some(pos) = g.p[j].board.iter().position(|&x| x == t) {
                let [a, b] = g.neighbors(j, pos);
                for x in [a, t, b] {
                    if x != 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0 {
                        g.buff(x, 1, 2);
                    }
                }
            }
            Ok(())
        })
        .target(SpellMinion),
        "WW_001t11" => Card::script(|g, Play { t, .. }| {
            g.set_stats(t, 6, 7);
            Ok(())
        }),
        "WW_001t12" => Card::play(Effect::EnemySpellWave(3)),
        "WW_001t16" => Card::default().on(Window::Death, Effect::FromPool("cycle2")),
        "WW_001t18" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(i, "GAME_005")?;
            }
            Ok(())
        }),
        "DEEP_999t1" => Card::script(|g, Play { i, id, t, .. }| {
            g.buff(t, 2, 2);
            g.reactions
                .push_back(Reaction::Mage(i, id, mage_chains::Follow::Star(2)));
            Ok(())
        })
        .target(FriendlySpellMinion),
        "DEEP_999t2" => Card::default().on(Window::End, Effect::EnemyEffect(2, true)),
        _ => return Option::None,
    })
}
