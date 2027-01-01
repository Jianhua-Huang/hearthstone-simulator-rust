use super::*;

fn kill(g: &mut Duel, x: Id) {
    g.e[x].hp = 0;
    g.deaths().unwrap();
    g.flush().unwrap();
}

#[test]
fn death_history_uses_the_right_side_and_printed_tribe() {
    let mut g = fixture(&["ICC_098", "RLK_531"]);
    let x = g.spawn(1, "CORE_EX1_012", 0).unwrap();
    kill(&mut g, x);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hand[1]].name(), "CORE_EX1_012");
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 2);
    let mut g = fixture(&["RLK_531"]);
    let x = g.spawn(0, "CORE_EX1_012", 0).unwrap();
    kill(&mut g, x);
    play(&mut g, 1, 0);
    let y = g.p[0].board[1];
    assert_ne!(x, y);
    assert!(g.e[y].has(REBORN));
    assert_eq!(g.e[y].name(), "CORE_EX1_012");
}

#[test]
fn death_history_razas_copies_are_separate_free_cards() {
    let mut g = fixture(&["TOY_383"]);
    g.p[0].deck.clear();
    for _ in 0..6 {
        let x = g.spawn(0, "AT_101", 0).unwrap();
        kill(&mut g, x);
    }
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), 5);
    for &x in &g.p[0].deck {
        assert_eq!((g.e[x].name(), g.e[x].local_cost()), ("AT_101", 0));
        assert!(!g.p[0].grave.contains(&x));
    }
}

#[test]
fn death_history_discard_excludes_burn_and_spells() {
    let mut g = fixture(&["AT_101", "CORE_CS2_029"]);
    for x in g.p[0].hand.clone() {
        g.discard_hand_card(0, x);
    }
    let other = g.alloc("CS2_065").unwrap();
    g.p[0].grave.push(other);
    let x = g.spawn(0, "UNG_830", 0).unwrap();
    kill(&mut g, x);
    assert_eq!(g.e[g.p[0].board[0]].name(), "AT_101");
}

#[test]
fn death_history_sources_freeze_on_grant_and_spend_only_if_possible() {
    for c in ["ETC_428", "REV_310", "SCH_162"] {
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "BOT_031", 0).unwrap();
        let h = g.p[1].hero;
        if c == "REV_310" {
            g.p[0].deck = vec![g.alloc("BOT_031").unwrap()];
        }
        kill(&mut g, x);
        assert_eq!(g.e[h].hp, 28);
        g.p[0].corpses = 5;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].corpses, if c == "ETC_428" { 0 } else { 5 });
        assert_eq!(g.e[h].hp, if c == "ETC_428" { 26 } else { 28 });
        if c == "REV_310" {
            assert_eq!(g.e[g.p[0].hand[0]].name(), "BOT_031");
        }
        if c == "SCH_162" {
            assert_eq!(g.p[0].board.len(), 3);
            for _ in 0..2 {
                let y = g.p[0].board[1];
                assert_eq!(g.e[y].name(), "SCH_162t");
                kill(&mut g, y);
            }
        } else {
            let y = g.p[0].board[0];
            kill(&mut g, y);
        }
        assert_eq!(g.e[h].hp, if c == "REV_310" { 26 } else { 24 });
    }
    let mut g = fixture(&["ETC_428"]);
    g.p[0].corpses = 5;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].corpses, 5);
}

#[test]
fn death_history_umbra_triggers_without_destroying() {
    let mut g = fixture(&["BOT_031"]);
    g.spawn(0, "UNG_900", 0).unwrap();
    play(&mut g, 1, 0);
    let h = g.p[1].hero;
    assert_eq!(g.e[h].hp, 28);
    let y = g.p[0].board[1];
    kill(&mut g, y);
    assert_eq!(g.e[h].hp, 26);
}

#[test]
fn death_history_cubes_store_base_and_release_at_distinct_times() {
    for c in ["LOOT_161", "WORK_042"] {
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "AT_101", 0).unwrap();
        g.buff(x, 3, 4);
        play(&mut g, 1, 10);
        assert_eq!(g.p[0].board.len(), 1);
        let y = g.p[0].board[0];
        if c == "WORK_042" {
            g.end().unwrap()
        } else {
            kill(&mut g, y)
        }
        assert_eq!(g.p[0].board.len(), 2);
        for &t in &g.p[0].board {
            if t != y {
                assert_eq!((g.e[t].name(), g.e[t].atk, g.e[t].max), ("AT_101", 5, 6));
            }
        }
    }
}

#[test]
fn death_history_lurker_replays_without_borrowing_a_victim() {
    let mut g = fixture(&["TLC_106"]);
    let lurker = g.spawn(0, "KAR_041", 0).unwrap();
    kill(&mut g, lurker);
    let other = g.spawn(0, "BOT_031", 0).unwrap();
    kill(&mut g, other);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    assert_eq!(g.p[0].board.len(), 1);
    assert!(g.p[1].board.is_empty());

    let mut g = fixture(&["KAR_041", "JAIL_940"]);
    g.spawn(1, "CS2_182", 0).unwrap();
    play(&mut g, 1, 20);
    assert!(g.p[1].board.is_empty());
    let x = g.p[0].board[0];
    kill(&mut g, x);
    let restored = g.p[1].board.clone();
    assert_eq!(restored.len(), 1);
    assert_eq!(g.e[restored[0]].name(), "CS2_182");
    play(&mut g, 1, 0);
    assert_eq!(g.p[1].board, restored);
    assert!(g.p[0].board.is_empty());
}

#[test]
fn death_history_all_printed_minions_can_replay_without_battlecry() {
    let base = fixture(&[]);
    let b = book();
    let mut failures = Vec::new();
    let mut counts = [0; 3];
    for (group, faces) in [b.faces.keys(), b.crafted.keys()].into_iter().enumerate() {
        for &name in faces {
            check_history(&base, name, &mut failures, &mut counts[group]);
        }
    }
    for &name in b.assembled.keys() {
        check_history(&base, name, &mut failures, &mut counts[2]);
    }
    println!("Deathrattle replay counts {counts:?}");
    assert!(failures.is_empty(), "{failures:?}");
}

fn check_history(base: &Duel, name: Name, failures: &mut Vec<(Name, i32)>, count: &mut usize) {
    let f = book().face(name).unwrap();
    if f.kind != "minion" || !f.printed_death || !f.card.playable() {
        return;
    }
    *count += 1;
    let mut g = base.clone();
    g.p[0].deaths.push(f);
    if let Err(e) = g.historical_rattles(0, 1) {
        failures.push((name, e as i32));
    }
}
