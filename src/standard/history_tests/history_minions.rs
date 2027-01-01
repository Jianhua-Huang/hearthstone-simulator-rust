use super::*;

// Original printings, independent of the standard Core catalogue.
// ID, cost, attack, health, combat flags, spell damage, tribes, class, rarity.
#[rustfmt::skip]
const FACES: &[(Name, i32, i64, i64, i32, i32, Name, Name, Name)] = &[
    ("CS2_200", 6, 6, 7, 0,                0, "-",               "neutral",      "free"),
    ("CS2_201", 7, 9, 5, 0,                0, "elemental,beast", "neutral",      "free"),
    ("GVG_044", 3, 3, 4, 0,                0, "mech",            "neutral",      "common"),
    ("AT_087",  3, 2, 1, CHARGE | SHIELD,  0, "-",               "neutral",      "common"),
    ("AT_095",  3, 2, 2, STEALTH | SHIELD, 0, "-",               "neutral",      "common"),
    ("AT_114",  4, 5, 4, TAUNT,            0, "-",               "neutral",      "common"),
    ("BOT_603", 4, 5, 1, RUSH,             0, "elemental,mech",  "neutral",      "common"),
    ("BOT_604", 4, 4, 3, 0,                2, "elemental",       "mage",         "common"),
    ("BT_423",  4, 3, 5, TAUNT | DRAIN,    0, "draenei",         "demon_hunter", "common"),
    ("DRG_061", 6, 4, 5, RUSH | WIND,      0, "mech",            "neutral",      "common"),
    ("EX1_032", 6, 4, 5, TAUNT | SHIELD,   0, "-",               "neutral",      "rare"),
    ("EX1_522", 2, 1, 2, STEALTH | POISON, 0, "-",               "rogue",        "epic"),
    ("CS2_147", 4, 2, 4, 0,                0, "-",               "neutral",      "free"),
    ("EX1_015", 2, 1, 1, 0,                0, "-",               "neutral",      "free"),
    ("CFM_646", 3, 3, 1, 0,                0, "-",               "neutral",      "common"),
];

#[test]
fn faces_and_pool_isolation() {
    let b = book();
    for &(name, cost, atk, hp, flags, spell, tribes, class, rarity) in FACES {
        let f = b.face(name).unwrap();
        assert_eq!(
            (f.kind, f.cost, f.atk, f.hp, f.dur),
            ("minion", cost, atk, hp, 0),
            "{name}"
        );
        assert_eq!(
            (f.flags, f.spell, f.tribes),
            (flags, spell, tribes),
            "{name}"
        );
        assert_eq!(f.neutral, class == "neutral", "{name}");
        if !f.neutral {
            let role = b.classes.iter().position(|c| c.name == class).unwrap();
            assert_eq!(b.card_roles[name], 1 << role, "{name}");
        }
        assert_eq!(f.cry, matches!(name, "CS2_147" | "EX1_015"), "{name}");
        assert_eq!(f.printed_death, name == "CFM_646", "{name}");
        assert_eq!(b.rarities[name], rarity, "{name}");
        assert!(
            !f.legend && f.card.playable() && !b.roots.contains(&name),
            "{name}"
        );
        for (&pool, ids) in &b.pools {
            assert_eq!(
                ids.contains(&name),
                pool == "past_minion"
                    || (pool == "past_elementals"
                        && tribes.split(',').any(|t| t == "elemental" || t == "all")),
                "{name} in {pool}"
            );
        }
    }
    assert!(b.roots.contains(&"Core_CS2_200"));
    assert_eq!(b.rarities["Core_CS2_200"], "common");
    assert_eq!(b.deck_ids["Core_CS2_200"], "CS2_200");
}

#[test]
fn summon_play_silence_and_replay() {
    for &(name, cost, atk, hp, flags, spell, tribes, ..) in FACES {
        let mut g = fixture(&[name]);
        let id = g.p[0].hand[0];
        let draws = usize::from(g.e[id].f.cry);
        let deck = [g.alloc("CS2_231").unwrap(), g.alloc("CS2_231").unwrap()];
        g.p[0].deck = deck.to_vec();
        for round in 0usize..2 {
            g.p[0].mana = 10;
            play(&mut g, (1 + round * draws) as i32, 0);
            assert_eq!(g.p[0].board, [id], "{name}");
            assert_eq!(g.p[0].mana, 10 - cost, "{name}");
            assert_eq!((g.e[id].atk, g.e[id].hp), (atk, hp), "{name}");
            assert_eq!(g.board_flags(0, id), flags, "{name}");
            assert_eq!(g.board_spell_damage(0), spell, "{name}");
            let count = (round + 1) * draws;
            assert_eq!(g.p[0].hand, deck[..count], "{name}");
            assert_eq!(g.p[0].deck, deck[count..], "{name}");
            if name == "CFM_646" {
                check_deathrattle(g.clone());
            }
            if round == 0 {
                assert_eq!(g.silence_minion(id), flags & SHIELD != 0, "{name}");
                assert!(g.e[id].silent);
                assert_eq!(g.board_flags(0, id), 0, "{name}");
                assert_eq!(g.board_spell_damage(0), 0, "{name}");
                g.return_minion(0, id, 0, 0).unwrap();
                assert_eq!(g.p[0].hand.last(), Some(&id));
            }
        }
        let mut s = fixture(&[]);
        let top = s.alloc("CS2_231").unwrap();
        s.p[0].deck = vec![top];
        let x = s.spawn(0, name, 0).unwrap();
        assert_eq!(s.p[0].board, [x]);
        assert_eq!(s.p[0].mana, 10);
        assert!(s.p[0].hand.is_empty());
        assert_eq!(s.p[0].deck, [top], "{name}");
        for tribe in ["elemental", "mech", "beast", "draenei"] {
            assert_eq!(
                s.e[x].tribe(tribe),
                tribes.split(',').any(|t| t == tribe),
                "{name}"
            );
        }
        if name == "CFM_646" {
            check_deathrattle(s);
        }
    }
}

fn check_deathrattle(mut game: Duel) {
    let leper = game.p[0].board[0];
    let mut muted = game.clone();
    muted.silence_minion(leper);
    muted.damage(leper, 1);
    muted.deaths().unwrap();
    assert_eq!(muted.e[muted.p[1].hero].hp, 30);
    let enemy = game.spawn(1, "CS2_231", 0).unwrap();
    game.combat(0, leper, enemy).unwrap();
    assert_eq!(game.e[game.p[1].hero].hp, 28);
    assert_eq!(game.e[game.p[0].hero].hp, 30);
}

#[test]
fn taunt_stealth_and_counterattacks() {
    for name in ["AT_095", "EX1_522", "AT_114", "EX1_032", "BT_423"] {
        let mut g = fixture(&[name]);
        g.damage(g.p[0].hero, 10);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        let enemy = g
            .spawn(
                1,
                if name == "BT_423" {
                    "CS2_201"
                } else {
                    "CS2_200"
                },
                0,
            )
            .unwrap();
        g.end().unwrap();
        let stealth = matches!(name, "AT_095" | "EX1_522");
        assert_eq!(g.legal(1).contains(&[4, 20, 10, 0]), !stealth);
        assert_eq!(g.legal(1).contains(&[4, 20, 1, 0]), stealth);
        if stealth {
            g.end().unwrap();
            if name == "AT_095" {
                g.apply([4, 10, 2, 0]).unwrap();
                assert_eq!(g.e[g.p[1].hero].hp, 28);
                assert!(!g.e[x].has(STEALTH) && g.e[x].has(SHIELD));
            } else {
                g.apply([4, 10, 20, 0]).unwrap();
                assert!(g.p[1].grave.contains(&enemy) && g.p[0].grave.contains(&x));
            }
        } else {
            g.apply([4, 20, 10, 0]).unwrap();
            assert_eq!(g.p[0].grave.contains(&x), name != "EX1_032");
            assert!(!g.e[x].has(SHIELD));
            if name == "EX1_032" {
                assert_eq!(g.e[x].hp, 5);
            }
            assert_eq!(g.e[g.p[0].hero].hp, if name == "BT_423" { 23 } else { 20 });
        }
    }
}

#[test]
fn charge_rush_windfury_and_spell_damage() {
    let mut g = fixture(&["AT_087"]);
    let enemy = g.spawn(1, "CS2_231", 0).unwrap();
    play(&mut g, 1, 0);
    assert!(g.legal(0).contains(&[4, 10, 2, 0]));
    g.apply([4, 10, 20, 0]).unwrap();
    let rider = g.p[0].board[0];
    assert!(g.p[1].grave.contains(&enemy));
    assert_eq!((g.e[rider].hp, g.e[rider].has(SHIELD)), (1, false));

    let mut g = fixture(&["BOT_603"]);
    let ogre = g.spawn(1, "CS2_200", 0).unwrap();
    play(&mut g, 1, 0);
    assert!(!g.legal(0).contains(&[4, 10, 2, 0]));
    g.apply([4, 10, 20, 0]).unwrap();
    assert_eq!(g.e[ogre].hp, 2);

    let mut g = fixture(&["DRG_061"]);
    play(&mut g, 1, 0);
    let gyro = g.p[0].board[0];
    for (target, hp) in [("GVG_044", 2), ("EX1_015", 1)] {
        let x = g.spawn(1, target, 0).unwrap();
        assert!(!g.legal(0).contains(&[4, 10, 2, 0]));
        g.apply([4, 10, 20, 0]).unwrap();
        assert!(g.p[1].grave.contains(&x));
        assert_eq!(g.e[gyro].hp, hp);
    }
    g.spawn(1, "CS2_231", 0).unwrap();
    assert!(!g.legal(0).iter().any(|a| a[0] == 4));

    let mut g = fixture(&["BOT_604", "CORE_CS2_029"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 22);
}
