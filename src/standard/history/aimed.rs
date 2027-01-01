use super::combat::strike;
use super::*;

impl Side {
    pub(in crate::standard) fn si7_count(&self) -> i32 {
        self.extra()
            .plays
            .iter()
            .filter(|r| {
                matches!(
                    r.face.name,
                    "CAP_000"
                        | "CAP_003"
                        | "EX1_134"
                        | "CORE_EX1_134"
                        | "EX1_186"
                        | "CORE_EX1_186"
                        | "ONY_030"
                        | "SW_411"
                        | "SW_412"
                        | "SW_413"
                        | "SW_417"
                        | "SW_418"
                )
            })
            .count() as i32
    }
}
impl Duel {
    pub(in crate::standard) fn sized_transform(
        &mut self,
        id: Id,
        x: Id,
        size: i64,
        rush: bool,
    ) -> Checked {
        let c = self.e[x].name();
        let entry = self.e[id].residence;
        self.transform_material(id, c, Some(x))?;
        if self.e[id].name() == c && self.e[id].residence != entry {
            self.mask_stats(id, size, size);
            if rush {
                self.e[id].flags |= RUSH;
            }
        }
        Ok(())
    }
}
fn destroy(g: &mut Duel, Play { id, t, .. }: Play) -> Checked {
    if t != 0 {
        g.destroy_by(id, t);
    }
    Ok(())
}
fn fragment(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if let Some(x) = g.select_tutor(i, None, |e| e.name() == "SCH_307t") {
        g.p[i].bury_destroyed(x);
        if g.rule_name(id) == "SCH_355" {
            g.perform(i, id, Effect::OthersDamage(3), usize::MAX)?;
        } else if t != 0 {
            g.ability_damage(i, id, t, 3);
        }
    }
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "AV_601" => Card::default().on(Window::PlayedRattle, Effect::None),
        "BAR_040" | "ETC_101" | "GIL_530" => Card::script(strike::<2>).target(Target::Character),
        "BAR_916" => Card::script(strike::<6>).target(Target::AnyMinionIfAvailable),
        "BT_106" => Card::script(|g, Play { i, id, .. }| {
            if let Some(k) = g.p[i].board.iter().position(|&x| x == id) {
                for x in g.neighbors(i, k) {
                    if x != 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 {
                        g.change_tier(x, 1)?;
                    }
                }
            }
            Ok(())
        }),
        "CFM_855" => Card::script(super::targets::silence).target(Target::AnyRattleIfAny),
        "DAL_030" | "ETC_110" | "YOG_501" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) {
                match g.rule_name(id) {
                    "DAL_030" => g.sized_transform(id, t, 2, false)?,
                    "ETC_110" => g.sized_transform(id, t, 3, false)?,
                    _ => g.transform_material(id, g.e[t].name(), Some(t))?,
                }
            }
            Ok(())
        })
        .target(match c {
            "DAL_030" => Target::FriendlyRattleIfAny,
            "ETC_110" => Target::AnyMinionIfAvailable,
            _ => Target::WoundedIfAny,
        }),
        "ETC_336" | "SW_411" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.rule_name(id) == "SW_411" {
                g.p[i].si7_count()
            } else {
                g.p[i]
                    .extra()
                    .plays
                    .iter()
                    .filter(|r| r.face.name == "ETC_336")
                    .count() as i32
            };
            g.perform(i, id, BuffSelf(n, n), usize::MAX)
        }),
        "JAM_014" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, id) {
                g.transform_material(t, g.e[id].name(), Some(id))?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "LOOT_111" => Card::script(destroy).target(Target::WeakIfAny),
        "OG_328" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.change_tier(t, 1)?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "RLK_711" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.buff(t, g.source_attack(i, id), 0);
            }
            Ok(())
        })
        .target(Target::HandMinion),
        "SCH_355" => Card::script(fragment),
        "SCH_517" => Card::script(fragment).target(Target::Character),
        "TRL_326" => Card::script(destroy)
            .target(Target::WoundedEnemyIfAny)
            .when(Condition::Dragon),
        "TTN_742" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                let x = g.copy_to_hand(i, t)?;
                g.e[x].temporary = true;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "ULD_162" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.living(i, t) {
                g.destroy_by(id, t);
                g.deaths()?;
                g.reactions
                    .push_back(Reaction::Effect(i, id, Summon("ULD_162t")));
            }
            Ok(())
        })
        .target(Target::FriendlyLackey),
        "ULD_162t" => Card::default(),
        "VAC_341" => Card::script(destroy).target(Target::EnemyAttackBound),
        "WW_906" | "YOG_527" => Card::script(strike::<4>).target(Target::Character),
        "TOY_391" => Card::script(|g, Play { i, .. }| {
            g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.local_cost() >= 5);
            Ok(())
        }),
        "REV_511" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].hand.contains(&t) {
                g.shuffle_hand_card(i, i, t, false);
            }
            Ok(())
        })
        .target(Target::OtherHand),
        "LOOT_517" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().runi_cry = Some(g.turn);
            Ok(())
        }),
        "RLK_218" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().spells_no_heroes = Some(g.turn);
            Ok(())
        }),
        "DAL_081" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().elusive_until_start = true;
            Ok(())
        }),
        "BAR_064" | "BOT_531" => Card::script(|g, Play { i, .. }| {
            let turn = g.turn;
            let bonus = &mut g.p[i].extra_mut().next_spell_power;
            *bonus = (turn, 2 + if bonus.0 == turn { bonus.1 } else { 0 });
            Ok(())
        }),
        "SW_112" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().next_fire_power += 2;
            Ok(())
        }),
        "SW_417" => Card::script(destroy)
            .when(Condition::Combo)
            .target(Target::ComboEnemyMinion),
        "ONY_030" => {
            Card::script(|g, Play { i, .. }| g.summon_from_tier(i, 1 + g.p[i].si7_count(), 1))
        }
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn aimed_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [34, 1]);
    }
    #[test]
    fn aimed_sized_rattle_and_weak_targets() {
        let mut g = fixture(&["EX1_096", "DAL_030"]);
        let x = g.spawn(0, "AV_601", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!((g.e[x].name(), g.e[x].atk, g.e[x].hp), ("EX1_096", 2, 2));
        assert!(g.e[x].has(RUSH));
        play(&mut g, 1, 10);
        let y = g.p[0].board[2];
        assert_eq!(g.e[y].name(), "EX1_096");
        let mut g = fixture(&["LOOT_111"]);
        g.spawn(1, "CS2_182", 0).unwrap();
        g.spawn(1, "CS2_231", 1).unwrap();
        assert!(!g.legal(0).contains(&[2, 1, 20, 0]));
        play(&mut g, 1, 21);
        assert_eq!(g.p[1].board.len(), 1);
    }
    #[test]
    fn aimed_held_conditions_and_fragments() {
        let mut g = fixture(&["WW_906"]);
        assert!(!g.legal(0).contains(&[2, 1, 2, 0]));
        g.gain(0, "CS2_182").unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        let mut g = fixture(&["SCH_517"]);
        g.p[0].deck = vec![g.alloc("SCH_307t").unwrap()];
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 27);
        assert!(g.p[0].deck.is_empty());
    }
    #[test]
    fn aimed_spell_modifiers_and_gates() {
        let mut g = fixture(&["BOT_531", "CORE_CS2_024", "CORE_CS2_024"]);
        for t in [0, 2, 2] {
            play(&mut g, 1, t);
        }
        assert_eq!(g.e[g.p[1].hero].hp, 22);
        let mut g = fixture(&["RLK_218", "CORE_CS2_029"]);
        play(&mut g, 1, 0);
        let legal = g.legal(0);
        assert!(!legal.iter().any(|a| a[0] == 2 && matches!(a[2], 1 | 2)));
        assert!(legal.contains(&[2, 1, 10, -1]));
    }
    #[test]
    fn aimed_history_uses_prior_plays() {
        let mut g = fixture(&["SW_411", "SW_411", "SW_417"]);
        let a = g.p[0].hand[0];
        let b = g.p[0].hand[1];
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[a].atk, g.e[a].f.atk);
        assert_eq!(g.e[b].atk, g.e[b].f.atk + 1);
        assert_eq!(g.cost(0, g.p[0].hand[0]), 5);
        let mut g = fixture(&["TOY_391"]);
        let x = g.alloc("TOY_503").unwrap();
        g.p[0].deck = vec![g.alloc("CS2_182").unwrap(), x];
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand, [x]);
    }
}
