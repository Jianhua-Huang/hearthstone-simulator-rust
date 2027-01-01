//! Paid spell history and the cards that watch it from hand.
use super::wave::Ability;
use super::*;
use casting::Preference;
use replay::Record;

// Keep the play-time face, origin and allegiance. A target can change sides,
// be silenced or leave play before a later battlecry reads this history.
#[derive(Clone, Copy)]
pub(in crate::standard) struct Cast {
    record: Record,
    turn: i32,
    outside: bool,
    on_minion: bool,
    on_hero: bool,
}

impl Side {
    fn paid_spells_this_turn(&self, turn: i32) -> impl Iterator<Item = &Cast> {
        self.extra()
            .spell_plays
            .iter()
            .rev()
            .take_while(move |c| c.turn == turn)
    }
    pub(in crate::standard) fn finish_fire_turn(&mut self, turn: i32) {
        let streak = self.extra().fire_streak;
        if self
            .paid_spells_this_turn(turn)
            .any(|c| c.record.face.school == "fire")
        {
            self.extra_mut().fire_streak = (streak + 1).min(3);
        } else if streak > 0 {
            self.extra_mut().fire_streak = 0;
        }
    }
}

impl Duel {
    pub(in crate::standard) fn note_spell_play(&mut self, i: Seat, id: Id, t: Id, arg: i32) {
        let spell = &self.e[id];
        let second = if spell.f.card.target.two_targets() && arg > 0 {
            arg as Id
        } else {
            0
        };
        let row = Cast {
            record: Record::capture(id, spell, spell.f),
            turn: self.turn,
            outside: !spell.original_for(i),
            on_minion: [t, second]
                .into_iter()
                .any(|x| x != 0 && self.e[x].f.kind == "minion" && self.living(i, x)),
            on_hero: [t, second].contains(&self.p[i].hero),
        };
        self.p[i].extra_mut().spell_plays.push(row);
    }
}

fn memories(g: &mut Duel, i: Seat, id: Id, name: Name) -> Checked {
    if name == "RLK_803" && std::mem::replace(&mut g.p[i].extra_mut().rommath_used, true) {
        return Ok(());
    }
    let mut spells: Vec<_> = g.p[i]
        .extra()
        .spell_plays
        .iter()
        .filter(|c| match name {
            "BT_334" => c.on_hero || c.on_minion,
            "LOOT_216" => c.on_minion,
            "RLK_803" => c.outside,
            "SW_044" => c.record.face.school == "fel",
            _ => false,
        })
        .map(|c| c.record)
        .collect();
    g.rng.shuffle(&mut spells);
    if name == "LOOT_216" {
        spells.truncate(30);
    }
    for record in spells {
        if name == "BT_334" {
            if g.p[i].hand_space() == 0 {
                break;
            }
            let x = record.create(g)?;
            g.give(i, x);
        } else {
            let pref = match name {
                "LOOT_216" => Preference::Bound(id, g.e[id].residence),
                "SW_044" => Preference::Enemy,
                _ => Preference::Any,
            };
            g.reactions.push_back(Reaction::Replay(i, record, pref));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Memories(Name),
    Fireheart,
    Edwin(Id, i32),
    Velarok,
    School(Name),
}
fn reward(r: Reward) -> Effect {
    Effect::Historical(Ability::Chronicle(r))
}
pub(in crate::standard) fn fireheart() -> Effect {
    reward(Reward::Fireheart)
}
pub(in crate::standard) fn edwin(x: Id, entry: i32) -> Effect {
    reward(Reward::Edwin(x, entry))
}

impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        match self {
            Self::Memories(name) => memories(g, i, id, name)?,
            Self::Fireheart => {
                let options = g.class_picks(i, "sands", |f| f.cost >= 1)?;
                g.names(Choice::Fireheart, id, options);
            }
            Self::Edwin(x, entry) => {
                // The follow-up is attached to the drawn card. Only the
                // buff needs the original Edwin to still be on the board.
                if g.living(i, x) && g.e[x].residence == entry {
                    g.buff(x, 2, 2);
                }
                draws::Group::start(g, i, x, 1, draws::Reward::Edwin(entry))?;
            }
            Self::Velarok => {
                let cards = g.pick(g.class_pool(i, "shaku")?, 3, false)?;
                g.names(Choice::Gain(3, false), id, cards);
            }
            Self::School(school) => match school {
                "arcane" => g.draw_sequence(i, 2)?,
                "fire" => g.ability_damage(i, id, g.p[1 - i].hero, 6),
                "nature" => {
                    if g.living(i, id) {
                        g.buff(id, 2, 2);
                        g.e[id].flags |= TAUNT;
                    }
                }
                "holy" => g.heal(i, g.p[i].hero, 6),
                "fel" => g.perform(i, id, Effect::EnemyDamage(2, false), usize::MAX)?,
                "frost" | "shadow" => {
                    let mut enemies = g.minions(1 - i);
                    enemies.retain(|&x| g.e[x].hp > 0);
                    let frost = school == "frost";
                    for x in g.sample(&enemies, if frost { 3 } else { 2 }) {
                        if frost {
                            g.freeze_target(x);
                        } else {
                            g.destroy_by(id, x);
                        }
                    }
                }
                _ => return Err(5),
            },
        }
        Ok(())
    }
}

// Printed variants also have an independent battlecry after a bounce.
// Keep the order printed on each variant, even if the spells were reversed.
const CARRESS: [(Name, Name, Name); 21] = [
    ("VAC_449t", "arcane", "fire"),
    ("VAC_449t1", "arcane", "frost"),
    ("VAC_449t2", "arcane", "nature"),
    ("VAC_449t3", "arcane", "holy"),
    ("VAC_449t4", "arcane", "shadow"),
    ("VAC_449t5", "arcane", "fel"),
    ("VAC_449t6", "fire", "frost"),
    ("VAC_449t7", "fire", "nature"),
    ("VAC_449t8", "fire", "holy"),
    ("VAC_449t9", "fire", "shadow"),
    ("VAC_449t10", "fire", "fel"),
    ("VAC_449t11", "nature", "frost"),
    ("VAC_449t12", "holy", "frost"),
    ("VAC_449t13", "shadow", "frost"),
    ("VAC_449t14", "fel", "frost"),
    ("VAC_449t15", "nature", "holy"),
    ("VAC_449t16", "nature", "shadow"),
    ("VAC_449t17", "nature", "fel"),
    ("VAC_449t18", "holy", "shadow"),
    ("VAC_449t19", "holy", "fel"),
    ("VAC_449t20", "fel", "shadow"),
];

impl Piece {
    pub(in crate::standard) fn witness_held_spell(&mut self, school: Name, n: i32) {
        let matches = match self.name() {
            "TID_002" => school == "nature",
            "TID_706" => school == "fel",
            "TID_717" => school == "shadow",
            _ => true,
        };
        if matches && self.progress < n {
            self.progress += 1;
        }
    }
    pub(in crate::standard) fn learn_school(&mut self, bit: u8) {
        self.schools |= bit;
        self.progress = self.schools.count_ones() as i32;
        if self.progress == 2 {
            let &(c, _, _) = CARRESS
                .iter()
                .find(|&&(_, a, b)| casting::school_bit(a) | casting::school_bit(b) == self.schools)
                .unwrap();
            self.upgrade_hand(c, 2);
        }
    }
    pub(in crate::standard) fn swap_held_stats(&mut self, a: Name, b: Name) {
        self.f = &book().faces[if self.name() == a { b } else { a }];
        std::mem::swap(&mut self.atk, &mut self.hp);
        self.max = self.hp;
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Condition::SpellsHeld;
    use Effect::*;
    let passive = Card::default();
    Some(match name {
        "GIL_200" | "GIL_200t" | "GIL_201" | "GIL_201t" | "GIL_528" | "GIL_528t" | "GIL_529"
        | "GIL_529t" | "ICC_900t" => passive,
        "ICC_900" => passive.on(Window::FriendlyDeath, Summon("ICC_900t")),
        "GIL_827" => Card::play(GainOpponentClass),
        "TTN_844" => Card {
            attack_bonus: cards::AttackBonus::DrawsThisTurn,
            ..passive
        },
        "YOG_402" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].successful_draws > 0 {
                g.ability_damage(i, id, t, g.p[i].successful_draws);
            }
            Ok(())
        })
        .target(Target::Character),
        "BT_334" | "LOOT_216" | "SW_044" | "RLK_803" => Card::play(reward(Reward::Memories(name))),
        "TSC_074" | "VAC_449" | "WW_364" => passive, // targeted spell and held transformations
        "TOY_960" => Card::script(|g, Play { i, .. }| {
            let mut cards = g.p[i].extra().small_plays.clone();
            g.rng.shuffle(&mut cards);
            for c in cards.into_iter().take(g.p[i].hand_space()) {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "SW_113" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().fire_streak == 3 {
                let fireball = Record::printed(book().face("CORE_CS2_029")?);
                for _ in 0..3 {
                    g.reactions
                        .push_back(Reaction::Replay(i, fireball, Preference::Enemy));
                }
            }
            Ok(())
        }),
        "SCH_507" => Card::play(fireheart()),
        "DED_510" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 1, draws::Reward::Edwin(g.e[id].residence))
        }),
        "ETC_395" => Card::script(|g, Play { i, .. }| {
            g.order += 1;
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "spell" {
                    g.e[x].set_cost(0);
                    g.e[x].extra_mut().manastorm = Some(g.order);
                }
            }
            Ok(())
        }),
        "WW_364t" => passive.on(Window::AfterAttack, reward(Reward::Velarok)),
        _ if name.starts_with("VAC_449t") => {
            let &(_, a, b) = CARRESS.iter().find(|&&(c, _, _)| c == name)?;
            Card {
                before: reward(Reward::School(a)),
                ..Card::play(reward(Reward::School(b)))
            }
        }
        "NX2_003" => Card::play(ClassDiscover("old_elementals")).when(Condition::SpellLastTurn),
        "TSC_213" => Card::script(|g, Play { i, id, .. }| {
            let count = g.p[i].paid_spells_this_turn(g.turn).count() as i64;
            g.buff(id, count, count);
            Ok(())
        }),
        "DAL_603" => Card::script(|g, Play { i, .. }| {
            let count = g.p[i].paid_spells_this_turn(g.turn).count();
            for c in g.pick(
                g.class_pool(i, "sands")?,
                count.min(g.p[i].hand_space()),
                true,
            )? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "DED_524" => Card::script(|g, Play { i, .. }| {
            g.draw_sequence(i, g.p[i].cast_schools.count_ones().into())
        }),
        "TTN_478" => Card::script(|g, Play { i, id, .. }| {
            let n = 1 + g.p[i].cast_schools.count_ones() as i32;
            g.perform(i, id, EnemyDamage(n, false), usize::MAX)
        }),
        "YOG_411" => Card::play(EnemyDamage(2, true)).when(Condition::FiveSpells),
        "YOG_518" => Card::play(Draw(2)).when(Condition::FiveSpells),
        "YOG_528" => Card::play(RefreshMana(4)).when(Condition::FiveSpells),
        "TSC_071" => Card::script(|g, Play { i, .. }| {
            g.p[i].repeat_plays = g.p[i].repeat_plays.max(1);
            Ok(())
        })
        .when(SpellsHeld(1)),
        "TRL_065" => Card::script(|g, Play { i, .. }| {
            let mut records: Vec<_> = g.p[i]
                .extra()
                .spell_plays
                .iter()
                .map(|row| row.record)
                .collect();
            g.rng.shuffle(&mut records);
            for r in records {
                g.reactions
                    .push_back(Reaction::Replay(i, r, Preference::Any));
            }
            Ok(())
        }),
        "TSC_212" => Card::play(Draw(3)).when(SpellsHeld(3)),
        "TSC_609" => Card::play(TankCopies).when(SpellsHeld(3)),
        "TSC_643" => Card::play(ClassDiscover("sands")).when(SpellsHeld(1)),
        "TSC_826" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.tribe("naga"));
            Ok(())
        })
        .when(SpellsHeld(1)),
        "WW_407" => Card::play(HeroAttack(3)).when(SpellsHeld(1)),
        "TID_002" => Card::play(BuffOthers).when(SpellsHeld(1)),
        "TID_706" => Card::script(|g, Play { id, .. }| {
            g.e[id].flags |= RUSH;
            Ok(())
        })
        .when(SpellsHeld(1)),
        "NX2_035" => Card::play(reward(Reward::School("frost"))).when(SpellsHeld(3)),
        "TSC_017" => Card::script(super::combat::strike::<3>)
            .target(Target::Character)
            .when(SpellsHeld(1)),
        "TID_074" => Card::script(super::combat::strike::<5>)
            .target(Target::Character)
            .when(SpellsHeld(3)),
        "TID_717" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && t != id && g.e[t].hp > 0 {
                g.buff(t, 0, -2);
                if g.living(i, id) {
                    g.buff(id, 0, 2);
                }
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable)
        .when(SpellsHeld(1)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn deck(g: &mut Duel, cards: &[Name]) {
        g.p[0].deck = cards.iter().map(|&c| g.alloc(c).unwrap()).collect();
    }
    fn cycle(g: &mut Duel) {
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        g.p[0].mana = 10;
    }

    #[test]
    fn chronicle_summon_return_play_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [40, 28]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(
                g.p[0].hand.is_empty() && g.wait.is_none() && g.p[0].board == [x],
                "{c}"
            );
            g.return_minion(0, x, 0, 0).unwrap();
            assert_eq!(g.p[0].hand, [x]);
            let action = g.legal(0).into_iter().find(|a| a[0] == 2).unwrap();
            g.apply(action).unwrap();
            n += 1;
        }
        assert_eq!(n, 12);
    }

    #[test]
    fn chronicle_original_target_and_cast_survive_silence_death_and_replays() {
        let mut g = fixture(&["CS2_009", "DS1_185", "DS1_185", "LOOT_216", "BT_334"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        g.e[x].silent = true;
        g.p[0].repeat_plays = 1;
        play(&mut g, 1, 10);
        play(&mut g, 1, 1);
        play(&mut g, 1, 2);
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        let y = g.p[0].board[0];
        assert_eq!((g.e[y].atk, g.e[y].hp), (3, 4));
        assert_eq!(g.p[0].spells_finished, 5);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        let mut hand: Vec<_> = g.p[0].hand.iter().map(|&x| g.e[x].name()).collect();
        hand.sort_unstable();
        assert_eq!(hand, ["CS2_009", "DS1_185"]);
        assert_eq!(g.p[0].extra().spell_plays.len(), 3);
    }

    #[test]
    fn chronicle_copied_battlecry_uses_the_listener_as_recipient() {
        let mut g = fixture(&["CS2_009", "LOOT_216"]);
        let listener = g.spawn(0, "SW_115", 0).unwrap();
        g.spawn(0, "CS2_182", 1).unwrap();
        play(&mut g, 1, 11);
        play(&mut g, 1, 0);
        assert_eq!((g.e[listener].atk, g.e[listener].hp), (3, 7));
        assert_eq!(g.e[g.p[0].board[2]].atk, 3);
        assert_eq!(g.p[0].hand_cast_count, 1);
        assert_eq!(g.p[0].spells_finished, 3);

        let mut g = fixture(&["DED_510"]);
        deck(&mut g, &["CS2_231"; 4]);
        let listener = g.spawn(0, "SW_115", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 2, 0);
        assert_eq!(g.e[listener].atk, 3);
        assert_eq!(g.e[g.p[0].board[1]].atk, 4);
    }

    #[test]
    fn chronicle_bound_target_leaving_play_does_not_redirect() {
        let mut g = fixture(&["CS2_009"]);
        let x = g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 10);
        let pref = Preference::Bound(x, g.e[x].residence);
        let row = g.p[0].extra().spell_plays[0];
        g.return_minion(0, x, 0, 0).unwrap();
        play(&mut g, 1, 0);
        g.replay_card(0, row.record, pref, None).unwrap();
        assert_eq!(g.e[x].atk, 4);
        assert_eq!(g.p[0].spells_finished, 1);
    }

    #[test]
    fn chronicle_kotori_recasts_once_and_ignores_non_holy() {
        let mut g = fixture(&["CORE_BT_292", "CS2_009"]);
        deck(&mut g, &["CS2_231"; 3]);
        let a = g.spawn(0, "TSC_074", 0).unwrap();
        let b = g.spawn(0, "TSC_074", 1).unwrap();
        play(&mut g, 1, 10);
        assert_eq!((g.e[a].atk, g.e[b].atk, g.p[0].successful_draws), (4, 4, 3));
        assert_eq!(g.p[0].hand_cast_count, 1);
        play(&mut g, 1, 10);
        assert_eq!((g.e[a].atk, g.e[b].atk), (6, 4));
    }

    #[test]
    fn chronicle_rommath_uses_origin_once_and_jace_uses_paid_fel() {
        let mut g = fixture(&[
            "CORE_BT_035",
            "DS1_185",
            "GAME_005",
            "RLK_803",
            "RLK_803",
            "SW_044",
        ]);
        let original = g.p[0].hand[1];
        g.e[original].starting_owner = Some(0);
        deck(&mut g, &["CS2_231"; 5]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        let secret = g.alloc("EX1_287").unwrap();
        g.set_secret(1, secret, Secret::Counter);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].extra().spell_plays.len(), 2);
        for (name, n) in [("RLK_803", 2), ("RLK_803", 2), ("SW_044", 3)] {
            assert_eq!(g.e[g.p[0].hand[0]].name(), name);
            g.p[0].mana = 10;
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].successful_draws, 1 + n);
            assert_eq!(g.p[0].spells_finished, 1 + n as i32);
        }
        assert_eq!(g.p[0].hand_cast_count, 2);
    }

    #[test]
    fn chronicle_antonidas_requires_three_completed_fire_turns() {
        for gap in [false, true] {
            let mut g = fixture(&["BAR_546", "BAR_546", "BAR_546", "SW_113"]);
            deck(&mut g, &["CS2_231"; 5]);
            for k in 0..3 {
                if gap && k == 1 {
                    cycle(&mut g);
                }
                play(&mut g, 1, 0);
                cycle(&mut g);
            }
            play(&mut g, 1, 0);
            assert_eq!(g.e[g.p[1].hero].hp, if gap { 30 } else { 12 });
        }
    }

    #[test]
    fn chronicle_jepetto_uses_printed_stats_only_for_plays() {
        let mut g = fixture(&["CS2_231", "CS2_231", "TOY_960"]);
        g.spawn(0, "GIL_529", 0).unwrap();
        let x = g.p[0].hand[0];
        g.buff(x, 3, 3);
        for _ in 0..3 {
            play(&mut g, 1, 0);
        }
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0]
            .hand
            .iter()
            .all(|&x| g.e[x].name() == "CS2_231" && g.e[x].atk == 1));
    }

    #[test]
    fn chronicle_carress_distinct_schools_and_all_variants() {
        let mut seen = Vec::new();
        for (c, a, b) in CARRESS {
            let mut g = fixture(&["VAC_449"]);
            deck(&mut g, &["CS2_231"; 2]);
            let x = g.p[0].hand[0];
            let h = g.p[0].hero;
            g.e[h].hp = 20;
            let enemies: Vec<_> = (0..5).map(|k| g.spawn(1, "CS2_182", k).unwrap()).collect();
            for school in [b, b, a] {
                let name = match school {
                    "shadow" => "BE_071",
                    "fire" => "BAR_546",
                    "arcane" => "DS1_185",
                    "nature" => "CS2_009",
                    "fel" => "CORE_BT_035",
                    "holy" => "CORE_BT_292",
                    "frost" => "CS2_024",
                    _ => unreachable!(),
                };
                let id = g.alloc(name).unwrap();
                g.progress_hand(0, id);
                if school == b {
                    assert_eq!(g.e[x].name(), "VAC_449");
                }
            }
            assert_eq!(g.e[x].name(), c);
            let mask = g.e[x].schools;
            assert!(!seen.contains(&mask));
            seen.push(mask);
            play(&mut g, 1, 0);
            let has = |s| s == a || s == b;
            assert_eq!(g.e[x].has(TAUNT), has("nature"));
            assert_eq!(g.e[x].atk, if has("nature") { 5 } else { 3 });
            assert_eq!(g.e[h].hp, if has("holy") { 26 } else { 20 });
            assert_eq!(g.e[g.p[1].hero].hp, if has("fire") { 24 } else { 30 });
            assert_eq!(g.p[0].hand.len(), if has("arcane") { 2 } else { 0 });
            assert_eq!(g.p[1].board.len(), if has("shadow") { 3 } else { 5 });
            assert_eq!(
                enemies.iter().filter(|&&y| g.e[y].freeze).count(),
                if has("frost") { 3 } else { 0 }
            );
            for &y in &g.p[1].board {
                assert_eq!(g.e[y].hp, if has("fel") { 3 } else { 5 });
            }
        }
        let mut g = fixture(&["BAR_546", "GAME_005", "DS1_185", "VAC_449"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "VAC_449t");
    }

    #[test]
    fn chronicle_velarok_attacks_and_discount() {
        let mut g = fixture(&["CS2_231", "DS1_185", "WW_364"]);
        let x = g.p[0].hand[2];
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].name(), "WW_364");
        assert!(book().card_roles["DS1_185"] & (1 << g.role(0)) == 0);
        play(&mut g, 1, 2);
        assert_eq!(g.e[x].name(), "WW_364t");
        play(&mut g, 1, 0);
        g.apply([4, 11, 2, 0]).unwrap();
        assert!(g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .all(|(c, _)| book().card_roles[c] & (1 << g.role(0)) == 0));
        g.apply([5, 0, 0, 1]).unwrap();
        let y = g.p[0].hand[0];
        assert_eq!(g.e[y].discount, 3);
    }

    #[test]
    fn chronicle_follow_exact_edwin_draw_and_expiry() {
        let mut g = fixture(&["DED_510", "CS2_231"]);
        deck(&mut g, &["CS2_231"; 4]);
        let e = g.p[0].hand[0];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[e].atk, 4);
        play(&mut g, 1, 0);
        assert_eq!((g.e[e].atk, g.p[0].successful_draws), (6, 3));
        g.return_minion(0, e, 0, 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].successful_draws, 4);
        assert_eq!(g.e[e].atk, 4);
        cycle(&mut g);
        assert!(g.p[0].follow.is_empty());
        play(&mut g, 2, 0);
        assert_eq!(g.p[0].successful_draws, 1);
    }

    #[test]
    fn chronicle_fireheart_discovery_repeats_and_manastorm_tracks_group() {
        let mut g = fixture(&["SCH_507"]);
        let pool = book().pools[g.class_pool(0, "sands").unwrap()]
            .iter()
            .filter(|c| book().faces[*c].cost >= 1)
            .collect::<Vec<_>>();
        let idx = pool
            .iter()
            .position(|&&c| {
                !book().faces[c].card.target.two_targets()
                    && book().faces[c].card.target == Target::None
                    && book().faces[c].cost <= 3
                    && !book().faces[c].quest
            })
            .unwrap();
        let seed = (0..10000)
            .find(|&s| Random::new(s).below(pool.len()) == idx)
            .unwrap();
        g.rng = Random::new(seed);
        play(&mut g, 1, 0);
        assert!(g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .all(|(c, _)| book().faces[c].cost >= 1));
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].follow.len(), 1);
        play(&mut g, 1, 0);
        assert!(matches!(g.wait.as_ref().unwrap().kind, Choice::Fireheart));
        g.apply([5, 0, 0, 1]).unwrap();
        cycle(&mut g);
        assert!(g.p[0].follow.is_empty());

        let mut g = fixture(&["ETC_395", "DS1_185", "DS1_185", "CS2_024"]);
        play(&mut g, 1, 0);
        let fresh = g.gain(0, "DS1_185").unwrap();
        let last = g.p[0].hand[2];
        assert_eq!(g.cost(0, last), 0);
        play(&mut g, 1, 2);
        assert_eq!(g.cost(0, last), 1);
        play(&mut g, 1, 2);
        assert_eq!((g.cost(0, last), g.cost(0, fresh)), (2, 1));
    }

    #[test]
    fn chronicle_held_spell_conditions_count_from_entry() {
        let mut g = fixture(&[
            "TID_074", "DS1_185", "DS1_185", "DS1_185", "TSC_609", "TSC_212",
        ]);
        assert!(g.legal(0).contains(&[2, 1, 0, 0]));
        play(&mut g, 2, 2);
        let late = g.gain(0, "TID_074").unwrap();
        play(&mut g, 2, 2);
        play(&mut g, 2, 2);
        assert!(!g.legal(0).contains(&[2, 1, 0, 0]));
        assert_eq!(g.e[late].progress, 2);
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 19);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!((g.p[0].board.len(), g.p[0].successful_draws), (5, 4));

        let mut g = fixture(&["TID_717", "TID_706", "TID_002", "CORE_BT_035", "BE_071"]);
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 4, 0);
        let x = g.p[0].hand[1];
        play(&mut g, 2, 0);
        assert!(g.e[x].has(RUSH));
        assert_eq!(g.e[g.p[0].hand[0]].progress, 0);
        play(&mut g, 3, 0);
        let z = g.p[0].hand[0];
        play(&mut g, 1, 20);
        assert_eq!((g.e[z].hp, g.e[y].hp), (4, 2));
        assert_eq!(g.e[g.p[0].hand[0]].progress, 0);
    }

    #[test]
    fn chronicle_spell_count_schools_and_delayed_repeat() {
        let mut g = fixture(&[
            "TSC_071", "BAR_546", "DS1_185", "DS1_185", "DS1_185", "DS1_185", "YOG_411", "TTN_478",
            "DED_524", "YOG_528",
        ]);
        deck(&mut g, &["CS2_231"; 5]);
        play(&mut g, 2, 0);
        play(&mut g, 1, 0);
        cycle(&mut g);
        for _ in 0..4 {
            play(&mut g, 1, 2);
        }
        assert_eq!(g.e[g.p[1].hero].hp, 20);
        assert_eq!(g.p[0].hand_cast_count, 5);
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[1].hero].hp, 18);
        let enemy = g.spawn(1, "CS2_182", 0).unwrap();
        g.p[0].max = 10;
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert_eq!(g.e[enemy].hp, 2);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].successful_draws, 3);
        g.p[0].mana = 4;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].mana, 5);
    }

    #[test]
    fn chronicle_training_ghoul_fox_swap_draw_bonus() {
        let mut g = fixture(&["GIL_827", "GIL_528", "GIL_201", "GIL_200", "GIL_529"]);
        let x = g.spawn(0, "ICC_900", 0).unwrap();
        let y = g.spawn(0, "CS2_231", 1).unwrap();
        g.e[y].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].board[1]].name(), "ICC_900t");
        g.e[x].silent = true;
        play(&mut g, 1, 0);
        let pool = g.class_pool(1, "opponent_class").unwrap();
        assert!(book().pools[pool].contains(&g.e[g.p[0].hand[4]].name()));
        let a = g.spawn(0, "TTN_844", 3).unwrap();
        deck(&mut g, &["CS2_231"; 4]);
        g.draw(0);
        g.draw(0);
        assert_eq!(g.attack(0, a), 4);
        cycle(&mut g);
        assert_eq!(g.attack(0, a), 2);
        for (n, c) in ["GIL_528t", "GIL_201t", "GIL_200t", "GIL_529t"]
            .into_iter()
            .enumerate()
        {
            let e = &g.e[g.p[0].hand[n]];
            assert_eq!((e.name(), e.atk, e.hp), (c, e.f.atk, e.f.hp));
        }
        play(&mut g, 4, 0);
        assert_eq!(g.board_spell_damage(0), 1);
    }
}
