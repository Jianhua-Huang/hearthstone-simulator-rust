//! Starting, upgraded and Imbued powers. All class binding is per player.
use super::*;
pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "GDB_846hp" => cards::definition("CORE_DS1_184"),
        "TTN_717t" => Card::script(|g, Play { i, id, .. }| {
            if let Some(&x) = g.p[1 - i].deck.first() {
                // Only the acting player sees the card. First keeps it, second bottoms it.
                let c = g.e[x].name();
                g.offer_for(i, Choice::InspectTop, id, vec![(c, x), (c, x)]);
            }
            Ok(())
        }),
        "HERO_10bp" => Card::play(Effect::HeroAttack(1)),
        "HERO_07bp" => Card::script(|g, Play { i, id, .. }| {
            g.draw(i);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::OwnHeroDamage(2)));
            Ok(())
        }),
        "HERO_11bp" => Card {
            needs_area: true,
            ..Card::play(Effect::Summon("HERO_11bpt"))
        },
        "HERO_05bp" | "HERO_05bp2" => Card::script(|g, Play { i, id, t, .. }| {
            let target = if t == 0 { g.p[1 - i].hero } else { t };
            g.ability_damage(
                i,
                id,
                target,
                if g.e[id].name() == "HERO_05bp" { 2 } else { 3 },
            );
            g.deaths()
        }),
        "HERO_06bp" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 1;
            g.gain_armor(i, 1 + g.p[i].extra().power_armor);
            Ok(())
        }),
        "EDR_847p" => Card {
            needs_area: true,
            ..Card::script(|g, Play { i, .. }| {
                let n = g.p[i].imbue_applied.max(1);
                g.summon_then(i, "EDR_847pt2", 1, reactions::GroupReward::Soldier(n));
                Ok(())
            })
        },
        "EX1_625t" | "HERO_08bp" | "HERO_08bp2" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, if g.e[id].name() != "HERO_08bp" { 2 } else { 1 });
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "HERO_04bp" | "HERO_04bp2" => Card {
            needs_area: true,
            ..Card::script(|g, Play { i, id, .. }| {
                g.summon_then(
                    i,
                    "CS2_101t",
                    if g.e[id].name() == "HERO_04bp2" { 2 } else { 1 },
                    reactions::GroupReward::None,
                );
                Ok(())
            })
        },
        "HERO_01bp" => Card::play(Effect::Armor(2)),
        "HERO_02bp2" => Card {
            needs_area: true,
            ..Card::script(|g, Play { id, .. }| {
                g.names(Choice::ChooseTotem, id, vec![""; TOTEMS.len()]);
                Ok(())
            })
        },
        "HERO_02bp" => Card::script(|game, Play { i, .. }| {
            let v: Vec<_> = TOTEMS
                .into_iter()
                .filter(|&c| !game.controlled(i, c))
                .collect();
            if v.is_empty() || game.p[i].board.len() == 7 {
                return Ok(());
            }
            let k = game.rng.below(v.len());
            game.spawn(i, v[k], usize::MAX)?;
            Ok(())
        })
        .target(Target::Totem),
        "HERO_09bp" | "HERO_09bp2" => Card::script(|game, Play { i, id, t, .. }| {
            game.heal(
                i,
                t,
                if game.e[id].name() == "HERO_09bp2" {
                    4
                } else {
                    2
                },
            );
            game.deaths()
        })
        .target(Target::SpellCharacter),
        "EDR_448p" => {
            Card::script(|g, Play { i, t, .. }| g.change_tier(t, g.p[i].imbue_applied.max(1)))
                .target(Target::FriendlyMinion)
        }
        "EDR_449p" => Card::script(|game, Play { i, id, .. }| {
            game.moon(i, id)?;
            Ok(())
        }),
        "HERO_03bp" => Card::play(Effect::Equip("CS2_082")),
        "HERO_01bp2" => Card::play(Effect::Armor(4)),
        "HERO_03bp2" => Card::play(Effect::Equip("AT_132_ROGUEt")),
        "AT_132_ROGUEt" | "HERO_11bp2t" => Card::default(),
        "HERO_06bp2" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 2;
            g.gain_armor(i, 2 + g.p[i].extra().power_armor);
            Ok(())
        }),
        "HERO_07bp2" => Card::play(Effect::Draw(1)),
        "HERO_10bp2" => Card::play(Effect::HeroAttack(2)),
        "HERO_11bp2" => Card {
            needs_area: true,
            ..Card::play(Effect::Summon("HERO_11bp2t"))
        },
        "END_003p" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "END_000p" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("bronze", 1, true)?[0];
            let x = g.gain(i, c)?;
            g.e[x].discount += g.p[i].imbue_applied.max(1);
            Ok(())
        })
        .rewind(),
        "EDR_445p" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, i, std::iter::repeat_n(("EDR_445pt3", None), 2))
        }),
        "EDR_445pt3" => Card::script(|g, Play { i, .. }| {
            let key = format!("emerald{}", g.p[i].imbue_applied.max(1));
            if g.p[i].board.len() < 7 && book().pools.contains_key(key.as_str()) {
                for c in g.pick(&key, 1, true)? {
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "EDR_851p" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].imbue_applied.max(1);
            for _ in 0..n.min(7) {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon("EDR_851t")));
            }
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::SplitEnemy(n)));
            Ok(())
        }),
        "EDR_850p" => Card::script(|g, Play { i, .. }| {
            let beasts: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| {
                    let f = g.e[x].f;
                    f.kind == "minion" && f.tribes.split(',').any(|t| matches!(t, "beast" | "all"))
                })
                .collect();
            if !beasts.is_empty() {
                let x = beasts[g.rng.below(beasts.len())];
                let n = g.p[i].imbue_applied.max(1);
                g.buff(x, n, 0);
                g.e[x].discount += n;
            }
            Ok(())
        }),
        _ => return None,
    })
}
impl Duel {
    pub(super) fn imbue(&mut self, i: Seat) -> Checked {
        self.p[i].imbue += 1;
        let Some(c) = book().classes[self.role(i)].imbue else {
            return Ok(());
        };
        self.p[i].imbue_applied += 1;
        if self.e[self.p[i].power].name() != c {
            self.install(i, c)?
        }
        self.event(14, i, self.p[i].imbue);
        Ok(())
    }

    pub(super) fn herald(&mut self, i: Seat, id: Id) -> Checked {
        let p = &self.p[i];
        let k = p
            .board
            .iter()
            .position(|&j| j == id)
            .map_or(usize::MAX, |k| k + 1);
        let class = |seat| book().classes[self.role(seat)].soldier;
        let Some(soldier) = self.p[i]
            .herald_soldier
            .or_else(|| class(i))
            .or_else(|| {
                book()
                    .herald_sources
                    .get(self.e[id].name())
                    .and_then(|&r| book().classes[r].soldier)
            })
            .or(self.p[1 - i].herald_soldier)
            .or_else(|| class(1 - i))
        else {
            return Ok(());
        };
        self.event(13, i, self.p[i].herald + 1);
        self.p[i].herald_soldier = Some(soldier);
        let summoned = self.spawn(i, soldier, k)?;
        if summoned != 0 && self.e[id].name() == "CATA_160" {
            self.e[summoned].flags |= RUSH;
        }
        self.p[i].herald += 1;
        Ok(())
    }
}

impl Duel {
    pub(super) fn sacrifice_right(&mut self, i: Seat, id: Id) -> Checked {
        let j = 1 - i;

        if self.p[i].board.iter().any(|&x| {
            let e = &self.e[x];
            e.name() == "CATA_726" && !e.silent && e.dormant == 0 && e.hp > 0
        }) {
            if let Some(victim) = self.select_tutor(j, Option::None, |e| e.f.kind == "minion") {
                self.p[j].bury_destroyed(victim);
                let bonus = 2 * self.e[id].herald_scale;
                self.buff(id, bonus, bonus);
            }
            return Ok(());
        }
        let board = &self.p[i].board;
        // Locations and dormant minions still occupy the neighboring slot.
        if let Some(&x) = board
            .iter()
            .position(|&x| x == id)
            .and_then(|k| board.get(k + 1))
        {
            if self.e[x].f.kind == "minion" && self.e[x].hp > 0 && self.e[x].dormant == 0 {
                let bonus = 2 * self.e[id].herald_scale;
                self.destroy_by(id, x);
                self.deaths()?;
                if self.p[i].board.contains(&id) && self.e[id].hp > 0 {
                    self.buff(id, bonus, bonus);
                }
            }
        }

        Ok(())
    }
}

impl Duel {
    pub(super) fn soldier_reward(&mut self, i: Seat, id: Id) -> Checked {
        let scale = self.e[id].herald_scale;
        if matches!(self.e[id].name(), "CATA_158t" | "CATA_154t" | "CATA_154t1") {
            let c = self.pick(&format!("sinestra{}", self.role(i) + 1), 1, true)?[0];
            let x = self.gain(i, c)?;
            self.e[x].discount += scale;
        } else {
            let c = self.pick(&format!("cycle{}", 2 * scale), 1, true)?[0];
            let x = self.gain(i, c)?;
            self.e[x].health_cost_turn = self.turn;
        }

        Ok(())
    }
}
