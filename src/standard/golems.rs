//! Golem size, printed keyword and ability uniquely determine its face.
use super::*;
const SIZES: [Name; 3] = ["BAR_079_m1", "BAR_079_m2", "BAR_079_m3"];
pub(super) const KEYWORDS: [Name; 6] = [
    "BAR_079t4",
    "BAR_079t5",
    "BAR_079t6",
    "BAR_079t7",
    "BAR_079t8",
    "BAR_079t9",
];
const FLAGS_BY_KEY: [i32; 6] = [RUSH, TAUNT, SHIELD, DRAIN, STEALTH, POISON];
pub(super) fn abilities(base: Name) -> Checked<&'static [Name; 6]> {
    Ok(match base {
        "BAR_079_m1" => &[
            "BAR_079t10",
            "BAR_079t11",
            "BAR_079t12",
            "BAR_079t13",
            "BAR_079t14",
            "BAR_079t15",
        ],
        "BAR_079_m2" => &[
            "BAR_079t10b",
            "BAR_079t11",
            "BAR_079t12b",
            "BAR_079t13b",
            "BAR_079t14b",
            "BAR_079t15b",
        ],
        "BAR_079_m3" => &[
            "bar_079t10c",
            "BAR_079t11",
            "BAR_079t12c",
            "BAR_079t13c",
            "BAR_079t14c",
            "BAR_079t15c",
        ],
        _ => return Err(1),
    })
}

impl Book {
    pub(super) fn add_golem(&mut self, base: Name, key: Name, body: Name, name: Name) -> Checked {
        let template = *self.faces.get(base).ok_or(1)?;
        let flag = KEYWORDS.iter().position(|&x| x == key).ok_or(1)?;
        let part = abilities(base)?.iter().position(|&x| x == body).ok_or(1)?;
        let power = match template.cost {
            1 => 1,
            5 => 2,
            10 => 4,
            _ => return Err(1),
        };
        let card = match part {
            0 => Card::script(strengthen),
            1 => Card::script(copy),
            2 => Card::script(freeze),
            3 => Card::script(fire),
            4 => Card::default(),
            5 => Card::play(Effect::Draw(power)),
            _ => return Err(1),
        };
        self.minion_sets.insert(name, self.minion_sets[base]);
        self.crafted.insert(
            name,
            Face {
                name,
                flags: FLAGS_BY_KEY[flag],
                spell: if part == 4 { power as i32 } else { 0 },
                cry: part != 4,
                card,
                ..template
            },
        );
        self.golems.insert((base, key, body), name);
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    (name == "BAR_079").then(|| {
        Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deck.iter().all(|&x| g.e[x].local_cost() != 4) {
                g.names(Choice::GolemSize, id, SIZES.to_vec());
            }
            Ok(())
        })
    })
}
fn strengthen(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let n = match g.e[id].f.cost {
        1 => 1,
        5 => 2,
        _ => 4,
    };
    for x in g.minions(i) {
        if x != id {
            g.buff(x, n, n);
        }
    }
    Ok(())
}
fn copy(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.living(i, id) {
        g.copy_current(i, id, usize::MAX)?;
    }
    Ok(())
}
fn targets(g: &mut Duel, i: Seat, id: Id) -> Vec<Id> {
    let enemies = g.minions(1 - i);
    let n = match g.e[id].f.cost {
        1 => 1,
        5 => 2,
        _ => return enemies,
    };
    if enemies.len() <= n {
        enemies
    } else {
        g.sample(&enemies, n)
    }
}
fn freeze(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    for x in targets(g, i, id) {
        g.freeze_target(x);
    }
    Ok(())
}
fn fire(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    for x in targets(g, i, id) {
        g.ability_damage(i, id, x, 3);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn golem_no_four_and_three_stage_construction() {
        let mut g = fixture(&["BAR_079"]);
        let x = g.alloc("BAR_079").unwrap();
        g.p[0].deck = vec![x];
        play(&mut g, 1, 0);
        assert!(g.wait.is_none());
        g.p[0].deck.clear();
        let x = g.p[0].board[0];
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 1, 0);
        let mut selected = vec![];
        for _ in 0..3 {
            assert!(g.p[0].hand.is_empty());
            let opts = &g.wait.as_ref().unwrap().options;
            assert_eq!(opts.len(), 3);
            selected.push(opts[1].0);
            g.apply([5, 0, 0, 2]).unwrap();
        }
        assert_eq!(
            g.e[g.p[0].hand[0]].name(),
            book().golems[&(selected[0], selected[1], selected[2])]
        );
    }
    #[test]
    fn golem_all_faces_reenter_with_printed_ability() {
        assert_eq!(book().golems.len(), 108);
        for (tier, base) in SIZES.into_iter().enumerate() {
            for (k, key) in KEYWORDS.into_iter().enumerate() {
                for (part, &body) in abilities(base).unwrap().iter().enumerate() {
                    let c = book().golems[&(base, key, body)];
                    let mut g = fixture(&[]);
                    let x = g.spawn(0, c, 0).unwrap();
                    g.flush().unwrap();
                    assert_eq!(g.p[0].board, [x]);
                    g.return_minion(0, x, 0, 0).unwrap();
                    let ally = g.spawn(0, "CS2_182", 0).unwrap();
                    for pos in 0..3 {
                        g.spawn(1, "CS2_182", pos).unwrap();
                    }
                    let h = g.p[0].hero;
                    g.e[h].hp = 10;
                    play(&mut g, 1, 0);
                    assert_eq!(g.e[x].f.flags, FLAGS_BY_KEY[k]);
                    assert_eq!(g.e[x].f.cry, part != 4);
                    let n = [1, 2, 4][tier];
                    let hits = [1, 2, 3][tier];
                    match part {
                        0 => assert_eq!(g.e[ally].atk, g.e[ally].f.atk + n),
                        1 => assert_eq!(
                            g.p[0].board.iter().filter(|&&x| g.e[x].name() == c).count(),
                            2
                        ),
                        2 => assert_eq!(
                            g.p[1].board.iter().filter(|&&x| g.e[x].freeze).count(),
                            hits
                        ),
                        3 => {
                            if k == 5 {
                                assert_eq!(g.p[1].deaths.len(), hits);
                            } else {
                                assert_eq!(
                                    g.p[1]
                                        .board
                                        .iter()
                                        .filter(|&&x| g.e[x].hp < g.e[x].max)
                                        .count(),
                                    hits
                                );
                            }
                            if k == 3 {
                                assert_eq!(g.e[h].hp, 10 + 3 * hits as i64);
                            }
                        }
                        4 => assert_eq!(g.board_spell_damage(0), n as i32),
                        _ => assert_eq!(g.p[0].hand.len(), n as usize),
                    }
                }
            }
        }
    }
    #[test]
    fn golem_other_replay_dependencies() {
        let mut g = fixture(&["MIS_706", "TOY_400t3"]);
        let listener = g.spawn(1, "SW_073", 0).unwrap();
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!(g.p[0].hand.len(), 2);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand.len(), 3);
        let n = g.p[1].hand.len();
        play(&mut g, 1, 0);
        assert!(g.living(1, listener));
        assert_eq!(g.p[1].hand.len(), n + 1);
        assert_eq!(g.e[g.p[1].hand[n]].f.cost, 0);
    }
}
