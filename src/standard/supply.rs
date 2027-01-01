//! A supplied spell belongs to one board stay. Copies have no binding.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Supply {
    owner: Seat,
    source: Id,
    order: i32,
    spell: Id,
}

impl Duel {
    pub(super) fn settle_supplies(&mut self) -> Checked {
        if !self.has_supplier {
            return Ok(());
        }
        let active = |e: &Piece| e.name() == "TLC_241" && !e.silent && e.hp > 0 && e.dormant == 0;
        self.supplies.retain(|binding| {
            let e = &self.e[binding.source];
            let p = &mut self.p[binding.owner];
            if self.winner == 0
                && active(e)
                && e.order == binding.order
                && p.board.contains(&binding.source)
            {
                return true;
            }
            // A discarded, transformed or transferred card is no longer in
            // this controller's hand. Retiring a binding must not fetch it.
            let x = binding.spell;
            if self.e[x].name() == "TLC_241t" {
                p.hand.retain(|&id| id != x);
            }
            false
        });
        if self.winner != 0 {
            return Ok(());
        }
        for owner in 0..2 {
            if self.p[owner].hand.len() < 3 && self.aura_active(owner, Aura::MurlocRefill) {
                let n = (3 - self.p[owner].hand.len()).min(self.p[owner].hand_space());
                for c in self.pick("megafin", n, true)? {
                    self.gain(owner, c)?;
                }
            }
            for pos in 0..self.p[owner].board.len() {
                let source = self.p[owner].board[pos];
                if !active(&self.e[source]) || self.supplies.iter().any(|r| r.source == source) {
                    continue;
                }
                let order = self.e[source].order;
                let spell = self.alloc("TLC_241t")?;
                // Even a burned original consumes this stay's sole creation.
                self.supplies.push(Supply {
                    owner,
                    source,
                    order,
                    spell,
                });
                let old = std::mem::replace(&mut self.effect_source, source);
                self.give(owner, spell);
                self.effect_source = old;
            }
        }
        Ok(())
    }

    pub(super) fn return_supplied(&mut self, i: Seat, x: Id) -> Checked {
        if self.e[x].name() != "TLC_241t" {
            return Ok(());
        }
        self.settle_supplies()?;
        if self.supplies.iter().any(|r| r.owner == i && r.spell == x)
            && self.p[i].grave.contains(&x)
        {
            self.p[i].grave.retain(|&id| id != x);
            self.e[x] = Piece::new(self.e[x].f);
            // The returned physical card was revealed by the completed play.
            // Its initial creation and unrelated copies remain private.
            self.e[x].known = true;
            self.give(i, x);
        }
        Ok(())
    }
}
