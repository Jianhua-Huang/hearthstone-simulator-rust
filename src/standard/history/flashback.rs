//! Historical cards reached by Flashback, Wave of Nostalgia and their tokens.
use super::wave::Ability;
use super::*;

pub(super) const MINIS: [&str; 18] = [
    "MIS_025t",
    "TOY_307t",
    "TOY_312t",
    "TOY_340t1",
    "TOY_341t",
    "TOY_351t",
    "TOY_375t",
    "TOY_380t",
    "TOY_501t",
    "TOY_513t",
    "TOY_521t1",
    "TOY_601t",
    "TOY_652t",
    "TOY_801t",
    "TOY_811t",
    "TOY_813t",
    "TOY_828t",
    "TOY_915t",
];

impl Duel {
    pub(in crate::standard) fn fan_count(&self, id: Id, kind: Name) -> i64 {
        self.p
            .iter()
            .flat_map(|p| &p.board)
            .filter(|&&x| {
                let e = &self.e[x];
                e.name() == kind
                    && !e.silent
                    && e.dormant == 0
                    && e.hp > 0
                    && e.extra().fan_target == Some((id, self.e[id].residence))
            })
            .count() as i64
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "DRG_208" => Card::script(|g, Play { i, id, .. }| {
            g.p[i].hand_cap = 12;
            g.perform(i, id, Draw(4), usize::MAX)
        }),
        "ETC_087" => Card::script(|g, Play { i, .. }| {
            g.p[i].hand_cap = 11;
            g.p[i].mana_cap = 11;
            Ok(())
        }),
        "SCH_709" => Card::default().on(Window::Death, Gain("SCH_709t")),
        "SCH_709t" => Card::default(),
        "AV_126" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(1 - i).len() >= 2 {
                g.perform(i, id, EnemyDamage(1, false), usize::MAX)?;
            }
            Ok(())
        }),
        "GDB_720" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_draenei += 1;
            Ok(())
        }),
        "BT_722" | "BT_723" | "BT_724" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, 1);
                if g.e[t].hp > 0 {
                    match g.rule_name(id) {
                        "BT_722" => g.e[t].flags |= SHIELD,
                        "BT_724" => g.e[t].spell_bonus += 1,
                        _ => g.e[t].flags |= RUSH,
                    }
                }
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "TID_078" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextRattleDies);
            Ok(())
        }),
        "ETC_107" | "ETC_108" | "ETC_109" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.has_fan = true;
                g.e[id].extra_mut().fan_target = Some((t, g.e[t].residence));
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "OG_006" => Card::script(|g, Play { i, .. }| g.install(i, "OG_006b")),
        "OG_006a" => Card::default(),
        "OG_006b" => Card {
            needs_area: true,
            ..Card::play(Summon("OG_006a"))
        },
        "YOG_524" => Card::script(|g, Play { i, .. }| {
            let cards: Vec<_> = book()
                .roots
                .iter()
                .copied()
                .filter(|c| book().overload_ids.contains(c))
                .collect();
            let c = cards[g.rng.below(cards.len())];
            g.gain(i, c)?;
            Ok(())
        }),
        "GDB_234" => Card::script(|g, Play { i, .. }| g.cast_stored(i, "GDB_234t")),
        "GDB_234t" => Card::script(|g, Play { i, .. }| {
            // Pick once per cast. Replaying a spore's summons does not add
            // them to the next spore a second time.
            let c = g.pick("cycle5", 1, true)?[0];
            let n = g.p[i].extra().spore_minions.len();
            g.spawn_by_card(i, i, c, usize::MAX)?;
            for j in 0..n {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                let prior = g.p[i].extra().spore_minions[j];
                g.spawn_by_card(i, i, prior, usize::MAX)?;
            }
            g.p[i].extra_mut().spore_minions.push(c);
            Ok(())
        }),
        "EX1_062" => Card {
            attack_bonus: cards::AttackBonus::OtherMurlocs,
            ..Card::default()
        },
        "AT_070" | "ETC_399" | "DRG_104t2" => Card::default(),
        "AT_129" => Card::default().on(Window::TargetedByOwnSpell, Grant(SHIELD)),
        "BAR_902" => Card::default().on(Window::Declared, Historical(Ability::HolyDiscount)),
        "DAL_573" => Card {
            aura: Aura::DoubleSecret,
            ..Card::default()
        },
        "DRG_104" => Card::default().on(Window::SpellFinish, Historical(Ability::Chenvaala)),
        "SW_080" => Card::default().on(Window::EitherStartAndEnd, Draw(1)),
        "TOY_531" => Card::default().on(Window::SpellStart, FillSpellTier),
        "TRL_085" => Card {
            aura: Aura::AdjacentSpells,
            ..Card::default()
        },
        "GDB_127" => Card {
            spellburst: Historical(Ability::DarkStar),
            keep_spellburst_on: Some("shadow"),
            ..Card::default()
        },
        "GDB_442" => Card {
            spellburst: SummonTier(3, 1),
            keep_spellburst_on: Some("holy"),
            ..Card::default()
        },
        "VAC_321" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, i, std::iter::repeat_n(("VAC_321t", Option::None), 5))
        })
        .on(Window::End, Historical(Ability::UpgradeEruptions)),
        "VAC_321t" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 1 + g.p[i].extra().eruption_upgrades);
            g.perform(i, id, EnemyDamage(n, true), usize::MAX)
        }),
        "BT_126" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].hp > 0 {
                    let c = g.e[x].name();
                    g.e[id].extra_mut().returns.push(c);
                    g.destroy_by(id, x);
                }
            }
            g.deaths()
        })
        .on(Window::Death, Historical(Ability::Gorefiend)),
        "LOOT_165" => Card::default().on(Window::FriendlyDeath, RememberFallen),
        "TOY_906" => Card::default().on(Window::Damaged, Historical(Ability::Botface)),
        "TOY_307" | "TOY_307t" => Card::script(|g, Play { i, .. }| {
            let spells: Vec<_> = book()
                .roots
                .iter()
                .copied()
                .filter(|c| {
                    let f = &book().faces[c];
                    f.kind == "spell" && f.school == "frost"
                })
                .collect();
            for _ in 0..2 {
                let c = spells[g.rng.below(spells.len())];
                g.gain_temporary(i, c, 0)?;
            }
            Ok(())
        }),
        "TOY_340t1" => Card::default(), // first cast listener in notify_spell_start
        "TOY_513" | "TOY_513t" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 1;
            g.p[i].extra_mut().wind_turn = Some(g.turn);
            Ok(())
        }),
        "TOY_501" | "TOY_501t" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_triple_cry = true;
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod extended_hand {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn extended_hand_reentry() {
        crate::standard::history_tests::verify_history_plays(
            |c| match c {
                "DRG_208" | "ETC_087" | "SCH_709" | "SCH_709t" | "AV_126" => definition(c),
                _ => None,
            },
            [4, 1],
        );
    }
    #[test]
    fn extended_hand_draw_burn_and_target_both_seats() {
        let mut g = fixture(&["DRG_208"]);
        for _ in 0..9 {
            g.gain(0, "CS2_182").unwrap();
        }
        g.p[0].deck.clear();
        for _ in 0..4 {
            let x = g.alloc("CS2_172").unwrap();
            g.p[0].deck.push(x);
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 12);
        assert!(g.p[0].deck.is_empty());
        assert_eq!(g.p[0].hand_space(), 0);
        for i in 0..2 {
            let mut g = fixture(&[]);
            g.active = i;
            g.p[i].mana = 10;
            g.p[i].hand.clear();
            g.p[i].hand_cap = 12;
            g.gain(i, "CATA_200").unwrap();
            for _ in 0..11 {
                g.gain(i, "CS2_182").unwrap();
            }
            let last = g.p[i].hand[11];
            let slot = hand_slot(i, 11);
            assert_eq!(g.at(slot), last);
            g.offer_for(i, Choice::Copy(i), 0, vec![(g.e[last].name(), last)]);
            assert_eq!(g.view(i)[8], i64::from(slot));
            g.wait = None;
            let a = g
                .legal(i)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1 && a[2] == slot)
                .unwrap();
            g.apply(a).unwrap();
            assert_eq!(g.e[last].name(), "GAME_005");
            assert_eq!(g.at(hand_slot(i, 10)), last);
        }
    }
    #[test]
    fn extended_hand_eleven_and_twelve_are_not_ten() {
        let mut g = fixture(&["ETC_087", "SW_092"]);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].mana_cap, g.p[0].hand_cap), (11, 11));
        for _ in 0..9 {
            g.gain(0, "CS2_182").unwrap();
        }
        let x = g.p[0].hand[0];
        assert_ne!(g.cost(0, x), 1);
        g.gain(0, "CS2_182").unwrap();
        assert_eq!(g.cost(0, x), 1);
        g.gain(0, "CS2_182").unwrap();
        assert_eq!(g.p[0].hand.len(), 11);
    }
}
