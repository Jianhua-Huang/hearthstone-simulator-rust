//! Corpse payment belongs to the effect invocation, including repeated battlecries.
//! Gaining corpses only counts providers still alive when credit is granted.
use super::*;

pub(super) fn devourer(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let (_, [blood, frost, unholy]) = book().devourer[g.rule_name(id)];
    if blood > 0 {
        let enemies: Vec<_> = g
            .targets(i, false)
            .into_iter()
            .filter(|&slot| owner(slot) != i)
            .map(|slot| {
                let x = g.at(slot);
                (g.e[x].name(), x)
            })
            .collect();
        let count = enemies.len().min(blood as usize);
        if count > 0 {
            g.offer_for(i, Choice::DestroyMinions(count as u32), id, enemies);
        }
    }
    // Queue the remaining components behind the selection and its death batch.
    for _ in 0..frost {
        g.reactions.push_back(Reaction::DrawReduced(i, 3));
    }
    if unholy != 0 {
        let pool = ["cycle3", "cycle6", "cycle9"][usize::from(unholy - 1)];
        for _ in 0..2 {
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::PoolEnd(pool)));
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "BE_287" => Card::script(|g, Play { i, id, .. }| {
            g.reactions.push_back(Reaction::StealLowest(
                i,
                id,
                g.e[id].residence,
                6 + g.p[i].blood_played,
            ));
            Ok(())
        }),
        "END_005" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 hand_neighbors,
                 ..
             }| {
                // An earlier summon can fill the board or change the corpse bank.
                let one = Reaction::Effect(i, id, PoolEnd("cycle4"));
                g.reactions.push_back(one.clone());
                g.reactions
                    .push_back(Reaction::Effect(i, id, CorpsePool(4, "cycle4")));
                if hand_neighbors.is_some_and(|pair| pair.contains(&0)) {
                    g.reactions.push_back(one);
                }
                g.flush()
            },
        ),
        "TIME_618" => Card::script(|g, Play { i, .. }| {
            g.p[i].eternal_lives += 1;
            Ok(())
        }),
        "BE_298" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 && g.e[id].dormant == 0 {
                let mut options = Vec::with_capacity(3);
                for pool in ["scion_blood", "scion_frost", "scion_unholy"] {
                    options.extend(g.pick(pool, 1, false)?);
                }
                g.names(Choice::RuneKeywords(g.e[id].order), id, options);
            }
            Ok(())
        }),
        "TIME_610" => Card::script(|g, Play { i, .. }| {
            g.summon_then(i, "TIME_610t2", 4, reactions::GroupReward::Bonuses(2));
            Ok(())
        })
        .rewind(),
        "JAIL_454" => Card::script(|g, Play { i, t, .. }| {
            if g.p[1 - i].board.contains(&t) && g.e[t].hp > 0 {
                g.summon_then(
                    i,
                    "JAIL_454t",
                    4,
                    reactions::GroupReward::Attack {
                        friendly_allowed: false,
                        target: t,
                        order: g.e[t].order,
                    },
                );
            }
            Ok(())
        })
        .target(Target::EnemySpellMinion),
        "TLC_435" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("cavern_map", 3, false)?;
            g.names(Choice::Trail, id, options);
            Ok(())
        }),
        "TIME_612" => Card::play(ClassDiscover("blood_spell")),
        "EDR_817" => Card {
            before: Draw(2),
            ..Card::play(SummonMany("EDR_810t", 2))
        },
        "CORE_WW_374" => Card::script(|g, Play { i, .. }| {
            let cost = g.p[i].corpses.min(8);
            g.spend_corpses(i, cost);
            if g.p[i].board.len() < 7 {
                let c = g.pick(&format!("cycle{cost}"), 1, true)?[0];
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "CATA_471" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.e[x].extra_mut().granted_rattles.push(FromPool("cycle4"));
            }
            Ok(())
        }),
        "EDR_811" => Card::script(|g, Play { i, id, .. }| {
            if g.spend_corpses(i, 2) {
                g.discover_gift(i, id, "undead")
            } else {
                g.discover(i, id, "undead")
            }
        }),
        "TLC_434" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick("undead", 3, false)?;
            g.offer_for(
                i,
                Choice::KeepUndead,
                id,
                options.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "JAIL_451" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(&format!("clone{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::CloneMinion, id, options);
            Ok(())
        }),
        "TIME_615" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("undead", g.p[i].hand_space(), true)? {
                let x = g.gain(i, c)?;
                g.e[x].health_cost_turn = g.turn;
            }
            Ok(())
        }),
        "BE_749" => Card {
            before: SummonOnes,
            ..Card::default().on(Window::Death, TeamAttack(3))
        },
        "CORE_EDR_003" => Card {
            aura: Aura::DoubleCorpses,
            ..Card::play(DrawSpender)
        },
        "CORE_RLK_066" => Card {
            corpse_price: 1,
            ..Card::play(Discover("rune_blood"))
        },
        "CORE_RLK_116" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].undead_since_end {
                g.discover(i, id, "rune_unholy")?;
            }
            Ok(())
        }),
        "RLK_025" => Card::script(|g, Play { i, id, t, .. }| {
            let amount = g.spell(i, 3);
            let killed = g.deal_from(i, id, t, amount) > 0 && g.e[t].hp <= 0;
            g.deaths()?;
            if killed {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Discover("rune_frost")));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "RLK_061" => Card::default().on(Window::End, CorpseFootman),
        "DINO_416" => Card::default().on(Window::FriendlyDeath, CorpseReborn),
        "EDR_815" => Card {
            aura: Aura::CorpseFlower,
            ..Card::default()
        },
        "FIR_951" => Card::script(|g, Play { i, id, .. }| {
            let available = (g.p[i].corpses / 10).min(3) as usize;
            if available > 0 && g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.names(
                    Choice::SpendForStats,
                    id,
                    ["FIR_951t2", "FIR_951t3", "FIR_951t4"][..available].to_vec(),
                );
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

impl Duel {
    // Resolve the grants captured together for this death. Every copy pays,
    // but only the first recovery can change an already revived hero.
    // Re-evaluate after each point. This transfers maximum and current
    // health together, bypassing armor, shields and damage listeners.
    pub(super) fn steal_lowest(&mut self, i: Seat, id: Id, entry: i32, n: i32) -> Checked {
        if !self.living(i, id) || self.e[id].residence != entry || self.e[id].dormant != 0 {
            return Ok(());
        }
        let mut donors = self.characters(1 - i);
        let Some(low) = donors
            .iter()
            .map(|&x| self.e[x].hp)
            .filter(|&hp| hp > 0)
            .min()
        else {
            return Ok(());
        };
        donors.retain(|&x| self.e[x].hp == low);
        donors.sort_unstable();
        let x = if donors.len() == 1 {
            donors[0]
        } else {
            donors[self.rng.below(donors.len())]
        };
        self.buff(x, 0, -1);
        self.buff(id, 0, 1);
        self.deaths()?;
        if n > 1 && self.p.iter().all(|p| self.e[p.hero].hp > 0) {
            self.reactions
                .push_back(Reaction::StealLowest(i, id, entry, n - 1));
        }
        Ok(())
    }
    pub(super) fn resolve_hero_deaths(&mut self) {
        if self.defer_deaths != 0 {
            return;
        }
        for i in 0..2 {
            let p = &mut self.p[i];
            let hero = &mut self.e[p.hero];
            if hero.hp > 0 || p.eternal_lives == 0 {
                continue;
            }
            let grants = std::mem::take(&mut p.eternal_lives);
            let restored = p.corpses.min(20);
            let amount = p.corpses.min(20 * grants);
            if restored > 0 {
                hero.hp = i64::from(restored);
                self.note_hero_health_change(i);
            }
            self.spend_corpses(i, amount);
        }
    }

    pub(super) fn gain_corpse(&mut self, i: Seat) {
        let providers = self.p[i]
            .board
            .iter()
            .filter(|&&x| self.e[x].provides(Aura::DoubleCorpses))
            .count();
        self.p[i].corpses += 1 << providers;
    }

    pub(super) fn spend_corpses(&mut self, i: Seat, n: i32) -> bool {
        if self.p[i].corpses < n {
            return false;
        }
        self.p[i].corpses -= n;
        self.p[i].corpses_spent += n;
        self.quest_event(i, "TLC_433", n);
        true
    }

    pub(super) fn capture_flowers(&mut self, owner: Seat, target: Id) {
        let i = 1 - owner;

        let mut flowers: Vec<_> = self.p[i]
            .board
            .iter()
            .copied()
            .filter(|&x| self.e[x].provides(Aura::CorpseFlower))
            .collect();
        flowers.sort_unstable_by_key(|&x| self.e[x].order);
        for x in flowers {
            self.reactions.push_back(Reaction::Flower(
                i,
                x,
                self.e[x].order,
                target,
                self.e[target].order,
            ));
        }
    }
}
