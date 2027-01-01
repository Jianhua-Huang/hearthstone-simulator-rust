use super::*;
#[test]
fn state_layout() {
    println!(
        "Piece {} Side {} Duel {} Reaction {}",
        std::mem::size_of::<Piece>(),
        std::mem::size_of::<Side>(),
        std::mem::size_of::<Duel>(),
        std::mem::size_of::<Reaction>()
    );
}
#[test]
fn optional_state_is_shared_until_mutation() {
    let mut g = game();
    let x = g.gain(0, "CS2_065").unwrap();
    assert!(g.e[x].extras.is_none());
    assert!(g.e[x].extra().returns.is_empty());
    assert!(g.e[x].extras.is_none());
    g.e[x].extra_mut().returns.push("CS2_065");
    g.e[x]
        .extra_mut()
        .granted_rattles
        .push(Effect::Pass(Passing::Spirit, 1));
    g.e[x].extra_mut().stat_bonus = Some((2, 3));
    g.p[0].extra_mut().void_cards.push(x);
    let mut fork = g.clone();
    assert!(std::sync::Arc::ptr_eq(
        fork.e[x].extras.as_ref().unwrap(),
        g.e[x].extras.as_ref().unwrap()
    ));
    fork.e[x].extra_mut().returns.clear();
    fork.e[x].extra_mut().granted_rattles.clear();
    fork.e[x].extra_mut().stat_bonus = None;
    fork.p[0].extra_mut().void_cards.clear();
    assert_eq!(g.e[x].extra().returns, ["CS2_065"]);
    assert_eq!(
        g.e[x].extra().granted_rattles,
        [Effect::Pass(Passing::Spirit, 1)]
    );
    assert_eq!(g.e[x].extra().stat_bonus, Some((2, 3)));
    assert_eq!(g.p[0].extra().void_cards, [x]);
}

#[test]
fn apply_with_rejects_missing_or_invalid_indices_without_committing() {
    let mut g = Duel::new(4, 1010, 1).unwrap();
    let mut expected = g.clone();
    let before = g.audit();
    assert_eq!(g.apply_with(|_| None), Err(3));
    assert_eq!(g.apply_with(|moves| Some(moves.len())), Err(3));
    assert_eq!(g.audit(), before);
    for action in [[5, 0, 0, 4], [5, 0, 0, 0], [1, 0, 0, 0]] {
        g.apply_with(|moves| moves.iter().position(|&a| a == action))
            .unwrap();
        expected.apply(action).unwrap();
        assert_eq!(g.audit(), expected.audit());
        assert_eq!(
            g.training_view(g.actor()),
            expected.training_view(expected.actor())
        );
    }
}
#[test]
fn training_observation_hides_private_modifications() {
    let mut g = game();
    let id = g.gain(0, "CS2_065").unwrap();
    g.e[id].known = true;
    let old = g.training_view(1);
    let visible = g.training_view(0);
    g.grant_gift(id, 6).unwrap();
    g.e[id].extra_mut().carved = Some("CORE_CS2_029");
    assert_eq!(old, g.training_view(1));
    assert_ne!(visible, g.training_view(0));
    let choices = vec![("CS2_065", 0), ("CORE_EX1_012", 0)];
    let mut other = g.clone();
    g.offer_for(
        0,
        Choice::Gift([2, 3, 0], gifts::Delivery::Create(0)),
        id,
        choices.clone(),
    );
    other.offer_for(
        0,
        Choice::Gift([3, 2, 0], gifts::Delivery::Create(0)),
        id,
        choices,
    );
    assert_eq!(g.training_view(1), other.training_view(1));
    assert_ne!(g.training_view(0), other.training_view(0));
}
pub(super) fn original_recipes(b: &Book) -> std::collections::HashSet<Name> {
    let mut original = std::collections::HashSet::new();
    let mut sources = std::collections::HashSet::new();
    for seat in 1..=2 {
        for &c in &b.pools[format!("assemble{seat}").as_str()] {
            for &d in &b.pools[format!("a{seat}.{c}").as_str()] {
                sources.extend([c, d]);
                original.extend(b.recipes[&(c, d)].iter().copied());
            }
        }
    }
    assert_eq!(sources.len(), 90);
    assert!(sources.iter().all(|&id| b.faces[id].card.playable()));
    original
}
// The original preset, Mismatch and Mage menus are a separate regression gate.
// Other-class assembly adds new donors but must not regress any previous result.
pub(super) fn preset_recipes(b: &Book) -> std::collections::HashSet<Name> {
    let mut seen = std::collections::HashSet::new();
    for seat in 1..=2 {
        for (menu, secondary) in [("assemble", "a"), ("mage", "thaw"), ("mismatch", "heavy")] {
            for &a in &b.pools[format!("{menu}{seat}").as_str()] {
                for &d in &b.pools[format!("{secondary}{seat}.{a}").as_str()] {
                    seen.extend(b.recipes[&(a, d)].iter().copied());
                }
            }
        }
    }
    assert_eq!(seen.len(), 8447);
    seen
}
// The five-cost pool is complete. Keep the rejection path independent of its contents.
pub(super) fn unsupported_minion() -> Name {
    "test:unavailable_five"
}
pub(super) fn game() -> Duel {
    let mut g = Duel::new(4, 1010, 1).unwrap();
    for _ in 0..2 {
        g.apply([5, 0, 0, 0]).unwrap()
    }
    g
}

#[test]
fn private_knowledge() {
    let mut g = game();
    for seat in [0, 1] {
        g.active = seat;
        let original = (g.view(seat), g.legal(seat));
        let private = g.audit();
        g.p[1 - seat].hand.swap(0, 1);
        g.p[1 - seat].deck.reverse();
        g.p[seat].deck.reverse();
        g.rng.below(5);
        assert_ne!(private, g.audit());
        assert_eq!(original, (g.view(seat), g.legal(seat)));
    }
}

#[test]
fn unsupported_offer_restores_state() {
    let mut g = game();
    let source = g.p[0].hero;
    g.names(
        Choice::Gain(1, false),
        source,
        vec![unsupported_minion(), "CORE_EX1_012"],
    );
    let before = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.events.clone(),
        g.rng.clone(),
    );
    assert_eq!(g.apply([5, 0, 0, 1]), Err(5));
    assert_eq!(
        before,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.events.clone(),
            g.rng.clone()
        )
    );
    let mut fork = g.clone();
    fork.apply([5, 0, 0, 2]).unwrap();
    assert!(fork.wait.is_none() && g.wait.is_some());
    assert_eq!(g.view(1)[6], 0);
}

#[test]
fn full_board_still_records_herald() {
    let mut g = game();
    g.active = 1;
    for _ in 0..7 {
        g.spawn(1, "CATA_561t", usize::MAX).unwrap();
    }
    let before = g.e.len();
    g.herald(1, g.p[1].hero).unwrap();
    assert_eq!(g.p[1].herald, 1);
    assert_eq!(before, g.e.len());
}

#[test]
fn old_god_recharges_without_restoring_spent_choices() {
    let mut g = game();
    let id = g.spawn(0, "BE_013", 0).unwrap();
    g.use_skill(0, id, SKILLS[3], 0, true).unwrap();
    assert!(!g.e[id].free);
    g.end().unwrap();
    g.end().unwrap();
    assert!(g.e[id].free);
    assert!(!g.legal(0).contains(&[8, 10, 0, code(SKILLS[3])]));
    assert!(g.legal(0).contains(&[8, 10, 0, code(SKILLS[1])]));
}

fn assembled(a: Name, b: Name, option: usize) -> (Duel, Id) {
    let mut g = game();
    g.p[0].hand.clear();
    g.p[0].mana = 10;
    let name = book().recipes[&(a, b)][option];
    let id = g.gain(0, name).unwrap();
    assert!(g.legal(0).contains(&[2, 1, 0, 0]));
    (g, id)
}

#[test]
fn catalogue_keeps_every_python_face() {
    let _ = game();
    assert_eq!(book().treant_family.len(), 29);
    assert_eq!(book().trials.faces.len(), 108);
    assert_eq!(book().elise.faces.len(), 114);
    let b = book();
    // The historical pool grows in batches. Require every source ID exactly once
    // instead of editing a sum of old batch sizes.
    let printed: Vec<_> = include_str!("../../catalog/cards.tsv")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once('\t').unwrap().0)
        .collect();
    assert!(printed.len() >= 5025);
    for &c in &printed {
        assert_eq!(b.faces[c].name, c);
    }
    assert_eq!(
        (
            b.faces.len(),
            b.fragments.len(),
            b.pools.len(),
            b.recipes.len(),
            b.assembled.len()
        ),
        (printed.len(), 258, 4803, 27371, 52986)
    );
    let mut ordered: Vec<_> = b.assembled.keys().copied().collect();
    ordered.sort_unstable();
    // FNV-1a over the original Python card rows sorted by identity, omitting
    // the "card" column and projecting keywords to the R3 numeric bitmask.
    let mut stamp = 14695981039346656037u64;
    let mut supported = 0;
    let original = original_recipes(b);
    assert_eq!(original.len(), 4984);
    let mut old_stamp = stamp;
    let preset = preset_recipes(b);
    let mut preset_stamp = stamp;
    for name in ordered {
        let f = b.face(name).unwrap();
        let row = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            name,
            f.kind,
            f.cost,
            f.atk,
            f.hp,
            f.dur,
            f.flags,
            f.school,
            f.legend as u8,
            f.spell,
            f.tribes,
            f.cry as u8,
            f.cleave as u8
        );
        for byte in row.bytes() {
            stamp = (stamp ^ byte as u64).wrapping_mul(1099511628211);
            if preset.contains(name) {
                preset_stamp = (preset_stamp ^ byte as u64).wrapping_mul(1099511628211);
            }
            if original.contains(name) {
                old_stamp = (old_stamp ^ byte as u64).wrapping_mul(1099511628211);
            }
        }
        if preset.contains(name) {
            assert!(f.card.playable(), "{name}");
        }
        supported += usize::from(f.card.playable());
    }
    assert_eq!(old_stamp, 0x11acf895c22f77cb);
    assert_eq!(preset_stamp, 0x947e85c10757e2c3);
    assert_eq!(stamp, 0xf187f7f1fbf81808);
    assert_eq!(supported, b.assembled.len());
    println!(
        "{supported} of {} recipes have a supported program",
        b.assembled.len()
    );
    assert!(b.decks.iter().flatten().all(|c| b.faces[c].card.playable()));
}

#[test]
fn both_orientations_and_hand_actions() {
    let (mut g, id) = assembled("TLC_225", "JAIL_457", 0);
    assert_eq!((g.e[id].atk, g.e[id].hp), (1, 2));
    assert!(g.legal(0).contains(&[6, 1, 0, 0]));
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.e[g.p[0].board[1]].name(), "TLC_249");

    let (mut g, id) = assembled("TLC_225", "JAIL_457", 1);
    assert!(!g.legal(0).contains(&[6, 1, 0, 0]));
    let other = g.spawn(0, "CATA_561t", 0).unwrap();
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.e[other].atk, 1);
    g.e[id].hp = 0;
    g.deaths().unwrap();
    assert_eq!((g.e[other].atk, g.e[other].hp), (2, 2));

    let (mut g, id) = assembled("CORE_SW_072", "CATA_999", 1);
    assert!(g.legal(0).contains(&[6, 1, 0, 1]));
    g.apply([6, 1, 0, 1]).unwrap();
    assert!(g.p[0].deck.contains(&id));
    assert_eq!(g.e[g.p[1].hero].hp, 30);
}

#[test]
fn play_death_silence_and_summon_are_distinct() {
    let (mut g, id) = assembled("BE_151", "CATA_999", 1);
    let enemy = g.p[1].hero;
    let mut pulled = g.clone();
    pulled.p[0].hand.clear();
    pulled.summon(0, id, 0).unwrap();
    assert_eq!(pulled.e[enemy].hp, 30);
    pulled.e[id].hp = 0;
    pulled.deaths().unwrap();
    assert_eq!(pulled.e[enemy].hp, 26);
    g.apply([2, 1, 0, 0]).unwrap();
    assert_eq!(g.e[enemy].hp, 26);
    let mut silenced = g.clone();
    silenced.e[id].silent = true;
    for d in [&mut g, &mut silenced] {
        d.e[id].hp = 0;
        d.deaths().unwrap();
        d.deaths().unwrap();
    }
    assert_eq!(g.e[enemy].hp, 22);
    assert_eq!(silenced.e[enemy].hp, 26);
}

#[test]
fn start_and_either_end_respect_controller() {
    let (mut g, _) = assembled("JAIL_883", "CATA_999", 1);
    g.apply([2, 1, 0, 0]).unwrap();
    for expected in [26, 22] {
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, expected);
        assert_eq!(g.e[g.p[0].hero].hp, 30);
    }
    let (mut g, _) = assembled("CORE_NEW1_021", "TLC_225", 1);
    g.apply([2, 1, 0, 0]).unwrap();
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.p[0].board.len(), 1);
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!(g.e[g.p[0].board[1]].name(), "TLC_249");
}

#[test]
fn death_prefix_then_suffix_with_position() {
    let (mut g, id) = assembled("JAIL_912", "CATA_476", 1);
    let hero = g.p[0].hero;
    g.e[hero].hp = 20;
    let other = g.spawn(0, "CATA_561t", 0).unwrap();
    g.apply([2, 1, 0, 0]).unwrap();
    assert!(g.e[id].has(TAUNT));
    assert_eq!(g.e[hero].hp, 20);
    g.e[id].hp = 0;
    g.events.clear();
    g.deaths().unwrap();
    assert_eq!(g.e[hero].hp, 26);
    assert_eq!(g.p[0].board[0], other);
    assert_eq!(g.e[g.p[0].board[1]].name(), "CATA_476t");
    assert_eq!(g.events, vec![[7, 1, 0], [15, 1, 6], [2, 1, 0]]);
}

#[test]
fn discovery_pauses_then_executes_the_selected_suffix_once() {
    let (mut g, _) = assembled("FIR_927", "CATA_999", 1);
    g.apply([2, 1, 0, 0]).unwrap();
    let enemy = g.p[1].hero;
    assert_eq!(g.e[enemy].hp, 30);
    assert_eq!(g.view(1)[6], 0);
    let pending = g.wait.as_mut().unwrap();
    assert_eq!(pending.options.len(), 3);
    assert_eq!(pending.after, Some(Effect::DamageHero(4)));
    // Fix just the discovery result to isolate continuation and rollback.
    pending.options[0] = (unsupported_minion(), 0);
    pending.options[1] = ("CATA_308", 0);
    let snapshot = (
        g.view(0),
        g.view(1),
        g.audit(),
        g.events.clone(),
        g.rng.clone(),
    );
    assert_eq!(g.apply([5, 0, 0, 1]), Err(5));
    assert_eq!(
        snapshot,
        (
            g.view(0),
            g.view(1),
            g.audit(),
            g.events.clone(),
            g.rng.clone()
        )
    );
    g.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.e[enemy].hp, 26);
    assert_eq!(g.p[0].board.len(), 1);
    assert!(g.wait.is_none());
    assert_eq!(g.events.iter().filter(|v| v[0] == 9).count(), 1);
}

#[test]
fn missing_discovery_result_does_not_prune_the_offer() {
    let mut g = game();
    let pool = &book().pools["whelp1"];
    let missing = pool
        .iter()
        .copied()
        .find(|&id| !book().faces[id].card.playable());
    let pair = vec![missing.unwrap_or_else(unsupported_minion), "CATA_308"];
    assert!(pool.contains(&pair[1]));
    assert_eq!(pair.len(), 2);
    assert!(!book().face(pair[0]).unwrap().card.playable());
    assert!(book().face(pair[1]).unwrap().card.playable());
    g.names(Choice::Gain(2, false), g.p[0].hero, pair.clone());
    let snapshot = (
        g.audit(),
        g.view(0),
        g.view(1),
        g.events.clone(),
        g.rng.clone(),
    );
    assert_eq!(g.apply([5, 0, 0, 1]), Err(5));
    assert_eq!(
        snapshot,
        (
            g.audit(),
            g.view(0),
            g.view(1),
            g.events.clone(),
            g.rng.clone()
        )
    );
    g.apply([5, 0, 0, 2]).unwrap();
    let id = *g.p[0].hand.last().unwrap();
    assert_eq!(g.e[id].name(), pair[1]);
    assert_eq!(g.e[id].discount, 2);
}

#[test]
fn assembled_damage_uses_actual_damage_for_lifesteal() {
    for (a, b, option, n) in [
        ("CATA_304", "CATA_999", 1, 4),
        ("TLC_249", "CATA_304", 0, 2),
    ] {
        let (mut g, id) = assembled(a, b, option);
        let [hero, enemy] = [g.p[0].hero, g.p[1].hero];
        g.e[hero].hp = 20;
        assert!(g.e[id].has(DRAIN));
        let mut shield = g.clone();
        shield.e[enemy].flags |= SHIELD;
        let mut armor = g.clone();
        armor.p[1].armor = n;
        let n = i64::from(n);
        for d in [&mut g, &mut shield, &mut armor] {
            d.apply([2, 1, 0, 0]).unwrap();
        }
        assert_eq!((g.e[hero].hp, g.e[enemy].hp), (20 + n, 30 - n));
        assert_eq!(
            (armor.e[hero].hp, armor.e[enemy].hp, armor.p[1].armor),
            (20 + n, 30, 0)
        );
        let passed = if n == 2 { 1 } else { 0 };
        assert_eq!(
            (shield.e[hero].hp, shield.e[enemy].hp),
            (20 + passed, 30 - passed)
        );
        assert!(!shield.e[enemy].has(SHIELD));
    }
}

#[test]
fn combat_shield_prevents_on_damage_effects() {
    let mut g = game();
    let a = g.spawn(0, "CATA_561t", 0).unwrap();
    let t = g.spawn(1, "CATA_561t", 0).unwrap();
    let h = g.p[0].hero;
    g.e[h].hp = 20;
    g.e[a].flags |= DRAIN | POISON;
    g.e[t].flags |= SHIELD;
    g.fight(0, a, t).unwrap();
    assert_eq!(g.e[h].hp, 20);
    assert_eq!(g.p[1].board, vec![t]);
    assert!(!g.e[t].has(SHIELD));
}

pub(super) fn inflate(data: &[u8]) -> String {
    use std::io::Read;
    let mut result = String::new();
    flate2::read::GzDecoder::new(data)
        .read_to_string(&mut result)
        .unwrap();
    result
}
