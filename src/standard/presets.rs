//! Card programs shared by the original preset decks and custom matches.
use super::*;
pub(super) fn definition(name: Name) -> Card {
    match name {
        "EDR_519" => Card::script(|g, Play { i, .. }| {
            g.imbue(i)?;
            let power = g.p[i].power;
            let t = if g.e[power].f.card.target == Target::FriendlyMinion {
                let targets = g
                    .targets(i, true)
                    .into_iter()
                    .filter(|&slot| owner(slot) == i)
                    .map(|slot| g.at(slot))
                    .collect::<Vec<_>>();
                if targets.is_empty() {
                    return Ok(());
                }
                g.random_target(targets)?
            } else {
                0
            };
            let count = if g.repeats(i, Aura::RepeatPower) {
                2
            } else {
                1
            };
            for _ in 0..count {
                if t == 0 || g.living(i, t) {
                    g.automatic_body(i, power, t, 0)?;
                    g.deaths()?;
                }
            }
            Ok(())
        }),

        "CATA_615" => Card::default(),
        "CATA_615t" => Card::script(|g, Play { i, .. }| {
            let base = book().classes[g.role(i)].power;
            let upgraded = book().faces.get(format!("{base}2").as_str()).ok_or(5)?.name;
            let current = g.e[g.p[i].power].name();
            if current == base {
                g.install(i, upgraded)?;
            }
            if g.e[g.p[i].power].name() == upgraded {
                g.e[g.p[i].power].set_cost(1);
            }
            Ok(())
        }),

        "CATA_190p" => Card::script(|game, Play { i, .. }| {
            game.e[game.p[i].hero].atk += 5;
            Ok(())
        }),

        "ICC_832p" => Card::script(|game, Play { i, arg, .. }| {
            if arg != code("ICC_832pa") {
                game.e[game.p[i].hero].atk += 3
            }
            if arg != code("ICC_832pb") {
                game.gain_armor(i, 3)
            }
            Ok(())
        })
        .target(Target::PowerChoice),
        "GVG_028t" | "GAME_005" | "CORE_EX1_169" | "EX1_169" => {
            Card::script(|game, Play { i, .. }| {
                let p = &mut game.p[i];
                p.mana += 1;
                if game.single_turn.is_none() || p.mana > p.max - p.locked + p.temp {
                    p.temp += 1;
                }
                Ok(())
            })
        }
        "CORE_EX1_246" | "EX1_246" => Card::script(|game, Play { t, .. }| {
            let mut frog = Piece::new(&book().faces["hexfrog"]);
            frog.entered = game.e[t].entered;
            frog.attacks = game.e[t].attacks;
            frog.order = game.e[t].order;
            if game.p[game.side(t)].crystal_core {
                frog.apply_crystal_base();
            }
            game.e[t] = frog;
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_GIL_836" => Card::script(|game, Play { i, id, .. }| {
            let opts = game.pick(&format!("invocation{}", game.role(i) + 1), 3, false)?;
            game.names(Choice::Gain(1, false), id, opts);
            Ok(())
        }),
        "TIME_218" => Card::script(|game, Play { i, id, t, .. }| {
            game.ability_damage(i, id, t, game.spell(i, 1));
            game.e[game.p[i].hero].atk += 1;
            Ok(())
        })
        .target(Target::SpellMinion),
        "CATA_525" | "CATA_530" | "CATA_160" | "CATA_722" | "CATA_497" | "CATA_565"
        | "CATA_561" => Card::script(|game, Play { i, id, .. }| {
            let name = game.e[id].name();
            if name == "CATA_497" {
                game.p[i].dragon_discount += 1 + game.p[i].herald
            }
            game.herald(i, id)?;
            if name == "CATA_530" {
                game.e[game.p[i].hero].flags |= DRAIN;
            }
            if name == "CATA_561" {
                for _ in 0..2 {
                    game.gain(i, "CATA_561t")?;
                }
            }
            Ok(())
        }),
        "CATA_153" => Card::script(|game, Play { i, id, .. }| {
            let tier = format!("wind{}", game.attack(i, id));
            // Inventory exports all distinct printed costs, including empty menus.
            if !book().pools.contains_key(tier.as_str()) {
                return Ok(());
            }
            for name in game.pick(&tier, 2, true)? {
                let x = game.gain(i, name)?;
                game.e[x].fixed = Some(1)
            }
            Ok(())
        }),
        "CATA_190h" => Card::script(|game, Play { i, id, .. }| {
            game.names(Choice::Cataclysm(game.mul(i)), id, CATACLYSMS.to_vec());
            Ok(())
        }),
        "BE_303" => Card::script(|game, Play { i, id, .. }| {
            let j = 1 - i;
            if game.e[id].schools.count_ones() >= 2 {
                for x in game.characters(j) {
                    game.damage(x, 4)
                }
            }
            Ok(())
        }),
        "BE_870" => Card::script(|game, Play { i, id, .. }| {
            // The pool contains spells of exactly this cost. An attack
            // buff can put the source above the highest cost in the set.
            let tier = game.attack(i, id);
            if let Some(pool) = book().spell_tier(tier) {
                let opts = game.pick_from(pool.to_vec(), 3);
                game.names(Choice::Gain(0, true), id, opts);
            }
            Ok(())
        }),
        "BE_004" | "BE_044" | "BE_262" | "BE_229" | "BE_851" | "BE_571" => {
            Card::script(|g, Play { i, id, .. }| g.assemble(i, id))
        }
        "BE_702" => Card::script(|g, Play { i, id, .. }| g.assemble(i, id)).when(Condition::Combo),
        "BE_114" | "BE_553" | "BE_045" | "BE_087" | "BE_740" | "BE_257" => {
            Card::script(|g, Play { i, id, .. }| {
                if g.e[id].name() == "BE_087" {
                    for _ in 0..2 {
                        g.spawn_by_card(i, i, "BE_087t", usize::MAX)?;
                    }
                }
                g.assemble(i, id)
            })
        }
        "BE_087t" => Card::default(),
        "BE_EVENT_103" => Card::script(|g, Play { i, .. }| {
            let first = g.draw(i);
            if g.p[i].has_fragments {
                g.settle_fragments()?;
            }
            let second = g.draw(i);
            if let (Some(a), Some(b)) = (first, second) {
                if g.p[i].hand.contains(&a) && g.p[i].hand.contains(&b) {
                    let ra = g.e[a].residence;
                    let rb = g.e[b].residence;
                    g.e[a].extra_mut().loot_partner = Some((b, rb));
                    g.e[b].extra_mut().loot_partner = Some((a, ra));
                }
            }
            Ok(())
        }),
        "BE_EVENT_104" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].progress > 0 {
                g.discover(i, id, "corrupted_past")?;
            }
            Ok(())
        }),
        "BE_EVENT_105" => Card::script(|g, p| {
            if g.p[p.i].extra().played_old_god {
                carved::spin(g, p)?;
            }
            Ok(())
        }),
        "BE_EVENT_106" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].max = (g.p[i].max + 1).min(g.p[i].mana_cap);
            if g.p[i].original_deck.contains(&"BE_013") {
                g.names(Choice::Remnant, id, SKILLS.to_vec());
            }
            Ok(())
        }),
        "BE_EVENT_108" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().old_god_discount += 2;
            g.draw_sequence(i, 2)
        }),
        "BE_EVENT_107" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].armor >= 3 {
                g.p[i].lose_armor(3, g.turn);
                g.names(Choice::Remnant, id, SKILLS.to_vec());
            }
            Ok(())
        }),
        "BE_778" | "BE_014" => Card::script(|game, Play { i, id, .. }| {
            let name = game.e[id].name();
            let n = if name == "BE_778" { 2 } else { 1 };
            if name != "BE_014" || game.p[i].original_deck.contains(&"BE_013") {
                game.names(Choice::Skill(n, SKILLS.to_vec()), id, SKILLS.to_vec())
            }
            Ok(())
        }),
        "CORE_EX1_197" | "EX1_197" | "END_028" => Card::script(|game, Play { i, id, .. }| {
            let name = game.e[id].name();
            let high = matches!(name, "CORE_EX1_197" | "EX1_197");
            for x in game.all() {
                if (game.attack(game.side(x), x) >= 5) == high {
                    game.e[x].hp = 0
                }
            }
            if !high {
                game.deaths()?;
                game.overload(i, 2)
            }
            Ok(())
        }),
        "EDR_476" => Card::script(|game, Play { i, id, .. }| {
            let j = 1 - i;
            let amount = game.spell(i, 4);
            for x in game.characters(j) {
                game.ability_damage(i, id, x, amount)
            }
            game.deaths()?;
            game.heal_group(i, game.characters(i), 4, true);
            Ok(())
        }),
        "EDR_970" => Card::script(|game, Play { i, .. }| {
            let j = 1 - i;
            for x in game.minions(j) {
                game.e[x].penalty += 2
            }
            game.imbue(i)
        }),
        "TIME_890" => Card::script(|game, Play { id, .. }| {
            for x in game.all() {
                if x != id {
                    game.e[x].silent = true;
                    game.e[x].flags = 0;
                    game.e[x].hp = 0
                }
            }
            Ok(())
        }),
        "TIME_432" => Card::script(|game, Play { i, id, .. }| {
            let j = 1 - i;
            game.copy_choice(id, i);
            if game.wait.is_none() {
                game.copy_choice(id, j)
            }
            Ok(())
        }),
        "END_025" | "CORE_ICC_055" => Card::script(|game, Play { i, id, t, .. }| {
            let name = game.e[id].name();
            let n = game.spell(i, 3);
            game.ability_damage(i, id, t, n);
            if game.e[t].hp <= 0 && name == "END_025" {
                game.p[i].eternal.push(id)
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "CATA_216" => Card::script(|game, Play { i, .. }| {
            game.p[i].healing += 2;
            Ok(())
        }),
        "CATA_308" => Card::script(|game, Play { i, id, .. }| {
            let n = game.spell(i, 4);
            for x in game.all() {
                game.ability_damage(i, id, x, n)
            }
            Ok(())
        }),
        "CAP_805" => Card::script(|game, Play { i, .. }| {
            let j = 1 - i;
            let mut originals = [vec![], vec![]];
            for k in [i, j] {
                for x in game.minions(k) {
                    originals[k].push(game.e[x].name());
                    game.e[x].hp = 0
                }
            }
            game.deaths()?;
            for k in [i, j] {
                let spell = game.gain(k, "CAP_805t")?;
                game.e[spell].extra_mut().returns = std::mem::take(&mut originals[k])
            }
            Ok(())
        }),
        "CAP_805t" => Card::script(|game, Play { i, id, .. }| {
            for c in game.e[id].extra().returns.clone() {
                game.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "BE_221" | "BE_222" | "BE_223" => Card::script(|game, Play { i, id, .. }| {
            let body = match game.e[id].name() {
                "BE_221" => Effect::DrawCheaper,
                "BE_222" => Effect::SummonMany("BE_222t", 2),
                _ => Effect::RandomEnemy(game.spell(i, 3)),
            };
            game.perform(i, id, body, usize::MAX)?;
            game.p[i].ancient = Some(if game.e[id].name() == "BE_223" {
                Effect::RandomEnemy(3)
            } else {
                body
            });
            Ok(())
        }),
        "BE_222t" => Card::default(),

        _ => generated::definition(name),
    }
}

impl Duel {
    pub(super) fn cthun_skill(
        &mut self,
        i: Seat,
        id: Id,
        k: usize,
        target: Id,
        native: bool,
    ) -> Checked {
        // Only the original Old God benefits, starting with the next activation.
        let m = if native && self.p[i].skills == 15 {
            4
        } else {
            1
        };
        self.p[i].skills |= 1 << k;
        match k {
            0 => self.split_hits(i, id, 6 * m)?,
            1 => {
                let mut allies = self.minions(i);
                allies.retain(|&j| j != id);
                allies.sort_unstable();
                for t in self.sample(&allies, 2) {
                    self.buff(t, m * 2, m * 2);
                }
            }
            2 if target != 0 => {
                let dealt = self.deal_from(i, id, target, 5 * m);
                self.drain_group(i, id, [dealt]);
                self.deaths()?;
            }
            3 => {
                for _ in 0..2 {
                    self.spawn_group(i, i, "BE_013t5", usize::MAX, |g, t| {
                        g.buff(t, (m - 1) * 2, (m - 1) * 2);
                        Ok(())
                    })?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn cataclysm(&mut self, i: Seat, c: Name) -> Checked {
        match c {
            "CATA_190t10" => {
                self.spawn(i, "CATA_190t14", usize::MAX)?;
            }
            "CATA_190t11" => {
                let mut v = self.minions(1 - i);
                if let Some(max) = v.iter().map(|&id| self.e[id].hp).max() {
                    v.retain(|&id| self.e[id].hp == max);
                    self.e[v[self.rng.below(v.len())]].hp = 0;
                }
            }
            "CATA_190t12" => {
                for t in self.minions(1 - i) {
                    self.damage(t, 4)
                }
            }
            "CATA_190t13" => {
                if self.p[i].deck.len() < 99 {
                    self.note_shuffle(i);
                }
                for c in self.pick("dragons", 5, true)? {
                    if self.p[i].deck.len() == 99 {
                        break;
                    }
                    let id = self.alloc(c)?;
                    self.e[id].fixed = Some(1);
                    let p = &mut self.p[i];
                    p.deck.insert(self.rng.below(p.deck.len() + 1), id);
                    self.shuffled_card(i, id);
                }
            }
            _ => return Err(5),
        }
        self.deaths()
    }
}
