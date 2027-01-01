//! Generated hand cards, selection and delivery, and their printed providers.
use super::*;

pub(super) fn forger(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let choices = g.temporary_spells(i)?;
    #[cfg(test)]
    g.forger_offers.push(choices.clone());
    if !choices.is_empty() {
        let name = choices[g.rng.below(choices.len())];
        g.gain_temporary(i, name, 0)?;
    }
    Ok(())
}

fn split_hand_minion(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let hand: Vec<_> = g.p[i]
        .hand
        .iter()
        .copied()
        .filter(|&x| g.e[x].f.kind == "minion")
        .collect();
    if hand.is_empty() {
        return Ok(());
    }
    let x = hand[g.rng.below(hand.len())];
    g.split_minion(i, x)
}
impl Duel {
    pub(super) fn split_minion(&mut self, i: Seat, x: Id) -> Checked {
        let original = self.e[x].physical_copy();
        let quote = i64::from(self.cost(i, x));
        // Roll independently in price, attack, health order. A 1-health original
        // produces two 1-health copies without spending a remainder roll.
        let mut halves = |n: i64| {
            let a = n / 2
                + if n % 2 == 1 {
                    self.rng.below(2) as i64
                } else {
                    0
                };
            [a, n - a]
        };
        let costs = halves(quote);
        let attacks = halves(original.atk);
        let health = halves(original.max.max(2));
        self.retire_hand_entry(i, x);
        self.p[i].hand.retain(|&id| id != x);
        for index in 0..2 {
            let y = self.alloc(original.name())?;
            let e = &mut self.e[y];
            *e = original.clone();
            e.copied = true;
            e.cost_origin = self.order;
            e.set_cost(costs[index] as i32);
            e.atk = attacks[index];
            e.max = health[index];
            e.hp = e.max;
            self.give(i, y);
        }
        Ok(())
    }
}
pub(super) fn definition(name: Name) -> Card {
    use Effect::*;
    match name {
        "CATA_161" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                let attack = g.attack(i, id);
                if g.p[i].hand.contains(&t) {
                    g.e[t].gain_stats(attack, 0);
                } else if g.living(i, t) {
                    g.buff(t, attack, 0);
                }
            }
            Ok(())
        })
        .target(Target::FriendlyHandOrBoard),
        "EDR_517" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.pick(&format!("destination{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::ChooseSpellDestination, id, opts);
            Ok(())
        }),
        "EDR_526" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            let count = 1 + g.p[i].renferal_plays;
            let hand = g.p[j].hand.clone();
            let targets = if hand.len() > count {
                g.sample(&hand, count)
            } else {
                hand
            };
            let deadline = g.p[j].turns_started + if g.active == j { 1 } else { 2 };
            for x in targets {
                let lock = &mut g.e[x].locked_until[j];
                *lock = (*lock).max(deadline);
            }
            Ok(())
        }),
        "CATA_EVENT_002" => Card::script(|g, Play { i, t, .. }| {
            if t != 0
                && g.p[i].played_schools & casting::school_bit("fire") != 0
                && g.living(g.side(t), t)
            {
                g.destroy_by(g.effect_source, t);
            }
            Ok(())
        })
        .target(Target::AfterFire),
        "JAIL_507" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.len() == 7 {
                return Ok(());
            }
            let key = if g.p[i].max >= 10 { "cycle6" } else { "cycle2" };
            let pool: Vec<_> = book().pools[key]
                .iter()
                .copied()
                .filter(|c| book().faces[c].flags & TAUNT != 0)
                .collect();
            if !pool.is_empty() {
                let name = pool[g.rng.below(pool.len())];
                g.spawn_by_card(i, i, name, usize::MAX)?;
            }
            Ok(())
        }),
        "JAIL_461" => Card {
            disguised: true,
            ..Card::script(|g, Play { id, .. }| {
                let owner = g.side(id);
                if let Some(k) = g.p[owner].board.iter().position(|&x| x == id) {
                    let targets: Vec<_> = g
                        .neighbors(owner, k)
                        .into_iter()
                        .filter(|&x| {
                            x != 0
                                && g.e[x].f.kind == "minion"
                                && g.e[x].hp > 0
                                && g.e[x].dormant == 0
                        })
                        .collect();
                    if !targets.is_empty() {
                        let x = targets[g.rng.below(targets.len())];
                        g.destroy_by(g.effect_source, x);
                    }
                }
                Ok(())
            })
        },
        "EDR_518" => Card::script(|g, Play { i, t, .. }| {
            g.imbue(i)?;
            if t != 0 && g.p[i].hand.contains(&t) {
                g.e[t].discount += 1;
            }
            Ok(())
        })
        .target(Target::HandMinion),
        "JAIL_118" => Card::script(|g, Play { .. }| {
            for x in g.all() {
                if !book().paladin.contains(g.e[x].name()) {
                    g.destroy_by(g.effect_source, x);
                }
            }
            Ok(())
        }),
        "JAIL_205" => Card::default().on(Window::End, TakeNewHandCards),
        "TIME_858" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(1 - i, t) {
                let before = g.e[t].hp;
                let dealt = g.deal_from(i, id, t, 5);
                g.lifesteal(i, id, dealt);
                if dealt > before {
                    // Resolve deaths and their draws before the excess-damage reward.
                    g.deaths()?;
                    g.reactions.push_back(Reaction::DrawMore(i, dealt - before));
                }
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "JAIL_909" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].combo_active && g.living(i, id) {
                let previous = g.p[i].played - 1;
                g.buff(id, previous, previous);
            }
            Ok(())
        })
        .hand(HandAction::Prepare),
        "TIME_710" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].combo_active && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "EDR_873" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].deck.clone() {
                let e = &g.e[x];
                if book().deck_ids.get(e.name()) == Some(&"-") {
                    return Err(5);
                }
                if e.f.neutral {
                    let owner = e.starting_owner;
                    let name = g.pick("envoy", 1, true)?[0];
                    g.e[x] = Piece {
                        starting_owner: owner,
                        face_replaced: true,
                        cost_origin: g.order,
                        ..Piece::new(book().face(name)?)
                    };
                }
            }
            Ok(())
        }),
        "BE_143" => Card::script(|g, Play { i, .. }| {
            let originals: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| {
                    let f = g.e[x].f;
                    f.kind == "spell" && f.school == "holy"
                })
                .collect();
            let before = g.p[i].deck.len();
            for x in originals {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let copy = g.alloc(g.e[x].name())?;
                g.e[copy] = Piece {
                    known: false,
                    copied: true,
                    cast_when_drawn: true,
                    cost_origin: g.order,
                    ..g.e[x].physical_copy()
                };
                let pos = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(pos, copy);
                g.shuffled_card(i, copy);
            }
            if g.p[i].deck.len() > before {
                g.note_shuffle(i);
            }
            Ok(())
        }),
        "BE_565" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            p.rush_has_charge |= p.deaths.len() - p.deaths_at_start >= 5;
            Ok(())
        }),
        "CORE_CATA_006" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.e[x].extra_mut().granted_rattles.push(SummonCarrierTier);
                }
            }
            Ok(())
        }),
        "TLC_828" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                if e.f.kind == "minion" && e.tribe("beast") {
                    e.gain_stats(2, 2);
                }
            }
            for x in g.minions(i) {
                if g.e[x].tribe("beast") {
                    g.buff(x, 2, 2);
                }
            }
            Ok(())
        }),
        "TIME_030" => Card::script(split_hand_minion),
        "BE_856" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                if e.f.kind == "minion" && e.tribe("beast") {
                    e.atk *= 2;
                    e.max += e.hp;
                    e.hp *= 2;
                }
            }
            Ok(())
        }),
        "CORE_EDR_004_2026" => Card::script(|g, Play { i, id, .. }| {
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            let discount = if twice {
                2
            } else if g.qualifies_kindred(i, id) {
                1
            } else {
                0
            };
            g.discover_discounted_gift(i, id, &format!("raptor_gift{}", g.role(i) + 1), discount)
        })
        .rewind(),
        "CATA_614" => Card::script(|g, Play { i, id, .. }| {
            g.discover(i, id, &format!("informant{}", g.informant_class(i, id)))
        }),
        "CATA_612" => Card::script(|g, Play { id, .. }| {
            if g.p[g.side(id)].board.contains(&id) {
                g.freeze_target(id);
            }
            Ok(())
        }),
        "BE_728" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                e.discount += match e.f.kind {
                    "minion" => 1,
                    "spell" => -1,
                    _ => 0,
                };
            }
            Ok(())
        }),
        "JAIL_303" | "JAIL_851" => {
            let base = Card::script(|g, Play { i, id, .. }| {
                let augur = g.rule_name(id) == "JAIL_303";
                let hand = g.p[1 - i].hand.clone();
                let choices = g
                    .sample(&hand, if augur { 3 } else { 4 })
                    .into_iter()
                    .map(|x| {
                        g.e[x].known = true;
                        (g.e[x].name(), x)
                    })
                    .collect();
                g.offer(
                    if augur {
                        Choice::Augur(g.e[id].residence)
                    } else {
                        Choice::Investigate
                    },
                    id,
                    choices,
                );
                Ok(())
            });
            if name == "JAIL_303" {
                base.on(Window::Death, Effect::None)
            } else {
                base
            }
        }
        "JAIL_455" => Card {
            disguised: true,
            ..Card::script(|g, Play { id, .. }| {
                let i = g.side(id);
                for _ in 0..2 {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, Effect::DamageOtherAllies));
                }
                Ok(())
            })
        },
        "TIME_036" => Card::script(|g, Play { i, id, .. }| {
            if let Some(&x) = g.p[1 - i].hand.last() {
                g.e[x].known = true;
                g.names(Choice::Informant(x), id, vec![g.e[x].name(); 2]);
            }
            Ok(())
        }),
        "CATA_979" => Card::script(|g, Play { i, id, .. }| {
            let options = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .map(|x| (g.e[x].name(), x))
                .collect();
            g.offer(Choice::SplitSpell, id, options);
            Ok(())
        }),
        "BE_036" => Card::script(|g, Play { i, id, .. }| {
            let options = g.p[i].hand.iter().map(|&x| (g.e[x].name(), x)).collect();
            g.offer(Choice::Mother, id, options);
            Ok(())
        }),
        "CATA_EVENT_001" => Card::script(|g, Play { i, id, .. }| {
            let p = &g.p[i];
            let choices = p
                .hand
                .iter()
                .filter(|&&x| !p.burning.iter().any(|&(y, _, summon)| summon && x == y))
                .map(|&x| (g.e[x].name(), x))
                .collect();
            g.offer(Choice::Ignite, id, choices);
            Ok(())
        }),
        "JAIL_101" => Card::script(|g, Play { i, id, t, .. }| {
            if t == 0 || !g.p[1 - i].board.contains(&t) || g.e[t].hp <= 0 {
                return Ok(());
            }
            let stolen = g.board_flags(1 - i, t)
                & (TAUNT | SHIELD | ELUSIVE | DRAIN | POISON | REBORN | RUSH | WIND);
            g.e[t].flags &= !stolen;
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.e[id].flags |= stolen;
                let n = stolen.count_ones();
                g.buff(id, n, n);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "TLC_223" => Card::script(|g, Play { i, id, .. }| {
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            let bonus = if twice {
                4
            } else if g.qualifies_kindred(i, id) {
                2
            } else {
                0
            };
            if let Some(x) =
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "fire")
            {
                g.e[x].spell_bonus += bonus;
            }
            Ok(())
        }),
        "TLC_987" => Card::script(|g, Play { i, id, t, .. }| {
            if g.p[i].played_quest && t != 0 {
                g.ability_damage(i, id, t, 3);
            }
            Ok(())
        })
        .target(Target::QuestEnemy),
        "CATA_180" => Card::script(|g, Play { i, .. }| {
            g.p[i].murloc_health = true;
            Ok(())
        }),
        "EX1_014" | "CORE_EX1_014" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(1 - i, "EX1_014t")?;
            }
            Ok(())
        }),
        "EX1_014t" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 1, 1);
            Ok(())
        })
        .target(Target::SpellMinion),
        "JAIL_EVENT_101" => Card::script(|g, Play { i, .. }| {
            let power = g.p[i].power;
            if g.e[power].name() == "JAIL_EVENT_101hp" {
                g.e[power].spell_bonus += 1;
            } else {
                g.install(i, "JAIL_EVENT_101hp")?;
            }
            Ok(())
        }),
        "JAIL_EVENT_101hp" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, RandomEnemy(2 + g.e[id].spell_bonus), usize::MAX)
        }),
        "TIME_433" => Card::script(|g, Play { i, .. }| {
            let mut targets = g.minions(1 - i);
            targets.sort_unstable();
            if !targets.is_empty() {
                let x = if targets.len() == 1 {
                    targets[0]
                } else {
                    targets[g.rng.below(targets.len())]
                };
                g.e[x].silent = true;
                g.e[x].flags = 0;
                g.e[x].hp = 0;
                g.deaths()?;
            }
            Ok(())
        })
        .rewind(),
        "EDR_654" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].has_gift() && g.e[x].f.kind == "minion" {
                    g.e[x].discount += 2;
                }
            }
            Ok(())
        }),
        "BE_550" => Card::play(TankCopies).on(Window::Death, RandomEnemy(3)),
        "TLC_231" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "minion") {
                if g.e[x].atk >= 5 {
                    g.buff(x, 0, 5);
                    g.gain_armor(i, 5);
                }
            }
            Ok(())
        }),
        "CATA_475" => Card::default().on(Window::End, EnemyDamage(2, true)),
        "DRG_213" => Card::play(HitMinions(2, 4)),
        "TIME_016" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick("neon", 3, false)?;
            g.offer_for(
                i,
                Choice::Neon,
                id,
                options.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "GVG_058" | "YOD_010" | "DMF_064" | "DMF_064t" => Card::default(),
        "YOG_525" => Card::play(BuffHand(1, 1)).hand(HandAction::Forge("YOG_525t")),
        "YOG_525t" => Card::play(BuffHand(2, 2)),
        "TSC_644" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.len() < 99 {
                let x = g.alloc("TSC_644t")?;
                g.p[i].deck.push(x);
            }
            Ok(())
        }),
        "TSC_644t" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "TIME_448" => Card::script(|g, Play { i, id, .. }| g.lifesource(i, id, true)),
        "EDR_455" => Card::script(|g, Play { i, id, .. }| {
            let mut names = vec![];
            for f in &g.p[i].deaths {
                if f.tribes.split(',').any(|v| matches!(v, "dragon" | "all"))
                    && !names.contains(&f.name)
                {
                    names.push(f.name);
                }
            }
            let chosen = g.sample(&names, 3);
            g.names(Choice::DragonReturn, id, chosen);
            Ok(())
        }),
        "CORE_KAR_057" | "DINO_415" | "TLC_824" | "CORE_WON_350" => {
            Card::script(|g, Play { i, id, .. }| {
                let (key, choice) = match g.rule_name(id) {
                    "DINO_415" => ("umbra", Choice::Umbra),
                    "CORE_KAR_057" => ("ivory", Choice::IvoryKnight),
                    "TLC_824" => ("odd_map", Choice::Trail),
                    _ => ("guy", Choice::TauntGrant),
                };
                let options = if key == "odd_map" && g.e[g.p[i].hero].name() == "HERO_08" {
                    g.pick("toki_odd_map", 3, false)?
                } else if key == "guy" && g.e[g.p[i].hero].name() == "HERO_08" {
                    g.pick("toki_guy", 3, false)?
                } else {
                    g.pick(&format!("{key}{}", g.role(i) + 1), 3, false)?
                };
                g.names(choice, id, options);
                Ok(())
            })
        }
        "CORE_YOP_001" => Card::script(|g, Play { i, id, .. }| {
            g.discover(i, id, &format!("study{}", g.role(i) + 1))?;
            g.add_price(i, Price::NextOutcast);
            Ok(())
        }),
        "CATA_136" => Card::script(|g, Play { i, .. }| {
            let before = g.p[i].deck.len();
            for name in g.pick("triumph", 5, true)? {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let x = g.alloc(name)?;
                let f = g.e[x].f;
                g.buff(x, f.atk, f.hp);
                let k = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(k, x);
                g.shuffled_card(i, x);
            }
            if g.p[i].deck.len() > before {
                g.note_shuffle(i);
            }
            Ok(())
        }),
        "TIME_602" => Card::script(|g, Play { i, .. }| {
            // GenerateFromPool consumes its ticket even without a free slot.
            let name = g.pick("wormhole", 1, true)?[0];
            g.summon_then(i, name, 1, reactions::GroupReward::RandomAttack);
            Ok(())
        })
        .rewind(),
        "DINO_426" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.pick(&format!("ritual{}", g.role(i) + 1), 3, false)?;
            g.offer_for(
                i,
                Choice::SummonCopy(2, 3),
                id,
                opts.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "EDR_105" | "FIR_900" => Card::script(|g, Play { i, id, .. }| {
            let (key, discount) = if g.e[id].name() == "FIR_900" {
                ("cremate", 2)
            } else {
                ("creature", 0)
            };
            g.discover_discounted_gift(i, id, &format!("{key}{}", g.role(i) + 1), discount)
        }),
        "CORE_BAR_541" | "CORE_CATA_009" => Card::script(|g, Play { i, id, t, .. }| {
            let key = if g.e[id].name() == "CORE_BAR_541" {
                g.ability_damage(i, id, t, g.spell(i, 2));
                g.deaths()?;
                if g.p.iter().any(|p| g.e[p.hero].hp <= 0) {
                    return Ok(());
                }
                "orb"
            } else {
                g.freeze_target(t);
                "advance"
            };
            if g.e[g.p[i].hero].name() == "HERO_08" {
                return g.discover(
                    i,
                    id,
                    if key == "orb" {
                        "toki_orb"
                    } else {
                        "toki_advance"
                    },
                );
            }
            g.discover(i, id, &format!("{key}{}", g.role(i) + 1))
        })
        .target(Target::SpellCharacter),
        "JAIL_125" => Card::script(|g, Play { i, t, .. }| {
            g.freeze_target(t);
            let c = g.pick("snap", 1, true)?[0];
            g.gain(i, c)?;
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "EDR_848" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, t, 6);
            for c in g.pick("photo", 3, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "CAP_001" => Card::script(|g, Play { i, id, t, .. }| {
            g.buff(t, 3, 0);
            if g.e[t].has(STEALTH) {
                let n = g.attack(g.side(t), t).try_into().map_err(|_| 4)?;
                g.perform(i, id, RandomHit(g.spell(i, n)), usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "TLC_234" => Card::default().on(Window::Death, Summon("TLC_234t")),
        "TLC_234t" => Card::default().on(Window::Death, Summon("TLC_234")),
        "EDR_256" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i]
                .deck
                .iter()
                .any(|&x| g.e[x].starting_owner != Some(i))
            {
                g.tutor_matching(i, false, |e| e.starting_owner != Some(i));
                if g.p[i].board.contains(&id) {
                    g.buff(id, 2, 2);
                }
            }
            Ok(())
        }),
        "EDR_874" => Card::script(|g, Play { i, .. }| {
            for name in ["CS2_008", "EX1_173"] {
                let x = g.gain(i, name)?;
                g.e[x].spell_bonus = 1;
            }
            Ok(())
        }),
        "CS2_008" | "EX1_173" => Card::script(|g, Play { i, id, t, .. }| {
            let draw = g.e[id].name() == "EX1_173";
            let n = if draw { 5 } else { 1 };
            g.ability_damage(i, id, t, g.spell(i, n));
            if draw && (g.e[t].f.kind != "hero" || g.e[t].hp > 0) {
                g.draw(i);
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "EDR_493" => Card::script(|g, Play { i, .. }| {
            // These are transformations of the physical hand slots. Freeze
            // local numbers before replacement, excluding player-wide prices.
            let material: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion")
                .map(|x| (x, g.e[x].atk.max(0), g.e[x].max.max(0), g.e[x].local_cost()))
                .collect();
            for (x, atk, hp, cost) in material {
                let name = g.pick("alarashi", 1, true)?[0];
                let f = book().face(name)?;
                g.e[x] = Piece {
                    atk,
                    hp,
                    max: hp,
                    fixed: Some(cost),
                    cost_origin: g.order,
                    hand_entry_turn: g.e[x].hand_entry_turn,
                    residence: g.e[x].residence,
                    starting_owner: g.e[x].starting_owner,
                    face_replaced: true,
                    ..Piece::new(f)
                };
            }
            Ok(())
        }),
        "EDR_521" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            let hand = &g.p[j].hand;
            if let Some(min) = hand.iter().map(|&x| g.cost(j, x)).min() {
                let matches: Vec<_> = hand
                    .iter()
                    .copied()
                    .filter(|&x| g.cost(j, x) == min)
                    .collect();
                let k = if matches.len() == 1 {
                    0
                } else {
                    g.rng.below(matches.len())
                };
                g.copy_to_hand(i, matches[k])?;
            }
            Ok(())
        }),
        "EDR_524" => Card::script(|g, Play { i, .. }| {
            let j = 1 - i;
            let matches: Vec<_> = g.p[j]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.p[i].hand.iter().any(|&y| g.e[x].name() == g.e[y].name()))
                .collect();
            if !matches.is_empty() {
                let x = matches[g.rng.below(matches.len())];
                g.shuffle_hand_card(i, j, x, false);
            }
            Ok(())
        }),
        "CATA_490" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.discard_hand_card(i, t);
            }
            Ok(())
        })
        .target(Target::OtherHand),
        "TRL_345" | "CORE_TRL_345" => Card::script(|g, Play { i, .. }| {
            for record in g.p[i].previous_spells.clone() {
                let x = record.create(g)?;
                g.give(i, x);
            }
            Ok(())
        }),
        "TIME_028" | "TIME_029" => Card::script(|g, Play { i, id, .. }| {
            let positions: Vec<_> = g.p[i]
                .deck
                .iter()
                .enumerate()
                .filter_map(|(k, &x)| (g.e[x].name() == "TIME_025t").then_some(k))
                .collect();
            if positions.is_empty() {
                return Ok(());
            }
            let pos = positions[g.rng.below(positions.len())];
            let x = g.p[i].deck.remove(pos);
            let order = g.e[id].order;
            let name = g.e[id].name();
            g.automatic_spell(i, x)?;
            if g.e[id].order == order
                && g.e[id].name() == name
                && g.e[id].hp > 0
                && g.p[i].board.contains(&id)
            {
                if name == "TIME_028" {
                    g.buff(id, 3, 3);
                } else {
                    g.copy_current(i, id, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "TIME_025" => Card::play(Effect::ShuffleCopies("TIME_025t", 2, false)),
        "TIME_025t" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[i].hero, 3);
            Ok(())
        }),
        "BE_325" => Card::script(|g, Play { i, t, .. }| {
            let hp = g.e[t].hp;
            let j = g.side(t);
            g.e[t].hp = 0;
            g.deaths()?;
            g.heal_spell(i, g.p[j].hero, hp);
            Ok(())
        })
        .target(Target::SpellMinion),
        "BE_209" => Card::script(|g, Play { i, .. }| {
            g.p[i].neptulon = true;
            Ok(())
        }),
        "JAIL_443" => Card::default(),
        "JAIL_443t" => Card::script(|g, Play { i, id, .. }| {
            g.ability_damage(i, id, g.p[i].hero, g.spell(i, 2));
            Ok(())
        }),
        "CATA_586" => Card::default().on(Window::Death, RandomEnemy(2)),
        "CATA_499" => Card::play(SummonAcolytes),
        "MEND_805" => Card::script(|g, Play { i, .. }| {
            for k in g.p[i].deaths_at_start..g.p[i].deaths.len() {
                let x = g.gain(i, g.p[i].deaths[k].name)?;
                g.buff(x, 3, 3);
            }
            Ok(())
        }),
        "CORE_EX1_059" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.perform(g.side(t), t, SwapStats, usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "TLC_603" => Card::script(|g, Play { i, id, .. }| {
            if let Some(x) = g.draw(i) {
                if g.p[i].hand.contains(&x) {
                    g.e[x].extra_mut().discard_link = Some((id, g.e[id].order));
                }
            }
            Ok(())
        })
        .on(Window::Death, DiscardLinked),
        "CORE_EX1_082" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 3, HitTargets::Others))
        }
        "CORE_YOP_034" | "YOP_034" => Card::default().on(Window::End, RandomHit(10)),
        "CORE_BT_493" | "BT_493" => Card::default().on(Window::End, SplitEnemy(6)),
        "CORE_DRG_403" => Card::script(|g, Play { i, .. }| {
            g.add_price(1 - i, Price::PowerTax);
            Ok(())
        }),
        "CORE_BT_416" => Card::play(NextDemon),
        "EDR_471" => Card::default().on(Window::Damaged, ArmorAndAttack),
        "FIR_959" => Card::script(|g, Play { i, .. }| g.cast_fire_budget(i, 15)),
        "FIR_939" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 2));
            g.deaths()?;
            if g.p.iter().any(|p| g.e[p.hero].hp <= 0) {
                return Ok(());
            }
            if g.wait.is_some() || !g.reactions.is_empty() {
                let auto = g.auto_source == Some((id, i));
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::SuffusionGift(auto)));
                return Ok(());
            }
            g.discover_gift(i, id, "suffusion")
        })
        .target(Target::SpellCharacter),
        "BE_042" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].atk += 4;
            Ok(())
        }),
        "TIME_713" => Card::script(|g, Play { i, .. }| {
            g.spawn_by_card(i, 1 - i, "TIME_713t", usize::MAX)?;
            Ok(())
        }),
        "TIME_713t" => Card::default().on(Window::Death, CoinsForOpponent),
        "CORE_NEW1_018" => Card::script(|g, Play { i, id, .. }| {
            let w = g.p[i].weapon;
            if w != 0 {
                g.buff(id, g.weapon_attack(i), 0);
            }
            Ok(())
        }),
        "CORE_TRL_240" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.attack(i, g.p[i].hero));
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "JAIL_474" => Card::script(|g, Play { i, .. }| {
            let discount = g.p[i].two_mana_plays;
            for c in g.pick("cycle8", 2, true)? {
                let x = g.alloc(c)?;
                g.e[x].discount = discount;
                g.give(i, x);
            }
            Ok(())
        }),
        "JAIL_735" => Card::script(|g, Play { i, .. }| {
            let n = if g.p[i].spells_finished >= 3 { 2 } else { 1 };
            for c in g.pick("cycle8", n, true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        })
        .hand(HandAction::Prepare),
        "CORE_WON_337" => Card {
            before: Armor(4),
            ..Card::play(FromPool("cycle4"))
        },
        "CORE_KAR_077" => Card::script(|g, Play { i, id, t, .. }| {
            g.buff(t, 2, 2);
            g.perform(i, id, FromPool("cycle2"), usize::MAX)
        })
        .target(Target::SpellMinion),
        "TIME_712" => Card::script(|g, Play { i, id, t, .. }| {
            g.e[t].hp = 0;
            g.deaths()?;
            if g.e[id].combo_active {
                g.perform(i, id, FromPool("cycle8"), usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "EDR_488" => Card::play(FindGift("garden")),
        "EDR_273" => Card::play(ClassDiscover("symbiosis")),
        "EDR_882" => Card::script(|g, Play { i, id, .. }| {
            g.generated_gift(
                i,
                id,
                &format!("jumpscare{}", g.role(i) + 1),
                gifts::Delivery::ShuffleRest,
            )
        }),
        "BE_252" => Card::script(|g, Play { i, t, .. }| {
            if !g.living(i, t) || g.e[t].dormant != 0 || g.p[i].board.len() >= 7 {
                return Ok(());
            }
            let cost = g.e[t].local_cost().max(0);
            // The exported tiers cover every printed standard minion cost.
            let key = format!("cycle{cost}");
            if book().pools.contains_key(key.as_str()) {
                if let Some(&name) = g.pick(&key, 1, true)?.first() {
                    g.spawn_by_card(i, i, name, usize::MAX)?;
                }
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "EDR_270" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.pick(&format!("horn{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::Gain(2, false), id, opts);
            Ok(())
        }),
        "TLC_235" => Card::script(|g, Play { i, t, .. }| {
            let j = g.side(t);
            let Some(pos) = g.p[j].board.iter().position(|&x| x == t) else {
                return Ok(());
            };
            g.e[t].hp = 0;
            g.deaths()?;
            if g.p[j].board.len() < 7 {
                // Quote at replacement time: the destroyed minion no longer
                // taxes itself. Other surviving cost modifiers still apply.
                let cost = g.cost(j, t);
                if let Some(&key) = book().minion_tiers.get(&cost) {
                    let c = g.pick(key, 1, true)?[0];
                    g.spawn_by_card(i, j, c, pos)?;
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "CORE_EX1_189" | "EX1_189" => Card::play(GainRandom("brightwing")),
        "MEND_045" => Card::default().on(Window::Death, GainDiscounted("dragon", 2)),
        "TIME_613" => Card::default().on(Window::Death, GainDiscounted("legend", 1)),
        "CATA_469" => Card::default().on(Window::Declared, RefreshAttack),
        "TIME_055" => Card::default().on(Window::Damaged, TransformSeven),
        "FIR_904" => Card::default().on(Window::FelFinished, FelBurst),
        "TLC_819" => Card::default(),
        "JAIL_721" => Card::default()
            .on(Window::DemonSummoned, AbsorbDemon)
            .hand(HandAction::Prepare),
        "TLC_477" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 4, 4);
            g.e[t].extra_mut().granted_rattles.push(FromPool("cycle4"));
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "CORE_BAR_311" => Card::script(|g, Play { i, id, .. }| {
            g.split_damage(i, id, g.spell(i, 4), HitTargets::EnemyMinions)
        }),
        "TIME_427" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.e[id].hp);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "BE_732" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.reactions
                    .push_back(Reaction::DealAttack(i, x, g.e[x].order));
            }
            g.flush()
        }),
        "EDR_252" => Card::script(|g, Play { i, t, .. }| {
            let amount = if g.side(t) == i { 3 } else { 1 };
            g.set_stats(t, amount, amount);
            g.e[t].penalty = 0;
            Ok(())
        })
        .target(Target::SpellMinion),
        "CATA_307" => Card::script(|g, Play { i, .. }| {
            g.p[i].full_health_rewards += 1;
            let hero = g.p[i].hero;
            if g.e[hero].hp != g.e[hero].max.min(15) {
                g.note_hero_health_change(i);
            }
            g.e[hero].hp = g.e[hero].max.min(15);
            g.check_full_health(i);
            Ok(())
        }),
        "EDR_527" => Card::script(|g, Play { i, .. }| {
            let n = g.p[1 - i].deck.len();
            if n == 0 {
                return Ok(());
            }
            for _ in 0..g.p[i].hand_space() {
                let original = g.p[1 - i].deck[g.rng.below(n)];
                let x = g.alloc(g.e[original].name())?;
                g.e[x] = g.e[original].physical_copy();
                g.e[x].extra_mut().copied_from = Some(original);
                g.e[x].cost_origin = g.order;
                g.e[x].discount += 3;
                g.e[x].copied = true;
                g.give(i, x);
            }
            Ok(())
        }),

        "END_030" | "CAP_802t" | "CAP_400t2t" => Card::default(),

        "TLC_438" => Card::play(CastDeckSpell(Some(2))),
        "SCH_141" => Card {
            spellburst: CastDeckSpell(Option::None),
            ..Card::default()
        },
        "TLC_401" => Card::default().on(Window::Death, RandomDamageBatch(3, 6)),
        "TLC_251" => Card::script(|g, Play { i, .. }| {
            g.p[i].next_kindred = true;
            Ok(())
        }),
        "TLC_454" => Card::script(|g, Play { i, id, .. }| {
            let high = g.qualifies_kindred(i, id);
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            g.perform(i, id, Kodo(high), usize::MAX)?;
            if twice && high {
                g.reactions.push_back(Reaction::Effect(i, id, Kodo(true)));
            }
            Ok(())
        }),
        "END_032" => Card::script(|g, Play { i, id, .. }| {
            g.overload(i, 2);
            if g.p[i].board.contains(&id) && g.e[id].hp > 0 {
                g.e[id].immune_turn = g.turn;
                g.e[id].flags |= WIND;
            }
            Ok(())
        })
        .when(Condition::Combo),
        "TLC_243" => Card::script(|g, Play { id, .. }| {
            g.e[id].immune_turn = g.turn;
            Ok(())
        })
        .when(Condition::Kindred),
        "DINO_138" => Card::play(DamageEndpoints(6)).when(Condition::Kindred),
        "DINO_404" => Card::play(RushOthers).when(Condition::Kindred),
        "DINO_435" => Card::play(CopySelf).when(Condition::Kindred),
        "TLC_226" => Card::play(CopySelf)
            .when(Condition::Kindred)
            .on(Window::Death, DrawSpell),
        "TLC_903" => Card::play(HeroAttack(5)).when(Condition::Kindred),
        "TLC_820" => Card::default().on(Window::Death, Gain("TLC_813")),
        "TLC_813" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 0, if g.side(t) == i { 2 } else { -2 });
            Ok(())
        })
        .target(Target::SpellMinion),
        "BE_259" => Card::play(SummonMany("BE_254", 2)),
        "BE_254" => Card::default(),
        "CATA_552" | "CATA_552t" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(i, id, t, g.attack(i, id));
            }
            Ok(())
        })
        .target(Target::Character),
        "TIME_705" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].deck.iter().rev().take(5) {
                g.e[x].set_cost(1);
            }
            Ok(())
        }),
        "TLC_624" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].hp < g.e[x].max {
                    g.copy_group(i, x, usize::MAX, |g, copy| g.e[copy].flags |= RUSH)?;
                }
            }
            Ok(())
        }),
        "CORE_RLK_505" => Card::script(|g, Play { i, id, .. }| {
            let count = g.p[i].corpses.min(5);
            g.spend_corpses(i, count);
            for _ in 0..count {
                g.reactions
                    .push_back(Reaction::Effect(i, id, RandomEnemy(2)));
            }
            Ok(())
        }),
        // Only cards generated after the opening can reach these presets.
        "JAIL_800" => Card::default(),
        "CATA_213" => Card::script(|g, Play { i, .. }| {
            let initial: i32 = g.p[i]
                .original_deck
                .iter()
                .map(|c| &book().faces[c])
                .filter(|f| f.kind == "minion")
                .map(|f| f.cost)
                .sum();
            if initial == 100 {
                let group: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion")
                    .collect();
                if !group.is_empty() {
                    let extra = g.sample(&group, 50 % group.len());
                    for &x in &group {
                        let n = (50 / group.len()) as i64 + i64::from(extra.contains(&x));
                        g.buff(x, n, n);
                    }
                }
            }
            Ok(())
        }),
        "TIME_435" => Card::script(|g, Play { i, t, .. }| {
            g.take_control(i, t);
            Ok(())
        })
        .target(Target::EnemyHealthBound),
        "CAP_002" => Card::play(FollowFootsteps),
        "CAP_101" => Card::play(FollowFuse),
        "CAP_402" => Card::play(FollowEvidence),
        "CAP_802" => Card::play(FollowGhost),
        "CATA_474" => Card::default().on(Window::End, GainDiscounted("holy", 3)),
        "END_029" => Card::default().on(Window::End, GainRandom("shadow")),
        "TIME_054" => Card::default().on(Window::EitherEnd, CoinForActive),

        "TRL_900" | "CORE_TRL_900" => Card::play(FillLynxes),
        "NEW1_034" | "NEW1_032" | "TRL_348t" | "UNG_999t2t1" => Card::default(),
        "NEW1_033" => Card {
            friendly_attack: 1,
            ..Card::default()
        },
        "TLC_245" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::Raptor, id, vec![""; 3]);
            Ok(())
        }),
        "CATA_484" => Card::play(Discover("one_spell")),
        "CORE_WON_096" => Card::play(ClassDiscover("black_market")),
        "CORE_ONY_022" => Card::play(ClassDiscover("vicar")),
        "CORE_BT_321" => Card::play(ClassDiscover("nether")),
        "Core_UNG_072" => Card::play(ClassDiscover("stone")),
        "CORE_TID_931" => Card::script(|g, Play { i, .. }| {
            for c in g.pick(&format!("jackpot{}", g.role(i) + 1), 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "TIME_000" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("portal", 1, true)?[0];
            let x = g.gain(i, c)?;
            g.e[x].discount = 3;
            Ok(())
        })
        .rewind(),
        "EDR_888" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick("malorne", 3, false)?;
            g.names(
                if g.p[i].imbue >= 4 {
                    Choice::GainAtCost(1)
                } else {
                    Choice::Gain(0, false)
                },
                id,
                options,
            );
            Ok(())
        }),
        "TLC_109" => Card::script(|g, Play { i, id, .. }| {
            if let Some(&top) = g.p[i].deck.first() {
                let rarity = book().rarity(g.e[top].name())?;
                g.destroy_stored_matching(i, false, |x, _| x == top);
                let key = format!("miner_{rarity}{}", g.role(i) + 1);
                g.discover(i, id, &key)?;
            }
            Ok(())
        }),
        "TLC_462" => Card::script(|g, Play { i, .. }| {
            let pool = if g.p[i].discovered_turn == g.turn {
                "cycle4"
            } else {
                "cycle2"
            };
            let c = g.pick(pool, 1, true)?[0];
            g.spawn_by_card(i, i, c, usize::MAX)?;
            Ok(())
        }),
        "TIME_102" => Card::script(|g, Play { i, .. }| {
            let c = g.pick("cycle8", 1, true)?[0];
            let id = g.gain(i, c)?;
            g.e[id].turn_discount += 1;
            Ok(())
        }),
        "CATA_566" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].turn_discount += 1;
            }
            Ok(())
        })
        .target(Target::OtherHand),
        "CORE_ETC_111" => Card::default().on(Window::End, TopSpellForOpponent),
        "CORE_BOT_256" => Card::play(SummonForHand),
        "EDR_264" => Card::script(|g, Play { i, .. }| {
            if g.p[i].board.len() < 7 {
                let c = g.pick("cycle2", 1, true)?[0];
                let x = g.alloc(c)?;
                g.e[x].flags |= TAUNT;
                g.recruit(i, i, x, usize::MAX)?;
            }
            g.imbue(i)
        }),
        "JAIL_878" => Card::default().on(Window::Death, FromPool("dog")),
        "JAIL_876" => Card::script(|g, Play { t, .. }| {
            g.e[t].extra_mut().granted_rattles.push(PoolPair("cycle4"));
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "EDR_465" => Card::default().on(Window::Death, DragonsForDeaths),
        "DINO_422" => Card::default().on(Window::Death, AttackWithBeasts),
        "CAP_105" => Card {
            before: ClassDiscover("pirate"),
            ..Card::play(SummonMany("CAP_107t", 2))
        },
        "CAP_102" => Card {
            before: Draw(2),
            ..Card::play(SummonMany("CAP_107t", 2))
        },
        "CAP_106" => Card::play(SummonMany("CAP_107t", 2)),
        "CAP_107" => Card::play(Gain("CAP_107t")),
        "CAP_107t" => Card::default().on(Window::End, CannonShots),
        "EDR_209" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::BuffOrSummon(3), id, vec![""; 2]);
            Ok(())
        }),
        "EDR_209t5" => Card::default(),
        "TLC_242" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::Stegodon, id, vec![""; 3]);
            Ok(())
        }),
        _ => spells::definition(name),
    }
}

impl Duel {
    pub(super) fn follow_hand(&mut self, i: Seat, id: Id, effect: Effect) -> Checked {
        use Effect::*;
        match effect {
            FollowGhost => {
                self.spawn_by_card(i, i, "CAP_802t", usize::MAX)?;
            }
            FollowFuse => {
                let mut targets = self.characters(1 - i);
                targets.sort_unstable();
                let x = targets[self.rng.below(targets.len())];
                let n = if self.e[id].f.kind == "spell" {
                    self.spell(i, 2)
                } else {
                    2
                };
                self.ability_damage(i, id, x, n);
                self.deaths()?;
            }
            FollowEvidence => {
                if self.p[1 - i].deck.len() < 99 {
                    let x = self.alloc("CAP_400t2t")?;
                    let k = self.rng.below(self.p[1 - i].deck.len() + 1);
                    self.p[1 - i].deck.insert(k, x);
                }
            }
            FollowFootsteps => {
                // A follow-up uses the played minion as its actual discovery source.
                let mut pool =
                    book().pools[format!("footsteps{}", self.role(i) + 1).as_str()].clone();
                pool.retain(|&c| c != self.e[id].name());
                let options = self.pick_from(pool, 3);
                self.names(Choice::FollowDiscovery, id, options);
                return Ok(());
            }
            _ => unreachable!(),
        }
        // The Python hand grant checks available mana, independent of valid targets.
        let candidates: Vec<_> = self.p[i]
            .hand
            .iter()
            .copied()
            .filter(|&x| {
                (effect != FollowFuse || self.e[x].tribe("pirate"))
                    && self.cost(i, x) <= self.p[i].mana
            })
            .collect();
        if !candidates.is_empty() {
            let target = candidates[self.rng.below(candidates.len())];
            self.p[i].follow.push((target, effect));
        }
        Ok(())
    }
    pub(super) fn informant_class(&self, i: Seat, id: Id) -> usize {
        let name = self.e[id].extra().stored.unwrap_or(self.class_name(i));
        book()
            .discovery_classes
            .iter()
            .position(|&c| c == name)
            .expect("exported class")
    }
    pub(super) fn lifesource(&mut self, i: Seat, id: Id, first: bool) -> Checked {
        let options = self.pick(&format!("lifesource{}", self.role(i) + 1), 3, false)?;
        self.offer_for(
            i,
            Choice::LifeSource(first),
            id,
            options.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(super) fn discover(&mut self, i: Seat, id: Id, key: &str) -> Checked {
        let cards = self.pick(key, 3, false)?;
        self.offer_for(
            i,
            Choice::Gain(0, false),
            id,
            cards.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }
    pub(super) fn beast_attack(&mut self, i: Seat, id: Id, order: i32) -> Checked {
        if self.p[i].board.contains(&id)
            && self.e[id].order == order
            && self.e[id].hp > 0
            && self.e[id].dormant == 0
        {
            let mut targets = self.characters(1 - i);
            targets.retain(|&x| self.e[x].hp > 0);
            if !targets.is_empty() {
                let t = targets[self.rng.below(targets.len())];
                self.combat(i, id, t)?;
            }
        }
        Ok(())
    }
}
