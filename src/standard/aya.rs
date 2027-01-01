//! Aya's permanent coin replacement, shared Jade progression and ordered potions.
use super::*;
const COINS: [Name; 3] = ["JAIL_504t", "JAIL_504t2", "JAIL_504t3"];
const VIOLET: [Name; 4] = [
    "JAIL_504tt01",
    "JAIL_504tt04",
    "JAIL_504tt07",
    "JAIL_504tt20",
];
const CLASSIC: [Name; 4] = ["CFM_712_t01", "CFM_712_t04", "CFM_712_t07", "CFM_712_t20"];

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "JAIL_504" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::Counterfeit,
                id,
                COINS.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "JAIL_504t" | "JAIL_504t2" | "JAIL_504t3" => Card::script(coin),
        "CFM_621_m2" | "CFM_621_m3" | "CFM_621_m4" | "CFM_621_m5" => Card::default(),
        c if VIOLET.contains(&c) || CLASSIC.contains(&c) => Card::default(),
        _ => return None,
    })
}

impl Book {
    pub(super) fn build_potions(&mut self) -> Checked {
        for (&(base, a, b), &name) in &self.potions {
            let template = *self.faces.get(base).ok_or(1)?;
            let parts = [a, b];
            let target = if parts
                .iter()
                .any(|c| matches!(*c, "CFM_621t2" | "CFM_621t16" | "CFM_621t25"))
            {
                Target::SpellCharacter
            } else {
                Target::None
            };
            let face = Face {
                name,
                card: Card::script(potion).target(target),
                ..template
            };
            self.potion_faces.insert(name, (face, parts));
            if base == "JAIL_504t3p" {
                for foreign in &mut self.other_spells {
                    foreign.insert(name);
                }
            }
        }
        Ok(())
    }
}

impl Book {
    pub(super) fn mix_potion(&self, size: Name, a: Name, b: Name) -> Checked<Name> {
        let &(base, _) = self.kazakus.get(size).ok_or(5)?;
        self.potions
            .get(&(base, a, b))
            .or_else(|| self.potions.get(&(base, b, a)))
            .copied()
            .ok_or(5)
    }
}
impl Duel {
    pub(super) fn offer_ingredients(
        &mut self,
        i: Seat,
        source: Id,
        size: Name,
        first: Option<Name>,
    ) -> Checked {
        let (_, menu) = book().kazakus.get(size).ok_or(5)?;
        let mut parts = menu.clone();
        parts.retain(|&c| Some(c) != first);
        let opts = self.sample(&parts, 3);
        self.offer_for(
            i,
            Choice::PotionPart(size, first),
            source,
            opts.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(super) fn install_coin(&mut self, i: Seat, c: Name) -> Checked {
        self.p[i].coin = Some(book().face(c)?);
        let cards: Vec<_> = self.p[i]
            .hand
            .iter()
            .chain(&self.p[i].deck)
            .copied()
            .collect();
        for x in cards {
            self.replace_coin(i, x);
        }
        for _ in 0..3 {
            self.gain(i, c)?;
        }
        Ok(())
    }
    pub(super) fn replace_coin(&mut self, i: Seat, id: Id) {
        let Some(face) = self.p[i].coin else { return };
        let e = &self.e[id];
        if e.name() != face.name && book().coins.contains(e.name()) {
            self.order += 1;
            self.e[id] = Piece {
                residence: self.order,
                cost_origin: self.order,
                starting_owner: e.starting_owner,
                hand_entry_turn: e.hand_entry_turn,
                face_replaced: true,
                known: e.known,
                ..Piece::new(face)
            };
        }
    }

    pub(super) fn jade_golem(&mut self, i: Seat, violet: bool) -> Checked {
        self.summon_jade(i, violet, false)
    }
    pub(super) fn summon_jade(&mut self, i: Seat, violet: bool, taunt: bool) -> Checked {
        self.p[i].jade = (self.p[i].jade + 1).min(30);
        if self.p[i].board.len() == 7 {
            return Ok(());
        }
        let size = self.p[i].jade;
        let tier = match size {
            1..=3 => 0,
            4..=6 => 1,
            7..=19 => 2,
            _ => 3,
        };
        let x = self.alloc(if violet { VIOLET[tier] } else { CLASSIC[tier] })?;
        self.e[x].imprint_jade(size);
        if taunt {
            self.e[x].flags |= TAUNT;
        }
        self.recruit(i, i, x, usize::MAX)
    }
}

impl Piece {
    pub(super) fn imprint_jade(&mut self, size: i32) {
        self.jade_size = size;
        self.atk = size.into();
        self.hp = self.atk;
        self.max = self.hp;
    }
    pub(super) fn innate_stats(&self) -> (i64, i64) {
        if self.crystal_base {
            (5, 5)
        } else if self.extra().lackey_base {
            (4, 4)
        } else if let Some(stats) = self.extra().printed_growth {
            stats
        } else if self.jade_size > 0 {
            (self.jade_size.into(), self.jade_size.into())
        } else {
            (self.f.atk, self.f.hp)
        }
    }
}

fn coin(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    g.p[i].mana += 1;
    g.p[i].temp += 1;
    match g.e[id].name() {
        "JAIL_504t" => g.jade_golem(i, true)?,
        "JAIL_504t2" => g.perform(i, id, Effect::RandomHit(g.spell(i, 2)), usize::MAX)?,
        "JAIL_504t3" => {
            let mut pair = g.sample(&book().ingredients, 2);
            pair.sort_by_key(|c| book().ingredients.iter().position(|x| x == c));
            let name = *book()
                .potions
                .get(&("JAIL_504t3p", pair[0], pair[1]))
                .ok_or(5)?;
            g.gain(i, name)?;
        }
        _ => return Err(5),
    }
    Ok(())
}
fn potion(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let (face, parts) = book().potion_faces.get(g.e[id].name()).ok_or(5)?;
    let tier = match face.cost {
        1 => 1,
        5 => 2,
        10 => 3,
        _ => return Err(5),
    };
    let j = 1 - i;
    // Ingredients use the printed priority, with a single death check after both.
    // In particular Goldthorn can save a minion hit by Felbloom.
    for &part in parts {
        match part {
            "CFM_621t21" => {
                let targets = g.minions(j);
                if !targets.is_empty() {
                    let x = targets[g.rng.below(targets.len())];
                    g.transform_into(x, "CFM_621_m5")?;
                }
            }
            "CFM_621t29" => {
                for x in g.all() {
                    g.transform_into(x, "CFM_621_m5")?;
                }
            }
            "CFM_621t4" | "CFM_621t18" | "CFM_621t33" => {
                let n = g.spell_base(i, id, 2 * tier) * g.spell_factor(i);
                for x in g.all() {
                    g.ability_damage(i, id, x, n);
                }
            }
            "CFM_621t10" | "CFM_621t20" | "CFM_621t28" => {
                let c = ["CFM_621_m4", "CFM_621_m2", "CFM_621_m3"][tier as usize - 1];
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            "CFM_621t37" | "CFM_621t38" | "CFM_621t39" => {
                let mut deaths: Vec<_> = g.p[i].deaths.iter().map(|f| f.name).collect();
                for _ in 0..tier {
                    if g.p[i].board.len() == 7 || deaths.is_empty() {
                        break;
                    }
                    let c = deaths.swap_remove(g.rng.below(deaths.len()));
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            "CFM_621t2" | "CFM_621t16" | "CFM_621t25" => {
                if t != 0 && g.characters(g.side(t)).contains(&t) {
                    let base = [3, 5, 8][tier as usize - 1];
                    let n = g.spell_base(i, id, base) * g.spell_factor(i);
                    g.ability_damage(i, id, t, n);
                }
            }
            "CFM_621t3" | "CFM_621t17" | "CFM_621t26" => g.gain_armor(i, 1 + 3 * tier),
            "CFM_621t6" | "CFM_621t24" | "CFM_621t32" => {
                for x in g.minions(i) {
                    g.buff(x, 0, 2 * tier);
                }
            }
            "CFM_621t5" | "CFM_621t19" | "CFM_621t27" => {
                let mut targets = g.minions(j);
                targets.retain(|&x| g.e[x].hp > 0);
                targets.sort_unstable();
                for _ in 0..tier {
                    if targets.is_empty() {
                        break;
                    }
                    let x = if targets.len() == 1 {
                        targets.pop().unwrap()
                    } else {
                        targets.swap_remove(g.rng.below(targets.len()))
                    };
                    g.freeze_target(x);
                }
            }
            "CFM_621t8" | "CFM_621t22" | "CFM_621t30" => g.draw_sequence(i, tier.into())?,
            "CFM_621t9" | "CFM_621t23" | "CFM_621t31" => {
                // Finish any pending draw sequence before adding the demons.
                for _ in 0..tier {
                    g.reactions.push_back(Reaction::Effect(
                        i,
                        id,
                        Effect::GainRandom("potion_demon"),
                    ));
                }
            }
            _ => return Err(5),
        }
    }
    g.deaths()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn kazakus_create_only_after_three_private_choices() {
        let mut g = fixture(&["CFM_621"]);
        let x = g.alloc("CS2_182").unwrap();
        let y = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![x, y];
        play(&mut g, 1, 0);
        assert!(g.wait.is_none());
        for tier in 0..3 {
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CFM_621", 0).unwrap();
            g.flush().unwrap();
            assert!(g.wait.is_none());
            g.return_minion(0, x, 0, 0).unwrap();
            g.p[0].deck.truncate(1);
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1 << tier]).unwrap();
            let first = g.wait.as_ref().unwrap().options[0].0;
            g.apply([5, 0, 0, 1]).unwrap();
            assert!(g.p[0].hand.is_empty());
            let opts = &g.wait.as_ref().unwrap().options;
            assert_eq!(opts.len(), 3);
            assert!(opts.iter().all(|&(c, _)| c != first));
            let second = opts[0].0;
            g.apply([5, 0, 0, 1]).unwrap();
            assert!(g.wait.is_none());
            let actual = g.e[g.p[0].hand[0]].name();
            assert_eq!(
                actual,
                book()
                    .mix_potion(
                        ["CFM_621t11", "CFM_621t12", "CFM_621t13"][tier],
                        second,
                        first
                    )
                    .unwrap()
            );
        }
    }
    #[test]
    fn kazakus_each_pair_is_castable_at_its_own_price() {
        let mut counts = [0; 5];
        for (&(base, _, _), &c) in &book().potions {
            let mut g = fixture(&[c]);
            let x = g.spawn(0, "CS2_182", 0).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            for i in 0..2 {
                g.spawn(i, "CS2_182", 0).unwrap();
            }
            let f = book().face(c).unwrap();
            let k = match base {
                "CFM_621t" => 0,
                "CFM_621t14" => 1,
                "CFM_621t15" => 2,
                "JAIL_504t3p" => 3,
                "VAC_523t" => 4,
                _ => panic!(),
            };
            counts[k] += 1;
            assert_eq!(f.cost, [1, 5, 10, 1, 1][k]);
            play(
                &mut g,
                1,
                if f.card.target == Target::SpellCharacter {
                    2
                } else {
                    0
                },
            );
            assert_eq!(g.p[0].mana, 10 - f.cost);
        }
        assert_eq!(counts, [36, 45, 45, 36, 36]);
    }
    #[test]
    fn kazakus_pair_priority_and_single_death_check() {
        let c = book()
            .mix_potion("CFM_621t12", "CFM_621t24", "CFM_621t18")
            .unwrap();
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        g.e[x].hp = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board, [x]);
        assert_eq!(g.e[x].hp, 2);
        let c = book()
            .mix_potion("CFM_621t13", "CFM_621t39", "CFM_621t29")
            .unwrap();
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .board
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["CFM_621_m5", "CS2_182"]
        );
    }
}
