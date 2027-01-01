//! Cards shuffled into the opposing deck, with their cast-on-draw effects.
use super::*;

const PLAGUES: [Name; 3] = ["TTN_450t", "TTN_450t2", "TTN_450t3"];

impl Face {
    pub(in crate::standard) fn plague(&self) -> bool {
        PLAGUES.contains(&self.name)
    }
}
impl Duel {
    pub(in crate::standard) fn roll_plague(&mut self) -> Name {
        PLAGUES[self.rng.below(PLAGUES.len())]
    }
    pub(in crate::standard) fn note_plague(&mut self, owner: Seat, x: Id) {
        if self.e[x].f.plague() {
            self.p[1 - owner].extra_mut().plagues_shuffled += 1;
        }
    }
}

fn plague(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let j = 1 - i;
    g.ability_damage(i, id, g.p[i].hero, g.spell(i, 2));
    match g.e[id].name() {
        "TTN_450t" => g.heal_spell(i, g.p[j].hero, 2),
        "TTN_450t2" => g.spawn_by_card(i, j, "RLK_070t", usize::MAX)?,
        _ => g.add_price(i, Price::FrostPlague),
    }
    Ok(())
}

fn tnt(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    for hand in [true, false] {
        let zone = if hand { &g.p[i].hand } else { &g.p[i].deck };
        let choices: Vec<_> = zone
            .iter()
            .copied()
            .filter(|&x| g.e[x].name() != "WW_372t")
            .collect();
        if choices.is_empty() {
            continue;
        }
        let x = choices[g.rng.below(choices.len())];
        if hand {
            g.retire_hand_entry(i, x);
        }
        g.destroy_stored_matching(i, hand, |y, _| y == x);
    }
    let board: Vec<_> = g.p[i]
        .board
        .iter()
        .copied()
        .filter(|&x| {
            let e = &g.e[x];
            e.f.kind == "location"
                || (e.f.kind == "minion" && e.hp > 0 && e.dormant == 0 && !e.building())
        })
        .collect();
    if !board.is_empty() {
        let x = board[g.rng.below(board.len())];
        if g.e[x].f.kind == "location" {
            g.remove_location(i, x);
        } else {
            g.destroy_by(id, x);
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "WW_372" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, 1 - i, std::iter::repeat_n(("WW_372t", Option::None), 3))
        }),
        "WW_372t" => Card::script(tnt),
        "TTN_450" => Card::default().on(Window::Death, Historical(super::wave::Ability::Plagues)),
        "TTN_850" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].extra_mut().endless_plagues = true;
            g.shuffle_generated(i, 1 - i, PLAGUES.into_iter().map(|c| (c, Option::None)))
        }),
        "TTN_455" => Card::script(|g, Play { i, id, .. }| {
            let choices: Vec<_> = g.p[1 - i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.plague())
                .collect();
            if !choices.is_empty() {
                let x = choices[g.rng.below(choices.len())];
                g.destroy_stored_matching(1 - i, false, |y, _| x == y);
                g.perform(i, id, EnemyDamage(3, false), usize::MAX)?;
            }
            Ok(())
        }),
        c if PLAGUES.contains(&c) => Card::script(plague),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn plagues_zone_and_direct_play() {
        crate::standard::history_tests::verify_history_plays(definition, [4, 4]);
    }
    #[test]
    fn plagues_endless_reinsert_after_replacement_draw_and_fatigue() {
        for empty in [true, false] {
            let mut g = fixture(&["TTN_850", "TTN_459"]);
            let guardian = g.p[0].hand[1];
            let hero = g.p[0].hero;
            let enemy = g.p[1].hero;
            g.damage(hero, 4);
            g.p[1].deck.clear();
            g.p[1].hand.clear();
            play(&mut g, 1, 0);
            assert_eq!(g.cost(0, guardian), 8);
            assert_eq!(g.p[1].deck.len(), 3);
            for c in PLAGUES {
                assert!(g.p[1].deck.iter().any(|&x| g.e[x].name() == c));
            }
            if !empty {
                let x = g.alloc("CS2_182").unwrap();
                g.p[1].deck.push(x);
            }
            g.draw(1);
            g.flush().unwrap();
            assert_eq!(g.e[enemy].hp, 24 - i64::from(empty));
            assert_eq!(g.e[hero].hp, 28);
            assert_eq!(g.cost(0, guardian), 5);
            assert_eq!(g.p[1].deck.len(), 3);
            assert_eq!(g.p[1].hand.len(), usize::from(!empty));
            assert!(g.controlled(0, "RLK_070t"));
            let y = g.gain(1, "CS2_182").unwrap();
            assert_eq!(g.cost(1, y), 5);
            g.p[1].pay_modifiers(&g.e[y]);
            assert_eq!(g.cost(1, y), 4);
        }
    }
    #[test]
    fn plagues_destroyed_burned_and_held_are_not_endless_draws() {
        let mut g = fixture(&["TTN_450", "TTN_455"]);
        g.p[1].deck.clear();
        let victim = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        g.e[g.p[0].board[0]].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[1].deck.len(), 2);
        g.p[1].extra_mut().endless_plagues = true;
        play(&mut g, 1, 0);
        assert_eq!(g.e[victim].hp, 2);
        assert_eq!(g.p[1].deck.len(), 1);
        while g.p[1].hand.len() < 10 {
            g.gain(1, "CS2_182").unwrap();
        }
        g.draw(1);
        g.flush().unwrap();
        assert!(g.p[1].deck.is_empty());
        assert_eq!(g.e[g.p[1].hero].hp, 30);
        g.gain(0, "TTN_450t3").unwrap();
        g.p[0].extra_mut().endless_plagues = true;
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        assert!(g.p[0].deck.is_empty());
        let big = g.gain(0, "TTN_459").unwrap();
        assert_eq!(g.cost(0, big), 10);
    }
    #[test]
    fn plagues_tnt_excludes_other_tnt_and_triggers_board_deaths() {
        let mut g = fixture(&["WW_372t", "WW_372t", "CS2_182"]);
        let kept = g.alloc("WW_372t").unwrap();
        let other = g.alloc("WW_044t").unwrap();
        g.p[0].deck = vec![kept, other];
        g.spawn(0, "WW_044", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [kept]);
        assert!(g.p[0].board.is_empty());
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.e[x].name())
                .collect::<Vec<_>>(),
            ["WW_372t", "WW_044t"]
        );
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        g.draw(0);
        g.flush().unwrap();
        assert!(g.p[0].deck.is_empty());
        assert_eq!(g.p[0].hand.len(), 1);
        assert_eq!(g.e[g.p[0].hero].hp, 29);
    }
    #[test]
    fn plagues_lightray_and_sand_worm_follow_up() {
        let mut g = fixture(&["BT_020", "TID_077", "GAME_005"]);
        play(&mut g, 1, 0);
        play(&mut g, 2, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 8);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].extra().paladin_plays, 2);
        let mut g = fixture(&["OG_308"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.e[x].entered = 0;
        g.spawn(1, "CS2_182", 0).unwrap();
        g.spawn(1, "CS2_182", 1).unwrap();
        g.apply([4, 10, 20, 0]).unwrap();
        assert!(g.legal(0).contains(&[4, 10, 20, 0]));
        g.apply([4, 10, 2, 0]).unwrap();
        assert!(!g.legal(0).contains(&[4, 10, 20, 0]));
    }
}
