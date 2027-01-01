//! Shatter changes physical hand entities. Spell copies and automatic casts
//! outside the hand use the same effects without invoking the hand lifecycle.
use super::*;

#[derive(Debug)]
pub(super) struct Family {
    pub(super) whole: Name,
    left: Name,
    right: Name,
}
static FAMILIES: [Family; 5] = [
    Family {
        whole: "CATA_306",
        left: "CATA_306t1",
        right: "CATA_306t2",
    },
    Family {
        whole: "CATA_479",
        left: "CATA_479t",
        right: "CATA_479t2",
    },
    Family {
        whole: "CATA_134",
        left: "CATA_134t",
        right: "CATA_134t2",
    },
    Family {
        whole: "CATA_489",
        left: "CATA_489t",
        right: "CATA_489t2",
    },
    Family {
        whole: "CATA_820",
        left: "CATA_820t",
        right: "CATA_820t2",
    },
];

pub(super) fn definition(name: Name) -> Option<Card> {
    if name == "CATA_202" {
        return Some(Card::script(|g, Play { i, .. }| {
            let pool = g.class_pool(i, "shatter")?;
            for c in g.pick(pool, 1, true)? {
                let x = g.gain(i, c)?;
                g.e[x].combined = true;
            }
            Ok(())
        }));
    }
    let family = FAMILIES
        .iter()
        .find(|f| [f.whole, f.left, f.right].contains(&name))?;
    let target = match family.whole {
        "CATA_306" => Target::FriendlySpellMinion,
        "CATA_489" if name != family.right => Target::SpellCharacter,
        _ => Target::None,
    };
    Some(Card {
        family: Some(family),
        target,
        ..Card::script(cast)
    })
}

fn cast(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let name = g.e[id].name();
    let f = g.e[id].f.card.family.ok_or(5)?;
    let left = name != f.right;
    let right = name != f.left;
    match f.whole {
        "CATA_306" => {
            if left {
                g.buff(t, 2, 3);
                g.e[t].flags |= ELUSIVE;
            }
            if right {
                g.copy_current(i, t, usize::MAX)?;
            }
        }
        "CATA_479" | "CATA_134" => {
            let dragon = f.whole == "CATA_479";
            if left {
                for _ in 0..2 {
                    g.spawn_by_card(
                        i,
                        i,
                        if dragon { "CATA_479t3" } else { "CATA_134t3" },
                        usize::MAX,
                    )?;
                }
            }
            if right {
                for x in g.minions(i) {
                    if dragon {
                        g.buff(x, 1, 0);
                        g.e[x].flags |= SHIELD;
                    } else {
                        g.e[x]
                            .extra_mut()
                            .granted_rattles
                            .push(Effect::SummonAtSource("CATA_134t3"));
                    }
                }
            }
        }
        "CATA_489" => {
            if left {
                g.ability_damage(i, id, t, g.spell(i, 4));
                g.deaths()?;
            }
            if right && g.p.iter().all(|p| g.e[p.hero].hp > 0) {
                g.perform(i, id, Effect::EnemyDamage(g.spell(i, 2), true), usize::MAX)?;
            }
        }
        "CATA_820" => {
            if left {
                for _ in 0..3 {
                    g.tutor(i, None, false);
                }
            }
            if right {
                for k in 0..g.p[i].hand.len() {
                    let x = g.p[i].hand[k];
                    if g.e[x].f.kind == "minion" {
                        g.buff(x, 2, 2);
                    }
                }
            }
        }
        _ => return Err(5),
    }
    Ok(())
}

impl Duel {
    fn combine_balance(&mut self, i: Seat) -> Checked {
        loop {
            let hand = &self.p[i].hand;
            let half = |name| hand.iter().position(|&x| self.e[x].name() == name);
            let (Some(a), Some(b)) = (half("TLC_817t3"), half("TLC_817t4")) else {
                return Ok(());
            };
            let (left, right) = (hand[a], hand[b]);
            let result = self.fragment_face(left, "TLC_817t5", true)?;
            let original = &self.e[left];
            let (attack, health) = (original.atk - original.f.atk, original.max - original.f.hp);
            self.e[result].gain_stats(attack, health);
            self.p[i].hand.remove(a.max(b));
            self.p[i].hand[a.min(b)] = result;
            self.p[i].grave.extend([left, right]);
            for id in [left, right] {
                self.retire_hand_entry(i, id);
            }
            self.observe(i, |w, _| w == Window::HandEntry);
        }
    }
    fn fragment_face(&mut self, source: Id, name: Name, combined: bool) -> Checked<Id> {
        let x = self.alloc(name)?;
        let src = &self.e[source];
        self.e[x] = Piece {
            hand_entry_turn: self.turn,
            combined,
            fixed: src.fixed,
            discount: src.discount,
            temporary: src.temporary,
            cheap_turn: src.cheap_turn,
            zero_turn: src.zero_turn,
            turn_discount: src.turn_discount,
            spell_bonus: src.spell_bonus,
            health_cost_turn: src.health_cost_turn,
            pay_health: src.pay_health,
            ..Piece::new(self.e[x].f)
        };
        Ok(x)
    }
    pub(super) fn settle_fragments(&mut self) -> Checked {
        for i in 0..2 {
            if !self.p[i].has_fragments {
                continue;
            }
            while let Some((k, id, f)) = self.p[i].hand.iter().enumerate().find_map(|(k, &id)| {
                let e = &self.e[id];
                let f = e.f.card.family?;
                (e.name() == f.whole && !e.combined).then_some((k, id, f))
            }) {
                self.p[i].hand.remove(k);
                self.p[i].grave.push(id);
                let a = self.fragment_face(id, f.left, false)?;
                let b = self.fragment_face(id, f.right, false)?;
                self.p[i].hand.insert(0, a);
                self.observe(i, |w, x| w == Window::HandEntry && x != id);
                if self.p[i].hand_space() > 0 {
                    self.p[i].hand.push(b);
                    self.observe(i, |w, x| w == Window::HandEntry && x != id);
                } else {
                    self.p[i].grave.push(b);
                }
                self.observe(i, |w, _| w == Window::Shattered);
            }
            while let Some((k, a, b, f)) =
                self.p[i].hand.windows(2).enumerate().find_map(|(k, pair)| {
                    let (a, b) = (pair[0], pair[1]);
                    let f = self.e[a].f.card.family?;
                    let (x, y) = (self.e[a].name(), self.e[b].name());
                    ((x == f.left && y == f.right) || (x == f.right && y == f.left))
                        .then_some((k, a, b, f))
                })
            {
                let primary = if self.e[a].name() == f.left { a } else { b };
                let x = self.fragment_face(primary, f.whole, true)?;
                // In the archived mage games both separately enchanted halves
                // contribute to the recombined spell. Keep the fixed full-game
                // ruleset unchanged until its own patch has been calibrated.
                if let Some(turn) = self.single_turn.as_mut().filter(|_| f.whole == "CATA_489") {
                    turn.joined = Some(([a, b], x));
                    let secondary = if primary == a { b } else { a };
                    self.e[x].discount += self.e[secondary].discount;
                    self.e[x].spell_bonus += self.e[secondary].spell_bonus;
                }
                self.p[i].grave.extend([a, b]);
                self.p[i].hand[k] = x;
                self.p[i].hand.remove(k + 1);
                self.observe(i, |w, id| w == Window::HandEntry && id != a);
            }
            self.combine_balance(i)?;
            self.collide_stars(i);
            self.p[i].has_fragments = self.p[i].hand.iter().any(|&id| {
                self.e[id].balance_half()
                    || matches!(self.e[id].name(), "GDB_118t" | "GDB_118t2")
                    || (self.e[id].f.card.family.is_some() && !self.e[id].combined)
            });
        }
        Ok(())
    }
}
