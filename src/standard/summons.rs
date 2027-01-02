//! Fixed summon groups, their actual tokens and follow-up effects.
use super::*;

// CAP_806 freezes successful death references before any new summons.
// Picks consume one death, even when several share a face. Combat starts
// only after the last entry and its listeners have settled.
#[derive(Clone, Default)]
pub(super) struct Returns {
    deaths: Vec<usize>,
    skip_attack: bool,
    copies: Option<(Name, usize)>,
    entered: Vec<(Id, i32)>,
}

impl Returns {
    pub(super) fn without_attack(deaths: Vec<usize>) -> Self {
        Self {
            deaths,
            skip_attack: true,
            ..Self::default()
        }
    }
    pub(super) fn advance(mut self: Box<Self>, g: &mut Duel, i: Seat) -> Checked {
        if g.p[i].board.len() < 7 && (self.copies.is_some() || !self.deaths.is_empty()) {
            let (name, n) = self.copies.take().unwrap_or_else(|| {
                let death = self.deaths.remove(g.rng.below(self.deaths.len()));
                (g.p[i].deaths[death].name, g.summon_quantity(i))
            });
            let x = g.spawn(i, name, usize::MAX)?;
            if !self.skip_attack {
                self.entered.push((x, g.e[x].order));
            }
            if n > 1 {
                self.copies = Some((name, n - 1));
            }
            g.reactions.push_back(Reaction::ReturnReborn(i, self));
        } else {
            for (x, order) in self.entered {
                g.reactions
                    .push_back(Reaction::AttackEnemyMinion(i, x, order));
            }
        }
        Ok(())
    }
}

impl Piece {
    pub(super) fn tick_dormancy(&mut self, turn: i32) {
        if self.dormant > 0 && self.dormant != INDEFINITE_DORMANCY {
            self.dormant -= 1;
            if self.dormant == 0 {
                self.entered = turn;
            }
        }
    }
}

impl Duel {
    pub(super) fn scramble_group(
        &mut self,
        i: Seat,
        mut entries: Vec<(Id, i32)>,
        next: Option<Name>,
    ) -> Checked {
        if let Some(token) = next {
            self.reactions.push_back(Reaction::SummonGroup {
                owner: i,
                reward: reactions::GroupReward::Scramble(None),
                token,
                remaining: 1,
                copies_left: 0,
                entries,
            });
            return Ok(());
        }
        // Only actual deliveries from these two requests participate. Keep dormant
        // values in the shuffle, but never write through an inactive body.
        entries.retain(|&(x, order)| self.e[x].order == order && self.p[i].board.contains(&x));
        let mut values = Vec::with_capacity(2 * entries.len());
        for &(x, _) in &entries {
            values.extend([self.attack(i, x), self.e[x].hp]);
        }
        self.rng.shuffle(&mut values);
        for ((x, _), pair) in entries.into_iter().zip(values.chunks_exact(2)) {
            if self.e[x].dormant == 0 && self.e[x].hp > 0 {
                self.set_stats(x, pair[0], pair[1]);
            }
        }
        Ok(())
    }

    pub(super) fn summon_then(
        &mut self,
        owner: Seat,
        token: Name,
        count: u8,
        reward: reactions::GroupReward,
    ) {
        self.reactions.push_back(Reaction::SummonGroup {
            owner,
            reward,
            token,
            remaining: count,
            copies_left: 0,
            entries: Vec::new(),
        });
    }
}

impl Duel {
    // Charge once per original pick. Copies advance placement by the number
    // delivered, even when a summoned minion immediately leaves the board.
    pub(super) fn summon_budget(
        &mut self,
        i: Seat,
        source: Id,
        left: i32,
        mechs: bool,
        pos: usize,
    ) -> Checked {
        if self.p[i].board.len() >= 7 {
            return Ok(());
        }
        let key = if mechs && left == 4 && self.e[source].name() == "BE_900" {
            "mech_original4".to_string()
        } else if mechs {
            format!("mech_worth{left}")
        } else {
            format!("worth{left}")
        };
        let Some(&name) = self.pick(&key, 1, true)?.first() else {
            return Ok(());
        };
        let rest = left - book().faces[name].cost;
        self.summon_then(
            i,
            name,
            1,
            reactions::GroupReward::Budget {
                source,
                rest,
                mechs,
                pos,
            },
        );
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Card {
    use Effect::*;
    let death = |body| Card::default().on(Window::Death, body);
    match name {
        "CAP_806" => Card::script(|g, Play { i, .. }| {
            let mut deaths = g.p[i].reborn_deaths.clone();
            deaths.sort_unstable();
            if !deaths.is_empty() {
                g.reactions.push_back(Reaction::ReturnReborn(
                    i,
                    Box::new(Returns {
                        deaths,
                        ..Returns::default()
                    }),
                ));
            }
            Ok(())
        }),
        "TLC_482" => Card::script(|g, Play { i, id, .. }| {
            let twice = std::mem::take(&mut g.p[i].next_kindred);
            let repeats = if g.qualifies_kindred(i, id) {
                1 + u8::from(twice)
            } else {
                0
            };
            g.summon_then(
                i,
                "TLC_249",
                2,
                reactions::GroupReward::TriggerFriendly("TLC_249", repeats),
            );
            Ok(())
        }),
        "TLC_831" => death(HatchThief),
        "TLC_831t" | "TSC_029t" | "TSC_029t2" => Card::default(),
        "TSC_029" => Card::default().on(Window::MechAttack, EnemyDamage(1, true)),
        "TSC_030" => Card::default().on(Window::AfterAttack, Dredge),
        "TSC_030t2" => Card::default().on(Window::AfterAttack, Draw(1)),
        "JAIL_940" => Card::play(HistoricalRattles(1)),
        "TLC_106" => Card::play(HistoricalRattles(5)),
        "TIME_443t" | "TIME_443t2" | "TLC_903t" | "AV_337t" | "BAR_035t" | "BOT_102t"
        | "EX1_131t" | "EX1_506a" | "CS2_065" | "RLK_063t" | "SW_429t" | "TSC_076t3"
        | "TSC_076t2" | "TSC_076t" | "DINO_130t" | "GVG_079" | "TIME_873t" | "TLC_237t"
        | "TLC_443t" | "TLC_468t1" | "TLC_468t2" => Card::default(),

        "FP1_028" => Card::default().on(Window::RattleSummoned, Effect::BuffSelf(1, 1)),
        "BT_727" => Card {
            mirror_to_hero: true,
            ..Card::default()
        },
        "TIME_711" => Card::script(|g, Play { i, id, .. }| {
            let bonus = i32::from(g.e[id].combo_active);
            for c in g.pick("past_one", 2, true)? {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let x = g.alloc(c)?;
                g.buff(x, bonus, 0);
                g.recruit(i, i, x, usize::MAX)?;
            }
            Ok(())
        }),
        "DINO_430" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("taka", 3, false)?;
            g.names(Choice::DiscoverForDeath(g.e[id].order), id, options);
            Ok(())
        })
        .on(Window::Death, SummonDiscoveries),
        "TIME_024" => Card::script(|g, Play { id, .. }| {
            g.e[id].attack_due = g.turn + 2;
            Ok(())
        })
        .on(Window::Start, SetMaxAttack),
        "END_002" => death(EquipOrBuff),
        "CORE_AV_337" => death(SummonMany("AV_337t", 2)),
        "CORE_LOOT_368" | "LOOT_368" => death(SummonMany("CS2_065", 3)),
        "AV_309t" | "DMF_533t" | "BT_304t" | "BT_728t" | "TOY_914t" | "VAC_943t" | "BT_159t"
        | "DAL_751t" | "DMF_247t" | "BT_352t" => Card::default(),
        "AV_309" => death(SummonAtSource("AV_309t")),
        "DMF_533" => death(SummonPair("DMF_533t")),
        "BT_304" => death(SummonAtSource("BT_304t")),
        "BT_728" => death(SummonAtSource("BT_728t")),
        "TOY_914" => death(SummonPair("TOY_914t")),
        "VAC_943" => death(SummonOwnTurn("VAC_943t")),
        "BOT_224" | "REV_244" => Card::play(CopySelf),
        "REV_244t" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "DAL_751" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                while g.p[side].board.len() < 7 {
                    g.spawn_by_card(i, side, "DAL_751t", usize::MAX)?;
                }
            }
            Ok(())
        }),
        "BT_159" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                g.spawn_by_card(i, 1 - i, "BT_159t", usize::MAX)?;
            }
            Ok(())
        }),
        "DINO_130" => death(SummonAndBuff("DINO_130t")),
        "TIME_017" => death(Summon("GVG_079")),
        "TLC_237" => death(SummonMany("TLC_237t", 4)),
        "TLC_443" => death(Summon("TLC_443t")),
        "TLC_468" => death(SummonGroup(&["TLC_468t1", "TLC_468t2"])),
        "JAIL_376" => death(DamagedAllies),
        "CORE_EX1_506" => Card::play(Summon("EX1_506a")),
        "CORE_EX1_131" => Card::script(|g, Play { i, .. }| {
            if g.p[i].played > 1 {
                g.spawn_by_card(i, i, "EX1_131t", usize::MAX)?;
            }
            Ok(())
        }),
        "CORE_TSC_076" => Card::play(SummonGroup(&["TSC_076t3", "TSC_076t2", "TSC_076t"])),
        "CORE_SW_429" => Card::play(SummonMany("SW_429t", 2)).hand(HandAction::Trade),
        "CORE_BOT_451" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, SummonMany("BOT_102t", 2), usize::MAX)?;
            g.overload(i, 1);
            Ok(())
        }),
        "TIME_873" => Card::script(|g, Play { i, id, .. }| {
            g.gain_armor(i, 10);
            g.perform(1 - i, id, SummonMany("TIME_873t", 2), usize::MAX)
        }),
        "TLC_902" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                g.gain(i, "TLC_630t")?;
            }
            Ok(())
        }),
        "CORE_BAR_801" | "TLC_630t" | "CORE_SW_088" | "CORE_RLK_063" => {
            Card::script(|g, Play { i, id, t, .. }| {
                let (amount, body) = match g.e[id].name() {
                    "CORE_BAR_801" => (1, Summon("BAR_035t")),
                    "TLC_630t" => (2, Summon("TLC_903t")),
                    "CORE_SW_088" => (3, SummonMany("CS2_065", 2)),
                    _ => (5, Summon("RLK_063t")),
                };
                g.ability_damage(i, id, t, g.spell(i, amount));
                g.deaths()?;
                if g.e[id].name() == "CORE_RLK_063" {
                    for x in g.minions(1 - i) {
                        g.apply_freeze(x);
                    }
                }
                g.perform(i, id, body, usize::MAX)
            })
            .target(Target::SpellCharacter)
        }
        "TIME_443" => Card::script(|g, Play { i, .. }| {
            let mut group = Vec::with_capacity(2);
            for name in ["TIME_443t", "TIME_443t2"] {
                g.spawn_group(i, i, name, usize::MAX, |_, x| {
                    group.push(x);
                    Ok(())
                })?;
            }
            if !g.p[i].deck.iter().any(|&x| g.e[x].f.kind == "minion") {
                for x in group {
                    g.reactions.push_back(Reaction::Effect(i, x, AttackLowest));
                }
                g.flush()?;
            }
            Ok(())
        }),
        "CORE_CATA_002" => Card::script(|g, Play { i, .. }| {
            let history = &g.p[i].deaths;
            if g.p[i].board.len() < 7 {
                if let Some(max) = history.iter().map(|f| f.cost).max() {
                    let choices: Vec<_> = history
                        .iter()
                        .filter(|f| f.cost == max)
                        .map(|f| f.name)
                        .collect();
                    let name = choices[g.rng.below(choices.len())];
                    g.spawn_by_card(i, i, name, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "EDR_238" => Card::script(|g, Play { i, .. }| {
            // Python selects a distinct card, then one of its actual deaths.
            // Keep first-death order and both draws, even for singleton groups.
            let mut groups = g.distinct_deaths(i, |f| f.cost >= 8);
            while g.p[i].board.len() < 7 && !groups.is_empty() {
                let (name, total) = groups.remove(g.rng.below(groups.len()));
                g.rng.below(total);
                g.spawn_by_card(i, i, name, usize::MAX)?;
            }
            Ok(())
        }),
        "DINO_136t" => Card::default(),
        "DINO_136" => Card::script(
            |g,
             Play {
                 i, hand_neighbors, ..
             }| {
                let edge = hand_neighbors.is_some_and(|pair| pair.contains(&0));
                for _ in 0..3 {
                    g.spawn_group(i, i, "DINO_136t", usize::MAX, |g, x| {
                        if edge {
                            g.e[x].immune_attack_turn = g.turn;
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            },
        ),
        "CATA_569" => Card::script(|g, Play { i, id, .. }| {
            for pool in ["cycle3", "cycle2", "cycle1"] {
                g.perform(i, id, FromPool(pool), usize::MAX)?;
            }
            g.overload(i, 1);
            Ok(())
        }),
        "JAIL_892" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 t,
                 hand_neighbors,
                 ..
             }| {
                let count = 1 + usize::from(hand_neighbors.is_some_and(|pair| pair.contains(&0)));
                for _ in 0..count {
                    if g.e[t].hp > 0 && (g.p.iter().any(|p| p.hero == t || p.board.contains(&t))) {
                        g.ability_damage(i, id, t, g.spell(i, 2));
                        g.deaths()?;
                    }
                    let name = g.pick("cosmic", 1, true)?[0];
                    let x = g.alloc(name)?;
                    let k = g.rng.below(g.p[i].deck.len() + 1);
                    g.p[i].deck.insert(k, x);
                    g.shuffled_card(i, x);
                    g.note_shuffle(i);
                }
                Ok(())
            },
        )
        .target(Target::SpellCharacter),
        "TIME_002" => Card::script(|g, Play { i, .. }| {
            for c in g.pick(&format!("wizard{}", g.role(i) + 1), 2, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        })
        .rewind(),
        "BE_721" => Card::play(Draw(2)),
        "JAIL_446" => Card::play(GrantKiss),
        "CATA_206" => Card::default(),
        "CORE_ULD_178" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::ChooseTwoKeywords, id, vec![""; 4]);
            Ok(())
        }),
        "CS2_101t" => Card::default(),
        "MEND_800" => death(RecruitBonus(1, 0)),
        "MEND_801" => Card::default().on(Window::OwnShieldLost, RecruitBonus(0, 1)),
        "MEND_802" | "MEND_900" => Card::script(|g, Play { i, id, .. }| {
            let shield = g.e[id].name() == "MEND_802";
            for _ in 0..if shield { 2 } else { 4 } {
                if g.p[i].board.len() >= 7 {
                    break;
                }
                let x = g.alloc("CS2_101t")?;
                if shield {
                    g.e[x].flags |= SHIELD;
                }
                g.recruit(i, i, x, usize::MAX)?;
            }
            if !shield {
                for _ in 0..4 {
                    g.gain(i, "CS2_101t")?;
                }
            }
            Ok(())
        }),
        "CORE_LOOT_309" | "LOOT_309" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 6);
            if g.p[i].board.len() < 7 {
                let pool: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].f.cost <= 4)
                    .collect();
                if !pool.is_empty() {
                    let x = pool[g.rng.below(pool.len())];
                    g.p[i].deck.retain(|&y| y != x);
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "CORE_SCH_181" => Card::script(|g, Play { i, .. }| {
            for hand in [true, false] {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let zone = if hand {
                    &mut g.p[i].hand
                } else {
                    &mut g.p[i].deck
                };
                let choices: Vec<_> = zone
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &x)| {
                        let e = &g.e[x];
                        (e.f.kind == "minion" && e.tribe("demon")).then_some(k)
                    })
                    .collect();
                if !choices.is_empty() {
                    let x = zone.remove(choices[g.rng.below(choices.len())]);
                    g.recruit(i, i, x, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "TIME_EVENT_301" => Card::script(|g, Play { i, id, .. }| {
            let waves = 1 + g.p[i]
                .hand
                .iter()
                .filter(|&&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
                .count();
            g.dragon_waves(i, id, waves)
        }),
        "TIME_038" => Card {
            rewind_retries: 3,
            ..Card::script(|g, Play { i, .. }| {
                for name in g.pick("clock", 2, true)? {
                    g.spawn_by_card(i, i, name, usize::MAX)?;
                }
                Ok(())
            })
        },
        "BE_852" => Card::script(|g, Play { i, .. }| {
            g.order += 1;
            g.p[i].ammunae.push(g.order);
            Ok(())
        }),
        "TLC_841" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "minion" {
                    let original = g.e[x].physical_copy();
                    g.e[x] = Piece {
                        starting_owner: g.e[x].starting_owner,
                        face_replaced: true,
                        cost_origin: g.order,
                        ..Piece::new(book().face("TLC_841t")?)
                    };
                    g.e[x].extra_mut().stored_material = Some(std::sync::Arc::new(original));
                }
            }
            Ok(())
        }),
        "TLC_841t" => death(ReleaseJar),
        "BE_733" | "CATA_151t" | "CATA_151t1" | "CATA_432" | "CATA_465t" | "RLK_118t3"
        | "RLK_008t" | "RLK_061t" | "EX1_383t" => Card::default(),
        "BE_560" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].armor >= 10 {
                g.buff(id, 4, 4);
            }
            Ok(())
        }),
        "TIME_715" => Card::play(Draw(2)),
        "JAIL_514" => Card::play(Draw(3)),
        "CATA_151" => Card {
            hero_wind: true,
            ..Card::default()
        },
        "CATA_432t1" => death(LoseHead(TAUNT)),
        "CATA_432t2" => death(LoseHead(DRAIN)),
        "CATA_432t3" => death(LoseHead(ELUSIVE)),
        "CATA_432t4" => death(LoseHead(SHIELD)),
        "CORE_EX1_383" | "EX1_383" => death(Equip("EX1_383t")),
        "EDR_978" => death(BottomCopy),
        "DINO_421" => death(BuffStored(3)),
        "EDR_891" => death(RevivePair(false)),
        "EDR_892" => death(RevivePair(true)),
        "DINO_401" => Card {
            on_minion_attack: cards::Contact::Others,
            ..Card::default()
        },
        "FIR_953" => Card::default().on(Window::AttackedMinion, SplitAttack),
        "CORE_OG_218" => Card {
            attack_bonus: cards::AttackBonus::Damaged(3),
            ..Card::default()
        },
        "CORE_EX1_414" | "EX1_414" => Card {
            attack_bonus: cards::AttackBonus::Damaged(6),
            ..Card::default()
        },
        "TLC_253" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::default()
        }
        .on(Window::Start, GrowOrWake),
        "BOT_443" => death(DemonHandBuff),
        "WORK_015" => death(DiscountHandMinion(6)),
        "CORE_BT_156" | "BT_156" | "EDR_979" | "TIME_046" | "TIME_063" | "BT_127" | "BT_305"
        | "TOY_647" | "BT_004" | "BT_121" | "BT_258" | "BT_934" | "BT_211" | "EDR_840t"
        | "EDR_840t1" | "EDR_840t2" => {
            let c = Card {
                dormant_turns: match name {
                    "TIME_063" => 5,
                    "TIME_046" | "EDR_840t2" => 3,
                    "EDR_840t1" => 1,
                    _ => 2,
                },
                ..Card::default()
            };
            match name {
                "EDR_979" => c.on(Window::End, ArmorDraw(3)),
                "BT_127" => c.on(Window::Awaken, DiscountHandMinion(5)),
                "EDR_840t" => c.on(Window::Awaken, HeroAttack(3)),
                "BT_305" => c.on(Window::Awaken, BuffHand(2, 2)),
                "BT_004" => c.on(Window::Awaken, EnemyDamage(2, false)),
                "BT_121" => c.on(Window::Awaken, Equip("CS2_106")),
                "BT_934" => c.on(Window::Awaken, SplitEnemy(10)),
                "BT_211" => c.on(Window::Awaken, AttackRandom(false)),
                "TOY_647" => c.on(Window::End, EnemyDamage(3, true)),
                _ => c,
            }
        }
        "CATA_494" => Card::default(),
        "CORE_UNG_928" => Card {
            attack_bonus: cards::AttackBonus::EnemyTurn(2),
            ..Card::default()
        },
        "TLC_605" => Card {
            attack_bonus: cards::AttackBonus::EnemyTurn(6),
            ..Card::default()
        },
        "CORE_RLK_506" | "RLK_060" => Card::script(|g, Play { i, id, .. }| {
            let (token, count) = if g.rule_name(id) == "CORE_RLK_506" {
                ("RLK_061t", 6)
            } else {
                ("RLK_008t", 5)
            };
            let n = g.p[i].corpses.min(count).min(7 - g.p[i].board.len() as i32);
            g.spend_corpses(i, n);
            g.perform(i, id, SummonMany(token, n as usize), usize::MAX)
        }),
        "CATA_465" | "CORE_RLK_118" => Card::script(|g, Play { i, id, .. }| {
            let (token, count, cost, keyword) = if g.e[id].name() == "CATA_465" {
                ("CATA_465t", 5, 8, RUSH)
            } else {
                ("RLK_118t3", 2, 4, REBORN)
            };
            let mut summoned = vec![];
            for _ in 0..count {
                g.spawn_group(i, i, token, usize::MAX, |_, x| {
                    summoned.push(x);
                    Ok(())
                })?;
            }
            if g.spend_corpses(i, cost) {
                for x in summoned {
                    g.e[x].flags |= keyword;
                }
            }
            Ok(())
        }),
        "END_037" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("dragon", 7 - g.p[i].board.len(), true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            let hero = g.p[i].hero;
            g.heal(i, hero, g.e[hero].max);
            g.p[i].skip_turns += 1;
            Ok(())
        }),
        "TIME_872" => Card::play(FillOpponent),
        "END_034" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, RandomDestroy, usize::MAX)?;
            g.deaths()?;
            let mut locations: Vec<_> = g.p[1 - i]
                .board
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "location" && g.e[x].dur > 0)
                .collect();
            if !locations.is_empty() {
                locations.sort_unstable();
                let x = locations[g.rng.below(locations.len())];
                g.destroy_location(1 - i, x)?;
            }
            g.break_weapon(1 - i);
            Ok(())
        }),
        "CS3_020" => Card {
            follow_hero: true,
            ..Card::default()
        },
        "TLC_811" => Card {
            share_health: true,
            ..Card::default()
        },
        "DINO_132" => Card::default().on(Window::End, RandomHit(5)),
        "CORE_AT_123" | "AT_123" => death(DragonBlast),
        "EDR_494" => Card::default().on(Window::End, ConsumeDeckMinion),
        "TLC_432" => Card::script(|g, Play { i, id, .. }| {
            let choices: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| {
                    let e = &g.e[x];
                    e.f.kind == "minion" && e.f.printed_death && e.local_cost() <= 3
                })
                .collect();
            if !choices.is_empty() {
                let x = choices[g.rng.below(choices.len())];
                g.p[i].deck.retain(|&v| v != x);
                g.draw_id(i, x);
                if g.p[i].hand.contains(&x)
                    && g.p[i]
                        .previous_tribes
                        .iter()
                        .any(|&t| t == "all" || g.e[id].tribe(t))
                {
                    g.e[x].set_cost(0);
                }
            }
            Ok(())
        }),
        "CS2_119" | "CS2_120" | "CS2_125" | "CS2_127" | "CS2_169" | "CS2_171" | "CS2_172"
        | "DMF_190" | "DRG_065" | "DRG_066" | "EX1_017" | "EX1_170" | "GIL_143" | "GIL_562"
        | "GVG_071" | "ICC_023" | "ICC_419" | "ICC_905" | "LEG_CS3_037" | "LOOT_125"
        | "LOOT_258" | "OG_325" | "OG_326" | "UNG_808" | "UNG_814" => Card::default(),
        "TSC_647" => Card {
            dormant_turns: 1,
            ..Card::default()
        },
        "TSC_065" => Card {
            cannot_attack: true,
            ..Card::default()
        },
        "AV_128" => Card::default().on(Window::FireFinished, Effect::ThawMammoth),
        "TIME_042" => Card::script(|g, Play { i, id, .. }| {
            for &x in &g.p[i].hand {
                g.reactions
                    .push_back(Reaction::Effect(i, x, Effect::DiscardCaptured));
            }
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::Gain("TIME_042t")));
            Ok(())
        }),
        "TIME_042t" => Card::script(|g, Play { i, t, .. }| {
            g.buff(t, 1, 1);
            g.gain(i, "TIME_042t")?;
            Ok(())
        })
        .target(Target::SpellMinion),
        "BRM_004" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id)
                && g.p[i]
                    .hand
                    .iter()
                    .any(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
            {
                g.buff(id, 0, 2);
            }
            Ok(())
        }),
        "SCH_312" => Card::play(NextPowerFree),
        "TOY_386" => Card::script(|g, Play { i, id, .. }| {
            let dragons: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].tribe("dragon"))
                .collect();
            if !dragons.is_empty() {
                let x = dragons[g.rng.below(dragons.len())];
                g.e[x].gain_stats(1, 1);
                if g.living(i, id) {
                    g.buff(id, 1, 1);
                }
            }
            Ok(())
        }),
        "AT_097" | "BT_701" | "CS1_042" | "CS2_168" | "DRG_239" | "EX1_008" | "EX1_010"
        | "EX1_405" | "GIL_558" | "ICC_038" | "ICC_220" | "KAR_300" | "LOE_010" | "LOOT_117"
        | "SCH_137" | "ULD_723" => Card::default(),
        "WC_803" | "ETC_359" => Card::script(|g, Play { i, id, .. }| {
            let p = &g.p[i];
            let active = if g.rule_name(id) == "WC_803" {
                p.healed_turn == g.turn
            } else {
                p.owed > 0 || p.locked > 0
            };
            if active {
                let spells: Vec<_> = p
                    .deck
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell")
                    .collect();
                let options = g.distinct_copies(&spells, false);
                g.offer_for(i, Choice::TakeFromDeck, id, options);
            }
            Ok(())
        }),
        "RLK_921" => Card::play(OwnHeroDamage(2)),
        "ETC_358" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i).into_iter().all(|x| x == id) {
                g.gain(i, "ETC_358")?;
            }
            Ok(())
        }),
        "BAR_873" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "holy");
            Ok(())
        }),
        "DRG_035" => Card::play(GivePair("DRG_035t", false)),
        "AV_114" => Card::script(|g, Play { i, .. }| {
            let mut spells: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            if let Some(cost) = spells.iter().map(|&x| g.cost(i, x)).max() {
                spells.retain(|&x| g.cost(i, x) == cost);
                let x = spells[g.rng.below(spells.len())];
                g.e[x].discount += 1;
            }
            Ok(())
        }),
        "BOT_079" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 1, 1);
            }
            Ok(())
        })
        .target(Target::FriendlyMech),
        "DED_503" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].hero_hit_turn == g.turn {
                g.ability_damage(i, id, t, g.p[i].hero_damage);
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "AT_105" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.ability_damage(i, id, id, 3);
            }
            Ok(())
        }),
        "BOT_447" => Card {
            before: OwnHeroDamage(5),
            ..Card::play(Armor(5))
        },
        "TRL_348" => Card::play(Gain("TRL_348t")),
        "DAL_544" => Card::script(|g, Play { i, .. }| {
            for x in g.characters(i) {
                g.heal(i, x, 2);
            }
            Ok(())
        }),
        "ETC_102" => Card::script(|g, Play { i, .. }| {
            let x = g.p[i].weapon;
            if x != 0 {
                g.e[x].dur += 1;
            }
            Ok(())
        }),
        "SCH_133" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "SCH_311" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.e[x].flags |= RUSH;
                }
            }
            Ok(())
        }),
        "SW_067" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].flags |= TAUNT;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "YOP_032" => Card::script(|g, Play { i, .. }| {
            g.gain_armor(i, 4);
            g.gain_armor(1 - i, 4);
            Ok(())
        }),
        "WON_062" | "GVG_009" => Card::script(|g, Play { i, id, .. }| {
            for j in [i, 1 - i] {
                g.ability_damage(i, id, g.p[j].hero, 3);
            }
            Ok(())
        }),
        "CS3_008" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextWeapon);
            Ok(())
        }),
        "GIL_580" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(RUSH));
            Ok(())
        }),
        "AV_308" => Card::script(|g, Play { i, id, .. }| {
            let options = g.p[i]
                .hand
                .iter()
                .filter_map(|&x| {
                    let e = &g.e[x];
                    (e.f.kind == "spell" && e.f.school == "fel").then_some((e.name(), x))
                })
                .collect();
            g.offer_for(i, Choice::CopyHeldSpell, id, options);
            Ok(())
        }),
        "BOT_283" => Card::script(|g, Play { i, id, .. }| {
            let bonus = 2 * (g.p[i].extra().hoppers - 1).max(0);
            if g.living(i, id) {
                g.buff(id, bonus, bonus);
            }
            Ok(())
        }),
        "LOE_076" => Card::script(|g, Play { i, id, .. }| {
            let current = g.e[g.p[i].power].name();
            let mask = book().card_roles.get(current).copied().unwrap_or(0);
            let options = book()
                .classes
                .iter()
                .enumerate()
                .filter_map(|(role, class)| {
                    (class.power != current && mask & (1 << role) == 0).then_some(class.power)
                })
                .collect();
            let picks = g.pick_from(options, 3);
            g.names(Choice::BasicPower, id, picks);
            Ok(())
        }),
        "TSC_908" => Card::script(|g, Play { i, .. }| {
            // Bottommost comes to hand first. The old hand goes back in
            // left-to-right order without drawing, shuffling or triggering fatigue.
            let hand = std::mem::take(&mut g.p[i].hand);
            let count = g.p[i].deck.len().saturating_sub(hand.len());
            let incoming = g.p[i].deck.split_off(count);
            for x in hand {
                g.retire_hand_entry(i, x);
                g.e[x].known = false;
                g.e[x].mirror = false;
                g.p[i].deck.push(x);
            }
            for x in incoming.into_iter().rev() {
                g.give(i, x);
            }
            Ok(())
        }),
        _ => generation::definition(name),
    }
}

use reactions::GroupReward;
impl Duel {
    pub(super) fn advance_group(
        &mut self,
        owner: Seat,
        reward: GroupReward,
        token: Name,
        remaining: u8,
        copies_left: usize,
        mut entries: Vec<(Id, i32)>,
    ) -> Checked {
        // Freeze the multiplier once per original request. Resolve each
        // entry's listeners before checking room for its next copy.
        let (remaining, copies) = if copies_left == 0 {
            (remaining - 1, self.summon_quantity(owner))
        } else {
            (remaining, copies_left)
        };
        let pos = match reward {
            GroupReward::Budget { pos, .. } | GroupReward::Forge(pos) => {
                pos.saturating_add(entries.len())
            }
            _ => usize::MAX,
        };
        let x = if let GroupReward::Soldier(n) | GroupReward::Spire(n) = reward {
            if self.p[owner].board.len() >= 7 {
                0
            } else {
                let x = self.alloc(token)?;
                self.set_stats(x, i64::from(n), i64::from(n));
                self.summon(owner, x, pos)?;
                self.deaths()?;
                x
            }
        } else {
            if matches!(reward, GroupReward::Rush) && self.p[owner].board.len() < 7 {
                let x = self.alloc(token)?;
                self.e[x].flags |= RUSH;
                self.summon(owner, x, pos)?;
                self.deaths()?;
                x
            } else {
                self.spawn(owner, token, pos)?
            }
        };
        if x != 0 {
            entries.push((x, self.e[x].order));
            if matches!(reward, GroupReward::Spire(_) | GroupReward::AttackEnemy) {
                self.reactions
                    .push_back(Reaction::AttackEnemyMinion(owner, x, self.e[x].order));
            }
        }
        if x != 0 && (remaining > 0 || copies > 1) {
            self.reactions.push_back(Reaction::SummonGroup {
                owner,
                reward,
                token,
                remaining,
                copies_left: copies - 1,
                entries,
            });
        } else {
            self.reactions
                .push_back(Reaction::RewardGroup(owner, entries, reward));
        }

        Ok(())
    }
    pub(super) fn finish_group(
        &mut self,
        owner: Seat,
        entries: Vec<(Id, i32)>,
        reward: GroupReward,
    ) -> Checked {
        match reward {
            GroupReward::None | GroupReward::Rush => {}
            GroupReward::FullBoardBuff => {
                if self.p[owner].board.len() == 7 {
                    for x in self.minions(owner) {
                        self.buff(x, 1, 1);
                    }
                }
            }
            GroupReward::Plague => {
                if !entries.is_empty() && self.minions(owner).len() < self.minions(1 - owner).len()
                {
                    self.summon_then(owner, "ICC_832t4", 1, GroupReward::Plague);
                }
            }
            GroupReward::ArborUp => {
                for x in self.minions(owner) {
                    self.buff(x, 2, 1);
                }
            }
            GroupReward::TauntBuff => {
                for x in self.minions(owner) {
                    self.buff(x, 2, 4);
                    self.e[x].flags |= TAUNT;
                }
            }
            GroupReward::DiscoverOnly => {
                if let Some(&(x, entry)) = entries.first() {
                    if self.e[x].order == entry && self.living(owner, x) {
                        self.note_discovery(owner, x);
                    }
                }
            }
            GroupReward::Discovered { freeze } => {
                // Only the first actual delivery receives the post-summon effect.
                if let Some(&(x, entry)) = entries.first() {
                    if self.e[x].order == entry && self.living(owner, x) && self.e[x].dormant == 0 {
                        if freeze {
                            self.freeze_target(x);
                        } else {
                            self.set_stats(x, 10, 10);
                        }
                        self.note_discovery(owner, x);
                    }
                }
            }
            GroupReward::Scramble(next) => {
                self.scramble_group(owner, entries, next)?;
                self.deaths()?;
            }
            GroupReward::Budget {
                source,
                rest,
                mechs,
                pos,
            } => {
                if rest > 0 && !entries.is_empty() {
                    self.reactions.push_back(Reaction::SummonBudget(
                        owner,
                        source,
                        rest,
                        mechs,
                        pos.saturating_add(entries.len()),
                    ));
                }
            }
            GroupReward::TriggerFriendly(name, repeats) => {
                // Slagclaw includes Cinders already on the board.
                for _ in 0..repeats {
                    for x in self.minions(owner) {
                        if self.e[x].name() == name {
                            self.reactions.push_back(Reaction::TriggerRattle(
                                owner,
                                x,
                                self.e[x].order,
                            ));
                        }
                    }
                }
            }
            GroupReward::Treants => {
                let family = &book().treant_family;
                let n = self.p[owner]
                    .deaths
                    .iter()
                    .filter(|f| family.contains(f.name))
                    .count() as i32;
                if n > 0 {
                    for (x, order) in entries {
                        if self.living(owner, x) && self.e[x].order == order {
                            self.buff(x, n, n);
                        }
                    }
                }
            }
            GroupReward::Forge(_) => {
                let mut paid = false;
                for (x, order) in entries {
                    if self.e[x].order == order
                        && self.e[x].hp > 0
                        && self.p[owner].board.contains(&x)
                    {
                        if !paid {
                            if self.p[owner].armor < 3 {
                                break;
                            }
                            self.p[owner].lose_armor(3, self.turn);
                            paid = true;
                        }
                        self.buff(x, 3, 3);
                    }
                }
            }
            reward => {
                for (x, entered) in entries {
                    match reward {
                        GroupReward::Attack {
                            target,
                            order,
                            friendly_allowed,
                        } => self.reactions.push_back(Reaction::ForcedDuel(
                            owner,
                            x,
                            entered,
                            target,
                            order,
                            friendly_allowed,
                        )),
                        GroupReward::RandomAttack => self
                            .reactions
                            .push_back(Reaction::RandomAttack(owner, x, entered)),
                        GroupReward::Bonuses(count) if self.e[x].order == entered => {
                            for _ in 0..count {
                                self.grant_bonus(owner, x);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

impl Duel {
    pub(super) fn revive_matching(&mut self, i: Seat, effect: Effect) -> Checked {
        use Effect::{HighestUndead, ReviveTier};

        if self.p[i].board.len() < 7 {
            let mut eligible: Vec<_> = self.p[i]
                .deaths
                .iter()
                .copied()
                .filter(|f| {
                    f.kind == "minion"
                        && match effect {
                            ReviveTier(cost) => f.cost == cost,
                            _ => f.tribes.split(',').any(|t| matches!(t, "undead" | "all")),
                        }
                })
                .collect();
            if effect == HighestUndead {
                if let Some(high) = eligible.iter().map(|f| f.cost).max() {
                    eligible.retain(|f| f.cost == high);
                }
            }
            if !eligible.is_empty() {
                let face = eligible[self.rng.below(eligible.len())];
                self.spawn_group(i, i, face.name, usize::MAX, |g, x| {
                    if matches!(effect, ReviveTier(_)) {
                        g.e[x].flags |= REBORN;
                    }
                    Ok(())
                })?;
            }
        }

        Ok(())
    }
}

impl Duel {
    pub(super) fn revive_pair(&mut self, i: Seat, id: Id, high: bool) -> Checked {
        if self.p[i].board.len() < 7 {
            let candidates: Vec<_> = self.p[i]
                .deaths
                .iter()
                .filter(|f| {
                    f.printed_death
                        && if high {
                            f.cost >= 5 && f.name != self.e[id].name()
                        } else {
                            f.cost <= 4
                        }
                })
                .map(|f| f.name)
                .collect();
            if !candidates.is_empty() {
                let name = candidates[self.rng.below(candidates.len())];
                let x = self.spawn(i, name, usize::MAX)?;
                if x != 0 {
                    self.copy_current(i, x, usize::MAX)?;
                }
            }
        }

        Ok(())
    }
}

impl Duel {
    pub(super) fn dragon_waves(&mut self, i: Seat, id: Id, count: usize) -> Checked {
        for left in (0..count).rev() {
            let mut options = self.all();
            options.retain(|&x| x != id && self.e[x].hp > 0);
            if options.is_empty() {
                break;
            }
            let x = options[self.rng.below(options.len())];
            self.destroy_by(id, x);
            self.deaths()?;
            if self.wait.is_some() || !self.reactions.is_empty() {
                if left > 0 {
                    self.reactions.push_back(Reaction::DragonWaves(i, id, left));
                }
                break;
            }
        }
        Ok(())
    }

    pub(super) fn historical_rattles(&mut self, i: Seat, n: usize) -> Checked {
        // Sample separate deaths without replacement. Allocate every base
        // carrier up front, before any of the selected abilities runs.
        let eligible = self.p[i]
            .deaths
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind == "minion" && f.printed_death)
            .map(|(k, _)| k)
            .collect();
        for death in self.pick_from(eligible, n) {
            let name = self.p[i].deaths[death].name;
            let x = self.alloc(name)?;
            if name == "EDR_454t" {
                for &(k, index) in &self.p[i].extra().egg_deaths {
                    if k == death {
                        self.e[x]
                            .extra_mut()
                            .granted_rattles
                            .push(Effect::HatchStored(index));
                    }
                }
            } else if !self.e[x].f.has_printed_rattle() {
                return Err(5);
            }
            self.reactions
                .push_back(Reaction::Death(i, x, usize::MAX, [0, 0], self.order));
        }
        self.flush()?;

        Ok(())
    }
}

impl Duel {
    pub(super) fn reform_beetles(&mut self, i: Seat, id: Id) -> Checked {
        if !self.living(i, id) {
            return Ok(());
        }
        let forms = [
            "nythendra.reformed.1",
            "nythendra.reformed.2",
            "nythendra.reformed.3",
            "nythendra.reformed.4",
            "nythendra.reformed.5",
            "nythendra.reformed.6",
            "EDR_818",
        ];
        let board = &mut self.p[i].board;
        let mut pos = usize::MAX;
        let mut count = 0;
        let mut kept = 0;
        board.retain(|&x| {
            let e = &self.e[x];
            if e.name() == "EDR_818t" && e.hp > 0 && e.dormant == 0 {
                pos = pos.min(kept);
                count += 1;
                false
            } else {
                kept += 1;
                true
            }
        });
        self.spawn_by_card(i, i, forms[count - 1], pos)?;

        Ok(())
    }
}
