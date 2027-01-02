use super::reaction_tests::{fixture, play};
use super::*;

#[test]
fn patch3722_costs_and_generation() {
    let g = fixture(&[
        "BE_009", "TIME_713", "BE_036", "BE_553", "BE_557", "BE_722", "BE_784", "CATA_581",
        "JAIL_444", "TIME_030",
    ]);
    assert_eq!(
        g.p[0]
            .hand
            .iter()
            .map(|&x| g.cost(0, x))
            .collect::<Vec<_>>(),
        [10, 6, 10, 1, 6, 4, 9, 5, 6, 7]
    );
    let b = book();
    for (key, id) in [
        ("cycle6", "TIME_713"),
        ("cycle6", "JAIL_444"),
        ("cycle6", "BE_557"),
        ("cycle4", "BE_722"),
        ("cycle10", "BE_036"),
        ("emerald6", "TIME_713"),
        ("boon4", "BE_722"),
        ("one_spell", "BE_553"),
        ("elemental7", "TIME_030"),
        ("elemental5", "CATA_581"),
        ("cycle3", "BE_EVENT_107"),
    ] {
        assert!(b.pools[key].contains(&id), "{key} {id}");
    }
    assert!(!b.pools["cycle2"].contains(&"BE_285"));
    for (key, items) in &b.pools {
        if let Some(tier) = [
            "cycle",
            "elemental",
            "emerald",
            "boon",
            "worth",
            "scavenger",
        ]
        .iter()
        .find_map(|prefix| {
            key.strip_prefix(prefix)
                .and_then(|k| k.split('.').next_back()?.parse::<i32>().ok())
        }) {
            for id in items {
                let n = b.faces[id].cost;
                assert!(
                    if key.starts_with("worth") {
                        n <= tier
                    } else {
                        n == tier
                    },
                    "{key} {id}"
                );
            }
        }
    }
    assert_eq!(b.pools["corrupted_past"].len(), 31);
    for id in &b.pools["corrupted_past"] {
        assert!(b.faces[id].card.playable(), "{id}");
    }
}

#[test]
fn patch3722_hero_weapon_and_tokens() {
    let mut g = fixture(&["BE_349"]);
    play(&mut g, 1, 0);
    g.apply([4, 1, 2, 0]).unwrap();
    assert_eq!(g.p[0].board.len(), 2);
    for &x in &g.p[0].board {
        assert_eq!(
            (g.e[x].name(), g.e[x].atk, g.e[x].hp, g.e[x].has(RUSH)),
            ("BE_349t", 2, 1, true)
        );
    }
    let mut g = fixture(&["BE_222"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 2);
    for &x in &g.p[0].board {
        assert_eq!((g.e[x].atk, g.e[x].hp), (3, 4));
    }
    let mut g = fixture(&["BE_722"]);
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 4);
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    for &x in &g.p[0].hand {
        assert_eq!(g.cost(0, x), 0);
    }
}

#[test]
fn patch3722_cthun_and_events() {
    let mut g = fixture(&["BE_EVENT_106"]);
    g.p[0].original_deck = vec!["BE_013"].into();
    g.p[0].max = 6;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].max, 7);
    g.apply([5, 0, 0, 1]).unwrap();
    let enemy = g.p[1].hero;
    assert_eq!(g.e[enemy].hp, 24);
    let x = g.spawn(0, "BE_013", 0).unwrap();
    g.p[0].skills = 15;
    g.use_skill(0, x, SKILLS[0], 0, true).unwrap();
    assert!(g.e[enemy].hp <= 0);
    let mut g = fixture(&["BE_EVENT_108", "BE_009"]);
    let n = g.p[0].deck.len();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), n - 2);
    assert_eq!(g.cost(0, g.p[0].hand[0]), 8);
    let x = g.gain(0, "BE_784").unwrap();
    assert_eq!(g.cost(0, x), 7);
}

#[test]
fn patch3722_physical_cards_and_conditions() {
    let mut g = fixture(&["BE_EVENT_103", "CS2_182"]);
    let a = g.alloc("CS2_182").unwrap();
    let b = g.alloc("CS2_182").unwrap();
    g.p[0].deck = vec![a, b];
    play(&mut g, 1, 0);
    play(&mut g, 2, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    assert!(g.p[0].grave.contains(&b));
    let mut g = fixture(&["BE_EVENT_104", "CS2_182"]);
    play(&mut g, 2, 0);
    play(&mut g, 1, 0);
    let offered = &g.wait.as_ref().unwrap().options;
    assert_eq!(offered.len(), 3);
    assert!(offered
        .iter()
        .all(|(c, _)| history::volleys::is_corrupted(c)));
    let mut g = fixture(&["DINO_402"]);
    g.spawn(0, "BE_013", 0).unwrap();
    g.spawn(0, "CS2_182", 1).unwrap();
    assert!(!g.legal(0).contains(&[2, 1, 10, -1]));
    assert!(g.legal(0).contains(&[2, 1, 11, -1]));
    let mut g = fixture(&["BE_207", "CS2_182"]);
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 1);
    g.deaths().unwrap();
    let y = &g.e[g.p[0].hand[0]];
    assert_eq!((y.atk, y.hp), (5, 5));
}

#[test]
fn patch3722_menus_and_quests() {
    let b = book();
    for id in [
        "TIME_720",
        "TLC_220",
        "CORE_RLK_121",
        "MEND_801",
        "CORE_SW_047",
    ] {
        assert!(b.faces[id].card.playable());
        for i in 1..=11 {
            for prefix in ["assemble", "mage", "mismatch", "BE_702.", "chisel"] {
                assert!(!b.pools[format!("{prefix}{i}").as_str()].contains(&id));
            }
        }
    }
    assert_eq!(b.faces["TLC_817t"].quest_goal(), 6);
    assert_eq!(b.faces["TLC_817t2"].quest_goal(), 6);
    let mut g = fixture(&["BE_258"]);
    assert!(!g.legal(0).contains(&[2, 1, 0, -1]));
    g.spawn(1, "CS2_182", 0).unwrap();
    play(&mut g, 1, 0);
    assert!(g.p[1].board.is_empty());
    let mut g = fixture(&["BE_721"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 2);
    let mut g = fixture(&["BE_012"]);
    let x = g.p[0].hand[0];
    g.e[x].progress = 1;
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options.len(), 4);
}
#[test]
fn patch3722_wheel_after_god_only() {
    let mut g = fixture(&["BE_EVENT_105"]);
    let rng = g.rng.clone();
    play(&mut g, 1, 0);
    assert_eq!(rng, g.rng);
    let mut g = fixture(&["BE_013", "BE_EVENT_105"]);
    play(&mut g, 1, 0);
    assert!(g.p[0].extra().played_old_god);
    g.p[0].mana = 10;
    let rng = g.rng.clone();
    play(&mut g, 1, 0);
    assert_ne!(rng, g.rng);
}
