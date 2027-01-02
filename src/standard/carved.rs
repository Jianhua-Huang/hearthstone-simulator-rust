//! Spells belong to the individual carrier. Teaching never delivers the
//! discovered spell as an extra card or transfers it to another pupil.
use super::*;

pub(super) fn issue_spells(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    // The frozen past-spell list belongs to Toki, including copies played
    // by another class. Track the physical cards on the actual controller.
    let mut issued = [0; 3];
    // Sample with replacement before allocating anything. Repeated names
    // still need independent paid plays of the original physical cards.
    let names = g.pick("toki_mage", 3, true)?;
    if names.len() != issued.len() {
        return Err(5);
    }
    for (x, c) in issued.iter_mut().zip(names) {
        *x = g.gain(i, c)?;
    }
    g.p[i].extra_mut().issued_spells.push(issued);
    Ok(())
}

pub(super) fn teach(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    // Use reviewed class menus where available. For an unreviewed
    // off-class use, fall back to the teacher's own Druid spell list.
    let pool = match g.class_name(i) {
        "mage" => "lesson_mage",
        "rogue" => "lesson_rogue",
        _ => "lesson_druid",
    };
    let x = g.gain(i, "TIME_704t")?;
    g.reactions
        .push_back(Reaction::Teach(i, id, x, g.e[x].residence, pool));
    Ok(())
}

pub(super) fn cast(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if let Some(c) = g.e[id].extra().carved {
        let child = g.alloc(c)?;
        g.cast_random_target(i, child, casting::Preference::Explicit(t))?;
    }
    Ok(())
}

pub(super) fn trees(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let pool = &book().pools["carved_nature"];
    // Indices are spell counts. Bit m means exactly m printed mana.
    let mut possible = [1u32, 0, 0];
    for k in 1..=2 {
        for &c in pool {
            possible[k] |= possible[k - 1] << book().faces[c].cost;
        }
    }
    let mut left = 12;
    for k in (0..3).rev() {
        let options: Vec<_> = pool
            .iter()
            .copied()
            .filter(|c| {
                let cost = book().faces[c].cost;
                cost <= left && possible[k] & (1 << (left - cost)) != 0
            })
            .collect();
        if options.is_empty() {
            return Err(5);
        }
        let c = options[g.rng.below(options.len())];
        left -= book().faces[c].cost;
        g.reactions.push_back(Reaction::CarvedTree(i, c));
    }
    Ok(())
}

pub(super) fn target(spell: Name) -> Target {
    match book().faces[spell].card.target {
        Target::SpellCharacter | Target::CharacterOrSummon | Target::HealOrCharacter => {
            Target::Character
        }
        Target::ChooseSpellMinion | Target::SpellMinion | Target::Swarm => {
            Target::AnyMinionIfAvailable
        }
        Target::EnemySpellMinion | Target::SummonOrDestroy => Target::EnemyIfAny,
        Target::FriendlySpellMinion => Target::FriendlyIfAny,
        Target::EnemySpellCharacter => Target::EnemyCharacter,
        _ => Target::None,
    }
}

impl Duel {
    pub(super) fn nightshade(&mut self, i: Seat, source: Id, minion: bool, then_spell: bool) {
        let kind = if minion { "minion" } else { "spell" };
        let cards: Vec<_> = self.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == kind)
            .collect();
        if cards.is_empty() && then_spell {
            return self.nightshade(i, source, false, false);
        }
        let options = self
            .sample(&cards, 3)
            .into_iter()
            .map(|x| (self.e[x].name(), x))
            .collect();
        self.offer_for(i, Choice::Nightshade(then_spell), source, options);
    }
}

fn projection(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    // Freeze eligible cast identities before replay. Roll just before each cast,
    // so any nested targeting consumes randomness before the next cost group.
    let mut groups = std::collections::BTreeMap::<i32, Vec<(Id, Name)>>::new();
    for &(source, c, done) in &g.p[i].cast_history {
        if done && c != g.e[id].name() {
            groups
                .entry(book().face(c)?.cost)
                .or_default()
                .push((source, c));
        }
    }
    resume_projection(g, i, groups.into_values().rev().collect())
}
pub(super) fn resume_projection(
    g: &mut Duel,
    i: Seat,
    mut groups: Vec<Vec<(Id, Name)>>,
) -> Checked {
    while let Some(group) = groups.pop() {
        let (source, c) = group[g.rng.below(group.len())];
        let x = if g.e[source].name() == c {
            g.fresh_spell_copy(source)?
        } else {
            g.alloc(c)?
        };
        g.cast_random_target(i, x, casting::Preference::Enemy)?;
        if g.p.iter().any(|p| g.e[p.hero].hp <= 0) {
            break;
        }
        if !groups.is_empty() && (g.wait.is_some() || !g.reactions.is_empty()) {
            g.reactions.push_back(Reaction::Projection(i, groups));
            break;
        }
    }
    Ok(())
}

fn deck_secrets(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    loop {
        let candidates: Vec<_> = g.p[i]
            .deck
            .iter()
            .copied()
            .filter_map(|x| match g.e[x].f.card.play {
                Effect::Secret(s) if g.can_set(i, s) => Some((x, s)),
                _ => None,
            })
            .collect();
        if candidates.is_empty() {
            return Ok(());
        }
        let j = if candidates.len() == 1 {
            0
        } else {
            g.rng.below(candidates.len())
        };
        let (x, s) = candidates[j];
        g.p[i].deck.retain(|&y| y != x);
        g.set_secret(i, x, s);
    }
}

fn wheel(g: &mut Duel, p: Play) -> Checked {
    if g.p[p.i].hand_cast_count < 10 {
        return Ok(());
    }
    spin(g, p)
}
pub(super) fn spin(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let n = g.p[i].hand_cast_count;
    match (g.rng.fraction() * 100.) as usize {
        0..=18 => g.cast_pool_sequence(i, "lesson_wisdom", n.min(30) as u8)?,
        19..=37 => {
            for c in g.pick("lesson_wisdom", g.p[i].hand_space(), true)? {
                let x = g.alloc(c)?;
                g.e[x].zero_turn = g.turn;
                g.give(i, x);
                if g.p[i].has_fragments {
                    g.settle_fragments()?;
                }
            }
        }
        38..=56 => {
            for owner in [i, 1 - i] {
                for c in g.pick("portal", 7 - g.p[owner].board.len(), true)? {
                    g.spawn_by_card(i, owner, c, usize::MAX)?;
                }
            }
            for x in g.minions(i) {
                g.e[x].flags |= RUSH;
            }
        }
        57..=75 => {
            let targets = g.minions(1 - i);
            for x in g.sample(&targets, 3) {
                g.take_control(i, x);
            }
        }
        76..=94 => {
            let (mut a, mut h) = (0, 0);
            let entry = g.e[id].residence;
            for x in g.all() {
                if x != id && g.e[x].hp > 0 {
                    a += g.attack(g.side(x), x).max(0);
                    h += g.e[x].hp;
                    g.destroy_by(id, x);
                }
            }
            g.deaths()?;
            if g.living(i, id) && g.e[id].residence == entry {
                g.buff(id, a, h);
            }
        }
        _ => g
            .reactions
            .push_back(Reaction::Effect(i, id, Effect::PyroLoop)),
    }
    Ok(())
}

pub(super) fn historic(name: Name) -> Option<Card> {
    Some(match name {
        "CORE_REV_311" | "REV_311" => Card::script(
            |g,
             Play {
                 both, i, id, first, ..
             }| {
                g.nightshade(i, id, first || both, both);
                Ok(())
            },
        )
        .target(Target::Choose),
        "GDB_857" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("lesson_druid_ten", 3, false)?;
            g.names(Choice::GainAtCost(1), id, options);
            Ok(())
        }),
        "DMF_004" => Card::script(wheel),
        "AV_290" => Card::script(|g, Play { i, id, .. }| {
            g.install_timer(i, id, Ongoing::Tower, 3);
            Ok(())
        }),
        "DAL_578" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("lesson_mage_six", 3, false)?;
            g.names(Choice::Sixes, id, options);
            Ok(())
        }),
        "ONY_029" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("lesson_mage_dragons", 3, false)?;
            g.names(Choice::Dragons(None), id, options);
            Ok(())
        })
        .hand(HandAction::Trade),
        "ICC_086" | "AT_079" | "WON_334" => Card::script(deck_secrets),
        "TOY_378" => Card::script(projection),
        "TTN_480" => Card::script(|g, Play { i, .. }| {
            let mut schools = 0;
            for &(_, c, _) in &g.p[i].cast_history {
                schools |= casting::school_bit(book().face(c)?.school);
            }
            let bodies = [
                "TTN_480t",
                "TTN_480t6",
                "TTN_480t5",
                "TTN_480t7",
                "TTN_480t2",
                "TTN_480t4",
                "TTN_480t1",
                "TTN_480t3",
            ];
            for _ in 0..schools.count_ones() {
                let c = bodies[g.rng.below(bodies.len())];
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "TTN_480t" | "TTN_480t6" | "TTN_480t5" | "TTN_480t7" | "TTN_480t2" | "TTN_480t4"
        | "TTN_480t1" | "TTN_480t3" => Card::default(),
        "WORK_012" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("lesson_naga", 7 - g.p[i].board.len(), true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "DEEP_028t" | "ICC_085t" | "ETC_373t" | "ONY_001t" | "AV_218t" | "DMF_104t"
        | "TSC_656t" | "DAL_256t2" | "RLK_544t" => Card::default(),
        "RLK_590" | "GDB_301" => Card::script(|g, Play { i, id, .. }| {
            let fire = g.e[id].name() == "GDB_301";
            let pool = if fire { "lesson_fire" } else { "lesson_wisdom" };
            for c in g.pick(pool, g.p[i].hand_space(), true)? {
                let x = g.alloc(c)?;
                if fire {
                    g.e[x].set_cost(1);
                }
                g.give(i, x);
                if g.p[i].has_fragments {
                    g.settle_fragments()?;
                }
            }
            Ok(())
        }),
        "BAR_539" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            p.max = 0;
            p.mana = p.temp;
            p.locked = 0;
            for &x in p.hand.iter().chain(&p.deck) {
                g.e[x].set_cost(1);
            }
            Ok(())
        }),
        "CORE_ICC_085" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 5));
            for e in [
                Effect::Draw(5),
                Effect::Armor(5),
                Effect::Summon("ICC_085t"),
            ] {
                g.reactions.push_back(Reaction::Effect(i, id, e));
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "DAL_256" | "DAL_256ts" => Card::script(|g, Play { i, id, .. }| {
            g.summon_then(i, "DAL_256t2", 5, reactions::GroupReward::None);
            if g.e[id].name() == "DAL_256" {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Gain("DAL_256ts")));
            }
            Ok(())
        }),
        "DEEP_028" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            let n = (p.mana_cap - p.max).clamp(0, 3);
            p.max += n;
            if n < 3 {
                g.summon_then(i, "DEEP_028t", (3 - n) as u8, reactions::GroupReward::None);
            }
            Ok(())
        }),
        "DMF_732" => Card::script(|g, Play { i, id, .. }| {
            g.gain_armor(i, 8);
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::FromPool("lesson_armor")));
            Ok(())
        }),
        "ETC_373" => Card::script(|g, Play { i, first, both, .. }| {
            if first || both {
                g.summon_then(
                    i,
                    "ETC_373t",
                    5,
                    if both {
                        reactions::GroupReward::TauntBuff
                    } else {
                        reactions::GroupReward::None
                    },
                );
            } else {
                for x in g.minions(i) {
                    g.buff(x, 2, 4);
                    g.e[x].flags |= TAUNT;
                }
            }
            Ok(())
        })
        .target(Target::Choose),
        "GVG_033" => Card::script(|g, Play { i, id, .. }| {
            g.heal_all_to_max(i, id);
            Ok(())
        }),
        "ONY_021" => Card::play(Effect::SummonMany("ONY_001t", 7)),
        "SCH_609" | "TTN_954" => Card::script(|g, Play { i, id, .. }| {
            let all = g.e[id].name() == "SCH_609";
            let n = if all { 4 } else { 2 };
            if all {
                g.buff_stored_minions(i, n, n);
            }
            for x in g.minions(i) {
                g.buff(x, n, n);
            }
            Ok(())
        }),
        "SCH_610" => Card::script(|g, Play { i, .. }| {
            for _ in 0..2 {
                if g.p[i].board.len() == 7 {
                    break;
                }
                let Some(x) = g.select_tutor(i, None, |e| e.tribe("beast") && e.local_cost() <= 5)
                else {
                    break;
                };
                g.recruit_with(i, i, x, usize::MAX, |g, t| g.e[t].flags |= RUSH)?;
            }
            Ok(())
        }),
        "TSC_656" => Card::script(|g, Play { i, .. }| {
            g.draw_sequence(i, 3)?;
            g.reactions.push_back(Reaction::HandPlant(i));
            Ok(())
        }),
        "VAC_907" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                match g.rng.below(3) {
                    0 => g.draw_sequence(i, 2)?,
                    1 => g.gain_armor(i, 5),
                    _ => g.p[i].refresh_mana(3),
                }
            }
            Ok(())
        }),
        "VAC_948" => Card::script(|g, Play { i, id, .. }| {
            // Death history retains the actual immutable face, including a
            // composed one. Silence and granted Taunt only change live flags.
            let mut candidates = Vec::new();
            for &face in &g.p[i].deaths {
                if face.flags & TAUNT != 0 && !candidates.iter().any(|&(_, c)| c == face.name) {
                    candidates.push((face.cost, face.name));
                }
            }
            candidates.sort_by_key(|&(cost, _)| std::cmp::Reverse(cost));
            for (_, c) in candidates.into_iter().take(3) {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon(c)));
            }
            Ok(())
        }),
        "AV_218" => Card::script(|g, Play { i, .. }| {
            for x in [g.minions(i), g.minions(1 - i)].concat() {
                g.transform_into(x, "AV_218t")?;
            }
            Ok(())
        }),
        "BOT_257" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                if g.e[x].f.kind == "minion" {
                    g.e[x].set_cost(1);
                }
            }
            Ok(())
        }),
        "BT_072" => Card::script(|g, Play { i, t, .. }| {
            g.freeze_target(t);
            g.summon_then(i, "CS2_033", 2, reactions::GroupReward::None);
            Ok(())
        })
        .target(Target::EnemySpellCharacter),
        "CFM_623" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::RandomEnemy(g.spell(i, 3))));
            }
            Ok(())
        }),
        "DMF_103" | "WW_427" => Card::script(|g, Play { i, id, .. }| {
            g.reactions.push_back(Reaction::Hits(
                i,
                id,
                g.spell(i, 10),
                reactions::HitTargets::Enemies,
            ));
            if g.e[id].name() == "WW_427" {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::FromPool("lesson_summon10")));
            }
            Ok(())
        }),
        "DMF_104" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].previous_elementals.min(6) as u8;
            g.summon_then(i, "DMF_104t", 1 + n, reactions::GroupReward::None);
            Ok(())
        }),
        "KAR_076" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 6));
            g.reactions
                .push_back(Reaction::Effect(i, id, Effect::FromPool("lesson_summon6")));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "RLK_544" => Card::play(Effect::SummonMany("RLK_544t", 2)),
        "VAC_509" => Card::script(|g, Play { i, .. }| {
            for _ in 0..3 {
                g.summon_then(i, "CS2_033", 1, reactions::GroupReward::RandomAttack);
            }
            Ok(())
        }),
        "AV_283" => Card::script(|g, Play { i, .. }| g.cast_budget(i, "lesson_mage_spells", 20)),
        "CORE_REV_365" | "REV_365" | "TOY_372" | "ULD_216" => {
            Card::script(|g, Play { i, id, .. }| {
                let (pool, n) = match g.e[id].name() {
                    "CORE_REV_365" | "REV_365" => ("lesson_druid_spells", 8),
                    "TOY_372" if !g.p[i].deck.iter().any(|&x| g.e[x].f.kind == "minion") => {
                        ("lesson_large", 5)
                    }
                    "TOY_372" => ("lesson_yogg", 5),
                    _ => ("lesson_box", 10),
                };
                g.cast_pool_sequence(i, pool, n)
            })
        }
        "EX1_183" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.buff(x, 2, 2);
                g.e[x].flags |= TAUNT;
            }
            Ok(())
        }),
        "ULD_273" => Card::script(|g, Play { i, id, .. }| {
            let targets = [vec![g.p[0].hero, g.p[1].hero], g.all()].concat();
            g.heal_group(i, targets, 5, true);
            g.perform(i, id, Effect::Draw(5), usize::MAX)
        }),
        "EX1_279" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 10));
            Ok(())
        })
        .target(Target::SpellCharacter),
        "CS2_032" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Effect::EnemyDamage(g.spell(i, 5), false), usize::MAX)
        }),
        "WW_410" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 7));
            g.perform(i, id, Effect::Draw(7), usize::MAX)
        })
        .target(Target::SpellMinion),
        "GDB_467" => Card::script(|g, Play { i, .. }| {
            let hand = g.p[i].hand.clone();
            if !hand.is_empty() {
                for x in hand {
                    g.p[i].hand.retain(|&y| x != y);
                    g.retire_hand_entry(i, x);
                    g.insert_shuffled(i, i, x, false);
                }
                g.rng.shuffle(&mut g.p[i].deck);
            }
            for &x in &g.p[i].deck {
                g.e[x].discount += 3;
            }
            Ok(())
        }),
        "ONY_031" => Card::script(draws::smokescreen),
        "TOY_519" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("cycle4", 2, true)? {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "VAC_700" => Card::script(|g, Play { i, id, .. }| {
            let mut targets = g.minions(1 - i);
            targets.retain(|&x| g.e[x].hp > 0);
            targets.sort_unstable();
            for x in g.sample(&targets, 2) {
                g.destroy_by(id, x);
            }
            g.deaths()
        }),
        _ => return None,
    })
}
