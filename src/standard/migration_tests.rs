//! Offline diagnostics. No private IDs or failure reasons enter the policy API.
use super::reaction_tests::{fixture, play};
use super::*;
use std::io::Write;

#[test]
fn two_cost_crystals_and_physical_neighbors() {
    for (own, enemy) in [(4, 8), (6, 3)] {
        let mut g = fixture(&["TLC_255"]);
        g.p[0].mana = own;
        g.p[0].max = own;
        g.p[1].max = enemy;
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].mana, g.p[0].max), (own - 2, own.max(enemy)));
    }
    for blocker in ["TIME_890t2", "MEND_040"] {
        let mut g = fixture(&[]);
        let soldier = g.spawn(0, "CATA_725t", 0).unwrap();
        let middle = g.spawn(0, blocker, 1).unwrap();
        let other = g.spawn(0, "CS2_065", 2).unwrap();
        g.end().unwrap();
        assert_eq!(g.p[0].board, [soldier, middle, other]);
        assert_eq!(g.e[soldier].atk, 1);
    }
}

#[test]
fn armor_gain_survives_loss_but_not_the_next_turn() {
    let mut g = fixture(&["BE_559", "BE_559"]);
    let a = g.spawn(1, "Core_CS2_200", 0).unwrap();
    let b = g.spawn(1, "Core_CS2_200", 1).unwrap();
    g.gain_armor(0, 3);
    g.damage(g.p[0].hero, 3);
    assert_eq!(g.p[0].armor, 0);
    play(&mut g, 1, 20);
    assert!(g.p[1].grave.contains(&a));
    g.end().unwrap();
    g.end().unwrap();
    g.p[0].mana = 10;
    play(&mut g, 1, 20);
    assert_eq!(g.e[b].hp, 4);
}

#[test]
fn quantity_uses_the_card_controller_and_freezes_before_delivery() {
    let mut g = fixture(&[]);
    let provider = g.spawn(0, "CORE_DAL_575", 0).unwrap();
    g.spawn_by_card(0, 1, "CS2_231", 0).unwrap();
    assert_eq!(g.p[1].board.len(), 2);
    g.spawn_by_card(0, 0, "CORE_DAL_575", 1).unwrap();
    assert_eq!(g.p[0].board.len(), 3);
    g.e[provider].silent = true;
    g.spawn_by_card(0, 1, "CS2_231", 2).unwrap();
    assert_eq!(g.p[1].board.len(), 6);
}

#[test]
fn steamcleaner_uses_physical_membership_on_both_sides() {
    let mut g = fixture(&["CORE_REV_946"]);
    let foreign = g.p[0].deck.remove(0);
    g.p[1].deck.push(foreign);
    let original = [g.p[0].deck.clone(), g.p[1].deck.clone()];
    let mut generated = Vec::new();
    for i in 0..2 {
        let card = original[i][0];
        let copy = g.alloc(g.e[card].name()).unwrap();
        g.e[copy] = g.e[card].physical_copy();
        g.p[i].deck.insert(1, copy);
        generated.push(copy);
    }
    let rng = g.rng.clone();
    play(&mut g, 1, 0);
    assert_eq!(rng, g.rng);
    for i in 0..2 {
        assert_eq!(g.p[i].deck, original[i]);
        assert!(g.p[i].grave.contains(&generated[i]));
        assert!(g.p[i].deaths.is_empty());
    }
}

#[test]
fn trading_does_not_discount_the_shuffle_tracker() {
    let mut g = fixture(&["TLC_520", "CATA_203"]);
    let tracker = g.p[0].hand[0];
    let traded = g.p[0].hand[1];
    let drawn = g.p[0].deck[0];
    let before = (g.p[0].shuffles, g.cost(0, tracker));
    assert!(g.legal(0).contains(&[6, 2, 0, 1]));
    g.apply([6, 2, 0, 1]).unwrap();
    assert_eq!((g.p[0].shuffles, g.cost(0, tracker)), before);
    assert_eq!(g.p[0].hand, [tracker, drawn]);
    assert!(g.p[0].deck.contains(&traded));
    assert_eq!(g.p[0].mana, 9);
}

#[test]
fn remnant_armor_and_four_skills() {
    let mut short = fixture(&["BE_EVENT_107"]);
    short.p[0].armor = 2;
    play(&mut short, 1, 0);
    let body = &short.e[short.p[0].board[0]];
    assert_eq!(
        (short.p[0].mana, short.p[0].armor, body.atk, body.hp),
        (7, 2, 3, 3)
    );
    assert!(short.wait.is_none());
    let mut g = fixture(&["BE_EVENT_107"]);
    g.p[0].armor = 4;
    g.p[0].skills = 15;
    play(&mut g, 1, 0);
    assert_eq!((g.p[0].mana, g.p[0].armor), (7, 1));
    assert_eq!(g.wait.as_ref().unwrap().options, SKILLS.map(|c| (c, 0)));
    assert_eq!(g.apply([5, 0, 0, 3]), Err(3));
    assert_eq!(g.p[0].armor, 1);
    let mut hits = g.clone();
    let enemy = g.p[1].hero;
    hits.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(hits.e[enemy].hp, g.e[enemy].hp - 6);
    let mut tokens = g.clone();
    tokens.apply([5, 0, 0, 8]).unwrap();
    assert_eq!(tokens.p[0].board.len(), 3);
    for x in tokens.p[0].board[1..].to_vec() {
        assert_eq!(tokens.e[x].name(), "BE_013t5");
        assert!(tokens.e[x].has(TAUNT));
        tokens.silence_minion(x);
        assert_eq!((tokens.e[x].atk, tokens.e[x].max), (2, 2));
    }
    g.apply([5, 0, 0, 4]).unwrap();
    assert!(g.wait.is_none());
    let mut buffs = fixture(&["BE_EVENT_107"]);
    buffs.p[0].armor = 3;
    let a = buffs.spawn(0, "CS2_182", 0).unwrap();
    let b = buffs.spawn(0, "CS2_182", 1).unwrap();
    play(&mut buffs, 1, 0);
    buffs.apply([5, 0, 0, 2]).unwrap();
    assert_eq!((buffs.p[0].armor, buffs.p[0].skills), (0, 2));
    for x in [a, b] {
        assert_eq!((buffs.e[x].atk, buffs.e[x].hp), (6, 7));
    }
    assert_eq!(buffs.e[buffs.p[0].board[2]].atk, 3);
}

#[test]
fn remnant_glare_targets_and_lifesteal() {
    let mut g = fixture(&["BE_EVENT_107"]);
    let hero = g.p[0].hero;
    g.e[hero].hp = 16;
    g.p[0].armor = 3;
    let a = g.spawn(1, "CS2_182", 0).unwrap();
    let b = g.spawn(1, "CS2_182", 1).unwrap();
    let hidden = g.spawn(1, "CS2_182", 2).unwrap();
    g.e[hidden].flags |= STEALTH;
    g.e[a].flags |= SHIELD;
    play(&mut g, 1, 0);
    g.apply([5, 0, 0, 4]).unwrap();
    assert_eq!(
        g.wait.as_ref().unwrap().options,
        [("CS2_182", a), ("CS2_182", b)]
    );
    let mut shield = g.clone();
    shield.apply([5, 0, 0, 1]).unwrap();
    assert!(!shield.e[a].has(SHIELD));
    assert_eq!(shield.e[hero].hp, 16);
    g.apply([5, 0, 0, 2]).unwrap();
    assert!(g.p[1].grave.contains(&b));
    assert_eq!((g.e[hero].hp, g.p[0].armor, g.p[0].skills), (21, 0, 4));
    assert!(g.wait.is_none());
}

#[test]
fn standard_inventory() {
    tests::game();
    let roots = book().roots.clone();
    assert_eq!(roots.len(), 1323);
    assert!(roots.windows(2).all(|pair| pair[0] < pair[1]));
    let mut report = String::new();
    let mut count = 0;
    for cid in roots {
        let face = &book().faces[cid];
        let state = match face.card.play {
            Effect::Missing => "missing",
            Effect::BoardOnly => "board_only",
            _ => "registered",
        };
        count += usize::from(face.card.playable());
        report.push_str(&format!("{cid}\t{}\t{state}\n", face.kind));
    }
    assert_eq!(count, 1323);
    println!("standard registrations: {count}/1323 (not behavioral verification)");
    if let Ok(path) = std::env::var("R3_INVENTORY") {
        std::fs::File::create_new(path)
            .unwrap()
            .write_all(report.as_bytes())
            .unwrap();
    }
    if let Ok(path) = std::env::var("R3_DEPENDENCIES") {
        let b = book();
        let mut rows = Vec::new();
        for (&name, face) in &b.faces {
            let status = match face.card.play {
                Effect::Missing => "missing",
                Effect::BoardOnly => "board_only",
                _ => "registered",
            };
            rows.push(format!("face\t{name}\t{status}\n"));
        }
        for (&(a, b_id), choices) in &b.recipes {
            for (k, &name) in choices.iter().enumerate() {
                if !b.face(name).unwrap().card.playable() {
                    rows.push(format!("recipe\t{a}\t{b_id}\t{k}\n"));
                }
            }
        }
        rows.sort_unstable();
        std::fs::File::create_new(path)
            .unwrap()
            .write_all(rows.concat().as_bytes())
            .unwrap();
    }
}

#[test]
#[ignore = "optional legacy R3_TRACE"]
fn trace_blockers() {
    let Ok(path) = std::env::var("R3_TRACE") else {
        return;
    };
    tests::game();
    let mut seen = std::collections::BTreeSet::new();
    let mut played = std::collections::BTreeSet::new();
    for row in std::fs::read_to_string(path).unwrap().lines() {
        let mut steps = row.split_whitespace();
        let seed: u32 = steps.next().unwrap().parse().unwrap();
        assert!(seen.insert(seed));
        let expected = steps.next().unwrap();
        let mut g = Duel::new(4 + u32::from(seed % 2 == 0), seed, 1).unwrap();
        let mut failed = false;
        for index in steps {
            assert!(!failed);
            let a = g.legal(g.actor())[index.parse::<usize>().unwrap()];
            let source = (a[0] == 2).then(|| g.e[g.p[g.actor()].hand[a[1] as usize - 1]].name());
            if let Err(e) = g.apply(a) {
                assert_eq!(e, 5);
                failed = true;
                let mut probe = g.clone();
                assert_eq!(probe.advance(a), Err(e));
                println!(
                    "block {seed} {a:?} {source:?} {}",
                    probe.failure.describe(&probe)
                );
            } else if let Some(name) = source {
                played.insert(name);
            }
        }
        assert_eq!(failed, expected == "unsupported_effect");
        assert_eq!(g.winner != 0, expected == "finished");
    }
    assert!(seen.into_iter().eq(2000..2064));
    let count = book().roots.iter().filter(|c| played.contains(*c)).count();
    println!("standard identities played in exploration: {count}");
}

#[test]
fn schools_shields_and_draw() {
    let mut g = fixture(&["CORE_SW_442", "CORE_CS2_094"]);
    let h = g.p[0].hero;
    g.e[h].hp = 18;
    g.spawn(0, "CORE_EX1_012", 0).unwrap();
    let target = g.spawn(1, "CORE_GVG_085", 0).unwrap();
    let hp = g.e[target].hp;
    play(&mut g, 1, 20);
    assert_eq!(
        (g.e[h].hp, g.e[target].hp, g.e[target].has(SHIELD)),
        (18, hp, false)
    );
    let drawn = g.p[0].deck[0];
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[1].hero].hp, 26);
    assert_eq!(g.p[0].hand, [drawn]);
    g.p[0].mana = 10;
    g.gain(0, "CORE_SW_442").unwrap();
    play(&mut g, 2, 2);
    assert_eq!(g.e[h].hp, 23);
}

#[test]
fn physical_neighbors_and_eternal_return() {
    let mut g = fixture(&["END_025", "DINO_137", "CORE_CS2_029", "CORE_CS2_029"]);
    let spent = g.p[0].hand[0];
    let target = g.spawn(1, "CORE_ULD_191", 0).unwrap();
    play(&mut g, 2, 0);
    let costs: Vec<_> = g.p[0].hand.iter().map(|&x| g.cost(0, x)).collect();
    assert_eq!(costs, [2, 3, 4]);
    play(&mut g, 1, 20);
    assert!(g.p[1].grave.contains(&target));
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].hand.last(), Some(&spent));
    assert_eq!(g.cost(0, spent), 3);
}

#[test]
fn freezing_taunts_and_battlecry_targets() {
    let mut g = fixture(&["CORE_UNG_205", "CORE_EX1_002"]);
    let x = g.spawn(1, "EDR_598", 0).unwrap();
    let y = g.spawn(1, "CORE_CS2_179", 1).unwrap();
    assert!(g.legal(0).contains(&[2, 1, 20, 0]));
    assert!(!g.legal(0).contains(&[2, 1, 1, 0]));
    assert!(g.legal(0).contains(&[6, 2, 0, 1]));
    play(&mut g, 1, 20);
    assert!(!g.legal(0).contains(&[2, 1, 20, 1]));
    play(&mut g, 1, 21);
    assert!(g.p[1].grave.contains(&y));
    g.apply([1, 0, 0, 0]).unwrap();
    assert!(g.e[x].freeze);
    assert!(!g.legal(1).iter().any(|a| a[0] == 4 && a[1] == 20));
    g.apply([1, 0, 0, 0]).unwrap();
    assert!(!g.e[x].freeze);
}

#[test]
fn attack_weapon_before_defender_deathrattle() {
    let mut g = fixture(&["BE_349"]);
    let t = g.spawn(1, "TIME_EVENT_300", 0).unwrap();
    g.e[t].hp = 1;
    play(&mut g, 1, 0);
    g.apply([4, 1, 20, 0]).unwrap();
    let summoned: Vec<_> = g
        .events
        .iter()
        .filter(|e| e[0] == 2)
        .map(|e| e[1])
        .collect();
    assert_eq!(summoned, [1, 1, 2]);
    assert!(g.p[0].board[1] < g.p[1].board[0]);
}

#[test]
fn evolve_empty_tiers_spend_power_without_changing_the_recipient_or_rng() {
    // 15 is present but empty. The other four tiers have no menu at all.
    assert!(book().pools["evolve15"].is_empty());
    for c in ["AV_265", "BE_017", "WW_373", "TRL_300", "JAM_030"] {
        let mut g = fixture(&[]);
        g.install(0, "EDR_448p").unwrap();
        g.p[0].imbue_applied = 6;
        let x = g.spawn(0, c, 0).unwrap();
        g.buff(x, 2, 3);
        g.e[x].hp -= 1;
        g.e[x].attacks = 1;
        g.e[x].discount = 12;
        let state = |g: &Duel| {
            let e = &g.e[x];
            (
                e.name(),
                e.residence,
                e.atk,
                e.hp,
                e.max,
                e.flags,
                e.attacks,
                e.discount,
            )
        };
        let before = state(&g);
        let random = g.rng.clone();
        let power = g.p[0].power;
        let action = [3, 0, 10, 0];
        assert!(g.legal(0).contains(&action));
        g.apply(action).unwrap();
        assert_eq!(state(&g), before, "{c}");
        assert_eq!(g.p[0].board, [x]);
        assert_eq!(g.rng, random, "{c}");
        assert_eq!((g.p[0].mana, g.p[0].power_uses, g.e[power].used), (8, 1, 1));
        assert!(!g.legal(0).contains(&action));
        assert_eq!(g.apply(action), Err(3));
        assert_eq!(g.p[0].mana, 8);
    }
}

#[test]
fn evolve_capped_and_same_cost_tiers_still_roll() {
    for (c, tier) in [("CS2_182", 10), ("TLC_248", 11)] {
        let mut g = fixture(&[]);
        g.install(0, "EDR_448p").unwrap();
        g.p[0].imbue_applied = 9;
        let x = g.spawn(0, c, 0).unwrap();
        g.e[x].discount = 4;
        let entry = g.e[x].residence;
        let pool = &book().pools[format!("evolve{tier}").as_str()];
        let mut expected = g.rng.clone();
        let name = pool[expected.below(pool.len())];
        g.apply([3, 0, 10, 0]).unwrap();
        assert_eq!(g.e[x].name(), name);
        assert_ne!(g.e[x].residence, entry);
        assert_eq!(g.e[x].discount, 0);
        assert_eq!(g.rng, expected);
    }
}

#[test]
fn evolve_group_skips_only_empty_entries_and_remembers_real_transforms() {
    for c in [
        "CATA_567",
        "JAIL_EVENT_102",
        "OG_027",
        "ONY_005ta13",
        "DEEP_999t5",
    ] {
        let mut g = fixture(&[c]);
        let x = g.spawn(0, "TRL_300", 0).unwrap();
        let y = g.spawn(0, "CS2_182", 1).unwrap();
        g.e[x].discount = 23;
        let before = g.e[x].residence;
        play(&mut g, 1, 0);
        assert_eq!(
            (g.e[x].name(), g.e[x].residence, g.e[x].discount),
            ("TRL_300", before, 23),
            "{c}"
        );
        assert!(g.e[x].extra().granted_rattles.is_empty());
        assert_eq!(
            g.e[y].f.cost,
            if matches!(c, "ONY_005ta13" | "DEEP_999t5") {
                7
            } else {
                5
            },
            "{c}"
        );
        if c == "CATA_567" {
            assert_eq!(g.stored_minions.len(), 1);
            assert_eq!(g.stored_minions[0].name(), "CS2_182");
            assert!(matches!(
                g.e[y].extra().granted_rattles.as_slice(),
                [Effect::SummonStoredCopy(0)]
            ));
        }
    }
    let mut g = fixture(&["CATA_567"]);
    let v = g.spawn(0, "REV_925", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 2);
    assert_eq!(g.e[v].name(), "REV_925");
    assert!(g.stored_minions.is_empty());
    assert!(g.e[v].extra().granted_rattles.is_empty());
}

#[test]
fn evolve_secret_and_replacement_do_not_fall_back_to_lower_costs() {
    let mut g = fixture(&[]);
    let x = g.spawn(1, "TRL_300", 0).unwrap();
    g.e[x].discount = 22;
    let attacker = g.spawn(0, "CS2_182", 0).unwrap();
    let secret = g.alloc("BT_042").unwrap();
    g.set_secret(1, secret, Secret::Bamboozle);
    let random = g.rng.clone();
    g.historical_secret(
        1,
        secret,
        Secret::Bamboozle,
        SecretEvent::Attack(attacker, x),
    )
    .unwrap();
    assert!(g.p[1].secrets.is_empty());
    assert_eq!(g.e[x].name(), "TRL_300");
    let pod = g.spawn(0, "EDR_529", 1).unwrap();
    g.transform_into(pod, "TRL_300").unwrap();
    assert_eq!(g.e[pod].name(), "EDR_529");
    assert_eq!(g.rng, random);
    g.change_tier(x, -1).unwrap();
    assert_eq!(g.e[x].f.cost, 11);
}

#[test]
fn evolve_uses_printed_cost_and_preserves_physical_slot() {
    let mut g = fixture(&["EDR_231"]);
    g.p[0].role = 1;
    let id = g.spawn(0, "CORE_GIL_531", 0).unwrap();
    g.e[id].attacks = 1;
    g.e[id].discount = 3;
    play(&mut g, 1, 1);
    assert_eq!(g.e[g.p[0].power].name(), "EDR_448p");
    assert_eq!(g.p[0].imbue, 1);
    assert!(g.legal(0).contains(&[3, 0, 10, 0]));
    // Every real tier-one outcome is supported. Keep the transactional
    // rejection check for incomplete higher tiers, with no candidate pruning.
    let first = &book().pools["evolve1"];
    assert_eq!(first.len(), 72);
    assert_eq!(first, &book().pools["amalgam_one"]);
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..10000 {
        let mut expected = Random::new(seed);
        let name = first[expected.below(first.len())];
        if !seen.insert(name) {
            continue;
        }
        let mut branch = g.clone();
        branch.rng = Random::new(seed);
        branch
            .apply([3, 0, 10, 0])
            .unwrap_or_else(|err| panic!("evolve1 {name}: {err}"));
        assert_eq!(branch.p[0].board, [id]);
        let e = &branch.e[id];
        assert_eq!((e.name(), e.attacks, e.f.cost, e.discount), (name, 1, 1, 0));
        // A Dryad transformed by the power sees that same power finish.
        let dormant = if name == "EDR_469" {
            0
        } else {
            e.f.card.dormant_turns
        };
        assert_eq!(e.dormant, dormant, "{name}");
        assert_eq!(branch.rng, expected);
        if seen.len() == first.len() {
            break;
        }
    }
    assert_eq!(seen.len(), first.len());

    g.e[id] = Piece::new(book().face("CORE_EX1_509").unwrap());
    g.e[id].discount = 3;
    let second = &book().pools["evolve2"];
    assert_eq!(second.len(), 132);
    let mut resolved = std::collections::BTreeSet::new();
    let mut rejected = std::collections::BTreeSet::new();
    let missing: std::collections::BTreeSet<_> = second
        .iter()
        .copied()
        .filter(|c| book().faces[c].card.play == Effect::Missing)
        .collect();
    for seed in 0..10000 {
        if rejected.len() + resolved.len() == second.len() {
            break;
        }
        let name = second[Random::new(seed).below(second.len())];
        if rejected.contains(name) || resolved.contains(name) {
            continue;
        }
        let mut branch = g.clone();
        branch.rng = Random::new(seed);
        if !missing.contains(name) {
            branch
                .apply([3, 0, 10, 0])
                .unwrap_or_else(|err| panic!("evolve2 {name}: {err}"));
            assert_eq!(branch.e[id].name(), name);
            assert!(branch.p[0].board.contains(&id));
            resolved.insert(name);
            continue;
        }
        rejected.insert(name);
        let before = (
            branch.audit(),
            branch.view(0),
            branch.view(1),
            branch.rng.clone(),
            branch.events.clone(),
        );
        assert_eq!(branch.apply([3, 0, 10, 0]), Err(5), "{name}");
        assert_eq!(
            (
                branch.audit(),
                branch.view(0),
                branch.view(1),
                branch.rng,
                branch.events
            ),
            before
        );
    }
    assert_eq!(rejected, missing);
    assert_eq!(rejected.len() + resolved.len(), second.len());
    println!(
        "evolve1: {} settled, evolve2: {} settled, {} distinct rollback checks",
        seen.len(),
        resolved.len(),
        rejected.len()
    );
}

#[test]
fn random_damage_consumes_singleton_but_not_empty() {
    let mut g = fixture(&["FIR_923", "FIR_923"]);
    let mut expected = g.rng.clone();
    play(&mut g, 1, 0);
    assert_eq!(g.rng, expected);
    let id = g.spawn(1, "Core_CS2_200", 0).unwrap();
    play(&mut g, 1, 0);
    expected.below(1);
    assert_eq!(g.rng, expected);
    assert_eq!(g.e[id].hp, 3);
}

#[test]
fn swarm_uses_the_owners_corpses_and_legal_branch() {
    let mut g = fixture(&["EDR_813", "EDR_813", "EDR_813"]);
    let ants = [2, 1, 0, branch("ants", 0)];
    let bites = [2, 1, 20, branch("bites", 0)];
    assert!(g.legal(0).contains(&ants));
    assert!(!g.legal(0).contains(&bites));
    let enemy = g.spawn(1, "Core_CS2_200", 0).unwrap();
    assert!(g.legal(0).contains(&bites));
    g.apply(bites).unwrap();
    assert_eq!(g.e[enemy].hp, 7);
    g.apply(ants).unwrap();
    assert_eq!(g.p[0].board.len(), 2);
    for id in g.minions(0) {
        assert_eq!(g.e[id].name(), "EDR_813at");
        g.damage(id, 1);
    }
    g.deaths().unwrap();
    for seat in 0..2 {
        let view = g.view(seat);
        assert_eq!(&view[view.len() - 2..], &[2, 0]);
    }
    g.apply(bites).unwrap();
    assert_eq!((g.e[enemy].hp, g.p[0].corpses), (3, 0));
}

#[test]
fn shield_lost_and_surviving_damage_are_different_windows() {
    let mut g = fixture(&["Core_CS2_200", "CORE_CS2_029"]);
    let held = g.p[0].hand[0];
    let paladin = g.spawn(0, "CORE_SW_047", 0).unwrap();
    let glass = g.spawn(0, "TIME_050", 1).unwrap();
    g.damage(paladin, 2);
    g.damage(glass, 2);
    g.deaths().unwrap();
    assert_eq!((g.e[held].atk, g.e[held].hp), (11, 12));
    assert_eq!((g.e[glass].atk, g.e[glass].hp, g.e[glass].max), (7, 4, 4));
    g.damage(glass, 4);
    g.deaths().unwrap();
    assert!(g.p[0].grave.contains(&glass));
    assert_eq!(g.e[held].atk, 11);
}

#[test]
fn deathrattle_generation_preserves_original_pool_and_position() {
    let mut g = fixture(&[]);
    let maw = g.spawn(0, "TLC_479", 0).unwrap();
    let other = g.spawn(0, "JAIL_448", 1).unwrap();
    g.damage(maw, 8);
    g.deaths().unwrap();
    assert_eq!(g.p[0].board[1], other);
    assert!(["TLC_446t2", "TLC_446t3", "TLC_446t4"].contains(&g.e[g.p[0].board[0]].name()));
    let mut expected = g.clone();
    let names = expected.pick("karov", 3, true).unwrap();
    g.damage(other, 6);
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 3);
    for (&x, name) in g.p[0].hand.iter().zip(names) {
        assert_eq!(
            (g.e[x].name(), g.e[x].atk, g.e[x].max, g.cost(0, x)),
            (name, 1, 1, 1)
        );
    }
}

#[test]
fn resurrection_only_counts_real_friendly_deaths() {
    let mut g = fixture(&["EDR_238"]);
    let discarded = g.alloc("CATA_570").unwrap();
    g.p[0].grave.push(discarded);
    for i in [0, 0, 1] {
        let id = g
            .spawn(i, if i == 0 { "CORE_SW_068" } else { "CATA_570" }, 0)
            .unwrap();
        g.damage(id, 20);
        g.deaths().unwrap();
    }
    let mut expected = g.rng.clone();
    expected.below(1);
    expected.below(2);
    play(&mut g, 1, 0);
    assert_eq!(g.rng, expected);
    assert_eq!(g.p[0].board.len(), 2);
    let fresh = g.p[0].board[1];
    assert_eq!((g.e[fresh].name(), g.e[fresh].hp), ("CORE_SW_068", 8));
    assert!(!g.p[0].grave.contains(&fresh));
    assert_eq!(g.p[0].armor, 16);
}

#[test]
fn outcast_captures_both_edges_before_drawing() {
    for (slot, count) in [(1, 2), (2, 1), (3, 2)] {
        let mut g = fixture(&["CORE_BT_491"; 3]);
        let before = g.p[0].deck.len();
        play(&mut g, slot, 0);
        assert_eq!(before - g.p[0].deck.len(), count);
    }
}

#[test]
fn limited_space_still_overloads_and_respects_summon_order() {
    let mut g = fixture(&["CORE_TSC_076", "CORE_BOT_451"]);
    for _ in 0..3 {
        g.spawn(0, "CORE_ULD_191", 0).unwrap();
    }
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].owed, 1);
    let names: Vec<_> = g.p[0].board[3..].iter().map(|&x| g.e[x].name()).collect();
    assert_eq!(names, ["TSC_076t3", "TSC_076t2", "TSC_076t", "BOT_102t"]);
    g.apply([1, 0, 0, 0]).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!((g.p[0].locked, g.p[0].owed), (1, 0));
}

#[test]
fn hounds_retarget_after_first_kill_only_with_no_minions_in_deck() {
    for empty in [false, true] {
        let mut g = fixture(&["TIME_443"]);
        if empty {
            g.p[0].deck.clear();
        }
        let first = g.spawn(1, "CORE_ULD_191", 0).unwrap();
        let second = g.spawn(1, "Core_CS2_200", 1).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[1].grave.contains(&first), empty);
        assert_eq!(g.e[second].hp, if empty { 4 } else { 7 });
        assert_eq!(g.p[0].board.len(), if empty { 1 } else { 2 });
    }
}

#[test]
fn live_deathrattles_use_the_original_appendage_multiplier() {
    let mut g = fixture(&["CATA_150"]);
    g.p[0].herald = 2;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 3);
    g.p[0].herald = 4;
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.e[g.p[1].hero].hp, 22);
    assert_eq!(g.p[0].board.len(), 3);
    assert_eq!(g.p[0].corpses, 0);
}

#[test]
fn heal_enemy_attack_requires_actual_healing() {
    for hp in [30, 26] {
        let mut g = fixture(&["JAIL_941"]);
        g.spawn(0, "TLC_821", 0).unwrap();
        let enemy = g.p[1].hero;
        g.e[enemy].hp = hp;
        play(&mut g, 1, 2);
        assert_eq!(g.e[enemy].hp, if hp == 30 { 30 } else { 24 });
        assert_eq!(g.e[g.p[0].hand[0]].name(), "JAIL_941t");
    }
}

#[test]
fn buffed_copy_attacks_its_own_source() {
    let mut g = fixture(&[]);
    g.spawn(0, "BE_196", 0).unwrap();
    let original = g.spawn(1, "CORE_ULD_191", 0).unwrap();
    g.buff(original, 1, 3);
    g.apply([1, 0, 0, 0]).unwrap();
    let copy = g.p[0].board[1];
    assert_ne!(copy, original);
    assert_eq!((g.e[copy].hp, g.e[original].hp), (3, 3));
}

#[test]
fn outcast_raptors_only_prevent_retaliation_this_turn() {
    for edge in [true, false] {
        let mut g = fixture(&["CORE_CS2_029", "DINO_136", "CORE_CS2_029"]);
        if edge {
            g.p[0].hand.remove(0);
        }
        let t = g.spawn(1, "Core_CS2_200", 0).unwrap();
        play(&mut g, if edge { 1 } else { 2 }, 0);
        assert_eq!(g.p[0].board.len(), 3);
        let id = g.p[0].board[0];
        g.apply([4, 10, 20, 0]).unwrap();
        assert_eq!(g.p[0].board.contains(&id), edge);
        assert_eq!(g.e[t].hp, 5);
        if edge {
            g.apply([1, 0, 0, 0]).unwrap();
            g.apply([1, 0, 0, 0]).unwrap();
            g.apply([4, 10, 20, 0]).unwrap();
            assert!(!g.p[0].board.contains(&id));
        }
    }
}

#[test]
fn opu_casts_fan_on_play_combo_and_death() {
    let mut g = fixture(&["GAME_005", "TLC_522"]);
    let target = g.spawn(1, "Core_CS2_200", 0).unwrap();
    let count = g.p[0].deck.len();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.e[target].hp, 5);
    let opu = g.p[0].board[0];
    g.damage(opu, 5);
    g.deaths().unwrap();
    assert_eq!((g.e[target].hp, g.p[0].deck.len()), (4, count - 3));
}

#[test]
fn generated_tokens_are_playable_and_deck_copy_stays_private() {
    let mut g = fixture(&["TLC_902", "CORE_EX1_193"]);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hand[1]].name(), "TLC_630t");
    play(&mut g, 2, 2);
    assert_eq!(g.e[g.p[0].board[0]].name(), "TLC_903t");
    let enemy = g.p[1].deck.clone();
    play(&mut g, 1, 0);
    let copy = *g.p[0].hand.last().unwrap();
    assert!(g.e[copy].starting_owner.is_none());
    assert_eq!(g.p[1].deck, enemy);
    assert!(g.e[copy].copied && !g.e[copy].known);
    let before = g.view(1);
    g.e[copy].f = &book().faces["CORE_CS2_029"];
    assert_eq!(before, g.view(1));
}
