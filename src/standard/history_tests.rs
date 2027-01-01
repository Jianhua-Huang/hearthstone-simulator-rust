use super::reaction_tests::{fixture, play};
use super::*;
mod afterlife;
mod classic;
mod custody;
mod cycles;
mod demons;
mod derivatives;
mod discovery;
mod draw;
mod excavation;
mod exchange;
mod extra_targets;
mod fixed;
mod history_minions;
mod limited;
mod material;
mod menus;
mod named;
mod persistent;
mod portal;
mod primes;
mod professions;
mod redirect;
mod ritual;
mod strength;
mod treasures;
mod ungoro;
mod ungoro_choices;
mod ungoro_pack;
mod ungoro_triggers;
mod volleys;
mod watchers;

#[test]
fn history_ignite_redraw_increases_base_only() {
    let mut g = fixture(&["SW_110"]);
    g.p[0].deck.clear();
    g.spawn(0, "CORE_EX1_012", 0).unwrap();
    let h = g.p[1].hero;
    for (hp, next) in [(27, 3), (23, 4)] {
        play(&mut g, 1, 2);
        assert_eq!(g.e[h].hp, hp);
        assert_eq!(g.p[0].deck.len(), 1);
        let x = g.p[0].deck[0];
        assert_eq!(
            (g.e[x].name(), g.e[x].spell_base_value),
            ("SW_110", Some(next))
        );
        g.draw(0);
        g.deaths().unwrap();
        assert_eq!(g.p[0].hand, [x]);
    }
}

#[test]
fn history_convoke_uses_same_random_cast_sequence_as_core() {
    let mut finished = 0;
    for seed in 1..=16 {
        let mut a = fixture(&["CORE_REV_365"]);
        let mut b = fixture(&["REV_365"]);
        a.rng = Random::new(seed);
        b.rng = Random::new(seed);
        let act = [2, 1, 0, -1];
        assert!(b.legal(0).contains(&act));
        let ok = a.apply(act).is_ok();
        assert_eq!(ok, b.apply(act).is_ok());
        if ok {
            assert_eq!(a.rng, b.rng);
            assert_eq!(a.p[0].spells_finished, b.p[0].spells_finished);
            assert_eq!(a.p[0].board, b.p[0].board);
            assert_eq!(a.p[0].hand, b.p[0].hand);
            assert_eq!(a.e[a.p[1].hero].hp, b.e[b.p[1].hero].hp);
            if b.p[0].spells_finished >= 9 {
                finished += 1;
            }
        }
    }
    assert!(finished > 0);
}

#[test]
fn history_ranks_stones_and_forge_keep_identity() {
    for (max, expected, n) in [(4, "BAR_044", 2), (5, "BAR_044t", 3), (10, "BAR_044t2", 4)] {
        let mut g = fixture(&[]);
        g.p[0].max = max;
        g.p[0].mana = max;
        let x = g.gain(0, "BAR_044").unwrap();
        assert_eq!(g.e[x].name(), expected);
        let a = g.spawn(1, "AT_101", 0).unwrap();
        let b = g.spawn(1, "AT_101", 1).unwrap();
        let rng = g.rng.clone();
        play(&mut g, 1, 20);
        assert_eq!((g.e[a].hp, g.e[b].hp), (6 - n, 6 - n));
        assert_eq!(g.rng, rng);
    }
    let mut g = fixture(&["LOOT_064", "LOOT_051"]);
    let (x, y) = (g.p[0].hand[0], g.p[0].hand[1]);
    g.e[x].set_cost(1);
    g.e[y].discount = 1;
    g.gain_armor(0, 3);
    g.overload(0, 3);
    assert_eq!((g.cost(0, x), g.cost(0, y)), (7, 1));
    g.gain_armor(0, 3);
    g.overload(0, 3);
    assert_eq!((g.e[x].name(), g.e[y].name()), ("LOOT_064t2", "LOOT_051t2"));
    g.spawn(0, "CS2_065", 0).unwrap();
    play(&mut g, 1, 10);
    assert_eq!(g.p[0].board.len(), 4);
    let mut g = fixture(&["TTN_951"]);
    let x = g.alloc("EX1_154").unwrap();
    g.p[0].deck = vec![x];
    g.apply([6, 1, 0, 2]).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand, [x]);
    assert!(g.e[x].both_choices);
}

#[test]
fn history_hidden_choice_is_not_visible_to_opponent() {
    for (cid, labels) in [
        ("ICC_047", ["ICC_047a", "ICC_047b"]),
        ("ETC_387", ["ETC_387b", "ETC_387c"]),
    ] {
        let mut a = fixture(&[cid]);
        let mut b = a.clone();
        a.apply([2, 1, 0, branch(labels[0], 0)]).unwrap();
        b.apply([2, 1, 0, branch(labels[1], 0)]).unwrap();
        assert_eq!(a.view(1), b.view(1));
        assert_eq!(a.legal(1), b.legal(1));
        assert_eq!(
            a.visible_events(1).collect::<Vec<_>>(),
            b.visible_events(1).collect::<Vec<_>>()
        );
    }
}

#[test]
fn history_attack_auras_and_friendly_attacks() {
    let mut g = fixture(&["DS1_178", "LOOT_258"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert!(g.legal(0).contains(&[4, 10, 2, 0]));
    assert!(g.legal(0).contains(&[4, 11, 2, 0]));
    g.silence_minion(g.p[0].board[0]);
    assert!(!g.legal(0).contains(&[4, 11, 2, 0]));
    let mut g = fixture(&["ULD_179", "UNG_049"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let t = g.p[0].board[1];
    assert_eq!(g.attack(0, t), 3);
    g.end().unwrap();
    assert_eq!(g.attack(0, t), 6);
    let mut g = fixture(&["GIL_655", "GVG_086"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let a = g.p[0].board[0];
    let b = g.p[0].board[1];
    g.gain_armor(0, 2);
    g.deaths().unwrap();
    assert_eq!(g.e[b].atk, 6);
    g.combat(0, b, g.p[1].hero).unwrap();
    g.deaths().unwrap();
    assert_eq!(g.e[a].atk, 3);
}

#[test]
fn history_weapons_recruit_and_enemy_filters() {
    let mut g = fixture(&["DRG_082"]);
    let x = g.alloc("FIR_922").unwrap();
    g.install_weapon(1, x);
    g.e[x].dur = 1;
    play(&mut g, 1, 0);
    assert_eq!((g.p[1].weapon, g.p[0].weapon, g.e[x].dur), (0, x, 1));
    let mut g = fixture(&["LOOT_306", "REV_251"]);
    let x = g.alloc("CS2_065").unwrap();
    g.p[0].deck = vec![x];
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 2);
    g.deaths().unwrap();
    assert_eq!(g.p[0].board, [x]);
    g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[1], 5);
    g.deaths().unwrap();
    assert!(g.p[1].board.is_empty());

    let mut g = fixture(&["TOY_820", "EX1_564"]);
    play(&mut g, 1, 0);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    g.buff(x, 2, 1);
    play(&mut g, 1, 20);
    let y = g.p[0].board[1];
    assert_ne!(x, y);
    assert_eq!((g.e[y].name(), g.e[y].atk, g.e[y].hp), ("AT_101", 7, 7));
    g.spawn(1, "CS2_065", 1).unwrap();
    g.end().unwrap();
    assert_eq!(g.p[1].board, [x]);
    let mut g = fixture(&["LOE_003"]);
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options.len(), 3);
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].f.kind, "spell");
}

#[test]
fn history_dragon_turns_starting_hand_and_finale() {
    let mut g = fixture(&["TTN_718"]);
    g.p[0].starting_hand = Some(vec!["AT_101"].into());
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hand[0]].name(), "AT_101");
    let mut g = fixture(&["TOY_385", "TOY_385"]);
    g.p[0].completed_types = vec![("dragon", None); 8];
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    g.end().unwrap();
    assert_eq!(g.active, 0);
    g.end().unwrap();
    assert_eq!(g.active, 1);
    let mut g = fixture(&["ETC_099"]);
    g.spawn(1, "AT_101", 0).unwrap();
    assert!(g.legal(0).contains(&[6, 1, 0, 1]));
    assert!(!g.legal(0).contains(&[2, 1, 20, 0]));
    g.p[0].mana = 8;
    play(&mut g, 1, 20);
    assert!(g.p[1].board.is_empty());
}

#[test]
fn history_pair_copies_distinct_physical_cards_and_consumes_one_roll() {
    let mut g = fixture(&["MAW_022"]);
    g.p[1].hand.clear();
    let x = g.gain(1, "AT_101").unwrap();
    let y = g.gain(1, "CS2_065").unwrap();
    g.e[x].discount = 2;
    play(&mut g, 1, 0);
    let mut expected = g.rng.clone();
    expected.below(1);
    g.damage(g.p[0].board[0], 6);
    g.deaths().unwrap();
    assert_eq!(g.rng, expected);
    assert_eq!(g.p[1].hand, [x, y]);
    assert_eq!(g.p[0].hand.len(), 2);
    let copies = &g.p[0].hand;
    assert_eq!(
        (g.e[copies[0]].name(), g.e[copies[1]].name()),
        ("AT_101", "CS2_065")
    );
    assert_eq!(g.cost(0, copies[0]), 3);
    assert_ne!(copies[0], x);
    assert_ne!(copies[1], y);
}

#[test]
fn history_exchange_uses_remaining_health_and_real_attack() {
    let mut g = fixture(&["OG_102"]);
    let x = g.spawn(0, "AT_101", 0).unwrap();
    g.damage(x, 2);
    g.deaths().unwrap();
    play(&mut g, 1, 10);
    let y = g.p[0].board[1];
    assert_eq!((g.e[x].atk, g.e[x].hp, g.e[x].max), (3, 6, 6));
    assert_eq!((g.e[y].atk, g.e[y].hp, g.e[y].max), (5, 4, 4));

    let mut g = fixture(&["TOY_894"]);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    g.damage(x, 2);
    g.deaths().unwrap();
    play(&mut g, 1, 20);
    let y = g.p[0].board[0];
    assert_eq!((g.e[x].atk, g.e[x].hp, g.e[x].max), (1, 4, 6));
    assert_eq!((g.e[y].atk, g.e[y].hp), (5, 4));
    let mut g = fixture(&["LOOT_529"]);
    let x = g.spawn(1, "AT_101", 0).unwrap();
    let t = g.spawn(0, "CS2_065", 0).unwrap();
    g.damage(x, 2);
    g.deaths().unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.e[x].atk, g.e[x].hp, g.e[x].max), (4, 5, 5));
    assert_eq!((g.e[t].atk, g.e[t].hp), (3, 1));
}

#[test]
fn history_price_sets_and_forged_body() {
    let mut g = fixture(&["VAC_423"]);
    let x = g.alloc("AT_101").unwrap();
    g.p[0].deck.insert(0, x);
    play(&mut g, 1, 0);
    g.draw(0);
    assert_eq!(g.cost(0, x), 0);
    let mut g = fixture(&["ULD_435", "GAME_005", "CORE_CS2_029", "CS2_065"]);
    play(&mut g, 1, 0);
    let quotes: Vec<_> = g.p[0].hand.iter().map(|&x| g.cost(0, x)).collect();
    assert_eq!(quotes, [5, 5, 1]);
    let mut g = fixture(&["GDB_863", "GAME_005", "CS2_065"]);
    play(&mut g, 1, 0);
    assert_eq!(
        (g.cost(0, g.p[0].hand[0]), g.cost(0, g.p[0].hand[1])),
        (5, 1)
    );
    let mut g = fixture(&["DEEP_027", "CS2_065"]);
    let max = g.p[0].max;
    g.apply([6, 1, 0, 2]).unwrap();
    let k = g.p[0]
        .hand
        .iter()
        .position(|&x| g.e[x].name() == "DEEP_027t")
        .unwrap();
    play(&mut g, k as i32 + 1, 0);
    assert_eq!((g.p[0].max, g.p[0].hand.len()), (max, 1));
}

#[test]
fn history_combined_branches_keep_original_targets_and_capacity() {
    for cid in ["DRG_311", "TRL_254", "NEW1_007", "GDB_851"] {
        let mut g = fixture(&[cid]);
        let id = g.p[0].hand[0];
        g.e[id].both_choices = true;
        let a = [2, 1, 0, branch(g.e[id].combined_branch().unwrap(), 0)];
        assert!(g.legal(0).contains(&a), "{cid}");
        g.apply(a).unwrap();
        let expected = match cid {
            "DRG_311" => 1,
            "TRL_254" => 2,
            _ => 0,
        };
        assert_eq!(g.p[0].board.len(), expected);
        for &x in &g.p[0].board {
            assert!(!g.e[x].has(TAUNT));
        }
    }
    for (cid, option) in [
        ("DRG_311", "DRG_311a"),
        ("ULD_135", "ULD_135a"),
        ("TRL_254", "TRL_254b"),
        ("RLK_654", "RLK_654b"),
    ] {
        let mut g = fixture(&[cid]);
        for k in 0..7 {
            g.spawn(0, "CS2_231", k).unwrap();
        }
        let actions = g.legal(0);
        assert!(actions.iter().any(|a| a[0] == 2 && a[1] == 1));
        assert!(!actions.contains(&[2, 1, 0, branch(option, 0)]));
    }
    let mut g = fixture(&["TRL_254"]);
    let x = g.spawn(0, "CS2_065", 0).unwrap();
    g.e[g.p[0].hand[0]].both_choices = true;
    let a = [2, 1, 10, branch("TRL_254:combined", 0)];
    assert!(g.legal(0).contains(&a));
    g.apply(a).unwrap();
    assert_eq!((g.p[0].board.len(), g.e[x].atk, g.e[x].hp), (3, 3, 7));
}

#[test]
fn history_next_spell_rewards_preserve_consumption_and_expiry() {
    let mut g = fixture(&["YOG_082", "DS1_185", "DS1_185"]);
    play(&mut g, 1, 2);
    play(&mut g, 1, 2);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 21);
    let mut g = fixture(&["DMF_058", "DS1_185", "DS1_185"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 2);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 24);
    assert_eq!(g.p[0].spells_finished, 4);
    let mut g = fixture(&["DMF_058", "DS1_185"]);
    play(&mut g, 1, 0);
    g.end().unwrap();
    g.end().unwrap();
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 28);
    let mut g = fixture(&["TOY_800", "AT_101"]);
    play(&mut g, 1, 2);
    let x = g.p[0].hand[0];
    assert_eq!(g.cost(0, x), 3);
    g.end().unwrap();
    g.end().unwrap();
    assert_eq!(g.cost(0, x), 5);
}

#[test]
fn history_targets_depend_on_actual_resource_and_entry() {
    for (locked, owed) in [(0, 0), (1, 0), (0, 1)] {
        let mut g = fixture(&["DRG_223"]);
        g.p[0].locked = locked;
        g.p[0].owed = owed;
        let charged = locked + owed > 0;
        assert_eq!(g.legal(0).contains(&[2, 1, 2, 0]), charged);
        play(&mut g, 1, if charged { 2 } else { 0 });
        assert_eq!(g.e[g.p[1].hero].hp, if charged { 25 } else { 30 });
    }
    let mut g = fixture(&["WW_434"]);
    let hero = g.p[0].hero;
    g.damage(hero, 9);
    assert!(g.legal(0).contains(&[6, 1, 0, 1]));
    play(&mut g, 1, 2);
    assert_eq!((g.e[hero].hp, g.e[g.p[1].hero].hp), (27, 24));
    let mut g = fixture(&["WW_434"]);
    g.end().unwrap();
    g.end().unwrap();
    g.p[0].mana = 10;
    assert!(!g.legal(0).contains(&[2, 1, 2, 0]));
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].hero].hp, 30);
}

#[test]
fn history_damaged_and_end_turn_rewards() {
    let mut g = fixture(&["WORK_019"]);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    g.damage(x, 1);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), "GAME_005");
    g.damage(x, 6);
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    for (count, hp) in [(2, 30), (3, 15)] {
        let mut g = fixture(&[]);
        for k in 0..count {
            g.spawn(0, "ULD_703", k).unwrap();
        }
        g.end().unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, hp);
    }
}

#[test]
fn history_kill_rewards_capture_damage_not_destruction() {
    let mut g = fixture(&["AV_313"]);
    g.spawn(1, "CS2_231", 0).unwrap();
    let x = g.spawn(1, "CS2_231", 1).unwrap();
    g.buff(x, 2, 0);
    g.spawn(1, "CS2_065", 2).unwrap();
    play(&mut g, 1, 0);
    let monster = g.p[0].board[0];
    assert_eq!(g.e[monster].atk, 2 + 1 + 3);
    for (target, count) in [("CS2_231", 2), ("CS2_065", 1)] {
        let mut g = fixture(&["TRL_521"]);
        let x = g.spawn(1, target, 0).unwrap();
        play(&mut g, 1, 0);
        g.combat(0, g.p[0].board[0], x).unwrap();
        g.deaths().unwrap();
        assert_eq!(g.p[0].board.len(), count);
    }
    let mut g = fixture(&[]);
    let x = g.spawn(1, "AV_121", 0).unwrap();
    let t = g.spawn(0, "CS2_231", 0).unwrap();
    g.combat(0, t, x).unwrap();
    g.deaths().unwrap();
    assert_eq!(g.e[x].atk, 1);
    let src = g.spawn(0, "AV_121", 0).unwrap();
    g.e[src].flags |= POISON;
    g.ability_damage(0, src, x, 1);
    g.deaths().unwrap();
    assert_eq!(g.e[src].atk, 1);
}

#[test]
fn history_cost_auras_and_passed_deathrattles() {
    let mut g = fixture(&["REV_837", "CS2_065"]);
    let mine = g.p[0].hand[1];
    let theirs = g.gain(1, "CS2_065").unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.cost(0, mine), g.cost(1, theirs)), (3, 3));
    let tax = g.p[0].board[0];
    g.damage(tax, 5);
    g.deaths().unwrap();
    assert_eq!((g.cost(0, mine), g.cost(1, theirs)), (1, 1));
    let mut g = fixture(&["RLK_653", "CS2_231"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let (first, second) = (g.p[0].board[0], g.p[0].board[1]);
    g.damage(first, 4);
    g.deaths().unwrap();
    g.damage(second, 1);
    g.deaths().unwrap();
    assert_eq!(g.p[0].board.len(), 1);
    let last = g.p[0].board[0];
    assert_ne!(first, last);
    assert_eq!((g.e[last].name(), g.e[last].hp), ("RLK_653", 4));
    let mut g = fixture(&["ETC_355", "ETC_355"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    g.gain_armor(0, 1);
    g.deaths().unwrap();
    assert_eq!(g.p[0].armor, 5);
}

#[test]
fn history_generated_tokens_use_native_stats_and_sides() {
    let mut g = fixture(&["BRM_006", "BT_352", "FIR_922"]);
    play(&mut g, 1, 0);
    let chief = g.p[0].board[0];
    g.damage(chief, 1);
    g.deaths().unwrap();
    let imp = g.p[0].board[1];
    assert_eq!(
        (g.e[imp].name(), g.e[imp].atk, g.e[imp].hp),
        ("BRM_006t", 1, 1)
    );
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    g.apply([4, 1, 2, 0]).unwrap();
    assert_eq!(g.e[*g.p[0].board.last().unwrap()].name(), "BT_352t");
    let mut g = fixture(&["WON_128", "LOOT_131"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    g.damage(g.p[0].board[0], 6);
    g.deaths().unwrap();
    g.end().unwrap();
    for (pos, name) in [(0, "WON_128t"), (2, "LOOT_131t1")] {
        let x = g.p[0].board[pos];
        assert_eq!(
            (g.e[x].name(), g.e[x].hp, g.e[x].has(TAUNT)),
            (name, 2, true)
        );
    }
    let mut g = fixture(&["GAME_005", "TRL_151"]);
    g.spawn(1, "SCH_710", 0).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].board[1]].name(), "SCH_710t");
    assert_eq!(g.e[g.p[0].board[1]].name(), "TRL_151t");
}

#[test]
fn history_elements_and_overkill() {
    let mut g = fixture(&["DS1_185", "DS1_185", "CS2_007", "TSC_648"]);
    play(&mut g, 1, 2);
    play(&mut g, 1, 2);
    play(&mut g, 1, 1);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 3);
    for &x in &g.p[0].board[1..] {
        assert_eq!(g.e[x].name(), "TSC_648t");
    }
    let mut g = fixture(&["YOD_029"]);
    let y = g.spawn(1, "AT_101", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 3);
    g.combat(0, g.p[0].board[1], y).unwrap();
    assert!(g.e[y].freeze);
    for (target, count) in [("CS2_231", 3), ("CS2_065", 1)] {
        let mut g = fixture(&["TRL_020"]);
        g.spawn(1, target, 0).unwrap();
        play(&mut g, 1, 0);
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.p[0].board.len(), count);
    }
}

#[test]
fn history_start_end_and_drawn_material() {
    let mut g = fixture(&[]);
    let doom = g.spawn(0, "OG_200", 0).unwrap();
    let watcher = g.spawn(0, "GIL_640", 1).unwrap();
    let start = g.e[watcher].atk;
    g.spawn(0, "ULD_270", 2).unwrap();
    g.damage(g.p[0].hero, 7);
    let sabotage = g.spawn(0, "RLK_607", 3).unwrap();
    g.p[1].hand.clear();
    let spell = g.gain(1, "GAME_005").unwrap();
    let safe = g.gain(1, "CS2_065").unwrap();
    g.end().unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 28);
    assert!(g.p[1].grave.contains(&spell) && g.p[1].hand.contains(&safe));
    assert!(g.p[0].board.contains(&sabotage));
    g.end().unwrap();
    assert_eq!(g.attack(0, doom), 7);
    assert_eq!(g.e[watcher].atk, start + 1);
    let mut g = fixture(&["GIL_645", "GIL_645"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    g.p[0].previous_elementals = 1;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 1);
}

#[test]
fn history_drawn_spell_discount_and_dragons() {
    let mut g = fixture(&["GDB_852", "DRG_318"]);
    let spell = g.alloc("CORE_CS2_029").unwrap();
    let dragon = g.alloc("DRG_054").unwrap();
    g.p[0].deck = vec![spell, dragon];
    g.p[0].max = 6;
    g.p[0].mana = 6;
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, spell), 3);
    play(&mut g, 1, 0);
    assert!(g.p[0].hand.contains(&dragon));
    assert_eq!(g.p[0].max, 7);
}

#[test]
fn history_weapon_count_survives_replacement_while_smith_is_continuous() {
    let mut g = fixture(&["CS2_221", "FIR_922", "CORE_TRL_111", "JAM_016"]);
    let smith = g.p[0].hand[0];
    let bassist = g.p[0].hand[3];
    assert_eq!(g.cost(0, bassist), 7);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, bassist), 5);
    assert_eq!(g.weapon_attack(0), 1);
    g.damage(smith, 1);
    assert_eq!(g.weapon_attack(0), 3);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, bassist), 3);
    assert_eq!(g.weapon_attack(0), 4);
    g.heal(0, smith, 1);
    assert_eq!(g.weapon_attack(0), 2);
    g.damage(smith, 1);
    g.silence_minion(smith);
    assert_eq!(g.weapon_attack(0), 2);
    g.break_weapon(0);
    assert_eq!(g.cost(0, bassist), 3);
}

#[test]
fn history_next_weapon_discount_crosses_turn_and_is_spent_once() {
    let mut g = fixture(&["FIR_922", "CORE_TRL_111"]);
    let pirate = g.spawn(0, "GDB_333", 0).unwrap();
    g.damage(pirate, 10);
    g.deaths().unwrap();
    g.end().unwrap();
    g.end().unwrap();
    let first = g.p[0].hand[0];
    let second = g.p[0].hand[1];
    assert_eq!((g.cost(0, first), g.cost(0, second)), (0, 1));
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, second), 2);
}

#[test]
fn history_neighbors_recruits_and_friendly_targets() {
    for (c, a, h) in [("ICC_028", 0, 2), ("SW_054", 1, 1)] {
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "AT_101", 0).unwrap();
        let y = g.spawn(0, "AT_101", 1).unwrap();
        let z = g.spawn(0, "AT_101", 2).unwrap();
        g.apply([2, 1, 0, 1]).unwrap();
        for t in [x, y] {
            assert_eq!((g.e[t].atk, g.e[t].hp), (5 + a, 6 + h));
        }
        assert_eq!((g.e[z].atk, g.e[z].hp), (5, 6));
    }
    let mut g = fixture(&["GVG_060", "EX1_623"]);
    let recruit = g.spawn(0, "CS2_101t", 0).unwrap();
    let other = g.spawn(0, "CS2_231", 1).unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.e[recruit].atk, g.e[recruit].hp), (3, 3));
    assert_eq!(g.e[other].hp, 1);
    play(&mut g, 1, 11);
    assert_eq!(g.e[other].hp, 4);
    let mut g = fixture(&["CFM_656"]);
    let friendly = g.spawn(0, "EX1_028", 0).unwrap();
    let enemy = g.spawn(1, "EX1_028", 0).unwrap();
    play(&mut g, 1, 0);
    assert!(g.e[friendly].has(STEALTH));
    assert!(!g.e[enemy].has(STEALTH));
}

#[test]
fn history_beast_copies_and_zone_changes() {
    for c in ["KAR_065", "WON_305"] {
        let mut g = fixture(&[c]);
        let beast = g.spawn(0, "GIL_545", 0).unwrap();
        g.buff(beast, 2, 1);
        play(&mut g, 1, 10);
        let copy = g.p[0].board[2];
        assert_ne!(beast, copy);
        assert_eq!(
            (g.e[copy].name(), g.e[copy].atk, g.e[copy].hp),
            ("GIL_545", 5, 5)
        );
    }
    let mut g = fixture(&["RLK_535", "CS2_065", "AT_101"]);
    play(&mut g, 1, 0);
    assert_eq!((g.p[0].discards, g.p[0].hand.len()), (2, 0));
    let mut g = fixture(&["TSC_034"]);
    g.p[0].deck.clear();
    for name in ["CORE_EX1_509", "AT_101", "CORE_EX1_506", "CORE_EX1_509"] {
        let x = g.alloc(name).unwrap();
        g.p[0].deck.push(x);
    }
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 3);
    assert!(g.p[0].hand.iter().all(|&x| g.e[x].tribe("murloc")));
    let mut g = fixture(&["TOY_891", "TOY_891"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    g.spawn(0, "BE_251", 1).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 2);
}

#[test]
fn history_scope_and_printed_minions() {
    let base = fixture(&[]);
    let b = book();
    let scope: std::collections::HashSet<_> = include_str!("../../fixtures/history_396.txt")
        .lines()
        .collect();
    let eligible: std::collections::HashSet<_> = b
        .pools
        .iter()
        .filter(|(pool, _)| **pool != "past_minion")
        .flat_map(|(_, ids)| ids.iter().copied())
        .collect();
    assert_eq!(scope.len(), 855);
    assert!(scope.is_subset(&eligible));
    for &c in &scope {
        assert!(b.faces[c].card.playable(), "{c}");
    }
    for &c in &b.pools["past_five"] {
        assert!(b.faces[c].card.playable(), "{c}");
    }
    assert_eq!(
        scope
            .iter()
            .filter(|&&c| b.faces[c].kind == "spell")
            .count(),
        183
    );
    println!(
        "Historical targets with programs: {}/855",
        scope
            .iter()
            .filter(|&&c| b.faces[c].card.playable())
            .count()
    );
    for (name, flags) in [
        ("AT_101", 0),
        ("GVG_070", 0),
        ("CFM_666", WIND),
        ("CS1_069", TAUNT),
        ("CS2_187", TAUNT),
        ("DAL_085", SHIELD),
        ("DRG_073", ELUSIVE),
        ("DRG_079", SHIELD | RUSH | ELUSIVE),
        ("DRG_310", TAUNT | ELUSIVE),
        ("EX1_028", STEALTH),
        ("EX1_563", 0),
        ("FP1_008", ELUSIVE),
        ("GIL_545", RUSH | SHIELD),
        ("ICC_032", POISON),
        ("LOOT_137", TAUNT),
        ("LOOT_315", POISON | TAUNT),
        ("NEW1_023", ELUSIVE),
        ("OG_145", TAUNT | SHIELD),
        ("SCH_310", 0),
        ("ULD_274", STEALTH | REBORN),
        ("CS3_021", TAUNT),
    ] {
        let mut g = base.clone();
        let x = g.gain(0, name).unwrap();
        let cost = g.e[x].f.cost;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board, [x], "{name}");
        assert_eq!(g.p[0].mana, 10 - cost, "{name}");
        assert_eq!(g.board_flags(0, x), flags, "{name}");
        assert_eq!(
            g.spell(0, 1),
            match name {
                "EX1_563" => 6,
                "SCH_310" => 2,
                _ => 1,
            }
        );
        if name == "CS3_021" {
            for k in 0..3 {
                g.spawn(1, "AT_101", k).unwrap();
            }
            g.combat(0, x, g.p[1].board[1]).unwrap();
            assert!(g.p[1].board.iter().all(|&t| g.e[t].hp == 2));
        }
    }
}

#[test]
fn history_attack_kill_requires_living_unsilenced_attacker() {
    for (target, silent, expect) in [
        ("CS2_231", false, true),
        ("CS2_231", true, false),
        ("OG_145", false, false),
        ("AT_101", false, false),
        ("hero", false, false),
    ] {
        let mut g = fixture(&["CFM_634"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert!(g.e[x].has(STEALTH));
        if silent {
            g.silence_minion(x);
        }
        let t = if target == "hero" {
            g.p[1].hero
        } else {
            g.spawn(1, target, 0).unwrap()
        };
        g.combat(0, x, t).unwrap();
        assert_eq!(g.e[x].has(STEALTH), expect, "{target} {silent}");
    }
}

#[test]
fn history_battlecry_tokens_and_summon_bypass() {
    for (name, seat, token, count) in [
        ("CS2_151", 0, "CS2_152", 1),
        ("GIL_682", 1, "GIL_682t", 2),
        ("EX1_116", 1, "EX1_116t", 2),
    ] {
        let mut g = fixture(&[name]);
        g.spawn(0, name, 0).unwrap();
        assert_eq!((g.p[0].board.len(), g.p[1].board.len()), (1, 0));
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[seat]
                .board
                .iter()
                .filter(|&&x| g.e[x].name() == token)
                .count(),
            count
        );
        if seat == 1 {
            let mut crowded = fixture(&[name]);
            for k in 0..6 {
                crowded.spawn(1, "CS2_231", k).unwrap();
            }
            play(&mut crowded, 1, 0);
            assert_eq!(crowded.p[1].board.len(), 7);
            assert_eq!(crowded.e[crowded.p[1].board[6]].name(), token);
        }
    }
}

#[test]
fn history_demon_buff_preserves_permanent_lifesteal() {
    let mut no_target = fixture(&["DMF_111"]);
    play(&mut no_target, 1, 0);
    for permanent in [true, false] {
        let mut g = fixture(&["DMF_111"]);
        let demon = g.spawn(0, "CS2_065", 0).unwrap();
        g.spawn(0, "CS2_231", 1).unwrap();
        g.spawn(1, "CS2_065", 0).unwrap();
        if permanent {
            g.e[demon].flags |= DRAIN;
        }
        assert!(!g.legal(0).iter().any(|a| a[0] == 2 && a[2] != 10));
        play(&mut g, 1, 10);
        assert_eq!(g.attack(0, demon), 4);
        let hero = g.p[0].hero;
        g.damage(hero, 6);
        g.combat(0, demon, g.p[1].hero).unwrap();
        assert_eq!(g.e[hero].hp, 28);
        g.end().unwrap();
        assert_eq!(g.attack(0, demon), 1);
        assert_eq!(g.board_flags(0, demon) & DRAIN != 0, permanent);
    }
}

#[test]
fn history_draw_damage_and_heal_windows() {
    let mut g = fixture(&["DRG_054", "KAR_029"]);
    let before = g.p[0].deck.len();
    g.spawn(0, "DRG_054", 0).unwrap();
    assert_eq!(g.p[0].deck.len(), before);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), before - 1);
    let egg = g.p[0].board[2];
    g.damage(egg, 2);
    g.deaths().unwrap();
    assert_eq!(g.p[0].deck.len(), before - 2);
    let mut g = fixture(&["EX1_399", "DS1_055"]);
    play(&mut g, 1, 0);
    let x = g.p[0].board[0];
    let abom = g.spawn(1, "EX1_097", 0).unwrap();
    g.damage(abom, 4);
    g.deaths().unwrap();
    assert_eq!((g.e[x].atk, g.e[x].hp), (5, 6));
    assert_eq!(g.e[g.p[0].hero].hp, 28);
    play(&mut g, 1, 0);
    assert_eq!(
        (g.e[x].hp, g.e[g.p[0].hero].hp, g.e[g.p[1].hero].hp),
        (8, 30, 28)
    );
}

#[test]
fn history_magnet_and_single_adapt() {
    for name in ["BOT_020", "BOT_563"] {
        let mut g = fixture(&[name]);
        let x = g.spawn(0, "OG_145", 0).unwrap();
        let card = book().faces[name];
        let (a, h) = (g.e[x].atk, g.e[x].hp);
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.p[0].board, [x]);
        assert_eq!((g.e[x].atk, g.e[x].hp), (a + card.atk, h + card.hp));
        assert_eq!(g.e[x].has(RUSH), name == "BOT_020");
    }
    let mut g = fixture(&["UNG_100"]);
    play(&mut g, 1, 0);
    assert!(matches!(
        g.wait.as_ref().unwrap().kind,
        Choice::Adapt { remaining: 1, .. }
    ));
    g.apply([5, 0, 0, 1]).unwrap();
    assert!(g.wait.is_none() && g.p[0].adaptations.is_empty());
}

#[test]
fn history_jade_progress_and_printed_overload() {
    let mut g = fixture(&["CFM_343", "WON_303"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].jade, 2);
    for n in 1..=2 {
        let x = g.p[0].board[n * 2 - 1];
        assert_eq!((g.e[x].atk, g.e[x].hp), (n as i64, n as i64));
    }
    let mut g = fixture(&["MIS_306", "YOP_022"]);
    let x = g.p[0].hand[0];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].owed, 4);
    assert!(g.e[x].has(RUSH));
    play(&mut g, 1, 10);
    assert_eq!(g.p[0].owed, 5);
    assert_eq!((g.e[x].atk, g.e[x].hp), (13, 13));
    let mut g = fixture(&[]);
    g.spawn(0, "MIS_306", 0).unwrap();
    g.spawn(0, "YOP_022", 1).unwrap();
    assert_eq!(g.p[0].owed, 0);
}

#[test]
fn history_attack_restriction_and_draw_before_combat() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "GIL_156", 0).unwrap();
    g.e[x].entered = g.turn - 1;
    let action = [4, 10, 2, 0];
    assert!(g.legal(0).contains(&action));
    g.damage(x, 1);
    assert!(!g.legal(0).contains(&action));
    g.heal(0, x, 1);
    assert!(g.legal(0).contains(&action));
    g.damage(x, 1);
    g.silence_minion(x);
    assert!(g.legal(0).contains(&action));
    let mut g = fixture(&[]);
    let x = g.spawn(0, "SCH_616", 0).unwrap();
    let y = g.spawn(1, "AT_101", 0).unwrap();
    g.combat(0, x, y).unwrap();
    assert!(g.p[0].grave.contains(&x));
    assert_eq!(g.p[0].hand.len(), 2);
}

#[test]
fn history_growth_below_cap_and_frozen_or_low_health_conditions() {
    for (cid, n) in [("CS2_013", 1), ("BT_130", 2), ("CFM_713", 1)] {
        let mut g = fixture(&[cid]);
        g.p[0].max = 6;
        g.p[0].mana = 6;
        play(&mut g, 1, 0);
        assert_eq!(
            (g.p[0].max, g.p[0].mana),
            (6 + n, 6 - book().faces[cid].cost)
        );
        assert!(g.p[0].hand.is_empty());
    }
    for (cid, n) in [("BRM_024", 3), ("CFM_671", 2)] {
        let mut g = fixture(&[cid]);
        let enemy = g.p[1].hero;
        g.e[enemy].hp = 15;
        g.e[enemy].freeze = true;
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!((g.e[x].atk, g.e[x].hp), (g.e[x].f.atk + n, g.e[x].f.hp + n));
    }
}

/// Smoke-test the physical hand path for every registration, including dependent tokens.
/// Dedicated tests below the definitions check the individual outcomes.
pub(super) fn verify_history_plays(definition: fn(Name) -> Option<Card>, counts: [usize; 2]) {
    let b = book();
    let mut actual = [0; 2];
    let mut names: Vec<_> = b
        .faces
        .keys()
        .copied()
        .filter(|&c| definition(c).is_some())
        .collect();
    names.sort_unstable();
    for name in names {
        actual[usize::from(!b.pools["past_minion"].contains(&name))] += 1;
        let f = b.faces[name];
        assert!(!b.roots.contains(&name) && f.card.playable(), "{name}");
        let mut g = fixture(&[]);
        let x = if f.kind == "minion" {
            assert!(b.minion_sets.contains_key(name), "{name}");
            let x = g.spawn(0, name, 0).unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].board, [x], "{name}");
            assert!(g.p[0].hand.is_empty() && g.wait.is_none(), "{name}");
            g.return_minion(0, x, 0, 0).unwrap();
            assert_eq!(g.p[0].hand, [x], "{name}");
            x
        } else {
            g.gain(0, name).unwrap()
        };
        g.spawn(0, "CS2_182", 0).unwrap();
        g.spawn(1, "CS2_182", 0).unwrap();
        let a = g
            .legal(0)
            .into_iter()
            .find(|a| a[0] == 2 && a[1] == 1)
            .unwrap_or_else(|| panic!("no legal play for {name}"));
        g.apply(a).unwrap_or_else(|e| panic!("{name} play {e}"));
        for _ in 0..6 {
            if g.wait.is_none() {
                break;
            }
            let a = g
                .legal(g.actor())
                .into_iter()
                .find(|a| a[0] == 5)
                .unwrap_or_else(|| panic!("no choice for {name}"));
            g.apply(a).unwrap_or_else(|e| panic!("{name} choice {e}"));
        }
        assert!(g.wait.is_none(), "{name}");
        if f.printed_death && g.p[0].board.contains(&x) {
            g.e[x].hp = 0;
            g.deaths().unwrap_or_else(|e| panic!("{name} death {e}"));
            g.flush().unwrap_or_else(|e| panic!("{name} flush {e}"));
        }
    }
    assert_eq!(actual, counts);
}
