use super::*;
const IMPROVED: [Name; 6] = [
    "AV_113t1", "AV_113t2", "AV_113t3", "AV_113t7", "AV_113t8", "AV_113t9",
];
impl Duel {
    pub(in crate::standard) fn improved_traps(&mut self, i: Seat, source: Id, first: bool) {
        let rows = IMPROVED
            .into_iter()
            .filter(|c| matches!(book().faces[c].card.play,Effect::Secret(s) if self.can_set(i,s)))
            .collect();
        let opts = self
            .pick_from(rows, 3)
            .into_iter()
            .map(|c| (c, 0))
            .collect();
        self.offer_for(i, Choice::Ring(first), source, opts);
    }
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match c {
        "AV_113" => Card::script(|g, Play { i, id, .. }| {
            g.improved_traps(i, id, true);
            Ok(())
        }),
        "AV_113p" => Card {
            needs_area: true,
            ..Card::play(Companions(companions::Mode::Random))
        },
        "AV_113t3t2" | "TTN_711" => Card::default(),
        "BAR_030" => Card::script(|g, Play { i, id, .. }| {
            let rows = book().pools[g.class_pool(i, "ungoro_path")?]
                .iter()
                .copied()
                .filter(|c| {
                    let f = &book().faces[c];
                    f.kind == "weapon"
                        || matches!(f.card.play, Secret(_))
                        || f.tribes.split(',').any(|t| matches!(t, "beast" | "all"))
                })
                .collect();
            let opts = g.pick_from(rows, 3);
            g.names(Choice::Gain(0, false), id, opts);
            Ok(())
        }),
        "BRM_016" | "WON_338" => Card::default().on(
            Damaged,
            Historical(super::wave::Ability::Rally(
                super::rally::Reward::EnemyHero(2),
            )),
        ),
        "BT_715" => Card::default().on(Damaged, BuffSelf(2, 0)),
        "DAL_550" => Card::default().on(SurvivedDamage, CopySelf),
        "ICC_408" => Card::default().on(SurvivedDamage, Summon("ICC_900t")),
        "ULD_167" => Card::default().on(OwnHeroHit, SummonTier(3, 1)),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn set(g: &mut Duel, i: Seat, c: Name) {
        let x = g.alloc(c).unwrap();
        let Effect::Secret(s) = g.e[x].f.card.play else {
            panic!("{c}")
        };
        g.set_secret(i, x, s);
    }
    #[test]
    fn tavish_two_improved_secrets_then_pet() {
        let mut g = fixture(&["AV_113", "BAR_030"]);
        play(&mut g, 1, 0);
        for _ in 0..2 {
            assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert_eq!(g.p[0].secrets.len(), 2);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].board.len(), 1);
        g.p[0].mana = 5;
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].hand.len(), 1);
    }
    #[test]
    fn tavish_improved_attack_secrets_have_distinct_values() {
        for c in ["AV_113t1", "AV_113t2", "AV_113t3", "AV_113t7"] {
            let mut g = fixture(&[]);
            set(&mut g, 1, c);
            let a = g.spawn(0, "CS2_182", 0).unwrap();
            let t = if matches!(c, "AV_113t1" | "AV_113t2") {
                g.p[1].hero
            } else {
                g.spawn(1, "CS2_182", 0).unwrap()
            };
            g.combat(0, a, t).unwrap();
            g.flush().unwrap();
            assert!(g.p[1].secrets.is_empty());
            match c {
                "AV_113t1" => assert_eq!(g.e[g.p[0].hero].hp, 27),
                "AV_113t2" => assert_eq!(g.cost(0, a), 8),
                "AV_113t3" => assert_eq!(
                    g.p[1]
                        .board
                        .iter()
                        .filter(|&&x| g.e[x].name() == "AV_113t3t2")
                        .count(),
                    3
                ),
                _ => assert_eq!(g.p[1].board.len(), 3),
            }
        }
    }
    #[test]
    fn tavish_cage_and_ice_trap() {
        let mut g = fixture(&["CS2_029"]);
        set(&mut g, 1, "AV_113t9");
        set(&mut g, 1, "AV_113t8");
        g.spawn(1, "CS2_171", 0).unwrap();
        g.spawn(1, "CS2_171", 0).unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 6);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[1].board.len(), 4);
    }
    #[test]
    fn tavish_attack_and_damage_are_different_events() {
        let mut g = fixture(&[]);
        let a = g.spawn(1, "TTN_711", 0).unwrap();
        let n = g.p[1].hand.len();
        g.damage(a, 1);
        g.flush().unwrap();
        assert_eq!(g.p[1].hand.len(), n);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        g.combat(0, x, a).unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[1].hand.len(), n + 1);
        for c in [
            "BRM_016", "WON_338", "BT_715", "DAL_550", "ICC_408", "ULD_167",
        ] {
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            let atk = g.e[x].atk;
            g.damage(if c == "ULD_167" { g.p[0].hero } else { x }, 1);
            g.flush().unwrap();
            match c {
                "BRM_016" | "WON_338" => assert_eq!(g.e[g.p[1].hero].hp, 28),
                "BT_715" => assert_eq!(g.e[x].atk, atk + 2),
                _ => assert_eq!(g.p[0].board.len(), 2, "{c}"),
            }
        }
    }
}
