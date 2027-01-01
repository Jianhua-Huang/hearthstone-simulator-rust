//! Local ranking for Zephrys. Only public board data, available mana,
// hand sizes and attack legality are used to score the offers.
use super::*;

const CURVE: [Name; 10] = [
    "EX1_319",
    "NEW1_023",
    "CORE_NEW1_031",
    "CS2_033",
    "EX1_165",
    "EX1_534",
    "EX1_178",
    "EX1_383",
    "EX1_572",
    "EX1_323",
];
const BURN: [(Name, i64); 9] = [
    ("EX1_279", 10),
    ("CS2_029", 6),
    ("EX1_241", 5),
    ("EX1_308", 4),
    ("CS2_075", 3),
    ("EX1_238", 3),
    ("DS1_185", 2),
    ("CS2_008", 1),
    ("EX1_539", 3),
];
const CLEAR: [(Name, i64); 10] = [
    ("CS2_032", 5),
    ("EX1_259", 3),
    ("CS2_028", 2),
    ("CS2_093", 2),
    ("CS1_112", 2),
    ("CS2_025", 1),
    ("EX1_129", 1),
    ("EX1_400", 1),
    ("CORE_CS2_062", 3),
    ("CS2_012", 1),
];

fn rank(g: &Duel, i: Seat) -> Vec<Name> {
    let j = 1 - i;
    let (p, q) = (&g.p[i], &g.p[j]);
    let (own, enemy) = (g.minions(i), g.minions(j));
    let mana = p.mana;
    let hp = g.e[q.hero].hp + i64::from(q.armor);
    let life = g.e[p.hero].hp + i64::from(p.armor);
    let threat = enemy.iter().map(|&x| g.attack(j, x)).sum::<i64>();
    let cost = |c| g.generated_cost(i, &book().faces[c], 0);
    let mut scores = Vec::<(Name, i64)>::new();
    let mut offer = |c: Name, value: i64| {
        if let Some(existing) = scores.iter_mut().find(|r| r.0 == c) {
            existing.1 = existing.1.max(value);
        } else {
            scores.push((c, value));
        }
    };
    let legal = g.legal(i);
    let attackers: Vec<_> = legal
        .iter()
        .filter(|a| a[0] == 4 && a[2] == j as i32 + 1)
        .map(|a| g.at(a[1]))
        .collect();
    let swing = attackers.iter().map(|&x| g.attack(i, x)).sum::<i64>();
    let bodies = attackers.iter().filter(|&&x| x != p.hero).count() as i64;
    let face = !g.board_immune(j, q.hero) && !g.e[q.hero].has(STEALTH);
    let beast = own.iter().any(|&x| g.e[x].tribe("beast"));
    if face {
        for (c, n) in BURN {
            if cost(c) > mana || (g.aura_active(j, Aura::HeroElusive) && c != "CS2_075") {
                continue;
            }
            let n = n
                + if c == "EX1_539" && beast { 2 } else { 0 }
                + i64::from(g.board_spell_damage(i));
            offer(
                c,
                if n >= hp {
                    2000 + n
                } else if n + swing >= hp {
                    1800 + n
                } else if hp <= 10 {
                    330 + n
                } else {
                    20 + n
                },
            );
        }
        for (c, n) in [
            ("CS2_046", 3 * bodies),
            (
                "CS2_011",
                2 * bodies + if g.e[p.hero].freeze { 0 } else { 2 },
            ),
        ] {
            if cost(c) <= mana && bodies > 0 {
                offer(
                    c,
                    if swing + n >= hp {
                        1850 + n
                    } else {
                        85 * bodies
                    },
                );
            }
        }
        if !g.e[p.hero].freeze
            && g.e[p.hero].attacks == 0
            && !enemy.iter().any(|&x| g.board_flags(j, x) & TAUNT != 0)
        {
            for (c, n) in [
                ("BT_512", 8),
                ("CS2_105", 4),
                ("EX1_411", 7),
                ("CS2_097", 4),
            ] {
                if cost(c) <= mana && hp <= n + swing {
                    offer(c, 1650 + n);
                }
            }
        }
    }
    if enemy.len() >= 2 {
        for (c, n) in CLEAR {
            if cost(c) > mana {
                continue;
            }
            let dmg = n + i64::from(g.board_spell_damage(i));
            let kills = enemy
                .iter()
                .filter(|&&x| g.e[x].hp <= dmg && !g.e[x].has(SHIELD))
                .count() as i64;
            if c == "CORE_CS2_062" && life <= dmg {
                continue;
            }
            if kills >= 2 {
                offer(c, 650 + kills * 30 - i64::from(cost(c)));
            }
        }
        for c in [
            "EX1_312", "EX1_407", "CS2_026", "EX1_538", "DS1_183", "CS2_114",
        ] {
            if cost(c) <= mana {
                offer(
                    c,
                    if matches!(c, "EX1_407" | "EX1_312") && enemy.len() > own.len() + 1 {
                        620
                    } else {
                        280
                    },
                );
            }
        }
        if enemy.len() >= 4 && mana >= cost("EX1_085") {
            offer("EX1_085", 580);
        }
    }
    let mut shields = 0;
    for &x in &enemy {
        let e = &g.e[x];
        let flags = g.board_flags(j, x);
        if flags & SHIELD != 0 {
            shields += 1;
        }
        if flags & TAUNT != 0 {
            for c in ["EX1_626", "EX1_332", "EX1_002"] {
                if cost(c) <= mana {
                    offer(c, if threat >= life { 410 } else { 495 });
                }
            }
        }
        if flags & STEALTH != 0 || g.board_immune(j, x) {
            continue;
        }
        let a = g.attack(j, x);
        if a >= 5 || e.hp >= 5 {
            for c in [
                "EX1_622", "EX1_246", "CS1_113", "EX1_309", "EX1_581", "EX1_005", "EX1_617",
            ] {
                if cost(c) > mana
                    || (c == "EX1_622" && a < 5)
                    || (c == "EX1_005" && a < 7)
                    || (flags & ELUSIVE != 0 && book().faces[c].kind == "spell" && c != "EX1_617")
                {
                    continue;
                }
                offer(c, 450 + a + e.hp + i64::from(cost(c)));
            }
        }
        if e.tribe("murloc") && mana >= 1 {
            offer("NEW1_017", 440);
        }
        if a <= 2 && mana >= cost("EX1_091") {
            offer("EX1_091", 260 + e.hp);
        }
        if e.max > e.hp && mana >= cost("CORE_CS2_108") {
            offer("CORE_CS2_108", 290 + a);
        }
    }
    if shields >= 2 && mana >= 3 {
        offer("EX1_590", 535);
    }
    if life <= 12 || life <= threat + 3 {
        for c in [
            "CS2_089",
            "CS2_007",
            "EX1_354",
            "CORE_EX1_606",
            "CS2_088",
            "EX1_178",
            "EX1_250",
            "CS2_065",
        ] {
            if cost(c) <= mana {
                offer(
                    c,
                    if life <= threat { 720 } else { 380 } + i64::from(cost(c)),
                );
            }
        }
    }
    if q.weapon != 0 {
        for c in ["EX1_066", "EX1_558"] {
            if cost(c) <= mana {
                offer(c, 550 + i64::from(cost(c)));
            }
        }
    }
    if !q.secrets.is_empty() {
        for c in ["EX1_544", "EX1_186"] {
            if cost(c) <= mana {
                offer(c, 475);
            }
        }
    }
    if mana <= 0 && p.max <= 2 {
        for (c, n) in [("CS2_013", 200), ("CORE_NEW1_031", 199), ("EX1_189", 198)] {
            offer(c, n);
        }
    }
    if p.hand.len() < 4 {
        for c in ["CORE_CS2_004", "EX1_096", "EX1_189", "CS2_077"] {
            if cost(c) <= mana {
                offer(c, 95 + 3 * i64::from(cost(c)));
            }
        }
    }
    if mana < 5 && p.max < 5 {
        offer("CS2_013", 115);
    }
    for c in CURVE {
        let price = cost(c);
        let score = if price <= mana {
            105 + 6 * i64::from(price)
        } else {
            100 - i64::from((price - (p.max + 1).min(p.mana_cap)).abs())
        };
        offer(c, score);
    }
    scores.sort_by_key(|r| std::cmp::Reverse(r.1));
    scores.into_iter().take(3).map(|r| r.0).collect()
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "ULD_003" => Card::script(|g, Play { i, id, .. }| {
            if super::rewards::unique(g, i) {
                let menu = rank(g, i);
                g.names(Choice::Gain(0, false), id, menu);
            }
            Ok(())
        }),
        "GIL_549" => Card::script(|g, Play { i, .. }| {
            let pool = &book().pools["wave"];
            let index = pool.iter().position(|&c| c == "GIL_549").ok_or(5)?;
            let k = g.rng.below(pool.len() - 1);
            let c = pool[k + usize::from(k >= index)];
            g.gain(i, c)?;
            Ok(())
        }),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn wish(mana: i32, prepare: impl FnOnce(&mut Duel)) -> Vec<Name> {
        let mut g = fixture(&["ULD_003"]);
        g.p[0].deck.clear();
        g.p[0].mana = mana + 2;
        prepare(&mut g);
        play(&mut g, 1, 0);
        let Some(w) = &g.wait else {
            return vec![];
        };
        let options = w.options.iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(options.len(), 3);
        assert!(options.iter().all(|c| book().faces[c].card.playable()));
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.e[*g.p[0].hand.last().unwrap()].name(), options[0]);
        options
    }
    #[test]
    fn zephrys_duplicate_gate_lethal_and_public_information() {
        assert!(wish(4, |g| {
            for _ in 0..2 {
                let x = g.alloc("CS2_182").unwrap();
                g.p[0].deck.push(x);
            }
        })
        .is_empty());
        let face = |g: &mut Duel| {
            g.e[g.p[1].hero].hp = 6;
        };
        let menu = wish(4, face);
        assert_eq!(menu[0], "CS2_029");
        assert_eq!(
            menu,
            wish(4, |g| {
                face(g);
                for x in g.p[1].hand.clone() {
                    g.e[x] = Piece::new(&book().faces["EX1_279"]);
                }
            })
        );
        assert!(wish(0, |g| g.p[0].max = 2).contains(&"CS2_013"));
    }
    #[test]
    fn zephrys_public_removal_options() {
        let wide = wish(4, |g| {
            for _ in 0..4 {
                g.spawn(1, "CS2_171", 0).unwrap();
            }
        });
        assert!(wide.iter().any(|c| CLEAR.iter().any(|r| r.0 == *c)));
        assert!(wish(2, |g| {
            let x = g.alloc("CS2_080").unwrap();
            g.install_weapon(1, x);
        })
        .contains(&"EX1_066"));
        assert!(wish(2, |g| g.e[g.p[0].hero].hp = 4).contains(&"CS2_089"));
    }
    #[test]
    fn zephrys_wave_complete_and_toki_does_not_generate_herself() {
        let mut g = fixture(&[]);
        let pool = &book().pools["wave"];
        assert_eq!(pool.len(), 696);
        assert!(pool
            .iter()
            .all(|c| book().faces[c].legend && book().faces[c].card.playable()));
        assert_eq!(pool, &book().playable_history["wave"]);
        for &c in pool {
            let mut duel = fixture(&[]);
            let x = duel.spawn(0, "CS2_182", 0).unwrap();
            duel.transform_into(x, c)
                .unwrap_or_else(|e| panic!("{c} {e}"));
            duel.flush().unwrap_or_else(|e| panic!("{c} {e}"));
            assert_eq!(duel.e[x].name(), c);
        }
        let x = g.spawn(0, "GIL_549", 0).unwrap();
        assert!(g.p[0].hand.is_empty());
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 1, 0);
        let c = g.e[g.p[0].hand[0]].name();
        assert!(pool.contains(&c));
        assert_ne!(c, "GIL_549");
    }
}
