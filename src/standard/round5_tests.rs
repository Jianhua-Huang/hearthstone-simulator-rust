//! Fifth-round regressions. Public operations drive choices and atomic commits.
use super::reaction_tests::{fixture, play};
use super::*;

fn death_copy() -> Name {
    book().recipes[&("TLC_226", "BE_151")]
        .iter()
        .copied()
        .find(|&c| book().face(c).unwrap().card.trigger == Some((Window::Death, Effect::CopySelf)))
        .unwrap()
}

#[test]
fn challenge_counts_swings_per_battlecry_even_at_zero_attack() {
    let mut g = fixture(&[]);
    let a = g.spawn(0, "CORE_BT_120", 0).unwrap();
    let b = g.spawn(1, "CS2_231", 0).unwrap();
    g.set_stats(a, 0, 10);
    g.set_stats(b, 0, 100);
    for n in [30, 60] {
        g.run_card(0, a, b, 0, 0).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[a].attacks_completed, n);
        assert_eq!(g.e[b].hp, 100);
        assert!(g.reactions.is_empty());
    }
    g.set_stats(a, 1, 10);
    g.set_stats(b, 0, 2);
    g.run_card(0, a, b, 0, 0).unwrap();
    g.flush().unwrap();
    assert_eq!(g.e[a].attacks_completed, 62);
    assert!(g.p[1].grave.contains(&b));
}

#[test]
fn copies_stop_on_lethal_stat_loss_and_keep_independent_roots() {
    let mut g = fixture(&[]);
    let name = death_copy();
    let dead = g.spawn(0, name, 0).unwrap();
    g.set_stats(dead, 2, 0);
    g.deaths().unwrap();
    assert!(g.p[0].board.is_empty());
    assert_eq!(g.p[0].deaths.len(), 1);
    for _ in 0..2 {
        let x = g.spawn(0, name, 0).unwrap();
        g.set_stats(x, 1, 1);
        g.e[x]
            .extra_mut()
            .granted_rattles
            .push(Effect::AllDamage(2));
        g.e[x].hp = 0;
    }
    g.deaths().unwrap();
    assert_eq!(g.p[0].deaths.len(), 1 + 2 * 31);
    assert!(g.p[0].board.is_empty());
    assert!(g.death_copies.is_empty() && g.reactions.is_empty());
    let x = g.spawn(0, name, 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].board.len(), 1);
}

#[test]
fn spell_tier_uses_exact_attack_and_never_falls_back_to_ten() {
    for tier in [0, 2, 10, 11, 13] {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "BE_870", 0).unwrap();
        g.set_stats(x, tier, 3);
        let rng = g.rng.clone();
        g.run_card(0, x, 0, 0, 0).unwrap();
        if tier > 10 {
            assert!(g.wait.is_none() && g.p[0].hand.is_empty());
            assert_eq!(g.rng, rng);
        } else {
            let w = g.wait.as_ref().unwrap();
            assert!(w
                .options
                .iter()
                .all(|&(c, _)| book().faces[c].kind == "spell"
                    && i64::from(book().faces[c].cost) == tier));
            let visible = g.view(1);
            let option = w.options[0].0;
            g.wait.as_mut().unwrap().options.reverse();
            assert_eq!(visible, g.view(1));
            g.wait.as_mut().unwrap().options.reverse();
            g.apply([5, 0, 0, 1]).unwrap();
            assert_eq!(g.e[g.p[0].hand[0]].name(), option);
            assert_eq!(g.cost(0, g.p[0].hand[0]), 0);
        }
    }
}

#[test]
fn one_cost_reentry_battlecries_tutor_copy_and_repeat() {
    let mut g = fixture(&["GVG_009", "GIL_580", "AV_308", "CATA_528", "CORE_CS2_029"]);
    let a = g.p[0].hero;
    let b = g.p[1].hero;
    let health = (g.e[a].hp, g.e[b].hp);
    play(&mut g, 1, 0);
    assert_eq!((g.e[a].hp, g.e[b].hp), (health.0 - 3, health.1 - 3));
    let rush = g.alloc("BOT_020").unwrap();
    let keep = g.alloc("CS2_231").unwrap();
    g.p[0].deck = vec![keep, rush];
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck, [keep]);
    assert!(g.p[0].hand.contains(&rush));
    let fel = g.p[0].hand[1];
    play(&mut g, 1, 0);
    assert_eq!(g.wait.as_ref().unwrap().options, [("CATA_528", fel)]);
    g.apply([5, 0, 0, 1]).unwrap();
    let copy = *g.p[0].hand.last().unwrap();
    assert_ne!(copy, fel);
    assert!(g.e[copy].copied && g.e[copy].name() == "CATA_528");
    let mut g = fixture(&["BOT_283", "BOT_283", "BOT_283"]);
    for bonus in [1, 3, 5] {
        play(&mut g, 1, 0);
        let x = *g.p[0].board.last().unwrap();
        assert_eq!((g.e[x].atk, g.e[x].max), (bonus, bonus));
    }
}

#[test]
fn finley_excludes_current_power_and_swaps_bottom_without_draws() {
    let mut g = fixture(&["LOE_076"]);
    let original = g.p[0].power;
    play(&mut g, 1, 0);
    let w = g.wait.as_ref().unwrap();
    assert_eq!(w.options.len(), 3);
    assert!(w
        .options
        .iter()
        .all(|&(c, _)| c != g.e[original].name() && book().classes.iter().any(|r| r.power == c)));
    let picked = w.options[1].0;
    g.apply([5, 0, 0, 2]).unwrap();
    assert_eq!(g.e[g.p[0].power].name(), picked);
    let mut g = fixture(&["TSC_908", "CS2_231", "CORE_CS2_029"]);
    let hand = g.p[0].hand[1..].to_vec();
    let a = g.alloc("GVG_009").unwrap();
    let b = g.alloc("GVG_056t").unwrap();
    let c = g.alloc("AV_308").unwrap();
    g.p[0].deck = vec![a, b, c];
    let draws = g.p[0].successful_draws;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand, [c, b]);
    assert_eq!(g.p[0].deck, [a, hand[0], hand[1]]);
    assert_eq!(g.p[0].successful_draws, draws);
}

#[test]
fn wave_auras_end_with_silence() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "GIL_650", 0).unwrap();
    let y = g.spawn(0, "CS2_231", 1).unwrap();
    assert_eq!(g.board_flags(0, x) & RUSH, 0);
    assert_ne!(g.board_flags(0, y) & RUSH, 0);
    g.silence_minion(x);
    assert_eq!(g.board_flags(0, y) & RUSH, 0);
    let sif = g.spawn(0, "TTN_071", 2).unwrap();
    g.p[0].cast_schools = casting::school_bit("fire") | casting::school_bit("holy");
    assert_eq!(g.board_spell_damage(0), 3);
    let z = g.spawn(0, "TOY_807", 3).unwrap();
    assert_eq!(g.spell_base(0, y, 1), 9);
    g.silence_minion(z);
    assert_eq!(g.spell_base(0, y, 1), 4);
    g.silence_minion(sif);
    assert_eq!(g.spell_base(0, y, 1), 1);
}

#[test]
fn wave_damage_end_turn_and_spell_poison() {
    let mut g = fixture(&[]);
    let hogger = g.spawn(0, "OG_318", 0).unwrap();
    g.damage(hogger, 2);
    g.deaths().unwrap();
    let token = g.p[0].board[1];
    assert_eq!(g.e[token].name(), "OG_318t");
    assert!(g.e[token].has(TAUNT));
    let src = g.spawn(0, "SCH_539", 2).unwrap();
    let spell = g.alloc("CORE_CS2_029").unwrap();
    let enemy = g.spawn(1, "OG_318", 0).unwrap();
    g.ability_damage(0, spell, enemy, 1);
    assert!(g.e[enemy].hp <= 0);
    g.deaths().unwrap();
    assert_eq!(g.p[1].board.len(), 1);
    g.silence_minion(src);
    let t = g.p[1].board[0];
    g.ability_damage(0, spell, t, 1);
    assert_eq!(g.e[t].hp, 1);
    let mut g = fixture(&["ULD_258", "CS2_231"]);
    let a = g.p[0].hand[0];
    let b = g.p[0].hand[1];
    g.spawn(0, "ULD_258", 0).unwrap();
    g.spawn(0, "RLK_539", 1).unwrap();
    let h = g.p[0].hero;
    let enemy = g.p[1].hero;
    g.e[h].hp = 15;
    let hp = g.e[enemy].hp;
    g.apply([1, 0, 0, 0]).unwrap();
    assert_eq!((g.e[a].atk, g.e[a].max, g.e[b].atk), (6, 10, 1));
    assert_eq!((g.e[h].hp, g.e[enemy].hp), (21, hp - 6));
}

#[test]
fn wave_deathrattles_and_dormancy() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "GVG_035", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    let sleeper = g.p[0].board[0];
    assert_eq!(g.e[sleeper].dormant, INDEFINITE_DORMANCY);
    for n in [1, 2] {
        let beast = g.spawn(0, "ULD_258", 1).unwrap();
        g.e[beast].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[sleeper].dormant == 0, n == 2);
    }
    let mut g = fixture(&[]);
    let x = g.spawn(0, "SCH_621", 0).unwrap();
    for n in (1..9).rev() {
        let y = g.p[0].board[0];
        g.e[y].hp = 0;
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[0].board[0]].max, n);
    }
    assert!(g.p[0].grave.contains(&x));
    g.e[g.p[0].board[0]].hp = 0;
    g.deaths().unwrap();
    assert!(g.p[0].board.is_empty());
}

#[test]
fn wave_copy_and_trade_use_current_physical_cards() {
    let mut g = fixture(&["BOT_434", "CS2_231", "GVG_009"]);
    let floop = g.p[0].hand[0];
    play(&mut g, 2, 0);
    assert_eq!(
        (
            g.e[floop].name(),
            g.e[floop].atk,
            g.e[floop].max,
            g.cost(0, floop)
        ),
        ("CS2_231", 3, 4, 4)
    );
    play(&mut g, 2, 0);
    assert_eq!(g.e[floop].name(), "GVG_009");
    let mut g = fixture(&["CORE_SW_429"]);
    let trade = g.p[0].hand[0];
    g.spawn(0, "SW_045", 0).unwrap();
    let a = g.alloc("CS2_231").unwrap();
    let b = g.alloc("AV_308").unwrap();
    g.p[0].deck = vec![a, b];
    g.apply([6, 1, 0, 1]).unwrap();
    let w = g.wait.as_ref().unwrap();
    assert_eq!(w.options.len(), 2);
    assert!(w.options.iter().all(|&(_, x)| x != trade));
    let pick = w.options[0].1;
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.p[0].hand, [pick]);
    assert!(g.p[0].deck.contains(&trade));
}

#[test]
fn wave_battlecry_repeater_uses_the_listener_and_first_battlecry() {
    let mut g = fixture(&["BOT_283", "BOT_283", "GVG_009"]);
    let listener = g.spawn(0, "SW_115", 0).unwrap();
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    let hopper = g.p[0].board[2];
    assert_eq!(g.e[hopper].atk, 3);
    assert_eq!(g.e[listener].atk, 3);
    let h = g.p[1].hero;
    let before = g.e[h].hp;
    play(&mut g, 1, 0);
    assert_eq!(g.e[h].hp, before - 3);
    assert_eq!(g.e[listener].atk, 5);
}

#[test]
fn wave_crew_moves_only_the_original_adjacent_block() {
    let mut g = fixture(&["GDB_471t", "GDB_471t2", "GDB_471t3", "CS2_231", "GDB_471t4"]);
    let hand = g.p[0].hand.clone();
    play(&mut g, 2, 0);
    assert_eq!(g.p[0].board, [hand[1], hand[0], hand[2]]);
    assert_eq!(g.p[0].hand, hand[3..]);
    assert!(g.e[hand[0]].has(SHIELD) && g.e[hand[2]].has(RUSH));
    let mut g = fixture(&["GDB_117"]);
    g.p[0].deck.clear();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), 8);
    let id = g.p[0].board[0];
    g.e[id].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    assert_eq!(g.p[0].deck.len(), 6);
}

#[test]
fn wave_transform_replacement_and_attack_restriction() {
    let mut g = fixture(&[]);
    let v = g.spawn(0, "REV_925", 0).unwrap();
    g.transform_into(v, "AT_125").unwrap();
    assert_eq!(g.e[v].name(), "REV_925");
    assert_eq!(g.p[0].board.len(), 2);
    let x = g.p[0].board[1];
    let y = g.spawn(1, "CS2_231", 0).unwrap();
    assert!(g.legal(0).contains(&[4, 11, 20, 0]));
    assert!(!g.legal(0).contains(&[4, 11, 2, 0]));
    g.silence_minion(x);
    g.e[x].entered = g.turn - 1;
    assert!(g.legal(0).contains(&[4, 11, 2, 0]));
    g.silence_minion(v);
    g.transform_into(v, "DMF_529").unwrap();
    assert_eq!(g.e[v].name(), "DMF_529");
    let r = g.spawn(0, "AV_345", 2).unwrap();
    g.buff(r, 1, 1);
    assert_eq!((g.e[r].atk, g.e[r].max), (4, 4));
    let h = g.p[1].hero;
    let hp = g.e[h].hp;
    g.combat(0, r, y).unwrap();
    assert_eq!(g.e[h].hp, hp - 2);
}

#[test]
fn wave_killing_damage_and_weapons() {
    for amount in [5, 6] {
        let mut g = fixture(&[]);
        let x = g.spawn(1, "AV_143", 0).unwrap();
        g.damage(x, amount);
        g.deaths().unwrap();
        assert_eq!(g.p[1].board.len(), usize::from(amount == 6));
    }
    let mut g = fixture(&[]);
    let x = g.spawn(0, "REV_316", 0).unwrap();
    let target = g.spawn(1, "CS2_231", 0).unwrap();
    g.combat(0, x, target).unwrap();
    let w = g.p[0].weapon;
    assert_eq!((g.e[w].name(), g.e[w].dur), ("REV_316t", 9));
    assert!(g.p[0].board.is_empty());
    g.combat(0, g.p[0].hero, g.p[1].hero).unwrap();
    assert_eq!(g.p[0].weapon, 0);
    let y = g.p[0].board[0];
    assert_eq!((g.e[y].name(), g.e[y].hp), ("REV_316", 8));
}

#[test]
fn wave_attack_boost_and_discard_apply_per_physical_card() {
    let mut g = fixture(&["TRL_252"]);
    let x = g.p[0].hand[0];
    g.buff(x, 1, 2);
    g.discard_hand_card(0, x);
    g.flush().unwrap();
    assert_eq!(g.p[0].hand.len(), 2);
    for &y in &g.p[0].hand {
        assert_eq!((g.e[y].name(), g.e[y].atk, g.e[y].max), ("TRL_252", 4, 7));
    }
    let s = g.spawn(0, "CFM_341", 0).unwrap();
    g.buff(s, 2, 0);
    let enemy = g.spawn(1, "AV_345", 0).unwrap();
    g.e[s].hp = 0;
    g.deaths().unwrap();
    assert!(g.p[1].grave.contains(&enemy));
}

#[test]
fn wave_drains_and_cast_on_draw_are_not_silent() {
    let mut g = fixture(&[]);
    let h = g.p[0].hero;
    let enemy = g.p[1].hero;
    g.e[h].hp = 20;
    let x = g.spawn(0, "DMF_230", 0).unwrap();
    let hp = g.e[enemy].hp;
    g.lifesteal(0, x, 2);
    assert_eq!((g.e[h].hp, g.e[enemy].hp), (20, hp - 2));
    let mine = g.alloc("GVG_056t").unwrap();
    let next = g.alloc("CS2_231").unwrap();
    g.p[0].deck = vec![mine, next];
    g.draw(0);
    g.flush().unwrap();
    assert_eq!(g.e[h].hp, 10);
    assert_eq!(g.p[0].hand, [next]);
}

#[test]
fn wave_draws_armor_deathrattles_and_deck_changes() {
    let mut g = fixture(&[]);
    let x = g.spawn(0, "WC_026", 0).unwrap();
    g.damage(x, 1);
    g.deaths().unwrap();
    g.damage(x, 1);
    g.deaths().unwrap();
    assert_eq!(g.p[0].armor, 8);
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].weapon].name(), "WC_026t");
    let x = g.spawn(0, "ULD_177", 0).unwrap();
    let before = g.p[0].deck.len();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].deck.len(), before - 8);
    let mut g = fixture(&["CORE_EX1_012"]);
    g.spawn(0, "VAC_503", 0).unwrap();
    let before = g.p[0].deck.len();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 1);
    assert_eq!(g.p[0].deck.len(), before - 2);
}

#[test]
fn wave_cheap_spell_and_disabled_listener() {
    let mut g = fixture(&["CATA_528", "BAR_321", "CORE_CS2_029"]);
    let nature = g.p[0].hand[1];
    let source = g.spawn(0, "WC_006", 0).unwrap();
    assert_eq!(g.cost(0, nature), 0);
    g.silence_minion(source);
    assert_eq!(g.cost(0, nature), 1);
    let mut g = fixture(&["CS2_231", "CS2_231"]);
    g.spawn(0, "BOT_103", 0).unwrap();
    let count = g.p[0].deck.len();
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), count);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].deck.len(), count - 1);
}

#[test]
fn wave_dragon_and_summon_listeners_preserve_the_recipient() {
    let mut g = fixture(&["TIME_052"]);
    let dragon = g.p[0].hand[0];
    let old = g.e[dragon].atk;
    let x = g.spawn(0, "DRG_235", 0).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.e[dragon].atk, old + 3);
    assert_eq!(
        g.e[dragon].extra().granted_rattles,
        [Effect::Historical(history::wave::Ability::DragonLegacy)]
    );
    let mut g = fixture(&[]);
    g.spawn(0, "VAC_450", 0).unwrap();
    let x = g.spawn(0, "CS2_231", 1).unwrap();
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].board.len(), 2);
    assert_eq!(g.e[g.p[0].board[1]].f.cost, 1);
}

#[test]
fn death_copy_budget_includes_doubled_summons_and_resets() {
    let mut g = fixture(&[]);
    let name = death_copy();
    let x = g.spawn(0, name, 0).unwrap();
    let provider = g.spawn(0, "DAL_575", 1).unwrap();
    g.set_stats(provider, 1, 999);
    g.set_stats(x, 1, 1);
    g.e[x]
        .extra_mut()
        .granted_rattles
        .push(Effect::AllDamage(2));
    g.e[x].hp = 0;
    g.deaths().unwrap();
    assert_eq!(g.p[0].deaths.len(), 31);
    assert_eq!(g.p[0].board, [provider]);
    assert!(g.death_copies.is_empty());
}
