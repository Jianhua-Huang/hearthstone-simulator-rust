use super::*;

impl Duel {
    pub(in crate::standard) fn tiny_summon(&mut self, i: Seat, source: Id, k: usize) -> Checked {
        if self.p[i].board.len() >= 7 {
            return Ok(());
        }
        let x = self.alloc(self.e[source].name())?;
        self.e[x] = Piece {
            copied: true,
            cost_origin: self.order,
            ..self.e[source].physical_copy()
        };
        self.set_stats(x, 1, 1);
        self.recruit(i, i, x, k)
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "KAR_114" | "DAL_052" => Card::script(|g, Play { i, id, .. }| {
            let transform = g.rule_name(id) == "DAL_052";
            if !transform && g.p[i].board.len() >= 7 {
                return Ok(());
            }
            let candidates = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| {
                    g.e[x].f.kind == "minion" && (!transform || g.e[x].name() != "DAL_052")
                })
                .collect::<Vec<_>>();
            if !candidates.is_empty() {
                let x = candidates[g.rng.below(candidates.len())];
                if transform {
                    if g.living(i, id) {
                        g.transform_material(id, g.e[x].name(), Some(x))?;
                        g.set_stats(id, 4, 4 + g.e[id].aura_health);
                    }
                } else {
                    g.tiny_summon(i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "LOOT_412" => Card::default().on(Window::Death, TinyFromHand),
        "OG_291" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                let x = g.copy_to_hand(i, t)?;
                g.set_stats(x, 1, 1);
                g.e[x].set_cost(1);
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "TSC_649" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.copy_group(i, t, usize::MAX, |g, x| {
                    g.e[x].flags |= RUSH | WIND | SHIELD
                })?;
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("mech")),
        "DRG_076" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(i, t) {
                g.transform_material(t, g.e[id].name(), Some(id))?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "MAW_000" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) && g.living(i, t) {
                g.transform_material(id, g.e[t].name(), Some(t))?;
            }
            Ok(())
        })
        .target(Target::FriendlyImp),
        "LOOT_375" | "ONY_009" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.len() < 7 {
                let beast = g.rule_name(id) == "ONY_009";
                if let Some(x) = g.select_tutor(i, Option::None, |e| {
                    e.f.kind == "minion"
                        && if beast {
                            e.tribe("beast") && e.local_cost() <= 5
                        } else {
                            e.local_cost() <= 4
                        }
                }) {
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "ULD_288" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                let e = &g.e[x];
                if e.f.kind == "minion"
                    && !e.silent
                    && (e.f.printed_death || !e.extra().granted_rattles.is_empty())
                {
                    g.set_stats(x, 1, 1);
                    g.e[x].set_cost(1);
                }
            }
            Ok(())
        }),
        "GIL_837" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deck.iter().all(|&x| g.e[x].f.cost % 2 == 1) {
                for x in g.minions(i) {
                    if x != id {
                        g.buff(x, 0, g.e[x].hp);
                    }
                }
            }
            Ok(())
        }),
        "AT_104" => Card::script(|g, Play { i, .. }| {
            if g.joust_cost(i) > g.joust_cost(1 - i) {
                g.heal(i, g.p[i].hero, 7);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
