use super::wave::Ability;
use super::*;
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match c {
        "CS2_082" | "BT_922t" => passive,
        "SW_431" => passive.on(Declared, HeroAttack(3)),
        "ULD_709" => passive.on(HeroDeclared, Armor(5)),
        "RLK_827" => Card {
            aura: Aura::PiercingSight,
            ..passive
        },
        "AV_118" => passive.on(HeroAttacked, SummonMany("BT_922t", 2)),
        "DED_519" => passive.on(HeroAttacked, Historical(Ability::DoubleShot)),
        "BAR_912" => passive.on(Start, Historical(Ability::PullOne)),
        "ETC_328" | "ICC_812" => passive.on(Death, Historical(Ability::PullSmaller)),
        "SW_042" => passive
            .on(Death, Historical(Ability::PullTrader))
            .hand(HandAction::Trade),
        "REV_020" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].mana;
            g.pull_from_deck(i, |e| e.local_cost() <= n, 0)
        }),
        "AV_312" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                let cost = g.e[t].f.cost;
                g.destroy_by(id, t);
                g.deaths()?;
                g.reactions.push_back(Reaction::Effect(
                    i,
                    id,
                    Historical(Ability::PullTier(cost + 1)),
                ));
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn caravan_reentry_and_every_bunny_reward() {
        crate::standard::history_tests::verify_history_plays(definition, [11, 2]);
        for c in ["GAME_005", "WW_001t", "EX1_014t", "CS2_082"] {
            let mut g = fixture(&[c]);
            g.spawn(0, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("no legal play for {c}"));
            g.apply(a).unwrap();
        }
    }
    #[test]
    fn caravan_knife_attack_before_and_after_damage() {
        let mut g = fixture(&["CS2_082"]);
        for c in ["AV_118", "ULD_709", "RLK_827", "DED_519"] {
            g.spawn(0, c, 0).unwrap();
        }
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        g.apply([4, 1, 20, 0]).unwrap();
        assert!(g.p[1].grave.contains(&x));
        assert_eq!(g.p[0].armor, 5 - g.e[x].atk as i32);
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        assert_eq!(g.p[0].board.len(), 6);
    }
    #[test]
    fn caravan_pull_physical_minions_without_battlecries() {
        let mut g = fixture(&[]);
        let one = g.alloc("TOY_913t2").unwrap();
        let other = g.alloc("CS2_182").unwrap();
        let small = g.alloc("TOY_913").unwrap();
        g.p[0].deck = vec![other, one, small];
        g.spawn(0, "BAR_912", 0).unwrap();
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert!(g.p[0].board.contains(&one));
        let wagon = g.spawn(0, "ICC_812", 0).unwrap();
        g.buff(wagon, 4, 0);
        g.e[wagon].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert!(g.p[0].board.contains(&small));
        assert_eq!(g.p[0].hand.len(), 1);
    }
}
