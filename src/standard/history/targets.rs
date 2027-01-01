//! Historical minions using printed targets and ordinary hand/board transitions.
use super::wave::Ability;
use super::*;

fn copy_rattle(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t != 0 && g.living(i, id) && g.living(i, t) {
        let mut bodies = Vec::new();
        g.e[t].capture_rattles(t, &mut bodies);
        g.e[id].extra_mut().granted_rattles.extend(bodies);
    }
    Ok(())
}

pub(super) fn silence(g: &mut Duel, Play { t, .. }: Play) -> Checked {
    if t != 0 {
        let side = g.side(t);
        let shield = g.silence_minion(t);
        g.refresh_team(side);
        if shield {
            g.observe(side, |w, _| w == Window::FriendlyShieldLost);
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "TRL_507t" => passive,
        "AT_038" => Card::play(Historical(Ability::EmptyCrystal)).on(Death, LoseCrystal),
        "AT_106" => Card::script(silence).target(Target::AnyTribeIfAny("demon")),
        "TRL_524" => Card::script(silence).target(Target::EnemyTauntIfAny),
        "LOOT_132" => {
            Card::script(super::combat::strike::<6>).target(Target::AnyTribeIfAny("dragon"))
        }
        "AV_261" | "CFM_658" => passive.on(FriendlyDeath, BuffSelf(1, 0)),
        "BOT_606" => passive.on(Death, RandomHit(4)),
        "DRG_067" => Card::play(RandomHit(3)),
        "TTN_456" => Card::play(RandomHit(2)),
        "FP1_023" => passive.on(Death, Historical(Ability::DarkCultist)),
        "ETC_324" => passive.on(FriendlyShieldLost, Draw(1)),
        "TRL_507" => passive.on(HeroAttacked, Summon("TRL_507t")),
        "TSC_002" => passive.on(HeroAttacked, EnemyDamage(1, true)),
        "TSC_960" => Card::play(CopySelf),
        "WW_406" => Card::play(CopySelf).when(Condition::Outcast),
        "ETC_072" => Card::play(Historical(Ability::Volley)).when(Condition::Combo),
        "WW_363" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].combo_active || g.e[id].hand_entry_turn == g.turn {
                g.gain(i, "GAME_005")?;
            }
            Ok(())
        }),
        "CFM_693" => cards::definition("EX1_049")
            .target(Target::ComboFriendly)
            .when(Condition::Combo),
        "ICC_809" => cards::definition("EX1_191")
            .target(Target::ComboFriendly)
            .when(Condition::Combo),
        "NEW1_005" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                let j = g.side(t);
                g.return_minion(j, t, j, 0)?;
            }
            Ok(())
        })
        .target(Target::ComboMinion)
        .when(Condition::Combo),
        "TRL_059" | "WW_423" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.return_minion(i, t, i, 0)?;
                if g.p[i].hand.contains(&t) {
                    g.buff(t, 2, 2);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "BT_212" | "LOE_019" => Card::script(copy_rattle).target(Target::FriendlyRattleIfAny),
        "BT_737" => Card::script(|g, Play { t, .. }| {
            if t != 0 && g.living(g.side(t), t) && g.e[t].dormant == 0 {
                g.e[t].dormant = 2;
                g.refresh_team(g.side(t));
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "BOT_562" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && !g.e[id].has(STEALTH) {
                g.e[id].flags |= STEALTH;
                g.e[id].hide_until_start = true;
            }
            Ok(())
        }),
        "ICC_467" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].immune_turn = g.turn;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "DS1_070" | "ICC_705" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                let n = if g.rule_name(id) == "DS1_070" { 2 } else { 4 };
                g.buff(t, n, n);
                g.e[t].flags |= TAUNT;
            }
            Ok(())
        })
        .target(if name == "DS1_070" {
            Target::FriendlyTribeIfAny("beast")
        } else {
            Target::FriendlyIfAny
        }),
        "VAC_327" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 3, 3);
                g.apply_freeze(t);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "EX1_603" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 1);
                if g.e[t].hp > 0 {
                    g.buff(t, 2, 0);
                }
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "ETC_420" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.buff(t, g.source_attack(i, id), g.e[id].hp.max(0));
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "ICC_018" => Card::script(|g, Play { i, id, .. }| {
            let w = g.p[i].weapon;
            if w != 0 && g.living(i, id) {
                g.buff(id, g.weapon_attack(i), g.e[w].dur);
            }
            Ok(())
        }),
        "LOOT_367" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 2 * g.minions(1 - i).len() as i32);
            Ok(())
        }),
        "ONY_024" | "SW_317" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                let n = if g.rule_name(id) == "ONY_024" {
                    i64::from(g.p[i].armor)
                } else {
                    g.source_attack(i, id)
                };
                g.ability_damage(i, id, t, n);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "OG_254" => Card::script(|g, Play { i, id, .. }| {
            let secrets = g.p[1 - i].secrets.clone();
            for &(x, _) in &secrets {
                g.remove_secret(1 - i, x);
            }
            if !secrets.is_empty() && g.living(i, id) {
                let n = secrets.len() as i32;
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "REV_826" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.e[id].combo_active { 2 } else { 1 };
            for _ in 0..n {
                super::supply::Reward::SecretFromDeck(true).resolve(g, i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "BOT_507" => Card::script(|g, Play { i, pos, .. }| {
            let neighbors = g.neighbors(i, pos);
            for x in neighbors {
                if x != 0 && g.living(i, x) && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 {
                    g.copy_current(i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "CFM_672" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                let key = |c: Name| *book().same_name.get(c).unwrap_or(&c);
                let name = key(g.e[t].name());
                for x in g.p[i].deck.clone() {
                    if g.p[i].board.len() == 7 {
                        break;
                    }
                    if key(g.e[x].name()) == name
                        && g.e[x].f.kind == "minion"
                        && g.p[i].deck.contains(&x)
                    {
                        g.p[i].deck.retain(|&z| z != x);
                        g.recruit(i, i, x, usize::MAX)?;
                    }
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "DAL_606" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.destroy_by(id, t);
                for c in g.pick("lackey", 2, true)? {
                    g.gain(i, c)?;
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "GIL_515" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                let (a, h) = (g.attack(i, t), g.e[t].hp);
                g.destroy_by(id, t);
                if g.living(i, id) {
                    g.buff(id, a, h);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "TTN_754" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                let c = g.e[t].name();
                g.destroy_by(id, t);
                if g.living(i, id) {
                    g.e[id].extra_mut().returns.push(c);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny)
        .on(Death, SummonDiscoveries),
        "ULD_269" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                let c = g.e[t].name();
                g.destroy_by(id, t);
                g.deaths()?;
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "GVG_108" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.change_tier(t, 0)?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::{
        history_tests::verify_history_plays,
        reaction_tests::{fixture, play},
    };

    #[test]
    fn target_and_combo_paths() {
        verify_history_plays(definition, [45, 1]);
    }

    #[test]
    fn copied_rattles_are_attached_to_the_recipient() {
        for name in ["BT_212", "LOE_019"] {
            let mut g = fixture(&[name]);
            let donor = g.spawn(0, "LOOT_534", 0).unwrap();
            g.spawn(0, "CS2_182", 1).unwrap();
            assert!(!g.legal(0).iter().any(|a| a[0] == 2 && a[2] == 11));
            let copy = g.p[0].hand[0];
            play(&mut g, 1, 10);
            g.silence_minion(donor);
            g.e[copy].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].hand.len(), 1);
            assert_eq!(g.e[g.p[0].hand[0]].name(), "GAME_005");
        }
    }

    #[test]
    fn return_resets_board_buffs_and_then_adds_hand_stats() {
        for name in ["TRL_059", "WW_423"] {
            let mut g = fixture(&[name]);
            let x = g.spawn(0, "CS2_182", 0).unwrap();
            g.buff(x, 4, 4);
            play(&mut g, 1, 10);
            assert_eq!(g.p[0].hand, [x]);
            assert_eq!((g.e[x].atk, g.e[x].hp), (6, 7));
            play(&mut g, 1, 0);
            assert_eq!((g.e[x].atk, g.e[x].hp), (6, 7));
        }
        let mut g = fixture(&["GAME_005", "NEW1_005"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        assert!(g.legal(0).contains(&[2, 2, 0, 0]));
        play(&mut g, 1, 0);
        play(&mut g, 1, 20);
        assert!(g.p[1].hand.contains(&x));
        assert!(!g.p[1].board.contains(&x));
    }

    #[test]
    fn kraken_and_resurrection_use_the_victim_printing() {
        for name in ["TTN_754", "ULD_269"] {
            let mut g = fixture(&[name]);
            let victim = g.spawn(0, "AV_260", 0).unwrap();
            let source = g.p[0].hand[0];
            g.buff(victim, 2, 2);
            play(&mut g, 1, 10);
            assert!(g.p[0].grave.contains(&victim));
            if name == "TTN_754" {
                assert_eq!(g.p[0].board, [source]);
                g.e[source].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
            }
            let x = *g.p[0]
                .board
                .iter()
                .find(|&&x| g.e[x].name() == "AV_260")
                .unwrap();
            assert_ne!(x, victim);
            assert_eq!((g.e[x].atk, g.e[x].hp), (3, 2));
            assert!(g.p[0].hand.is_empty());
        }
    }

    #[test]
    fn armor_and_lifesteal_use_the_correct_source() {
        let mut g = fixture(&["ONY_024", "SW_317"]);
        let hero = g.p[0].hero;
        g.e[hero].hp = 20;
        g.p[0].armor = 2;
        let enemy = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 20);
        assert_eq!((g.p[0].armor, g.e[enemy].hp), (2, 3));
        let x = g.p[0].hand[0];
        g.buff(x, 1, 0);
        play(&mut g, 1, 20);
        assert_eq!((g.e[hero].hp, g.e[enemy].hp), (22, 1));
    }
}
