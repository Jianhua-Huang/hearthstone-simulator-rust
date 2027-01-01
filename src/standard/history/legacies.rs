//! Benefits granted by legendary minions, including grants surviving the source.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    let aura = |aura| Card {
        aura,
        ..Card::default()
    };
    Some(match name {
        "GDB_455" => Card::script(|g, Play { i, .. }| {
            // Independent grants can overlap on the next play without spending
            // the charge reserved for the following Draenei.
            for n in &mut g.p[i].extra_mut().draenei_copies {
                *n += 1;
            }
            Ok(())
        }),
        "TTN_752" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().eight_eights = 3;
            Ok(())
        }),
        "SW_447" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().cast_next_draw = 3;
            Ok(())
        }),
        "GDB_144" => aura(Aura::HeroShieldAfterDamage),
        "BOT_236" => aura(Aura::DoubleHealing),
        "DED_006" => aura(Aura::PirateCharge),
        "SCH_538" => aura(Aura::ProtectOtherAttackers),
        "ULD_173" => aura(Aura::OverloadedAttack),
        "BAR_048" => aura(Aura::NatureSpellDamage),
        "GDB_304" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                let e = &mut g.e[x];
                if e.f.kind == "minion" && e.tribe("elemental") {
                    e.extra_mut().fire_spell_damage += 1;
                }
            }
            Ok(())
        }),
        "RLK_820" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                if e.f.kind == "spell" && e.f.school == "arcane" {
                    e.spell_bonus += 1;
                }
            }
            Ok(())
        }),
        "TTN_811" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().odyn += 1;
            Ok(())
        }),
        "AV_145" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].armor_gained >= 15 && g.living(i, id) {
                g.buff(id, 3, 3);
                g.e[id].flags |= CHARGE;
            }
            Ok(())
        }),
        "REV_921" | "DRG_319" => Card::script(|g, Play { i, id, .. }| {
            if g.rule_name(id) == "REV_921" {
                g.p[i].extra_mut().totem_attack += 2;
            } else {
                g.p[i].extra_mut().treant_bonus += 1;
            }
            g.refresh_team(i);
            Ok(())
        }),
        "WW_026" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].elemental_streak + 1;
            g.perform(i, id, Effect::EnemyDamage(n, true), usize::MAX)
        }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    #[test]
    fn legacies_summon_return_and_play() {
        crate::standard::history_tests::verify_history_plays(definition, [16, 0]);
    }

    #[test]
    fn legacies_askara_copies_next_two_plays_not_summons_or_other_tribes() {
        let mut g = fixture(&["GDB_455", "CS2_121", "GDB_720", "GDB_720", "GDB_720"]);
        play(&mut g, 1, 0);
        let x = g.spawn(0, "GDB_720", 1).unwrap();
        assert_eq!(g.p[0].extra().draenei_copies, [1, 1]);
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 4);
        assert_eq!(g.p[0].extra().next_draenei, 1);
        play(&mut g, 1, 0);
        let a = g.p[0].board[4];
        let b = g.p[0].board[5];
        assert_ne!(a, b);
        assert_eq!((g.e[a].atk, g.e[b].atk), (4, 4));
        assert_eq!(g.p[0].extra().draenei_copies, [0, 0]);
        assert_eq!(g.p[0].extra().next_draenei, 1);
    }

    #[test]
    fn legacies_draw_only_spells_count_and_cast_exactly_three() {
        let mut g = fixture(&["SW_447"]);
        play(&mut g, 1, 0);
        let deck =
            ["CS2_121", "DS1_185", "DS1_185", "DS1_185", "DS1_185"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = deck.to_vec();
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(g.p[0].extra().cast_next_draw, 3);
        g.draw(0);
        g.flush().unwrap();
        assert_eq!(g.p[0].spells_finished, 3);
        assert_eq!(g.p[0].hand, [deck[0], deck[4]]);
    }

    #[test]
    fn legacies_damage_by_school_and_silence() {
        let mut g = fixture(&["GDB_304", "RLK_820", "DS1_185"]);
        let elemental = g.alloc("DAL_554t").unwrap();
        let arcane = g.alloc("DS1_185").unwrap();
        g.p[0].deck = vec![elemental, arcane];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let nature = g.alloc("CS2_009").unwrap();
        let fire = g.alloc("CORE_CS2_029").unwrap();
        let brukan = g.spawn(0, "BAR_048", 0).unwrap();
        assert_eq!(g.board_spell_damage(0), 0);
        assert_eq!(g.spell_base(0, nature, 1), 4);
        assert_eq!(g.spell_base(0, fire, 1), 1);
        g.pull_from_deck(0, |_| true, 0).unwrap();
        assert_eq!(g.spell_base(0, fire, 1), 2);
        for x in [arcane, g.p[0].hand[0]] {
            assert_eq!(g.spell_base(0, x, 1), 2);
        }
        g.silence_minion(brukan);
        g.silence_minion(elemental);
        assert_eq!(
            (g.spell_base(0, nature, 1), g.spell_base(0, fire, 1)),
            (1, 1)
        );
    }

    #[test]
    fn legacies_armor_tracks_gain_instead_of_balance() {
        let mut g = fixture(&["TTN_811", "AV_145"]);
        g.gain_armor(0, 12);
        play(&mut g, 1, 0);
        let h = g.p[0].hero;
        g.deal(h, 12);
        g.gain_armor(0, 3);
        assert_eq!(g.attack(0, h), 3);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        assert_eq!(g.e[x].atk, 9);
        assert!(g.e[x].has(CHARGE));
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.attack(0, h), 0);
    }

    #[test]
    fn legacies_hero_protection_is_per_hero_and_expires() {
        let mut g = fixture(&[]);
        g.spawn(0, "GDB_144", 0).unwrap();
        let a = g.p[0].hero;
        let b = g.p[1].hero;
        assert_eq!(
            (g.deal(a, 1), g.deal(a, 2), g.deal(b, 2), g.deal(b, 1)),
            (1, 0, 2, 0)
        );
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.deal(a, 2), 2);
    }

    #[test]
    fn legacies_persistent_tribes_apply_before_and_after_source_dies() {
        let mut g = fixture(&["REV_921", "DRG_319"]);
        let a = g.spawn(0, "CS2_050", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.attack(0, a), 3);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        for x in g.p[0].board[1..].to_vec() {
            g.e[x].hp = 0;
        }
        g.deaths().unwrap();
        let y = g.spawn(0, "DRG_311t", 1).unwrap();
        assert_eq!((g.attack(0, y), g.e[y].max), (3, 3));
        assert_eq!(g.attack(0, a), 3);
    }
}
