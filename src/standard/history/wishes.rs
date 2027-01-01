//! Legacy cards used in Zephrys offers.
use super::*;

fn adjacent(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let j = g.side(t);
    let Some(pos) = g.p[j].board.iter().position(|&x| x == t) else {
        return Ok(());
    };
    let near = g.neighbors(j, pos);
    let betrayal = g.rule_name(id) == "EX1_126";
    let (owner, source, n) = if betrayal {
        (j, t, g.attack(j, t))
    } else {
        let splash = g.spell(i, 2);
        g.ability_damage(i, id, t, g.spell(i, 5));
        (i, id, splash.into())
    };
    for x in near {
        if x != 0 {
            g.ability_damage(owner, source, x, n);
        }
    }
    g.deaths()
}
fn blood_knight(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let mut n = 0;
    for x in g.all() {
        if g.e[x].has(SHIELD) {
            g.remove_divine_shield(g.side(x), x);
            n += 3;
        }
    }
    if g.living(i, id) {
        g.buff(id, n, n);
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "EX1_044" => Card::default().on(Window::OtherPlayed, BuffSelf(1, 1)),
        "EX1_055" => Card::default().on(Window::SpellStart, ManaAddict),
        "EX1_076" | "EX1_335" | "EX1_616" | "EX1_411" | "CS2_080" | "EX1_538t" => Card::default(),
        "EX1_089" => Card::script(|g, Play { i, .. }| {
            g.p[1 - i].filled_crystals(1);
            Ok(())
        }),
        "EX1_258" => Card::default().on(Window::PlayedOverload, BuffSelf(1, 1)),
        "EX1_590" => Card::script(blood_knight),
        "CS2_075" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[1 - i].hero, g.spell(i, 3));
            Ok(())
        }),
        "CS2_046" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.e[x].turn_bonus += 3;
            }
            Ok(())
        }),
        "CS1_129" => Card::script(|g, Play { t, .. }| {
            g.e[t].atk = g.e[t].hp;
            Ok(())
        })
        .target(Target::SpellMinion),
        "EX1_332" => Card::script(super::targets::silence).target(Target::SpellMinion),
        "EX1_538" => Card::script(|g, Play { i, .. }| {
            for _ in g.minions(1 - i) {
                g.spawn_by_card(i, i, "EX1_538t", usize::MAX)?;
            }
            Ok(())
        }),
        "CS2_233" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].weapon != 0 {
                let n = g.spell(i, g.weapon_attack(i).clamp(0, i32::MAX as i64) as i32);
                g.break_weapon(i);
                g.perform(i, id, EnemyDamage(n, false), usize::MAX)?;
            }
            Ok(())
        }),
        "CS2_077" => Card::play(Draw(4)),
        "EX1_622" => Card::script(|g, Play { id, t, .. }| {
            g.destroy_by(id, t);
            g.deaths()
        })
        .target(Target::LargeSpellMinion),
        "EX1_617" => Card::play(RandomDestroy),
        "EX1_581" => Card::script(|g, Play { i, t, .. }| g.return_minion(1 - i, t, 1 - i, 0))
            .target(Target::EnemySpellMinion),
        "NEW1_003" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.heal_spell(i, g.p[i].hero, 5);
            g.deaths()
        })
        .target(Target::FriendlyTribe("demon")),
        "CS2_089" => Card::script(|g, Play { i, .. }| {
            g.heal_spell(i, g.p[i].hero, 8);
            Ok(())
        }),
        "EX1_126" => Card::script(adjacent).target(Target::EnemySpellMinion),
        "EX1_537" => Card::script(adjacent).target(Target::SpellMinion),
        "DS1_183" | "CS2_114" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, if g.rule_name(id) == "DS1_183" { 3 } else { 2 });
            for x in g.pick_from(g.minions(1 - i), 2) {
                g.ability_damage(i, id, x, n);
            }
            g.deaths()
        }),
        "CS2_104" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 3, 3);
            Ok(())
        })
        .target(Target::DamagedMinion),
        "CS2_092" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 4, 4);
            Ok(())
        })
        .target(Target::SpellMinion),
        "EX1_544" => Card::script(|g, Play { i, .. }| {
            for x in g.all() {
                g.e[x].flags &= !STEALTH;
            }
            for (x, _) in g.p[1 - i].secrets.clone() {
                g.remove_secret(1 - i, x);
            }
            g.draw(i);
            Ok(())
        }),
        "CS2_105" => Card::play(HeroAttack(4)),
        "BT_512" => Card::play(HeroAttack(8)),
        "EX1_539" => Card::script(|g, Play { i, id, t, .. }| {
            let beast = g.minions(i).iter().any(|&x| g.e[x].tribe("beast"));
            g.ability_damage(i, id, t, g.spell(i, if beast { 5 } else { 3 }));
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "EX1_410" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, g.p[i].armor));
            g.deaths()
        })
        .target(Target::SpellMinion),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn wishes_legacy_cards_can_be_played() {
        for c in [
            "EX1_044", "EX1_055", "EX1_076", "EX1_089", "EX1_258", "EX1_335", "EX1_590", "EX1_616",
            "EX1_411", "CS2_075", "CS2_046", "CS1_129", "EX1_332", "EX1_538", "EX1_538t",
            "CS2_233", "CS2_077", "CS2_080", "EX1_622", "EX1_617", "EX1_581", "NEW1_003",
            "CS2_089", "EX1_126", "EX1_537", "DS1_183", "CS2_114", "CS2_104", "CS2_092", "EX1_544",
            "CS2_105", "EX1_539", "EX1_410", "BT_512",
        ] {
            let mut g = fixture(&[c]);
            g.p[0].mana = 20;
            let x = g.spawn(0, "CS2_065", 0).unwrap();
            g.e[x].hp = 2;
            for _ in 0..2 {
                let x = g.spawn(1, "CS2_182", 0).unwrap();
                g.e[x].atk = 6;
            }
            if c == "CS2_233" {
                let w = g.alloc("CS2_080").unwrap();
                g.install_weapon(0, w);
            }
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("{c}"));
            g.apply(a).unwrap_or_else(|e| panic!("{c} {e}"));
        }
    }
    #[test]
    fn wishes_weapon_and_removal_targets() {
        let mut g = fixture(&["EX1_411", "EX1_622"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        assert!(!g.legal(0).contains(&[2, 2, 20, -1]));
        g.e[x].atk = 5;
        assert!(g.legal(0).contains(&[2, 2, 20, -1]));
        play(&mut g, 1, 0);
        g.apply([4, 1, 20, 0]).unwrap();
        let e = &g.e[g.p[0].weapon];
        assert_eq!((e.atk, e.dur), (6, 1));
    }
    #[test]
    fn wishes_blood_knight_collects_real_shields_and_light_tracks_health() {
        let mut g = fixture(&["EX1_590"]);
        let x = g.spawn(0, "EX1_335", 0).unwrap();
        g.damage(x, 2);
        assert_eq!(g.attack(0, x), g.e[x].hp);
        for i in 0..2 {
            g.spawn(i, "CORE_GVG_085", 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].board[2]].atk, 9);
        assert!(g.all().iter().all(|&x| !g.e[x].has(SHIELD)));
    }
    #[test]
    fn wishes_first_minion_and_overload() {
        let mut g = fixture(&["CS2_182", "CS2_182", "WW_382"]);
        g.p[0].mana = 30;
        g.spawn(0, "EX1_076", 0).unwrap();
        g.spawn(1, "EX1_616", 0).unwrap();
        let x = g.spawn(0, "EX1_258", 0).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[0]), 4);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 5);
        play(&mut g, 2, 0);
        assert_eq!(g.e[x].atk, g.e[x].f.atk + 1);
    }
}
