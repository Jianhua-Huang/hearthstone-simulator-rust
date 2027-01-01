use super::wave::Ability;
use super::*;

const SERVINGS: [[Name; 3]; 5] = [
    ["VAC_323", "VAC_323t", "VAC_323t2"],
    ["VAC_338", "VAC_338t", "VAC_338t2"],
    ["VAC_404", "VAC_404t1", "VAC_404t2"],
    ["VAC_916", "VAC_916t2", "VAC_916t3"],
    ["VAC_951", "VAC_951t", "VAC_951t2"],
];
const SOLDIERS: [Name; 8] = [
    "TOY_814t",
    "TOY_814t2",
    "TOY_814t3",
    "TOY_814t4",
    "TOY_814t5",
    "TOY_814t6",
    "TOY_814t7",
    "TOY_814t8",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Serve,
    Haunt,
    Soldiers,
    Doll,
    Prelate,
    Bottom(Name),
    Strike,
    Beast,
    Student,
    Merchant,
    Egg,
    Bones,
    Load,
    Fire,
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use Reward::*;
        match self {
            Serve => {
                let c = [
                    "VAC_323", "VAC_338", "VAC_404", "VAC_520", "VAC_916", "VAC_951",
                ][g.rng.below(6)];
                g.gain(i, c)?;
            }
            Haunt => {
                if !g.p[i].hand.is_empty() {
                    let x = g.p[i].hand[g.rng.below(g.p[i].hand.len())];
                    g.e[x].extra_mut().haunted = g.e[x].extra().haunted.saturating_add(1);
                }
            }
            Soldiers => {
                for j in 0..5 {
                    if g.p[i].board.len() == 7 {
                        break;
                    }
                    let c = SOLDIERS[g.rng.below(8)];
                    g.spawn_by_card(i, i, c, k.saturating_add(j))?;
                }
            }
            Doll => {
                let (a, h) = g.e[id].innate_stats();
                if h > 1 {
                    let x = g.alloc(g.e[id].name())?;
                    g.e[x].imprint_growth(Some(((a - 1).max(0), h - 1)));
                    g.recruit(i, i, x, k)?;
                }
            }
            Prelate => {
                let mut piece = g.e[id].physical_copy();
                piece.hp = piece.max;
                piece.dormant = 0;
                piece.attacks = 0;
                piece.turn_bonus = 0;
                piece.freeze = false;
                let x = g.e.len();
                g.e.push(piece);
                g.insert_shuffled(i, i, x, false);
            }
            Bottom(c) => {
                if g.p[i].deck.len() < 99 {
                    let x = g.alloc(c)?;
                    g.p[i].deck.push(x);
                    g.check_parity();
                }
            }
            Strike => {
                if let Some(x) = g.random_minion(1 - i, id) {
                    g.ability_damage(i, id, x, 5);
                    g.deaths()?;
                }
            }
            Beast => g.pull_from_deck(i, |e| e.f.kind == "minion" && e.tribe("beast"), 0)?,
            Student => {
                let (a, h) = g.e[id].innate_stats();
                let x = g.alloc(g.e[id].name())?;
                g.e[x].imprint_growth(Some((a + 3, h + 3)));
                g.insert_shuffled(i, i, x, false);
            }
            Merchant => {
                for x in g.e[id].extra().discarded_merchandise.clone() {
                    for _ in 0..2 {
                        g.copy_to_hand(i, x)?;
                    }
                }
            }
            Egg => {
                for (x, entry) in g.e[id].extra().eggs.clone() {
                    if g.e[x].residence == entry && g.p.iter().any(|p| p.board.contains(&x)) {
                        g.destroy_by(id, x);
                    }
                }
                g.deaths()?;
            }
            Bones => g.p[i].extra_mut().bone_piles.push(g.e[id].name()),
            Load => g.e[id].progress += 2,
            Fire => g.split_hits(i, id, g.e[id].progress)?,
        }
        Ok(())
    }
}
fn drink(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let (group, step) = SERVINGS
        .iter()
        .enumerate()
        .find_map(|(n, row)| row.iter().position(|&x| x == c).map(|k| (n, k)))
        .ok_or(5)?;
    match group {
        0 => g.perform(i, id, Effect::EnemyDamage(g.spell(i, 1), true), 0)?,
        1 => {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.buff(t, 2, 1);
            }
        }
        2 => {
            let n = g.spell(i, 2);
            g.ability_damage(i, id, t, n);
            g.ability_damage(i, id, g.p[i].hero, n);
        }
        3 => g.e[t].flags |= SHIELD,
        _ => g.ability_damage(i, id, t, g.spell(i, 3)),
    }
    if step < 2 {
        g.gain(i, SERVINGS[group][step + 1])?;
    }
    g.deaths()
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    let reward = |r| Historical(Ability::Drink(r));
    let death = |r| Card::default().on(Window::Death, reward(r));
    Some(match c {
        "ULD_290" => Card::default().on(Window::PlayedMinion, BuffRandomHand(1, 1)),
        "RLK_822" => death(Reward::Haunt),
        "RLK_822t" => Card::default(),
        "TOY_814" => death(Reward::Soldiers),
        _ if SOLDIERS.contains(&c) => Card::default(),
        "TOY_893" => death(Reward::Doll),
        "TRL_306" => death(Reward::Prelate),
        "TSC_057" => death(Reward::Bottom("TSC_057t")),
        "TSC_945" => death(Reward::Bottom("TSC_945t")),
        "TSC_057t" => Card::default().on(Window::AfterAttack, reward(Reward::Strike)),
        "TSC_945t" => death(Reward::Beast),
        "TTN_482" => death(Reward::Student),
        "ULD_163" => Card::script(|g, Play { i, id, .. }| {
            let Some(high) = g.p[i].hand.iter().map(|&x| g.cost(i, x)).max() else {
                return Ok(());
            };
            let choices = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.cost(i, x) == high)
                .collect();
            if let Some(x) = g.pick_from(choices, 1).pop() {
                g.e[id].extra_mut().discarded_merchandise.push(x);
                g.discard_hand_card(i, x);
            }
            Ok(())
        })
        .on(Window::Death, reward(Reward::Merchant)),
        "VAC_461" => death(Reward::Serve),
        "VAC_946" => Card::script(|g, Play { i, id, .. }| {
            g.spawn_group(i, i, "FP1_007", usize::MAX, |g, x| {
                let entry = g.e[x].residence;
                g.e[id].extra_mut().eggs.push((x, entry));
                Ok(())
            })
        })
        .on(Window::Death, reward(Reward::Egg)),
        "WC_027" => Card::default().on(Window::Death, FromPool("adventurer")),
        "WW_324" => death(Reward::Bones),
        "WW_431" => Card::default().on(Window::End, reward(Reward::Load)),
        _ if c.starts_with("VAC_") && SERVINGS.iter().any(|row| row.contains(&c)) => {
            Card::script(drink).target(match &c[..7] {
                "VAC_323" => Target::None,
                "VAC_338" => Target::HandMinion,
                "VAC_916" => Target::SpellCharacter,
                _ => Target::SpellMinion,
            })
        }
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }
    #[test]
    fn drinks_all_six_sequences_use_three_servings() {
        for row in SERVINGS
            .into_iter()
            .chain([["VAC_520", "VAC_520t", "VAC_520t2"]])
        {
            let mut g = fixture(&["CS2_182", row[0]]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            g.buff(x, 0, 20);
            g.e[g.p[0].hero].hp = 10;
            for c in row {
                assert_eq!(g.e[g.p[0].hand[1]].name(), c);
                let action = g
                    .legal(0)
                    .into_iter()
                    .find(|a| a[0] == 2 && a[1] == 2)
                    .unwrap_or_else(|| panic!("{c}"));
                g.apply(action).unwrap();
            }
            assert_eq!(g.p[0].hand.len(), 1);
            if row[0] == "VAC_951" {
                assert_eq!(g.e[g.p[0].hero].hp, 19);
            }
            if row[0] == "VAC_338" {
                assert_eq!(g.e[g.p[0].hand[0]].atk, 10);
            }
        }
    }
    #[test]
    fn drinks_death_storage_and_exact_egg() {
        let mut g = fixture(&["ULD_163", "CS2_182", "CS2_171"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        kill(&mut g, x);
        assert_eq!(g.p[0].hand.len(), 3);
        assert_eq!(g.p[0].discards, 1);
        let mut g = fixture(&["VAC_946"]);
        let other = g.spawn(0, "FP1_007", 0).unwrap();
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        kill(&mut g, x);
        assert!(g.living(0, other));
        assert_eq!(g.p[0].board.len(), 2);
    }
    #[test]
    fn drinks_shuffled_stats_and_shrinking_doll() {
        for c in ["TRL_306", "TTN_482"] {
            let mut g = fixture(&[]);
            g.p[0].deck.clear();
            let x = g.spawn(0, c, 0).unwrap();
            g.buff(x, 2, 2);
            kill(&mut g, x);
            let y = g.p[0].deck[0];
            assert_eq!(g.e[y].hp, g.e[y].f.hp + if c == "TRL_306" { 2 } else { 3 });
        }
        let mut g = fixture(&[]);
        g.spawn(0, "TOY_893", 0).unwrap();
        for h in [3, 2, 1] {
            let x = g.p[0].board[0];
            assert_eq!(g.e[x].hp, h);
            kill(&mut g, x);
        }
        assert!(g.p[0].board.is_empty());
    }
    #[test]
    fn drinks_haunt_and_excavate_consume_once() {
        let mut g = fixture(&["CS2_171"]);
        let x = g.spawn(0, "RLK_822", 0).unwrap();
        kill(&mut g, x);
        play(&mut g, 1, 0);
        assert!(g.controlled(0, "RLK_822t"));
        let x = g.spawn(0, "WW_324", 0).unwrap();
        kill(&mut g, x);
        for _ in 0..2 {
            g.excavate(0).unwrap();
            g.flush().unwrap();
        }
        assert_eq!(g.p[0].board.len(), 3);
    }
    #[test]
    fn drinks_sunken_rewards_and_miscellaneous_deaths() {
        for c in [
            "TOY_814", "TSC_057", "TSC_945", "VAC_461", "WC_027", "WW_431",
        ] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            if c == "WW_431" {
                g.apply([1, 0, 0, 0]).unwrap();
            }
            kill(&mut g, x);
            match c {
                "TOY_814" => assert_eq!(g.p[0].board.len(), 5),
                "TSC_057" | "TSC_945" => {
                    assert_eq!(g.e[*g.p[0].deck.last().unwrap()].name(), format!("{c}t"))
                }
                "WW_431" => assert_eq!(g.e[g.p[1].hero].hp, 28),
                "VAC_461" => assert_eq!(g.p[0].hand.len(), 1),
                _ => assert_eq!(g.p[0].board.len(), 1),
            }
        }
        let mut g = fixture(&["CS2_171", "CS2_182"]);
        g.spawn(0, "ULD_290", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].hp, 6);
    }
}
