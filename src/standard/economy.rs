//! Draw, resource and hand-position effects.
use super::*;

impl Side {
    pub(super) fn filled_crystals(&mut self, count: i32) {
        let gain = count.min(self.mana_cap - self.max);
        self.max += gain;
        self.mana += gain;
    }
    pub(super) fn refresh_mana(&mut self, amount: i32) {
        self.mana += (self.max - self.locked + self.temp - self.mana).clamp(0, amount);
    }
}

pub(super) fn definition(name: Name) -> Card {
    use Effect::*;
    let death = |body| Card::default().on(Window::Death, body);
    match name {
        "CATA_720" => Card::script(|g, _| {
            g.destroy_stored(false, |e| e.local_cost() <= 2);
            Ok(())
        }),
        "TLC_110" => Card::script(|g, Play { i, id, .. }| {
            // Wildcards don't constrain the intersection. An empty deck qualifies.
            let deck_minions = || {
                g.p[i]
                    .deck
                    .iter()
                    .map(|&x| &g.e[x])
                    .filter(|e| e.f.kind == "minion")
            };
            if let Some(first) = deck_minions().find(|e| e.f.tribes != "all") {
                if !first.tribes().any(|t| deck_minions().all(|e| e.tribe(t))) {
                    return Ok(());
                }
            }
            g.buff_stored_minions(i, 2, 2);
            for x in g.minions(i) {
                if x != id && g.e[x].hp > 0 {
                    g.buff(x, 2, 2);
                }
            }
            Ok(())
        }),
        "EDR_895" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            let due = p.turns_started + 3;
            p.extra_mut().lunar_deadlines.push(due);
            Ok(())
        }),
        "MEND_041" => Card::script(|g, Play { i, .. }| {
            if !g.p[i].previous_minion_play {
                g.p[i].refresh_mana(3);
            }
            Ok(())
        }),
        // Both are generated cards in the supported presets. Opening hooks
        // (including Azalina's deck size) do not run on generated copies.
        "EDR_000" => Card::script(|g, Play { i, .. }| {
            g.p[i].filled_crystals(3);
            Ok(())
        }),
        "END_033" => Card::default(),
        "BE_900" => death(MechBudget),
        "JAIL_502" => Card::default().on(Window::Start, SwapEnemyHand),
        "JAIL_882" => Card::script(|g, Play { i, .. }| {
            let spells: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            if !spells.is_empty() && g.p[i].deck.len() < 99 {
                g.note_shuffle(i);
            }
            for source in spells {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let x = g.e.len();
                let mut copy = g.e[source].physical_copy();
                copy.known = false;
                g.e.push(copy);
                let k = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(k, x);
                g.shuffled_card(i, x);
            }
            Ok(())
        })
        .on(Window::Death, DrawSpell),
        "JAIL_509" => Card::default(),
        "JAIL_430" => Card::script(|g, Play { i, .. }| {
            g.draw_sequence(i, g.p[i].hand_space() as i64)?;
            Ok(())
        }),
        "CATA_EVENT_400" => Card::script(|g, Play { i, .. }| {
            let mana = g.p[i].mana;
            g.consume_mana(i, mana);
            g.reactions.push_back(Reaction::SummonForMana(i, mana));
            Ok(())
        })
        .hand(HandAction::Prepare),
        "TLC_102" => Card::script(|g, Play { i, .. }| {
            // Keep the printed type even when the first draw burns or transforms.
            let registry = book();
            let Some(first) = g.select_tutor(i, Option::None, |e| {
                registry.native_kindred.contains(e.name())
            }) else {
                return Ok(());
            };
            let face = g.e[first].f;
            g.draw_id(i, first);
            g.reactions.push_back(Reaction::KindredPartner(i, face));
            Ok(())
        }),
        "JAIL_444" => Card::script(|g, Play { i, id, .. }| {
            let mut count = 0;
            for x in g.minions(i) {
                if x != id && g.e[x].hp > 0 {
                    g.destroy_by(g.effect_source, x);
                    count += 1;
                }
            }
            if count > 0 {
                g.deaths()?;
                g.reactions
                    .push_back(Reaction::DrawMore(i, i64::from(count)));
                g.reactions
                    .push_back(Reaction::Effect(i, id, RefreshMana(count)));
            }
            Ok(())
        })
        .hand(HandAction::Prepare),
        "EDR_489" => Card::script(|g, Play { i, .. }| {
            g.p[i].pay_with_enemy_health = true;
            Ok(())
        }),
        "BE_EVENT_100" | "BE_EVENT_101" => Card::script(|g, Play { i, id, .. }| {
            let (kind, n) = if g.e[id].name() == "BE_EVENT_100" {
                ("minion", 5)
            } else {
                ("spell", 6)
            };
            for _ in 0..2 {
                g.tutor_matching(i, false, |e| e.f.kind == kind);
            }
            let p = &mut g.p[i];
            p.refresh_mana(n);
            p.allowed_kind = Some(kind);
            Ok(())
        }),
        "CATA_208" | "CATA_155" | "CATA_155t" | "CATA_155t1" | "TTN_843t1" | "TLC_520"
        | "CATA_186t" => Card::default(),
        "CORE_TTN_843" | "TTN_843" => Card::default().on(Window::OwnDraw, Summon("TTN_843t1")),
        "CORE_DRG_107" | "DRG_107" => death(Gain("EX1_277")),
        "EDR_227" => death(Imbue),
        "EDR_890" => death(DiscountRightmost(2)),
        "EDR_495" => death(BuffStoredBoth(-2)),
        "EDR_572" => death(DrawDragons),
        "TLC_244" => death(DiscountOpposingMinion(2)),
        "TLC_621" => death(DiscardTop(3)),
        "BE_859" => death(DrawAttack),
        "JAIL_720" => death(Gain("GAME_005")),
        "JAIL_733" => death(Gain("JAIL_732")),
        "JAIL_447" => death(Gain("JAIL_447t")),
        "JAIL_447t" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 4, 4);
            g.e[t].flags |= RUSH;
            Ok(())
        })
        .target(Target::SpellMinion),
        "BE_722" => death(Larvae(2, true)),
        "CAP_803" => death(RestoreAndSpill(3)),
        "CORE_BT_201" | "BT_201" => death(SplitAttack),
        "CORE_YOD_026" | "YOD_026" => death(GiveAttack),
        "EDR_110" => death(RandomHit(1)),
        "CORE_WC_701" | "WC_701" => death(EnemyDamage(1, false)),
        "CATA_158" => death(HeraldDeath),
        "JAIL_399" => death(BottomCopies("JAIL_399t1", 2)),
        "JAIL_399t1" => Card::default(),
        "TLC_463" => Card::script(|g, Play { i, id, .. }| {
            let high = g.qualifies_kindred(i, id);
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            let target = if high { 1 - i } else { i };
            for _ in 0..=usize::from(twice && high) {
                g.reactions
                    .push_back(Reaction::Effect(target, id, DiscardRandom));
            }
            Ok(())
        }),
        "CORE_SW_439" | "SW_439" => death(ShuffleCopies("SW_439t", 4, false)),
        "EDR_260" => death(ShuffleCopies("EDR_260t", 2, false)),
        "TLC_518" => Card::play(ShuffleCopies("TLC_513t2", 3, false)),
        "TLC_513t2" => Card::default(),
        "CAP_404" => Card::script(|g, Play { i, id, .. }| {
            g.p[1 - i].next_play_tax[1] += 2;
            g.perform(i, id, ShuffleCopies("CAP_400t2t", 2, true), usize::MAX)
        }),
        "CAP_400" => death(ShuffleCopies("CAP_400t2t", 2, true)),
        "SW_439t" => Card::play(Summon("SW_439t2")),
        "SW_439t2" | "EDR_260t" => Card::default(),
        "EX1_306" => Card::play(DiscardRandom),
        "CORE_EX1_310" | "EX1_310" => Card::play(DiscardTwice),
        "UNG_833" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, DiscardLowest));
            }
            Ok(())
        }),
        "BT_301" => Card::play(DiscardHighest),
        "GIL_584" => Card::script(|g, Play { i, .. }| {
            g.tutor_extreme(i, Some(false), |e| e.f.kind == "minion");
            Ok(())
        }),
        "EX1_301" | "EDR_483" => Card::script(|g, Play { i, id, .. }| {
            let p = &mut g.p[i];
            p.max = (p.max - 1).max(0);
            p.mana = p.mana.min(p.max + p.temp);
            if g.e[id].name() == "EDR_483" {
                p.power_deadlines.push(p.turns_started + 2);
            }
            Ok(())
        }),
        "CATA_186" => Card::script(|g, Play { i, .. }| {
            g.gain(1 - i, "CATA_186t")?;
            Ok(())
        }),
        "TIME_061" => Card::script(|g, Play { i, .. }| {
            g.p[i].deck.reverse();
            Ok(())
        }),
        "JAIL_445" => Card::script(|g, Play { i, id, .. }| {
            g.split_hits(i, id, 3)?;
            if g.p[i].deaths.len() > g.p[i].deaths_at_start && g.e[g.p[1 - i].hero].hp > 0 {
                g.reactions
                    .push_back(Reaction::Hits(i, id, 3, HitTargets::Enemies));
            }
            Ok(())
        }),
        "TLC_246" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.contains(&id) {
                g.names(
                    Choice::Pterrordax,
                    id,
                    vec!["UNG_999t10", "UNG_999t5", "UNG_999t7"],
                );
            }
            Ok(())
        }),
        "CORE_BT_921" | "RLK_067" | "CATA_132t" => Card::default(),
        "EDR_950" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.draw(i) {
                g.e[x].cheap_turn = g.turn;
            }
            Ok(())
        }),
        "CATA_131" | "CATA_132" | "CATA_140" => Card {
            held_mana: match name {
                "CATA_131" => 4,
                "CATA_132" => 8,
                _ => 25,
            },
            ..Card::script(|g, Play { i, id, .. }| {
                let e = &g.e[id];
                let ready = e.progress >= e.f.card.held_mana;
                match e.name() {
                    "CATA_131" => {
                        let p = &mut g.p[i];
                        if ready {
                            p.filled_crystals(1);
                        } else {
                            p.temp += 1;
                            p.mana += 1;
                        }
                    }
                    "CATA_132" => {
                        for _ in 0..2 {
                            if ready {
                                g.spawn_by_card(i, i, "CATA_132t", usize::MAX)?;
                            } else {
                                g.gain(i, "CATA_132t")?;
                            }
                        }
                    }
                    _ => {
                        for c in g.pick("merithra", g.p[i].hand_space(), true)? {
                            let x = g.gain(i, c)?;
                            if ready {
                                g.e[x].fixed = Some(1);
                            }
                        }
                    }
                }
                Ok(())
            })
        },
        "TLC_827" => Card::default().on(Window::End, BuffSelf(1, 0)),
        "END_035" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.is_empty() {
                g.mill(1 - i, 5, false);
            }
            Ok(())
        }),
        "BE_730" => Card::play(SummonMany("BE_730t", 2)),
        "BE_730t" => Card::default(),
        "END_006" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 3;
            for n in &mut g.p[i].future_attack {
                *n += 3;
            }
            Ok(())
        }),
        "JAIL_434" => death(DiscountOpposingCopies),
        "JAIL_433" => Card::script(|g, Play { t, .. }| {
            g.e[t].hp = 0;
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_AT_064" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 3));
            g.gain_armor(i, 3);
            Ok(())
        })
        .target(Target::SpellCharacter),
        "CORE_BT_035" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 2;
            g.draw(i);
            Ok(())
        }),
        "CORE_BT_292" | "CORE_CS2_004" => Card::script(|g, Play { i, id, t, .. }| {
            let (atk, hp) = if g.e[id].name() == "CORE_BT_292" {
                (2, 1)
            } else {
                (0, 2)
            };
            g.buff(t, atk, hp);
            g.draw(i);
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_BT_480" | "BT_480" | "CORE_BT_491" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 hand_neighbors,
                 ..
             }| {
                if g.e[id].name() == "CORE_BT_491" {
                    g.draw(i);
                }
                if hand_neighbors.is_some_and(|pair| pair.contains(&0)) {
                    g.draw(i);
                }
                Ok(())
            },
        ),
        "CORE_CS2_023" => Card::play(Draw(2)),
        "CORE_EX1_096" => death(Draw(1)),
        "CORE_EX1_250" | "EX1_250" | "CS3_007" | "CORE_EX1_259" | "EX1_259" => {
            Card::script(|g, Play { i, id, .. }| {
                let name = g.e[id].name();
                let n = if matches!(name, "CORE_EX1_250" | "EX1_250") {
                    2
                } else {
                    1
                };
                g.overload(i, n);
                if matches!(name, "CORE_EX1_259" | "EX1_259") {
                    g.perform(i, id, EnemyDamage(g.spell(i, 3), false), usize::MAX)?;
                }
                Ok(())
            })
        }
        "JAIL_860" => Card::default(),
        "END_018" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].hand.is_empty() {
                let x = g.p[i].hand[g.rng.below(g.p[i].hand.len())];
                g.order += 1;
                g.e[x].lock_cost(g.order);
                if g.living(i, id) && !g.e[id].silent && g.e[id].name() == "END_018" {
                    g.e[id]
                        .extra_mut()
                        .granted_rattles
                        .push(ReleaseCost(x, g.order));
                }
            }
            Ok(())
        })
        .on(Window::Death, Effect::None),
        "CORE_EX1_606" => Card::play(ArmorDraw(5)),
        "CORE_NX2_028" => Card::default().on(Window::HeroAttacked, ArmorDraw(4)),
        "CORE_RLK_657" => Card::play(Armor(6)).on(Window::Death, Armor(6)),
        "CORE_SW_068" | "SW_068" => death(Armor(8)),
        "EDR_253" => Card::default().on(Window::AfterAttack, Draw(1)),
        "JAIL_872" => Card::default().on(Window::HeroAttacked, Draw(1)),
        "EDR_485" => death(TutorCard("minion", 7, "-")),
        "EDR_571" => death(TutorCard("spell", 5, "-")),
        "FIR_929" => death(TutorCard("spell", 0, "fire")),
        "RLK_511" => death(TutorCard("spell", 0, "frost")),
        "RLK_503" => Card::script(|g, Play { i, .. }| {
            g.gain_corpse(i);
            Ok(())
        }),
        "RLK_708" => Card::play(Draw(1)).on(Window::Death, Draw(1)),
        "RLK_709" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(g.spell(i, 2), true), usize::MAX)?;
            g.draw(i);
            Ok(())
        }),
        "TIME_023" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                if let Some(x) = g.p[i].deck.pop() {
                    g.draw_id(i, x);
                } else {
                    g.draw(i);
                }
            }
            Ok(())
        }),
        "TIME_601" => Card::play(DrawToThree),
        "EDR_847" => Card::play(NextPowerFree).on(Window::Death, NextPowerFree),
        "TLC_257" => Card::play(MinionsFive),
        "TLC_822" => Card::default().on(Window::End, DiscountBeast),
        "CATA_150" => Card::default().on(Window::End, TriggerRattles),
        "CATA_150t" | "CATA_150t1" | "CATA_580t" => death(FireHand),
        _ => summons::definition(name),
    }
}
