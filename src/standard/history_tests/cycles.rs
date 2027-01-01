use super::*;
#[test]
fn cycle_starting_shadow_gate_and_generated_bishop() {
    let mut g = fixture(&["SW_448"]);
    let old = g.p[0].power;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].power, old);
    for spell in ["BE_005", "CORE_CS2_004"] {
        let mut g = Duel::empty(4, 22, 1).unwrap();
        for i in 0..2 {
            g.starting_hero(i, i).unwrap();
            let mut cards = vec!["AT_101"; 10];
            cards.extend(["SW_448", spell]);
            g.opening_deck(i, &cards).unwrap();
        }
        g.finish_opening_decks().unwrap();
        assert_eq!(g.e[g.p[0].power].name() == "EX1_625t", spell == "BE_005");
        if spell == "BE_005" {
            for _ in 0..2 {
                g.apply([5, 0, 0, 0]).unwrap();
            }
            g.p[0].mana = 2;
            g.apply([3, 0, 2, 0]).unwrap();
            assert_eq!(g.e[g.p[1].hero].hp, 28);
        }
    }
}
#[test]
fn cycle_rat_counts_only_later_friendly_deaths() {
    let mut g = fixture(&["SW_323"]);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let y = g.p[0].board[0];
    assert_ne!(x, y);
    for i in [1, 0, 0, 0, 0, 0] {
        assert!(g.e[y].dormant > 0);
        let z = g.spawn(i, "AT_101", 1).unwrap();
        g.e[z].hp = 0;
        g.deaths().unwrap();
    }
    assert_eq!((g.e[y].dormant, g.e[y].hp), (0, 5));
}

#[test]
fn cycle_empty_deck_portal_refills_without_becoming_a_target() {
    let mut g = fixture(&["BAR_919"]);
    g.p[0].deck.clear();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 2);
    assert_eq!(g.minions(0).len(), 1);
    g.end().unwrap();
    assert_eq!(g.p[0].board.len(), 7);
    assert_eq!(
        g.minions(0)
            .iter()
            .filter(|&&x| g.e[x].name() == "BAR_914t3")
            .count(),
        5
    );
}
#[test]
fn cycle_lens_absorbs_once_and_sand_preserves_stats() {
    let mut g = fixture(&["DS1_185", "GAME_005"]);
    let x = g.spawn(0, "GDB_447", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let y = g.p[0].board[0];
    assert_eq!(g.e[y].name(), "GDB_136t");
    assert!(!g.legal(0).iter().any(|a| a[0] == 7));
    play(&mut g, 1, 2);
    play(&mut g, 1, 0);
    assert_eq!(g.e[y].extra().stored, Some("DS1_185"));
    g.apply([7, 10, 2, 0]).unwrap();
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    let mut g = fixture(&["VAC_923"]);
    let ally = g.spawn(0, "AT_101", 0).unwrap();
    g.spawn(1, "CS2_065", 0).unwrap();
    play(&mut g, 1, 0);
    let sand = g.p[0].board[1];
    g.apply([4, 11, 20, 0]).unwrap();
    assert_eq!((g.e[sand].name(), g.e[sand].dur), ("VAC_923t", 7));
    g.apply([7, 11, 10, 0]).unwrap();
    assert_eq!(
        (
            g.e[sand].name(),
            g.e[sand].hp,
            g.e[ally].atk,
            g.e[ally].has(RUSH)
        ),
        ("VAC_923", 6, 8, true)
    );
}
#[test]
fn cycle_curse_drain_and_rock_pass() {
    let mut g = fixture(&["TSC_959"]);
    let (h, j) = (g.p[0].hero, g.p[1].hero);
    g.e[h].hp = 20;
    play(&mut g, 1, 0);
    let curse = *g.p[1].hand.last().unwrap();
    g.end().unwrap();
    assert_eq!((g.e[h].hp, g.e[j].hp), (21, 29));
    g.end().unwrap();
    g.end().unwrap();
    assert_eq!((g.e[h].hp, g.e[j].hp), (22, 28));
    assert!(g.p[1].grave.contains(&curse));
    let mut g = fixture(&["JAM_037"]);
    g.p[0].mana = 5;
    play(&mut g, 1, 0);
    let pick = *g.p[1].hand.last().unwrap();
    g.end().unwrap();
    g.p[1].mana = 0;
    g.end().unwrap();
    assert!(g.p[0].hand.contains(&pick));
    assert_eq!(g.e[pick].progress, 10);
    g.end().unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 20);
}
#[test]
fn cycle_vista_only_replays_spells_after_the_battlecry() {
    let mut g = fixture(&["GAME_005", "VAC_519", "DS1_185"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    play(&mut g, 1, 2);
    let start = g.p[0].cast_history.len();
    for _ in 0..5 {
        g.end().unwrap();
        assert_eq!(g.p[0].cast_history.len(), start);
    }
    g.end().unwrap();
    assert_eq!(g.p[0].cast_history.len(), start + 1);
    assert_eq!(g.p[0].cast_history.last().unwrap().1, "DS1_185");
}
