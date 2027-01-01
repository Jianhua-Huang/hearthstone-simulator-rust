//! Fire spells shared by normal hand play and Fyrakk's generated casts.
use super::*;

pub(super) fn definition(name: Name) -> Card {
    use Target::*;
    match name {
        "CORE_SW_108" | "SW_108" | "SW_108t" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            if matches!(g.e[id].name(), "CORE_SW_108" | "SW_108") {
                g.gain(i, "SW_108t")?;
            }
            Ok(())
        })
        .target(SpellMinion),
        "FIR_954" => Card::script(|g, Play { i, id, t, .. }| {
            let owner = g.side(t);
            g.ability_damage(i, id, t, g.spell(i, 5));
            g.deaths()?;
            g.draw(owner);
            Ok(())
        })
        .target(SpellMinion),
        "FIR_909" => Card::script(|g, Play { i, id, .. }| {
            g.perform(
                i,
                id,
                Effect::RandomDamageBatch(3, g.spell(i, 2)),
                usize::MAX,
            )
        }),
        "CATA_585" => Card::script(|g, Play { i, id, t, .. }| {
            let before = g.e[t].hp;
            if before <= 0 {
                return Ok(());
            }
            let n = g.spell(i, g.e[id].spell_base_value.unwrap_or(8));
            let damage = g.deal_from(i, id, t, n);
            g.deaths()?;
            if damage > before && g.p[i].grave.contains(&id) {
                g.p[i].grave.retain(|&x| x != id);
                g.e[id] = Piece {
                    known: true,
                    spell_base_value: Some((damage - before).try_into().map_err(|_| 4)?),
                    starting_owner: g.e[id].starting_owner,
                    ..Piece::new(g.e[id].f)
                };
                g.give_from(i, id, training::RETURN);
            }
            Ok(())
        })
        .target(DamagedMinion),
        "CATA_581" | "CATA_582" => Card::script(|g, Play { i, id, .. }| {
            let rift = g.e[id].name() == "CATA_582";
            let targets = g.all();
            let n = g.spell(i, if rift { 1 } else { 1 + targets.len() as i32 });
            for x in targets {
                g.deal_from(i, id, x, n);
            }
            if rift {
                g.deaths()?;
                g.e[g.p[i].hero].atk += 3;
            }
            Ok(())
        }),
        "JAIL_307" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::ControlWave));
            }
            Ok(())
        }),
        "BE_554" => Card::script(|g, Play { i, id, .. }| {
            for wave in 0..2 {
                if wave > 0 && !g.minions(i).iter().any(|&x| g.e[x].tribe("mech")) {
                    break;
                }
                g.perform(i, id, Effect::RandomDestroy, usize::MAX)?;
                g.deaths()?;
                g.ability_damage(i, id, g.p[1 - i].hero, g.spell(i, 3));
                if g.e[g.p[1 - i].hero].hp <= 0 {
                    break;
                }
            }
            Ok(())
        }),
        "FIR_906" => Card::script(|g, Play { i, .. }| {
            let targets = g.minions(i);
            let amount = if g.discard_school(i, "nature") { 2 } else { 1 };
            for x in targets {
                g.buff(x, amount, amount);
            }
            Ok(())
        }),
        "FIR_910" => Card::script(|g, Play { i, id, t, .. }| {
            let order = g.e[t].order;
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.deaths()?;
            if g.p.iter().all(|p| g.e[p.hero].hp > 0)
                && g.discard_school(i, "fire")
                && g.e[t].hp > 0
                && g.e[t].order == order
            {
                g.ability_damage(i, id, t, g.spell(i, 3));
            }
            Ok(())
        })
        .target(SpellCharacter),
        "FIR_941" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "minion") {
                if g.p[i].board.len() < 7 {
                    let child = g.alloc(g.e[x].name())?;
                    g.e[child].atk = 8;
                    g.e[child].hp = 8;
                    g.e[child].max = 8;
                    g.e[child].flags |= SHIELD;
                    g.recruit(i, i, child, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "TLC_632" => Card::script(|g, Play { i, .. }| {
            let old = g.p[i].power;
            g.p[i].saved_powers.push(old);
            g.p[i].power = g.alloc("TLC_632t")?;
            Ok(())
        }),
        "TLC_632t" | "TLC_632t2" => Card::play(Effect::RandomEnemy(8)),
        _ => Card::play(Effect::Missing),
    }
}

impl Duel {
    fn discard_school(&mut self, i: Seat, school: Name) -> bool {
        let p = &mut self.p[i];
        let ids: Vec<_> = p
            .hand
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == "spell" && self.e[x].f.school == school)
            .collect();
        if ids.is_empty() {
            return false;
        }
        let x = ids[self.rng.below(ids.len())];
        self.discard_hand_card(i, x);
        true
    }
}
