//! Actual healing, attempted healing and excess are three different values.
use super::wave::Ability;
use super::*;

impl Duel {
    pub(in crate::standard) fn healing_rewards(
        &mut self,
        healer: Seat,
        j: Seat,
        target: Id,
        restored: i64,
        excess: i64,
    ) {
        let minion = self.e[target].f.kind == "minion";
        let entry = self.e[target].residence;
        for seat in [self.active, 1 - self.active] {
            for &x in &self.p[seat].board {
                let e = &self.e[x];
                if e.silent || e.hp <= 0 || e.dormant > 0 {
                    continue;
                }
                let reaction = match e.name() {
                    "ICC_245" if seat == j && !minion && restored > 0 => Reaction::Effect(
                        seat,
                        x,
                        Effect::RandomHit(restored.min(i32::MAX as i64) as i32),
                    ),
                    "GDB_441" if minion && x != target && excess > 0 => {
                        Reaction::BuffCaptured(j, target, entry, 0, excess)
                    }
                    "YOP_008" if minion && seat == healer => {
                        Reaction::BuffCaptured(j, target, entry, 0, 2)
                    }
                    "AV_326" if minion && seat == j && restored > 0 => {
                        Reaction::BuffCaptured(j, target, entry, 2, 0)
                    }
                    "ETC_339" if x == target && excess > 0 => Reaction::Effect(
                        j,
                        x,
                        Effect::SummonTier(excess.min(i32::MAX as i64) as i32, 1),
                    ),
                    _ => continue,
                };
                self.reactions.push_back(reaction);
            }
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "EX1_591" => Card {
            aura: Aura::InvertHealing,
            ..passive
        },
        "TRL_501" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().invert_turn = Some(g.turn);
            Ok(())
        }),
        "LEG_RLK_115" => Card {
            aura: Aura::PreventHealing,
            ..passive
        },
        "ETC_339" | "YOP_008" | "AV_326" | "GDB_441" | "ICC_245" => passive, // healing_rewards
        "DAL_355" => passive.on(OwnHeal, GainRandom("lesson_druid_spells")),
        "EX1_341" => passive.on(Start, Historical(Ability::Lightwell)),
        "JAM_024" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana == 0 {
                g.perform(i, id, BuffAnother(2), usize::MAX)?;
            }
            Ok(())
        })
        .on(Overheal, BuffAnother(2)),
        "ETC_332" => Card::script(|g, Play { i, id, .. }| {
            let n = g.heal_others_count(i, id, 3);
            g.buff(id, n, n);
            Ok(())
        }),
        "WW_381" => Card::play(SelfHit(4)).on(Overheal, EnemyDamage(2, true)),
        "AV_294" => Card::script(|g, Play { i, id, .. }| {
            for x in g.characters(i) {
                if x != id {
                    g.e[x].turn_bonus += 1;
                }
            }
            Ok(())
        }),
        "BAR_316" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(
                    i,
                    id,
                    t,
                    if g.e[id].hand_entry_turn == g.turn {
                        4
                    } else {
                        2
                    },
                );
            }
            Ok(())
        })
        .target(Target::Character),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn healing_play_and_returns() {
        crate::standard::history_tests::verify_history_plays(definition, [15, 0]);
    }
    #[test]
    fn healing_conversion_survives_use_not_silence_and_drain_does_not_loop() {
        let mut g = fixture(&["TRL_501"]);
        let h = g.p[0].hero;
        let x = g.spawn(0, "EX1_591", 0).unwrap();
        let y = g.spawn(0, "GDB_109", 1).unwrap();
        g.heal(0, h, 2);
        g.heal(0, h, 2);
        g.ability_damage(0, y, g.p[1].hero, 3);
        assert_eq!(g.e[h].hp, 23);
        g.silence_minion(x);
        g.heal(0, h, 2);
        assert_eq!(g.e[h].hp, 25);
        play(&mut g, 1, 0);
        g.heal(0, h, 1);
        g.heal(0, h, 1);
        assert_eq!(g.e[h].hp, 23);
        g.apply([1, 0, 0, 0]).unwrap();
        g.heal(0, h, 2);
        assert_eq!(g.e[h].hp, 25);
    }
    #[test]
    fn healing_blocks_differ_from_full_health_and_excess() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "ETC_339", 0).unwrap();
        g.spawn(0, "AV_326", 1).unwrap();
        g.spawn(0, "YOP_008", 2).unwrap();
        g.spawn(1, "GDB_441", 0).unwrap();
        let z = g.spawn(1, "LEG_RLK_115", 1).unwrap();
        g.heal(0, x, 3);
        g.flush().unwrap();
        assert_eq!(g.e[x].hp, 5);
        g.silence_minion(z);
        g.heal(0, x, 3);
        g.flush().unwrap();
        assert_eq!((g.e[x].hp, g.e[x].atk), (10, 2));
        assert_eq!(g.e[g.p[0].board[3]].f.cost, 3);
        g.e[x].hp -= 3;
        g.heal(0, x, 2);
        g.flush().unwrap();
        assert_eq!((g.e[x].hp, g.e[x].atk), (11, 4));
        assert_eq!(g.p[0].board.len(), 4);
    }
    #[test]
    fn healing_blackguard_uses_actual_and_group_counts_overheals() {
        let mut g = fixture(&["ETC_332"]);
        let z = g.spawn(0, "ICC_245", 0).unwrap();
        g.e[z].hp -= 3;
        g.spawn(0, "WW_381", 1).unwrap();
        let y = g.spawn(1, "CS2_182", 0).unwrap();
        let hero = g.p[0].hero;
        g.e[hero].hp = 29;
        g.heal(0, hero, 6);
        g.flush().unwrap();
        assert_eq!(g.e[y].hp, 4);
        play(&mut g, 1, 0);
        assert_eq!(g.e[y].hp, 2);
        assert_eq!(g.e[g.p[0].board[2]].atk, 2);
    }
}
