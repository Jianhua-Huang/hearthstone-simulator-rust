//! Historical Arcane spells offered by TIME_857.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "TIME_857" => Card::script(|g, Play { i, id, .. }| g.past_arcane(i, id, 2)),
        "TTN_485" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                if g.e[x].f.kind != "minion" {
                    continue;
                }
                let cost = g.e[x].local_cost();
                let tier = if cost > 10 { cost } else { (cost + 3).min(10) };
                let key = format!("cycle{tier}");
                if !book().pools.contains_key(key.as_str()) {
                    continue;
                }
                if let Some(&c) = g.pick(&key, 1, true)?.first() {
                    g.e[x] = Piece {
                        fixed: Some(cost),
                        starting_owner: g.e[x].starting_owner,
                        face_replaced: true,
                        cost_origin: g.order,
                        ..Piece::new(book().face(c)?)
                    };
                }
            }
            Ok(())
        }),
        "SCH_270" => Card::script(|g, Play { i, id, .. }| {
            let pool = g.class_pool(i, "studies")?;
            let cards = g.pick(pool, 3, false)?;
            g.names(Choice::Studies, id, cards);
            Ok(())
        }),
        "TOY_877" => Card::script(|g, Play { i, .. }| {
            g.buff_stored_minions(i, 2, 3);
            for x in g.minions(i) {
                if g.e[x].hp > 0 {
                    g.buff(x, 2, 3);
                }
            }
            Ok(())
        }),
        "GDB_479" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::Nebula, usize::MAX)?;
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Nebula));
            Ok(())
        }),
        "SCH_235" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::DevolveMissile));
            }
            Ok(())
        }),
        _ => return None,
    })
}

impl Duel {
    pub(super) fn devolve_missile(&mut self, enemy: Seat) -> Checked {
        // Capture one position from the current board for each missile.
        let mut targets = self.minions(enemy);
        targets.retain(|&x| self.e[x].hp > 0);
        if targets.is_empty() {
            return Ok(());
        }
        let x = targets[self.rng.below(targets.len())];
        let cap = (self.e[x].local_cost() - 1).max(0);
        if let Some((_, pool)) = book().minion_tiers.range(..=cap).next_back() {
            self.transform_from(x, pool)?;
        }
        Ok(())
    }
}
