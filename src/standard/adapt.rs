//! Adapt offers sample all ten options afresh. Ashalon installs its pair
//! only after both selections, and only subsequent plays inherit it.
use super::*;

pub(super) const OPTIONS: [Name; 10] = [
    "UNG_999t3",
    "UNG_999t4",
    "UNG_999t14",
    "UNG_999t6",
    "UNG_999t7",
    "UNG_999t8",
    "UNG_999t13",
    "UNG_999t5",
    "UNG_999t10",
    "UNG_999t2",
];

impl Duel {
    pub(super) fn adapt_offer(
        &mut self,
        i: Seat,
        x: Id,
        entry: i32,
        remaining: u8,
        first: Option<Name>,
    ) {
        let menu = self.sample(&OPTIONS, 3);
        self.offer_for(
            i,
            Choice::Adapt {
                entry,
                remaining,
                first,
            },
            x,
            menu.into_iter().map(|c| (c, 0)).collect(),
        );
    }

    pub(super) fn adapt(
        &mut self,
        i: Seat,
        x: Id,
        entry: i32,
        remaining: u8,
        first: Option<Name>,
        choice: Name,
    ) -> Checked {
        let remember = remaining <= 2 && (first.is_some() || self.e[x].name() == "TLC_229t14");
        if self.e[x].residence == entry && self.living(i, x) && self.e[x].dormant == 0 {
            self.apply_adaptation(x, choice)?;
        } else if !remember {
            return Ok(());
        }
        if remaining > 1 {
            self.adapt_offer(i, x, entry, remaining - 1, remember.then_some(choice));
        } else if let Some(a) = first {
            self.p[i].adaptations.extend([a, choice]);
        }
        Ok(())
    }

    pub(super) fn apply_adaptation(&mut self, x: Id, choice: Name) -> Checked {
        match choice {
            "UNG_999t3" => self.buff(x, 3, 0),
            "UNG_999t4" => self.buff(x, 0, 3),
            "UNG_999t14" => self.buff(x, 1, 1),
            "UNG_999t6" => self.e[x].flags |= TAUNT,
            "UNG_999t7" => self.e[x].flags |= WIND,
            "UNG_999t8" => self.e[x].flags |= SHIELD,
            "UNG_999t13" => self.e[x].flags |= POISON,
            "UNG_999t5" => self.e[x].flags |= ELUSIVE,
            "UNG_999t10" => {
                if !self.e[x].has(STEALTH) {
                    self.e[x].flags |= STEALTH;
                    self.e[x].hide_until_start = true;
                }
            }
            "UNG_999t2" => self.e[x]
                .extra_mut()
                .granted_rattles
                .push(Effect::LivingSpores),
            _ => return Err(5),
        }
        Ok(())
    }
}
