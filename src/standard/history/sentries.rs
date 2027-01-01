//! Live cost, combat and hero-power providers.
use super::wave::Ability;
use super::*;
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "AT_080" => aura(Aura::PowerTwice),
        "AT_085" => aura(Aura::PowerOne),
        "AT_109" => Card {
            cannot_attack: true,
            ..passive.on(ManualPower, Historical(Ability::InspireGuard))
        },
        "EX1_315" => aura(Aura::SummoningPortal),
        "TOY_102" => aura(Aura::GuardAdjacent),
        "RLK_952" => aura(Aura::Enchanter),
        "WC_015" | "AV_291" | "EX1_608" => passive,
        "BT_730" => Card {
            attack_bonus: cards::AttackBonus::Uninjured(2),
            ..passive
        },
        "TOY_821" => passive.on(FrostFinished, Grant(REBORN)),
        "CFM_853" => Card::play(BuffRandomHand(1, 1)),
        "GVG_040" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 1);
            Ok(())
        })
        .on(FriendlyMurlocDeath, Draw(1)),
        "BOT_550" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id)
                && g.p[i]
                    .hand
                    .iter()
                    .any(|&x| g.e[x].f.kind == "spell" && g.cost(i, x) >= 5)
            {
                g.buff(id, 1, 1);
            }
            Ok(())
        }),
        "RLK_867" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t]
                    .extra_mut()
                    .granted_rattles
                    .push(SummonAtSource("NX2_032t"));
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "BAR_307" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.kind == "spell")
                .count();
            g.perform(i, id, SplitEnemyMinions(n as i32), usize::MAX)
        }),
        "GIL_807" => passive.on(SpellStart, DrawMinion),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn sentries_returns() {
        crate::standard::history_tests::verify_history_plays(definition, [17, 0]);
    }
    #[test]
    fn sentries_power_cost_limit_and_guard() {
        let mut g = fixture(&[]);
        g.spawn(0, "AT_080", 0).unwrap();
        g.spawn(0, "AT_085", 1).unwrap();
        let guard = g.spawn(0, "AT_109", 2).unwrap();
        g.e[guard].entered -= 1;
        assert!(!g.legal(0).contains(&[4, 12, 2, 0]));
        assert_eq!(g.cost(0, g.p[0].power), 1);
        for _ in 0..2 {
            let a = g.legal(0).into_iter().find(|a| a[0] == 3).unwrap();
            g.apply(a).unwrap();
            while g.wait.is_some() {
                g.apply([5, 0, 0, 1]).unwrap();
            }
        }
        assert_eq!(g.p[0].mana, 8);
        assert!(g.legal(0).contains(&[4, 12, 2, 0]));
        assert!(!g.legal(0).iter().any(|a| a[0] == 3));
    }
    #[test]
    fn sentries_live_discounts_and_damage_domains() {
        let mut g = fixture(&["CS2_182", "CS2_172", "CORE_CS2_023", "GAME_005"]);
        let portal = g.spawn(0, "EX1_315", 0).unwrap();
        g.spawn(0, "EX1_608", 1).unwrap();
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.cost(0, x))
                .collect::<Vec<_>>(),
            [2, 1, 2, 0]
        );
        g.silence_minion(portal);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
        g.spawn(0, "RLK_952", 2).unwrap();
        let x = g.spawn(1, "BT_730", 0).unwrap();
        assert_eq!(g.attack(1, x), 3);
        g.damage(x, 1);
        assert_eq!(g.e[x].hp, 4);
        assert_eq!(g.attack(1, x), 1);
        g.active = 1;
        g.damage(x, 1);
        assert_eq!(g.e[x].hp, 3);
    }
    #[test]
    fn sentries_adjacency_solo_and_granted_death() {
        let mut g = fixture(&["RLK_867"]);
        let x = g.spawn(0, "WC_015", 0).unwrap();
        assert_ne!(g.board_flags(0, x) & POISON, 0);
        let guard = g.spawn(0, "TOY_102", 1).unwrap();
        assert_eq!(g.board_flags(0, x) & POISON, 0);
        assert!(g.protected_attacker(0, x));
        g.silence_minion(guard);
        assert!(!g.protected_attacker(0, x));
        play(&mut g, 1, 10);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[0].board[0]].name(), "NX2_032t");
    }
}
