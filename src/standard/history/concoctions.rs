//! A mixed Concoction has a fixed printing and effect order for each unordered pair.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Brew {
    Summon,
    Destroy,
    Damage,
    Foreign,
    Draw,
}
use Brew::*;

const SINGLE: [(Name, Brew); 5] = [
    ("RLK_570t1", Summon),
    ("RLK_570t2", Destroy),
    ("RLK_570t3", Damage),
    ("RLK_570t4", Foreign),
    ("RLK_570t5", Draw),
];
const MIXED: [(Name, Brew, Brew); 15] = [
    ("RLK_570t1t1", Summon, Foreign),
    ("RLK_570t1t2", Summon, Destroy),
    ("RLK_570t1t3", Damage, Summon),
    ("RLK_570t1t4", Summon, Summon),
    ("RLK_570t2t1", Damage, Destroy),
    ("RLK_570t2t2", Destroy, Destroy),
    ("RLK_570t3t", Damage, Damage),
    ("RLK_570t4t1", Foreign, Destroy),
    ("RLK_570t4t2", Damage, Foreign),
    ("RLK_570t4t3", Foreign, Foreign),
    ("RLK_570tt1", Draw, Summon),
    ("RLK_570tt2", Damage, Draw),
    ("RLK_570tt3", Draw, Foreign),
    ("RLK_570tt4", Draw, Destroy),
    ("RLK_570tt5", Draw, Draw),
];

fn single(c: Name) -> Option<Brew> {
    SINGLE.iter().find(|x| x.0 == c).map(|x| x.1)
}
fn recipe(c: Name) -> Option<(Brew, Option<Brew>)> {
    if let Some(b) = single(c) {
        return Some((b, None));
    }
    MIXED.iter().find(|x| x.0 == c).map(|x| (x.1, Some(x.2)))
}

impl Face {
    pub(in crate::standard) fn concoction(&self) -> bool {
        recipe(self.name).is_some()
    }
}
impl Duel {
    pub(in crate::standard) fn gain_concoction(&mut self, i: Seat) -> Checked {
        let c = SINGLE[self.rng.below(SINGLE.len())].0;
        self.gain(i, c)?;
        Ok(())
    }
    pub(in crate::standard) fn mix_concoction(&mut self, i: Seat, id: Id) {
        let Some(a) = single(self.e[id].name()) else {
            return;
        };
        let Some((other, b)) = self.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| x != id)
            .find_map(|x| single(self.e[x].name()).map(|b| (x, b)))
        else {
            return;
        };
        let &(c, _, _) = MIXED
            .iter()
            .find(|&&(_, x, y)| (x, y) == (a, b) || (x, y) == (b, a))
            .expect("complete Concoction table");
        self.p[i].hand.retain(|&x| x != other);
        self.retire_hand_entry(i, other);
        self.e[id] = Piece {
            starting_owner: self.e[id].starting_owner,
            face_replaced: true,
            cost_origin: self.order,
            ..Piece::new(&book().faces[c])
        };
    }
}

fn cast(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let (first, second) = recipe(g.e[id].name()).ok_or(5)?;
    for effect in [Some(first), second].into_iter().flatten() {
        let action = match effect {
            Summon => Effect::FromPool("cycle3"),
            Draw => Effect::Draw(2),
            Foreign => Effect::GainDiscounted(g.class_pool(i, "shaku")?, 3),
            Destroy => Effect::RandomDestroy,
            Damage => {
                if t != 0 && g.e[t].hp > 0 {
                    g.ability_damage(i, id, t, g.spell(i, 3));
                }
                continue;
            }
        };
        g.reactions.push_back(Reaction::Effect(i, id, action));
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    if name == "RLK_568" {
        return Some(Card::script(|g, Play { i, .. }| g.gain_concoction(i)));
    }
    let (first, _) = recipe(name)?;
    let card = Card::script(cast);
    Some(if first == Damage {
        card.target(Target::SpellCharacter)
    } else {
        card
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn concoction_complete_table_and_both_orders() {
        crate::standard::history_tests::verify_history_plays(definition, [1, 20]);
        for &(a, x) in &SINGLE {
            for &(b, y) in &SINGLE {
                let mut g = fixture(&[a, b]);
                assert_eq!(g.p[0].hand.len(), 1);
                let c = g.e[g.p[0].hand[0]].name();
                let (first, second) = recipe(c).unwrap();
                assert!((first, second) == (x, Some(y)) || (first, second) == (y, Some(x)));
                g.gain(0, a).unwrap();
                assert_eq!(g.p[0].hand.len(), 2);
                let hp = g.e[g.p[1].hero].hp;
                for _ in 0..2 {
                    g.spawn(1, "CS2_182", 0).unwrap();
                }
                let count = |kind| usize::from(kind == x) + usize::from(kind == y);
                play(&mut g, 1, if count(Damage) > 0 { 2 } else { 0 });
                assert_eq!(hp - g.e[g.p[1].hero].hp, 3 * count(Damage) as i64);
                assert_eq!(g.p[1].board.len(), 2 - count(Destroy));
                assert_eq!(g.p[0].board.len(), count(Summon));
                assert_eq!(g.p[0].hand.len(), 1 + count(Draw) * 2 + count(Foreign));
                assert_eq!(
                    g.p[0]
                        .hand
                        .iter()
                        .filter(|&&u| g.e[u].discount == 3)
                        .count(),
                    count(Foreign)
                );
            }
        }
    }
    #[test]
    fn concoction_full_hand_and_repeated_damage() {
        let mut g = fixture(&["RLK_570t3"]);
        for _ in 0..9 {
            g.gain(0, "CS2_182").unwrap();
        }
        g.gain(0, "RLK_570t1").unwrap();
        assert_eq!(g.p[0].hand.len(), 10);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "RLK_570t3");
        let mut g = fixture(&["RLK_570t3", "RLK_570t3"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[x].flags |= SHIELD;
        play(&mut g, 1, 20);
        assert_eq!(g.e[x].hp, 2);
    }
}
