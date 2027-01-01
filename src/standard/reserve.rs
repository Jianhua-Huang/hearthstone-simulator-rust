//! Finite Colossal appendages. Each successful summon spends one charge.
//! Existing limbs remain on board independently when the body goes away.
use super::*;

const LIMBS: [Name; 6] = [
    "CATA_550t",
    "CATA_550t2",
    "CATA_550t3",
    "CATA_550t4",
    "CATA_550t5",
    "CATA_550t6",
];
pub(super) const TOTAL: u8 = 99;

impl Duel {
    pub(super) fn open_reserve(&mut self, i: Seat, body: Id) -> Checked {
        if self.e[body].silent {
            return Ok(());
        }
        self.has_reserve = true;
        self.e[body].remaining = TOTAL;
        // Initial limbs share the body's entry, even if deaths are deferred.
        while self.p[i].board.len() < 7 && self.e[body].remaining > 0 {
            self.add_limb(i, body)?;
        }
        Ok(())
    }

    fn add_limb(&mut self, i: Seat, body: Id) -> Checked {
        let e = &self.e[body];
        let name = LIMBS[usize::from(TOTAL - e.remaining) % LIMBS.len()];
        let order = e.order;
        let k = self.p[i]
            .board
            .iter()
            .rposition(|&x| x == body || self.e[x].limb_of == order)
            .ok_or(5)?;
        let x = self.alloc(name)?;
        self.e[x].limb_of = order;
        self.e[body].remaining -= 1;
        self.summon(i, x, k + 1)
    }

    // Re-evaluate after each accepted reaction. Finish captured deathrattles
    // before refilling, including their summons; a pending Reborn may lose room.
    pub(super) fn queue_refill(&mut self) {
        if !self.has_reserve
            || self.defer_deaths > 0
            || self.p.iter().any(|p| self.e[p.hero].hp <= 0)
            || self.reactions.iter().any(|r| {
                matches!(
                    r,
                    Reaction::Death(..)
                        | Reaction::GrantedDeath(..)
                        | Reaction::DeathBody(..)
                        | Reaction::TriggerRattle(..)
                )
            })
        {
            return;
        }
        for i in [self.active, 1 - self.active] {
            if self.p[i].board.len() == 7 {
                continue;
            }
            let source=self.p[i].board.iter().copied().filter(|&x|{
                let e=&self.e[x];
                e.remaining>0 && !e.silent && e.hp>0 && e.dormant==0 &&
                    !self.reactions.iter().any(|r|matches!(r,Reaction::Refill(_,id,order,_) if *id==x && *order==e.order))
            }).min_by_key(|&x|self.e[x].order);
            if let Some(id) = source {
                let e = &self.e[id];
                self.reactions
                    .push_front(Reaction::Refill(i, id, e.order, e.remaining));
                return;
            }
        }
    }
    pub(super) fn refill(&mut self, i: Seat, id: Id, order: i32, remaining: u8) -> Checked<bool> {
        let e = &self.e[id];
        if self.p[i].board.len() < 7
            && self.p[i].board.contains(&id)
            && e.order == order
            && e.remaining == remaining
            && e.hp > 0
            && !e.silent
            && e.dormant == 0
        {
            self.add_limb(i, id)?;
            return Ok(true);
        }
        Ok(false)
    }
}
