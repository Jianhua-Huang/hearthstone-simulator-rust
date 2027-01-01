use super::reaction_tests::{fixture, play};
use super::*;

#[test]
fn last_turn_resolves_lethal_before_draw_and_skips_next_start() {
    let mut g = fixture(&[]);
    g.turn = 89;
    g.schedule_turn(0, None);
    let before = g.p.each_ref().map(|p| (p.deck.clone(), p.turns_started));
    let mut lethal = g.clone();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!((g.turn, g.winner), (89, 3));
    assert_eq!(
        before,
        g.p.each_ref().map(|p| (p.deck.clone(), p.turns_started))
    );
    assert!(!g.events.iter().any(|a| a[0] == 10));
    lethal.spawn(0, "EX1_249", 0).unwrap();
    lethal.e[lethal.p[1].hero].hp = 1;
    lethal.apply([1, 0, 0, 0]).unwrap();
    assert_eq!((lethal.turn, lethal.winner), (89, 1));
}

#[test]
fn recover_discarded_spell_and_copied_rattle_keep_payload() {
    let mut g = fixture(&["CATA_897", "TLC_829t", "BE_731"]);
    let spell = g.p[0].hand[1];
    g.e[spell].extra_mut().stat_bonus = Some((3, 3));
    g.e[spell].discount = 7;
    play(&mut g, 1, 31);
    play(&mut g, 1, 0);
    for &x in &g.p[0].board {
        g.e[x].hp = 0;
    }
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    for &x in &g.p[0].hand {
        assert_ne!(x, spell);
        assert_eq!(
            (g.e[x].name(), g.cost(0, x), g.e[x].extra().stat_bonus),
            ("TLC_829t", 1, Some((3, 3)))
        );
    }
    let x = g.spawn(0, "CS2_231", 0).unwrap();
    let before = (g.e[x].atk, g.e[x].max);
    g.p[0].mana = 10;
    play(&mut g, 1, 10);
    assert_eq!((g.e[x].atk, g.e[x].max), (before.0 + 3, before.1 + 3));
}

#[test]
fn circle_removes_the_victims_own_tax_before_replacement() {
    let mut g = fixture(&["TLC_235"]);
    let id = g.spawn(1, "JAIL_890", 0).unwrap();
    assert_eq!(g.cost(1, id), 12);
    let mut expected = g.rng.clone();
    let pool = &book().pools["cycle10"];
    let selected = pool[expected.below(pool.len())];
    play(&mut g, 1, 20);
    assert!(g.p[1].grave.contains(&id));
    assert!(g.p[1].board.iter().any(|&x| g.e[x].name() == selected));
}

#[test]
fn circle_no_matching_tier_consumes_no_draw() {
    let mut g = fixture(&["TLC_235"]);
    g.spawn(1, "JAIL_890", 0).unwrap();
    let x = g.spawn(1, "JAIL_890", 1).unwrap();
    let before = g.rng.clone();
    play(&mut g, 1, 20);
    assert_eq!(g.p[1].board, [x]);
    assert_eq!(g.rng, before);
}

#[test]
fn flashback_plays_trigger_once_and_skip_direct_entry() {
    let mut g = fixture(&["TID_078", "GDB_720", "GDB_722", "OG_006", "YOG_524"]);
    let rattle = g.p[0].hand[2];
    g.spawn(0, "TID_078", 0).unwrap();
    assert_eq!(g.cost(0, rattle), 3);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, rattle), 2);
    play(&mut g, 1, 0);
    assert!(g.p[0].grave.contains(&rattle));
    assert_eq!((g.e[rattle].atk, g.e[rattle].max), (6, 4));
    assert_eq!(g.p[0].mana, 6);
    let next = g.gain(0, "GDB_722").unwrap();
    assert_eq!(g.cost(0, next), 3);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].power].name(), "OG_006b");
    g.apply([3, 0, 0, 0]).unwrap();
    assert!(g.controlled(0, "OG_006a"));
    play(&mut g, 1, 0);
    let gained = g.e[*g.p[0].hand.last().unwrap()].name();
    assert!(book().roots.contains(&gained) && book().overload_ids.contains(gained));
}

#[test]
fn fan_expires_with_its_source_and_rocket_grants_rush() {
    let mut g = fixture(&["BT_723", "ETC_109"]);
    let x = g.spawn(0, "CS2_182", 0).unwrap();
    g.spawn(1, "CS2_182", 0).unwrap();
    let swing = [4, 10, 20, 0];
    assert!(!g.legal(0).contains(&swing));
    play(&mut g, 1, 10);
    assert!(g.e[x].has(RUSH));
    assert_eq!(g.e[x].hp, 4);
    assert!(g.legal(0).contains(&swing));
    play(&mut g, 1, 10);
    assert!(!g.legal(0).contains(&swing));
    g.silence_minion(g.p[0].board[2]);
    assert!(g.legal(0).contains(&swing));
}

#[test]
fn wave_damage_and_friendly_death_listeners() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "CS2_231", 0).unwrap();
    g.transform_into(x, "TOY_906").unwrap();
    g.deal(x, 1);
    g.flush().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    for &id in &g.p[0].hand {
        assert!(g.e[id].f.card.playable());
    }
    g.silence_minion(x);
    g.deal(x, 1);
    g.flush().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    g.transform_into(x, "LOOT_165").unwrap();
    let dead = g.spawn(0, "CS2_182", 1).unwrap();
    g.e[dead].hp = 0;
    g.deaths().unwrap();
    let y = *g.p[0].hand.last().unwrap();
    assert_eq!(
        (g.e[y].name(), g.e[y].atk, g.e[y].hp, g.cost(0, y)),
        ("CS2_182", 1, 1, 1)
    );
    g.transform_into(x, "BT_126").unwrap();
    let other = g.spawn(0, "CS2_182", 1).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].board, [other]);
}

#[test]
fn mini_battlecry_repeats_without_hero_damage() {
    let mut g = fixture(&["TOY_501t", "OG_122"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 6);
    let mut g = fixture(&["TOY_501t", "GVG_009"]);
    let h = g.p[1].hero;
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.e[h].hp, 30);
    let x = g.p[0].board[1];
    g.ability_damage(0, x, h, 2);
    assert_eq!(g.e[h].hp, 28);
}

#[test]
fn wave_auras_and_repeated_spellburst() {
    let mut g = fixture(&["CORE_CS2_004", "GAME_005", "GAME_005"]);
    let x = g.spawn(0, "AT_129", 0).unwrap();
    let y = g.spawn(0, "GDB_442", 1).unwrap();
    g.spawn(0, "DRG_104", 2).unwrap();
    g.spawn(0, "DAL_609", 3).unwrap();
    assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
    play(&mut g, 1, 10);
    assert!(g.e[x].has(SHIELD));
    assert!(!g.e[y].burst_used);
    assert_eq!(g.p[0].board.len(), 5);
    let extra = g.gain(0, "CORE_CS2_029").unwrap();
    assert_eq!(g.cost(0, extra), 4);
    play(&mut g, 1, 0);
    assert!(g.e[y].burst_used);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 7);
    assert!(g.controlled(0, "DRG_104t2"));
}

#[test]
fn wave_adjacent_spells_obey_silence() {
    let mut g = fixture(&["CS2_009", "CS2_009"]);
    let a = g.spawn(0, "AT_101", 0).unwrap();
    let b = g.spawn(0, "AT_101", 1).unwrap();
    let c = g.spawn(0, "TRL_085", 2).unwrap();
    play(&mut g, 1, 11);
    assert_eq!((g.e[a].atk, g.e[b].atk, g.e[c].atk), (7, 7, 3));
    g.silence_minion(c);
    play(&mut g, 1, 11);
    assert_eq!((g.e[a].atk, g.e[b].atk, g.e[c].atk), (7, 9, 1));
}

#[test]
fn wave_secret_repeats_effect_only() {
    for silent in [false, true] {
        let mut g = fixture(&[]);
        let x = g.spawn(1, "DAL_573", 0).unwrap();
        if silent {
            g.silence_minion(x);
        }
        let s = g.alloc("CORE_EX1_289").unwrap();
        g.set_secret(1, s, Secret::Barrier);
        g.check_secrets(1, SecretEvent::Attack(g.p[0].hero, g.p[1].hero));
        g.flush().unwrap();
        assert_eq!(g.p[1].armor, if silent { 8 } else { 16 });
        assert_eq!(g.p[1].grave.iter().filter(|&&id| id == s).count(), 1);
        assert!(g.p[1].secrets.is_empty());
    }
}

#[test]
fn wave_spores_remember_each_roll_once() {
    let mut g = fixture(&["GDB_234", "GDB_234t"]);
    g.opening_deck(0, &["GDB_234"]).unwrap();
    assert_eq!(
        g.p[0]
            .deck
            .iter()
            .filter(|&&x| g.e[x].name() == "GDB_234t")
            .count(),
        7
    );
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), 8);
    let remembered = g.p[0].extra().spore_minions[0];
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].extra().spore_minions.len(), 2);
    assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), remembered);
    assert!(g.p[1].extra().spore_minions.is_empty());
}

#[test]
fn wave_full_board_and_turn_listeners() {
    let mut g = fixture(&["GAME_005"]);
    g.spawn(0, "TOY_531", 0).unwrap();
    for _ in 0..6 {
        g.spawn(0, "CS2_231", 0).unwrap();
    }
    let before = g.rng.clone();
    play(&mut g, 1, 0);
    assert_eq!(before, g.rng);

    let mut g = fixture(&[]);
    g.spawn(0, "SW_080", 0).unwrap();
    g.spawn(0, "VAC_321", 1).unwrap();
    let deck = g.p[0].deck.len();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].deck.len() + 2, deck);
    assert_eq!(g.p[0].extra().eruption_upgrades, 1);
    assert_eq!(g.p[1].extra().eruption_upgrades, 0);
}

#[test]
fn wave_inherited_rattle_uses_the_donors_victims() {
    let mut g = fixture(&["BT_126", "BE_731"]);
    g.spawn(0, "CS2_182", 0).unwrap();
    play(&mut g, 1, 0);
    g.p[0].mana = 10;
    play(&mut g, 1, 0);
    let x = g.p[0].board[1];
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let copy = g.p[0].board[1];
    assert_eq!(
        (g.e[copy].name(), g.e[copy].atk, g.e[copy].max),
        ("CS2_182", 5, 6)
    );
}

#[test]
fn copied_ectoplasm_keeps_summons_and_mana_bind_creates_separate_cards() {
    let mut g = fixture(&["CAP_805t"]);
    let spell = g.p[0].hand[0];
    g.e[spell].extra_mut().returns.push("CS2_182");
    assert_eq!(
        g.e[spell].recast_effect(spell, "CAP_805t"),
        Effect::CastAbsorbed(spell)
    );
    g.spawn(1, "DAL_573", 0).unwrap();
    let s = g.alloc("UNG_024").unwrap();
    g.set_secret(1, s, Secret::ManaBind);
    let h = g.p[1].hand.len();
    play(&mut g, 1, 0);
    let copies = &g.p[1].hand[h..];
    assert_eq!(copies.len(), 2);
    assert_ne!(copies[0], copies[1]);
    for &x in copies {
        assert_eq!(g.e[x].extra().returns, ["CS2_182"]);
        assert_eq!(g.cost(1, x), 0);
    }
}
