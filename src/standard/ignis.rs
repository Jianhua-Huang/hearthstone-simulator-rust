//! Forging is a player action. Equipping a previously forged weapon does not count.
use super::*;
const BASES: [Name; 3] = ["TTN_060t", "TTN_060t1", "TTN_060t2"];
pub(super) const KEYS: [Name; 5] = [
    "TTN_060t3",
    "TTN_060t4",
    "TTN_060t5",
    "TTN_060t6",
    "TTN_060t9",
];
pub(super) fn powers(base: Name) -> Checked<&'static [Name; 5]> {
    Ok(match base {
        "TTN_060t" => &[
            "TTN_060t7",
            "TTN_060t8",
            "TTN_060t10",
            "TTN_060t12",
            "TTN_060t13",
        ],
        "TTN_060t1" => &[
            "TTN_060t7t",
            "TTN_060t8t",
            "TTN_060t10t",
            "TTN_060t12t",
            "TTN_060t13t",
        ],
        "TTN_060t2" => &[
            "TTN_060t7t1",
            "TTN_060t8t1",
            "TTN_060t10t1",
            "TTN_060t12t1",
            "TTN_060t13t1",
        ],
        _ => return Err(1),
    })
}
impl Book {
    pub(super) fn add_runed(&mut self, base: Name, key: Name, body: Name, name: Name) -> Checked {
        let template = *self.faces.get(base).ok_or(1)?;
        let k = KEYS.iter().position(|&x| x == key).ok_or(1)?;
        let tier = BASES.iter().position(|&x| x == base).ok_or(1)?;
        let ability = powers(base)?.iter().position(|&x| x == body).ok_or(1)?;
        let n = 1 << tier;
        let mut card = Card::default();
        if k == 4 {
            card.aura = Aura::ImmuneWeapon;
        }
        match ability {
            0 => card = card.on(Window::Death, Effect::EnemyDamage(n, true)),
            1 => card = card.on(Window::HeroAttacked, Effect::Armor(2 * n)),
            2 => card = card.on(Window::HeroAttacked, Effect::SummonTier(2 * n, 1)),
            3 => {
                card.script = Some(blast);
                card.target = Target::Character;
            }
            4 => card = card.on(Window::HeroAttacked, Effect::Draw(tier as u8 + 1)),
            _ => return Err(1),
        }
        self.crafted.insert(
            name,
            Face {
                name,
                flags: [POISON, DRAIN, WIND, 0, 0][k],
                cry: ability == 3,
                printed_death: ability == 0,
                cleave: k == 3,
                card,
                ..template
            },
        );
        self.runed.insert((base, key, body), name);
        Ok(())
    }
}
fn blast(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t != 0 {
        let n = match g.e[id].f.cost {
            1 => 2,
            5 => 4,
            _ => 6,
        };
        g.ability_damage(i, id, t, n);
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "TTN_751" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].extra().forged {
                g.names(Choice::RunedSize, id, BASES.to_vec());
            }
            Ok(())
        }),
        "TTN_724" | "TTN_724t" => Card::default().hand(HandAction::Forge("TTN_724t")),
        "TTN_076" => {
            Card::play(Effect::ClassDiscover("LOE_115b")).hand(HandAction::Forge("TTN_076t"))
        }
        "TTN_076t" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(i, "LOE_115b")?;
            let picks = g.pick(key, 3, false)?;
            g.names(Choice::Gain(3, false), id, picks);
            Ok(())
        }),
        "TTN_490" | "TTN_490t" => {
            let card = Card::script(|g, Play { i, id, .. }| {
                let spells: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell")
                    .collect();
                if spells.is_empty() {
                    return Ok(());
                }
                let x = spells[g.rng.below(spells.len())];
                g.discard_hand_card(i, x);
                let forged = g.rule_name(id) == "TTN_490t";
                for _ in 0..2 {
                    g.spawn_group(i, i, "TTN_960t6", usize::MAX, |g, x| {
                        if forged {
                            g.buff(x, 0, 2);
                            g.e[x].flags |= TAUNT;
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            });
            if c == "TTN_490" {
                card.hand(HandAction::Forge("TTN_490t"))
            } else {
                card
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn ignis_forge_once_repeated_giant_and_three_choices() {
        crate::standard::history_tests::verify_history_plays(definition, [4, 3]);
        let mut g = fixture(&["TTN_724", "TTN_751"]);
        let x = g.p[0].hand[0];
        for cost in [6, 4, 2] {
            g.apply([6, 1, 0, 2]).unwrap();
            assert_eq!(g.cost(0, x), cost);
        }
        play(&mut g, 2, 0);
        for _ in 0..3 {
            assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert!(book()
            .runed
            .values()
            .any(|&c| c == g.e[g.p[0].hand[1]].name()));
    }
    #[test]
    fn ignis_all_weapons_equip_attack_and_break() {
        assert_eq!(book().runed.len(), 75);
        for (tier, base) in BASES.into_iter().enumerate() {
            for (k, key) in KEYS.into_iter().enumerate() {
                for (a, &body) in powers(base).unwrap().iter().enumerate() {
                    let c = book().runed[&(base, key, body)];
                    let mut g = fixture(&[c]);
                    let h = g.p[0].hero;
                    g.e[h].hp = 10;
                    let enemy = g.p[1].hero;
                    let w = g.p[0].hand[0];
                    play(&mut g, 1, if a == 3 { 2 } else { 0 });
                    assert_eq!(g.p[0].weapon, w);
                    let attack = g.e[w].atk;
                    let dealt = if a == 3 { 2 * (tier + 1) as i64 } else { 0 };
                    assert_eq!(g.e[enemy].hp, 30 - dealt);
                    g.apply([4, 1, 2, 0]).unwrap();
                    assert_eq!(g.legal(0).contains(&[4, 1, 2, 0]), k == 2);
                    if a == 1 {
                        assert_eq!(g.p[0].armor, 2 << tier);
                    }
                    if a == 2 {
                        assert_eq!(g.p[0].board.len(), 1);
                    }
                    if a == 4 {
                        assert_eq!(g.p[0].hand.len(), tier + 1);
                    }
                    g.break_weapon(0);
                    g.flush().unwrap();
                    let total = attack + dealt + if a == 0 { 1 << tier } else { 0 };
                    assert_eq!(g.e[enemy].hp, 30 - total);
                    if k == 1 {
                        assert_eq!(g.e[h].hp, 10 + total);
                    }
                }
            }
        }
    }
    #[test]
    fn ignis_poison_rattle_kills_only_damaged_minions() {
        let c = book().runed[&(BASES[0], KEYS[0], "TTN_060t7")];
        let mut g = fixture(&[c]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        let y = g.spawn(1, "CS2_182", 1).unwrap();
        g.e[y].flags |= SHIELD;
        play(&mut g, 1, 0);
        g.break_weapon(0);
        g.flush().unwrap();
        assert!(g.p[1].grave.contains(&x));
        assert_eq!(g.p[1].board, [y]);
        assert!(!g.e[y].has(SHIELD));
    }
    #[test]
    fn ignis_poison_blast_cleave_and_immunity() {
        for k in [0, 3, 4] {
            let c = book().runed[&(BASES[0], KEYS[k], "TTN_060t12")];
            let mut g = fixture(&[c]);
            for n in 0..3 {
                g.spawn(1, "CS2_182", n).unwrap();
            }
            play(&mut g, 1, if k == 0 { 21 } else { 2 });
            if k == 0 {
                assert_eq!(g.p[1].board.len(), 2);
                continue;
            }
            g.apply([4, 1, 21, 0]).unwrap();
            assert_eq!(g.e[g.p[0].hero].hp == 30, k == 4);
            assert_eq!(
                g.p[1]
                    .board
                    .iter()
                    .filter(|&&x| g.e[x].hp < g.e[x].max)
                    .count(),
                if k == 3 { 3 } else { 1 }
            );
        }
    }
    #[test]
    fn ignis_forged_followups_and_draw_watchers() {
        let mut g = fixture(&["TTN_490", "CORE_CS2_029"]);
        g.apply([6, 1, 0, 2]).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].discards, 1);
        assert_eq!(g.p[0].board.len(), 3);
        assert!(g.p[0].board[1..]
            .iter()
            .all(|&x| g.e[x].hp == 4 && g.e[x].has(TAUNT)));
        let mut g = fixture(&["TOY_400t3"]);
        for c in ["WON_061", "AT_014", "TOY_943", "ONY_036"] {
            g.spawn(0, c, 0).unwrap();
        }
        let y = g.alloc("CS2_182").unwrap();
        g.p[0].deck.insert(0, y);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 29);
        assert_eq!(g.e[y].discount, 2);
    }
}
