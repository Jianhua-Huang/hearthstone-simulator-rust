//! Physical stored cards, remembered spell material and delayed choices.
use super::wave::Ability;
use super::*;

const POTIONS: [Name; 10] = [
    "CFM_021", "CFM_065", "CFM_094", "CFM_603", "CFM_604", "CFM_608", "CFM_611", "CFM_620",
    "CFM_661", "CFM_662",
];
const HANDS: [Name; 3] = ["MIS_916a", "MIS_916b", "MIS_916c"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Remember,
    Store,
    Collect,
    Challenge,
    HighNoon,
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        match self {
            Self::Remember => {
                for record in g.e[id].extra().remembered_spells.clone() {
                    if g.p[i].deck.len() >= 99 {
                        break;
                    }
                    let x = record.create(g)?;
                    g.insert_shuffled(i, i, x, false);
                }
            }
            Self::Store => {
                let n = g.p[i].deck.len();
                if n > 0 {
                    let k = g.rng.below(n);
                    let x = g.p[i].deck.remove(k);
                    for reward in &mut g.p[i].trail_rewards {
                        reward.left_deck(x);
                    }
                    g.e[id].extra_mut().stored_deck_cards.push(x);
                    g.check_parity();
                }
            }
            Self::Collect => {
                for x in g.e[id].extra().stored_deck_cards.clone() {
                    if g.p.iter().any(|p| {
                        p.hand.contains(&x)
                            || p.deck.contains(&x)
                            || p.board.contains(&x)
                            || p.grave.contains(&x)
                    }) {
                        g.copy_to_hand(i, x)?;
                    } else {
                        g.give(i, x);
                    }
                }
            }
            Self::Challenge => {
                if g.active != i && g.e[id].extra().pro_gamer.is_some() {
                    let pick = g.e[id].extra_mut().pro_gamer.take();
                    g.names(Choice::Challenge(pick), id, HANDS.to_vec());
                }
            }
            Self::HighNoon => draws::Group::start(g, i, id, 2, draws::Reward::HighNoon)?,
        }
        Ok(())
    }
}
impl Duel {
    pub(in crate::standard) fn remember_played_spell(&mut self, id: Id) {
        let record = replay::Record::capture(id, &self.e[id], self.e[id].f);
        for p in &self.p {
            for &x in &p.board {
                let e = &mut self.e[x];
                if e.name() == "SCH_714" && !e.silent && e.hp > 0 && e.dormant == 0 {
                    e.extra_mut().remembered_spells.push(record);
                }
            }
        }
    }
}
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let body = |r| Historical(Ability::Keepsake(r));
    Some(match name {
        "SCH_714" => passive.on(Death, body(Reward::Remember)),
        "SW_069" => passive.on(End, body(Reward::Store)),
        "WW_399" => passive.on(Death, body(Reward::HighNoon)),
        "MIS_916" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::Challenge(Option::None), id, HANDS.to_vec());
            Ok(())
        })
        .on(EitherStart, body(Reward::Challenge)),
        "CFM_619" => Card::script(|g, Play { i, .. }| {
            let name = POTIONS[g.rng.below(POTIONS.len())];
            g.gain(i, name)?;
            Ok(())
        }),
        "CFM_094" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, AllCharacterDamage(g.spell(i, 5)), usize::MAX)
        }),
        "CFM_603" | "EX1_334" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0
                && g.living(1 - i, t)
                && g.attack(1 - i, t) <= if g.e[id].name() == "EX1_334" { 3 } else { 2 }
                && g.p[i].board.len() < 7
            {
                g.take_control(i, t);
                g.e[t].entered = g.turn - 1;
                g.e[t].return_to = Some(1 - i);
                g.e[t].extra_mut().amulet = Some((g.turn, false));
            }
            Ok(())
        })
        .target(Target::SmallEnemySpell(if name == "EX1_334" {
            3
        } else {
            2
        })),
        "CFM_604" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.heal_spell(i, t, 12);
            }
            g.perform(i, id, Draw(1), usize::MAX)
        })
        .target(Target::FriendlySpellCharacter),
        "CFM_608" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            let p = &mut g.p[i];
            p.max = (p.max - 1).max(0);
            p.mana = p.mana.min(p.max + p.temp);
            Ok(())
        })
        .target(Target::SpellMinion),
        "CFM_611" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 3, if g.e[t].tribe("demon") { 3 } else { 0 });
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "CFM_661" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                g.e[x].turn_bonus -= 3;
            }
            Ok(())
        }),
        "CFM_662" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 5);
            for x in g.all() {
                if !g.e[x].tribe("dragon") {
                    g.ability_damage(i, id, x, n);
                }
            }
            Ok(())
        }),
        "SW_026" => passive.on(PlayedOverload, Summon("EX1_tk11")),
        "TID_098" => passive, // friendly_cast_targets
        "DRG_306" => Card::script(|g, Play { i, id, .. }| {
            let j = 1 - i;
            let n = g.p[j].hand.len();
            if n == 0 {
                return Ok(());
            }
            let answer = g.e[g.p[j].hand[g.rng.below(n)]].name();
            let mut pool = vec![];
            for &c in g.p[j].original_deck.iter() {
                if !g.p[j].hand.iter().any(|&x| g.e[x].name() == c) && !pool.contains(&c) {
                    pool.push(c);
                }
            }
            let mut picks = g.sample(&pool, 2);
            picks.push(answer);
            g.rng.shuffle(&mut picks);
            g.names(Choice::Glimmer(answer), id, picks);
            Ok(())
        }),
        "ETC_410" => Card::script(|g, Play { i, id, .. }| {
            let n =
                g.p.iter()
                    .map(|p| p.deaths.len() - p.deaths_at_start)
                    .sum::<usize>() as i64;
            if g.living(i, id) {
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "CFM_342" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].weapon != 0 && g.weapon_attack(i) >= 3 && g.living(i, id) {
                g.buff(id, 4, 4);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn keepsakes_returns_and_spells() {
        // The shared fixture has only 4-Attack minions, outside both control spells’ range.
        crate::standard::history_tests::verify_history_plays(
            |c| {
                if matches!(c, "CFM_603" | "EX1_334") {
                    None
                } else {
                    definition(c)
                }
            },
            [10, 6],
        );
        let mut g = fixture(&["CFM_603"]);
        let high = g.spawn(1, "CS2_182", 0).unwrap();
        let low = g.spawn(1, "CS2_142", 1).unwrap();
        assert!(!g.legal(0).contains(&[2, 1, 20, -1]));
        play(&mut g, 1, 21);
        assert!(g.p[0].board.contains(&low) && g.p[1].board.contains(&high));
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[1].board.contains(&low));
        for c in POTIONS {
            assert!(book().faces[c].card.playable());
        }
    }
    #[test]
    fn keepsakes_gamer_prompt_only_if_source_survives() {
        let mut g = fixture(&["MIS_916"]);
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        let mut lost = g.clone();
        lost.silence_minion(lost.p[0].board[0]);
        lost.apply([1, 0, 0, 0]).unwrap();
        assert!(lost.wait.is_none());
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.actor(), 1);
        assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
        let mut tie = g.clone();
        tie.apply([5, 0, 0, 1]).unwrap();
        g.apply([5, 0, 0, 2]).unwrap();
        assert_eq!(g.p[1].hand.len(), tie.p[1].hand.len() + 2);
        assert!(g.wait.is_none());
    }
    #[test]
    fn keepsakes_elekk_and_teller() {
        let mut g = fixture(&["GAME_005"]);
        let x = g.spawn(0, "SCH_714", 0).unwrap();
        let y = g.spawn(1, "SCH_714", 0).unwrap();
        g.p[0].deck.clear();
        g.p[1].deck.clear();
        play(&mut g, 1, 0);
        g.e[x].hp = 0;
        g.e[y].hp = 0;
        g.deaths().unwrap();
        for p in &g.p {
            assert_eq!(p.deck.len(), 1);
            assert_eq!(g.e[p.deck[0]].name(), "GAME_005");
        }
        let z = g.spawn(0, "SW_069", 0).unwrap();
        let stored = g.p[0].deck[0];
        g.apply([1, 0, 0, 0]).unwrap();
        assert!(g.p[0].deck.is_empty());
        g.e[z].hp = 0;
        g.deaths().unwrap();
        assert!(g.p[0].hand.contains(&stored));
    }
    #[test]
    fn keepsakes_only_lower_cost_draw_is_destroyed() {
        let mut g = fixture(&["CS2_182"]);
        let keep = g.p[0].hand[0];
        let a = g.alloc("GAME_005").unwrap();
        let b = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![a];
        g.p[1].deck = vec![b];
        let x = g.spawn(0, "WW_399", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.p[0].hand, [keep]);
        assert!(g.p[0].grave.contains(&a));
        assert!(g.p[1].hand.contains(&b));
    }
}
