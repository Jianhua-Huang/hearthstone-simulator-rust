use super::*;

pub(in crate::standard) const BOOM: &[Name] = &[
    "BOT_238p1",
    "BOT_238p2",
    "BOT_238p3",
    "BOT_238p4",
    "BOT_238p6",
];
pub(in crate::standard) const BULLETS: &[Name] = &[
    "WW_0700p1",
    "WW_0700p2",
    "WW_0700p3",
    "WW_0700p4",
    "WW_0700p5",
    "WW_0700p6",
    "WW_0700p7",
];
pub(in crate::standard) const ELEMENTS: &[Name] =
    &["AV_258pt", "AV_258p2", "AV_258pt3", "AV_258pt4"];
pub(in crate::standard) fn rotation(c: Name) -> Option<&'static [Name]> {
    match c.as_bytes().first() {
        Some(b'B') if BOOM.contains(&c) => Some(BOOM),
        Some(b'W') if BULLETS.contains(&c) => Some(BULLETS),
        Some(b'A') if ELEMENTS.contains(&c) => Some(ELEMENTS),
        _ if matches!(c, "AV_207p" | "AV_207p2") => Some(&["AV_207p", "AV_207p2"]),
        _ => None,
    }
}
impl Duel {
    pub(in crate::standard) fn initial_rotation(&mut self, pool: &[Name]) -> Name {
        pool[self.rng.below(pool.len())]
    }
}
fn bullet(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    g.ability_damage(i, id, t, 2);
    match g.rule_name(id) {
        "WW_0700p1" => g.p[i].refresh_mana(2),
        "WW_0700p2" => g.gain_armor(i, 4),
        "WW_0700p3" => g.perform(i, id, Effect::EnemyDamage(1, false), 0)?,
        "WW_0700p4" => {
            if let Some(x) = g.random_minion(i, id) {
                g.buff(x, 2, 2);
            }
        }
        "WW_0700p5" => g.discover(i, id, g.class_pool(i, "elise")?)?,
        "WW_0700p6" => g.perform(i, id, Effect::SummonTier(3, 1), 0)?,
        "WW_0700p7" => {
            g.draw(i);
        }
        _ => return Err(5),
    }
    g.deaths()
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "BAR_888" => Card::default().on(Window::FrostFinished, Summon("BAR_888t")),
        "BAR_888t" | "AV_127" | "AV_258t6" => Card::default(),
        "DRG_059" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id)
                && g.minions(i)
                    .iter()
                    .any(|&x| x != id && g.e[x].tribe("mech"))
            {
                g.buff(id, 1, 1);
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "BOT_238" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().mech_rush = true;
            Ok(())
        }),
        "BOT_238p1" | "AV_207p2" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, if g.rule_name(id) == "AV_207p2" { 5 } else { 3 });
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "BOT_238p2" => Card::play(Armor(7)),
        "BOT_238p3" => Card::play(EnemyDamage(1, true)),
        "BOT_238p4" => Card::script(|g, Play { i, id, .. }| {
            g.discover(i, id, g.class_pool(i, "discover_mech")?)
        }),
        "BOT_238p6" => Card {
            needs_area: true,
            ..Card::play(SummonMany("BOT_312t", 3))
        },
        "AV_207" => Card::script(|g, Play { i, .. }| {
            let mut faces = g.p[i]
                .deaths
                .iter()
                .copied()
                .filter(|f| f.has_printed_rattle())
                .collect::<Vec<_>>();
            g.rng.shuffle(&mut faces);
            for f in faces {
                let x = replay::Record::printed(f).create(g)?;
                g.reactions
                    .push_back(Reaction::Death(i, x, usize::MAX, [0, 0], g.order));
            }
            Ok(())
        }),
        "AV_207p" => Card::script(|g, Play { i, t, .. }| {
            g.heal(i, t, 5);
            Ok(())
        })
        .target(Target::SpellCharacter),
        "WW_0700" => Card::script(|g, Play { i, .. }| {
            if super::rewards::unique(g, i) {
                let victims: Vec<_> = g.p[1 - i]
                    .board
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion")
                    .collect();
                g.exile_group(&victims);
                g.deaths()?;
            }
            Ok(())
        }),
        _ if BULLETS.contains(&c) => Card::script(bullet).target(Target::SpellCharacter),
        "AV_258" => Card::script(|g, Play { id, .. }| {
            g.names(
                Choice::Elements(true),
                id,
                vec!["AV_258t", "AV_258t2", "AV_258t3", "AV_258t4"],
            );
            Ok(())
        }),
        "AV_258t" | "AV_258pt" => Card {
            needs_area: c == "AV_258pt",
            ..Card::play(SummonMany("AV_258t6", 2))
        },
        "AV_258t2" | "AV_258p2" => Card::play(HealAllies(6)),
        "AV_258t3" | "AV_258pt3" => Card::play(Historical(super::wave::Ability::Rally(
            super::rally::Reward::EnemyHero(6),
        ))),
        "AV_258t4" | "AV_258pt4" => Card::play(EnemyDamage(2, false)),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn rotating_every_power_executes_and_advances_even_if_unused() {
        for pool in [BOOM, BULLETS, ELEMENTS, &["AV_207p", "AV_207p2"]] {
            for &c in pool {
                let mut g = fixture(&[]);
                g.install(0, c).unwrap();
                let a = g
                    .legal(0)
                    .into_iter()
                    .find(|a| a[0] == 3)
                    .unwrap_or_else(|| panic!("{c}"));
                g.apply(a).unwrap();
                if g.wait.is_some() {
                    g.apply([5, 0, 0, 1]).unwrap();
                }
                g.apply([1, 0, 0, 0]).unwrap();
                let next = g.e[g.p[0].power].name();
                assert!(pool.contains(&next));
                assert_ne!(next, c);
            }
        }
    }
    #[test]
    fn rotating_brukan_chooses_different_invocations() {
        let mut g = fixture(&["AV_258"]);
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
        g.apply([5, 0, 0, 2]).unwrap();
        assert_eq!(g.p[0].board.len(), 2);
        assert_eq!(g.e[g.p[1].hero].hp, 24);
    }
    #[test]
    fn rotating_reno_preserves_class_and_exiles_without_deaths() {
        let mut g = fixture(&["WW_0700"]);
        let role = g.role(0);
        g.p[0].deck.clear();
        g.spawn(1, "SCH_708", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.role(0), role);
        assert!(g.p[1].board.is_empty() && g.p[1].deaths.is_empty());
    }
    #[test]
    fn rotating_xyrella_uses_printed_deaths_and_boom_keeps_mech_aura() {
        let mut g = fixture(&["BOT_238", "AV_207"]);
        g.p[0].mana = 20;
        let x = g.spawn(0, "CORE_GVG_085", 0).unwrap();
        g.p[0].deaths.push(&book().faces["SCH_708"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_ne!(g.board_flags(0, x) & RUSH, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "SCH_708t");
    }
    #[test]
    fn rotating_frost_triggers_and_miniature() {
        let mut g = fixture(&["RLK_042", "TOY_307", "DRG_059"]);
        let x = g.spawn(0, "AV_127", 0).unwrap();
        g.spawn(0, "BAR_888", 0).unwrap();
        g.spawn(0, "CORE_GVG_085", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].atk, 6);
        assert!(g.controlled(0, "BAR_888t"));
        play(&mut g, 1, 0);
        assert!(g.p[0].hand.iter().any(|&x| g.e[x].name() == "TOY_307t"));
        play(&mut g, 1, 0);
        assert!(g.e[*g.p[0].board.last().unwrap()].has(RUSH));
    }
}
