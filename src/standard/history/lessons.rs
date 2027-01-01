//! A learned spell belongs to the generated card, not to its teacher.
use super::*;
use casting::Preference;
use std::sync::Arc;

#[derive(Clone)]
pub(in crate::standard) struct Lesson {
    first: Name,
    second: Option<Name>,
    material: Option<Arc<Piece>>,
}

fn targeting(t: Target) -> Target {
    match t {
        Target::Choose | Target::ChooseUpper | Target::ChooseSummon => Target::None,
        Target::CharacterOrSummon
        | Target::HitOrHeal
        | Target::SummonOrHeal
        | Target::HealOrCharacter
        | Target::ComboCharacter => Target::SpellCharacter,
        Target::ChooseSpellMinion
        | Target::BuffOrSummon
        | Target::HitOrWave
        | Target::SummonOrBuff
        | Target::Swarm => Target::SpellMinion,
        Target::SummonOrDestroy | Target::WaveOrSleep => Target::EnemySpellMinion,
        Target::DamageOrBuff => Target::DamagedMinion,
        other => other,
    }
}

impl Piece {
    pub(in crate::standard) fn taught_spells(&self) -> impl Iterator<Item = Name> {
        self.extra()
            .carved
            .into_iter()
            .chain(self.extra().second_carved)
    }

    pub(in crate::standard) fn lesson(&self) -> Option<Lesson> {
        if !matches!(self.name(), "DAL_431t" | "TOY_504t" | "TSC_052t") {
            return None;
        }
        Some(Lesson {
            first: self.extra().carved?,
            second: self.extra().second_carved,
            material: self.extra().stored_material.clone(),
        })
    }
    pub(in crate::standard) fn restore_lesson(&mut self, lesson: Option<Lesson>) {
        if let Some(l) = lesson {
            let a = self.extra_mut();
            a.carved = Some(l.first);
            a.second_carved = l.second;
            a.stored_material = l.material;
        }
    }
    pub(in crate::standard) fn lesson_target(&self) -> Option<Target> {
        if !matches!(self.name(), "DAL_431t" | "TOY_504t" | "TSC_052t") {
            return None;
        }
        Some(
            self.taught_spells()
                .filter_map(|c| book().face(c).ok())
                .map(|f| targeting(f.card.target))
                .find(|&t| t != Target::None)
                .unwrap_or(Target::None),
        )
    }
}

impl Duel {
    pub(in crate::standard) fn horror_offer(
        &mut self,
        i: Seat,
        source: Id,
        first: Option<Name>,
    ) -> Checked {
        let free_only =
            first.is_some_and(|c| targeting(book().faces[c].card.target) != Target::None);
        // Swampqueen always teaches Shaman spells, even when another hero plays her.
        let role = book()
            .classes
            .iter()
            .position(|c| c.name == "shaman")
            .ok_or(5)?;
        let pool = &book().pools[format!("sands{}", role + 1).as_str()];
        let spells = pool
            .iter()
            .copied()
            .filter(|c| !free_only || targeting(book().faces[c].card.target) == Target::None)
            .collect();
        let options = self.pick_from(spells, 3);
        self.offer_for(
            i,
            Choice::Horror(first),
            source,
            options.into_iter().map(|c| (c, 0)).collect(),
        );
        Ok(())
    }

    pub(in crate::standard) fn make_slime(&mut self, i: Seat, x: Id) -> Checked {
        let old = &self.e[x];
        let cost = i64::from(old.local_cost().max(1));
        let lesson = Lesson {
            first: old.name(),
            second: None,
            material: Some(Arc::new(old.physical_copy())),
        };
        self.order += 1;
        let mut slime = Piece {
            residence: self.order,
            cost_origin: self.order,
            starting_owner: old.starting_owner,
            hand_entry_turn: old.hand_entry_turn,
            face_replaced: true,
            known: old.known,
            ..Piece::new(book().face("TOY_504t")?)
        };
        slime.restore_lesson(Some(lesson));
        slime.imprint_growth(Some((cost, cost)));
        if self.p[i].crystal_core {
            slime.apply_crystal_base();
        }
        self.e[x] = slime;
        Ok(())
    }

    pub(in crate::standard) fn queue_lesson(&mut self, i: Seat, lesson: Lesson, t: Id) -> Checked {
        let double = lesson.second.is_some();
        let entry = if t == 0 { 0 } else { self.e[t].residence };
        for name in std::iter::once(lesson.first).chain(lesson.second) {
            let x = self.alloc(name)?;
            if let Some(original) = lesson.material.as_ref() {
                self.e[x].inherit_spell(original);
                self.e[x].progress = original.progress;
            }
            let aimed = targeting(self.e[x].f.card.target) != Target::None;
            self.reactions
                .push_back(Reaction::Lesson(i, x, if aimed { t } else { 0 }, entry));
        }
        if double {
            self.defer_deaths += 1;
            self.reactions.push_back(Reaction::ReleaseDeaths);
        }
        Ok(())
    }

    pub(in crate::standard) fn cast_lesson(
        &mut self,
        i: Seat,
        x: Id,
        t: Id,
        entry: i32,
    ) -> Checked {
        let target = self.e[x].f.card.target;
        if t != 0
            && (self.e[t].residence != entry
                || !self.p.iter().any(|p| p.hero == t || p.board.contains(&t)))
        {
            return Ok(());
        }
        if target.two_targets() && t != 0 {
            let mut others: Vec<_> = self
                .targets(i, false)
                .into_iter()
                .map(|s| self.at(s))
                .filter(|&y| {
                    y != t
                        && self.e[y].hp > 0
                        && (target == Target::TwoMinions || self.side(y) != i)
                })
                .collect();
            let h = self.p[1 - i].hero;
            if target == Target::TwoEnemies && h != t && !self.board_immune(1 - i, h) {
                others.push(h);
            }
            if others.is_empty() {
                if target == Target::TwoMinions {
                    return Ok(());
                }
                return self.resolve_lesson_pair(i, x, t, 0);
            }
            if others.len() == 1 {
                return self.resolve_lesson_pair(i, x, t, others[0]);
            }
            self.offer_for(
                i,
                Choice::SecondLessonTarget(x, t),
                x,
                others.into_iter().map(|y| (self.e[y].name(), y)).collect(),
            );
            return Ok(());
        }
        self.cast_random_target(i, x, Preference::Explicit(t))
    }

    pub(in crate::standard) fn resolve_lesson_pair(
        &mut self,
        i: Seat,
        x: Id,
        t: Id,
        y: Id,
    ) -> Checked {
        self.capture_spell_price(i, x, self.cost(i, x));
        self.p[i].grave.push(x);
        self.cast_resolved(i, x, t, y as i32)
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "DAL_431" => Card::script(|g, Play { i, id, .. }| g.horror_offer(i, id, None)),
        "TOY_504" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 2, draws::Reward::Slimes)
        }),
        "TSC_052" => Card::script(|g, Play { i, id, .. }| {
            let x = g.gain(i, "TSC_052t")?;
            let options = g.class_picks(i, "elise", |f| f.cost <= 3)?;
            g.names(Choice::Teach(x, g.e[x].residence), id, options);
            Ok(())
        }),
        "DAL_431t" | "TOY_504t" | "TSC_052t" => Card::script(|g, Play { i, id, t, .. }| {
            if let Some(lesson) = g.e[id].lesson() {
                g.queue_lesson(i, lesson, t)?;
            }
            Ok(())
        }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn prepared(g: &mut Duel, first: Name, second: Option<Name>) -> Id {
        let x = g
            .gain(
                0,
                if second.is_some() {
                    "DAL_431t"
                } else {
                    "TSC_052t"
                },
            )
            .unwrap();
        g.e[x].restore_lesson(Some(Lesson {
            first,
            second,
            material: None,
        }));
        x
    }
    fn settle(g: &mut Duel) {
        for _ in 0..15 {
            if g.wait.is_none() {
                return;
            }
            let act = g.legal(g.actor()).into_iter().find(|a| a[0] == 5).unwrap();
            g.apply(act).unwrap();
        }
        panic!("choice did not complete");
    }

    #[test]
    fn lessons_transform_bounce_spell_order_overload_and_privacy() {
        crate::standard::history_tests::verify_history_plays(definition, [3, 3]);
        let mut g = fixture(&[]);
        let root = g.spawn(0, "CS2_231", 0).unwrap();
        g.transform_into(root, "DAL_431").unwrap();
        assert!(g.wait.is_none() && g.p[0].hand.is_empty());
        g.return_minion(0, root, 0, 0).unwrap();
        let pool = &book().pools["sands2"];
        let idx = pool.iter().position(|&c| c == "CORE_EX1_238").unwrap();
        let seed = (0..5000)
            .find(|&s| Random::new(s).below(pool.len()) == idx)
            .unwrap();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        assert_eq!(g.wait.as_ref().unwrap().options[0].0, "CORE_EX1_238");
        let before = g.view(0);
        assert!(g.apply([5, 0, 0, 8]).is_err());
        assert_eq!(before, g.view(0));
        g.apply([5, 0, 0, 1]).unwrap();
        let opts = &g.wait.as_ref().unwrap().options;
        assert!(opts.iter().all(
            |(c, _)| pool.contains(c) && targeting(book().faces[c].card.target) == Target::None
        ));
        let second = opts[0].0;
        g.apply([5, 0, 0, 1]).unwrap();
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].name(), "DAL_431t");
        assert_eq!(
            g.e[x].taught_spells().collect::<Vec<_>>(),
            ["CORE_EX1_238", second]
        );
        let mut hidden = g.clone();
        hidden.e[x].extra_mut().second_carved = Some("DS1_185");
        assert_ne!(g.view(0), hidden.view(0));
        assert_eq!(g.view(1), hidden.view(1));
        g.p[0].mana = 10;
        play(&mut g, 1, 2);
        settle(&mut g);
        assert_eq!(g.p[0].cast_history[0].1, "CORE_EX1_238");
        assert_eq!(g.p[0].cast_history[1].1, second);
        assert!(g.p[0].owed >= 1);
        assert_eq!(g.defer_deaths, 0);
        assert_eq!(g.p[0].hand_cast_count, 0);
    }

    #[test]
    fn lessons_all_shaman_spells_offer_and_resolve_on_a_horror() {
        let root = fixture(&[]);
        for &c in &book().pools["sands2"] {
            let mut g = root.clone();
            g.horror_offer(0, 0, Some(c)).unwrap();
            let options = &g.wait.take().unwrap().options;
            assert_eq!(options.len(), 3);
            if targeting(book().faces[c].card.target) != Target::None {
                assert!(
                    options
                        .iter()
                        .all(|(k, _)| targeting(book().faces[k].card.target) == Target::None),
                    "{c}"
                );
            }
            let ally = g.spawn(0, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            g.spawn(1, "CS2_182", 1).unwrap();
            g.e[ally].hp = 4;
            prepared(&mut g, "CORE_EX1_259", Some(c));
            let action = g.legal(0).into_iter().find(|a| a[0] == 2).unwrap();
            g.apply(action)
                .unwrap_or_else(|e| panic!("{c} action {action:?} failed {e}"));
            settle(&mut g);
            assert_eq!(g.defer_deaths, 0, "{c}");
            assert!(
                g.p[0]
                    .cast_history
                    .iter()
                    .skip(1)
                    .any(|row| row.1 == c && row.2),
                "{c} {action:?} {:?}",
                g.p[0].cast_history
            );
        }
    }

    #[test]
    fn lessons_two_targets_and_shared_death_window() {
        let mut g = fixture(&[]);
        let a = g.spawn(1, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_182", 1).unwrap();
        prepared(&mut g, "BE_302", Some("CORE_EX1_259"));
        play(&mut g, 1, 2);
        assert_eq!(g.defer_deaths, 1);
        assert_eq!(
            g.wait.as_ref().unwrap().options,
            [("CS2_182", a), ("CS2_182", b)]
        );
        g.apply([5, 0, 0, 2]).unwrap();
        assert_eq!(g.defer_deaths, 0);
        assert_eq!(g.p[1].board, [a]);
        assert_eq!((g.e[a].hp, g.e[g.p[1].hero].hp, g.p[0].owed), (2, 28, 2));
        let mut g = fixture(&[]);
        let x = g.spawn(1, "CS2_231", 0).unwrap();
        g.e[x].flags |= REBORN;
        prepared(&mut g, "CORE_EX1_238", Some("CORE_EX1_259"));
        play(&mut g, 1, 20);
        assert_eq!(g.p[1].board.len(), 1);
        assert_ne!(g.p[1].board[0], x);
        assert_eq!(g.e[g.p[1].board[0]].hp, 1);
    }

    #[test]
    fn lessons_slime_stats_follow_draw_and_survive_silence_return_shuffle() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "CS2_231", 0).unwrap();
        g.transform_into(x, "TOY_504").unwrap();
        g.return_minion(0, x, 0, 0).unwrap();
        let small = g.alloc("DS1_185").unwrap();
        let a = g.alloc("EX1_279").unwrap();
        let b = g.alloc("CORE_CS2_028").unwrap();
        g.e[a].discount = 3;
        g.p[0].deck = vec![small, a, b];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, [small]);
        for (x, n) in [(a, 7), (b, 6)] {
            assert_eq!(g.e[x].name(), "TOY_504t");
            assert_eq!(
                (g.cost(0, x), g.e[x].atk, g.e[x].hp),
                (n, n.into(), n.into())
            );
        }
        let slot = 1 + g.p[0].hand.iter().position(|&x| x == a).unwrap() as i32;
        g.p[0].mana = 10;
        play(&mut g, slot, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 20);
        g.buff(a, 3, 1);
        g.silence_minion(a);
        assert_eq!(g.e[a].atk, 7);
        g.return_minion(0, a, 0, 1).unwrap();
        assert_eq!(g.cost(0, a), 6);
        g.shuffle_hand_card(0, 0, a, true);
        assert_eq!(g.e[a].local_cost(), 7);
        assert_eq!(g.e[a].extra().carved, Some("EX1_279"));
        let copy = g.p[0].turn_cards[1].create(&mut g).unwrap();
        assert_eq!(
            (g.e[copy].extra().carved, g.e[copy].atk),
            (Some("EX1_279"), 7)
        );
    }

    #[test]
    fn lessons_school_teacher_only_chosen_spell_and_repeated_battlecry() {
        let mut g = fixture(&["TSC_052"]);
        g.p[0].role = 1;
        let pool = g.class_pool(0, "elise").unwrap();
        let spells: Vec<_> = book().pools[pool]
            .iter()
            .filter(|&c| book().faces[c].cost <= 3)
            .collect();
        let idx = spells.iter().position(|&&c| c == "CORE_EX1_238").unwrap();
        let seed = (0..5000)
            .find(|&s| Random::new(s).below(spells.len()) == idx)
            .unwrap();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        assert!(g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .all(|(c, _)| book().faces[c].cost <= 3));
        g.apply([5, 0, 0, 1]).unwrap();
        let x = g.p[0].hand[0];
        assert_eq!(g.e[x].extra().carved, Some("CORE_EX1_238"));
        g.p[0].turn_cards.clear();
        g.spawn(0, "SW_115", 1).unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.p[0].owed, 2);
        assert_eq!(g.p[0].spells_finished, 2);
    }
}
