//! Weapon destruction is distinct from discard, theft and durability loss.
use super::wave::Ability;
use super::*;

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match c {
        "ETC_400" => passive.on(WeaponDestroyed, Historical(Ability::Instrument)),
        "ICC_097" => passive.on(WeaponDestroyed, BuffSelf(1, 1)),
        "ICC_240" => Card {
            aura: Aura::ProtectWeapon,
            ..passive
        },
        "OG_322" => Card {
            aura: Aura::CheapWeapons,
            ..passive
        },
        "SCH_519" | "VAC_435" | "CS2_097" | "TSC_917t" => passive,
        "TOY_897" => passive.on(Death, Historical(Ability::Hydra)),
        "TSC_942" => Card::play(Dredge),
        "DRG_055" | "LOOT_389" => Card::script(|g, Play { i, id, .. }| {
            let broken = &g.p[i].extra().broken_weapons;
            if !broken.is_empty() {
                let c = broken[g.rng.below(broken.len())];
                let body = if g.rule_name(id) == "DRG_055" {
                    Equip(c)
                } else {
                    Gain(c)
                };
                g.perform(i, id, body, usize::MAX)?;
            }
            Ok(())
        }),
        "DRG_232" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deck.iter().all(|&x| !g.e[x].f.neutral) {
                g.perform(i, id, Equip("CS2_097"), usize::MAX)?;
            }
            Ok(())
        }),
        "TSC_917" | "TRL_349" | "MAW_029" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].weapon != 0 {
                let effect = match g.rule_name(id) {
                    "TSC_917" => Summon("TSC_917t"),
                    "TRL_349" => ClassDiscover("LOE_115b"),
                    _ => ImproveWeapon,
                };
                g.perform(i, id, effect, usize::MAX)?;
            } else if g.rule_name(id) == "MAW_029" {
                g.tutor_matching(i, false, |e| e.f.kind == "weapon");
            }
            Ok(())
        }),
        "CFM_755" | "JAM_035" | "ICC_096" => Card::script(|g, Play { i, id, .. }| {
            let mut weapons: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "weapon")
                .collect();
            if weapons.is_empty() {
                return Ok(());
            }
            match g.rule_name(id) {
                "ICC_096" => {
                    let (mut a, mut h) = (0, 0);
                    for x in weapons.drain(..) {
                        a += g.e[x].atk;
                        h += g.e[x].dur;
                        g.discard_hand_card(i, x);
                    }
                    if g.living(i, id) {
                        g.buff(id, a, h);
                    }
                }
                "CFM_755" => {
                    let w = weapons[g.rng.below(weapons.len())];
                    g.e[w].atk += 1;
                    g.e[w].dur += 1;
                }
                _ => {
                    let w = weapons[g.rng.below(weapons.len())];
                    g.discard_hand_card(i, w);
                    g.reactions.push_back(Reaction::Effect(i, id, Draw(3)));
                }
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
    fn armory_reentry() {
        crate::standard::history_tests::verify_history_plays(definition, [17, 2]);
    }
    #[test]
    fn armory_replacement_and_real_break_preserve_equipped_weapon() {
        let mut g = fixture(&["CS2_097", "TOY_913t1", "LOOT_389"]);
        let m = g.spawn(0, "ICC_097", 0).unwrap();
        for _ in 0..2 {
            g.spawn(0, "ETC_400", 0).unwrap();
        }
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].weapon].name(), "TOY_913t1");
        assert_eq!(g.e[m].atk, 5);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_097");
        g.break_weapon(0);
        g.flush().unwrap();
        assert!(book().pools["instruments"].contains(&g.e[g.p[0].weapon].name()));
        assert_eq!(g.p[0].extra().broken_weapons, ["CS2_097", "TOY_913t1"]);
        assert_eq!(g.e[m].atk, 6);
    }
    #[test]
    fn armory_own_turn_protection_discounts_and_repeatable_attack_bonus() {
        let mut g = fixture(&["CS2_097"]);
        let w = g.p[0].hand[0];
        g.spawn(0, "OG_322", 0).unwrap();
        g.spawn(0, "SCH_519", 0).unwrap();
        g.spawn(0, "ICC_240", 0).unwrap();
        assert_eq!(g.cost(0, w), 2);
        play(&mut g, 1, 0);
        g.e[g.p[0].hero].hp = 20;
        g.apply([4, 1, 2, 0]).unwrap();
        assert_eq!(
            (g.e[g.p[0].hero].hp, g.e[g.p[1].hero].hp, g.e[w].dur),
            (23, 24, 2)
        );
        g.apply([1, 0, 0, 0]).unwrap();
        g.spend_durability(0, w);
        assert_eq!(g.e[w].dur, 1);
    }
    #[test]
    fn armory_hydra_permanent_growth_and_discount_timing() {
        let mut g = fixture(&["TOY_400t3", "CORE_CS2_029"]);
        let x = g.spawn(0, "TOY_897", 0).unwrap();
        g.buff(x, 3, 3);
        g.spawn(0, "VAC_435", 1).unwrap();
        let spell = g.p[0].hand[1];
        assert_eq!(g.cost(0, spell), 2);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, spell), 4);
        g.p[0].deck.clear();
        g.e[x].hp = -1;
        g.deaths().unwrap();
        g.flush().unwrap();
        let y = g.draw(0).unwrap();
        assert_eq!(g.e[y].innate_stats(), (10, 14));
        play(&mut g, 3, 0);
        g.return_minion(0, y, 0, 0).unwrap();
        assert_eq!((g.e[y].atk, g.e[y].max), (10, 14));
    }
    #[test]
    fn armory_discard_is_not_weapon_destruction() {
        let mut g = fixture(&["ICC_096", "CS2_097", "TOY_913t1"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!((g.e[x].atk, g.e[x].hp), (12, 11));
        assert_eq!(g.p[0].discards, 2);
        assert!(g.p[0].extra().broken_weapons.is_empty());
    }
}
