use super::*;

const RIDERS: [Name; 4] = ["ICC_829t2", "ICC_829t3", "ICC_829t4", "ICC_829t5"];
impl Duel {
    fn rider_present(&self, i: Seat, c: Name) -> bool {
        self.p[i]
            .board
            .iter()
            .any(|&x| self.e[x].name() == c && self.living(i, x))
    }
    pub(in crate::standard) fn check_horsemen(&mut self, i: Seat) {
        if RIDERS.iter().all(|&c| self.rider_present(i, c)) {
            self.e[self.p[1 - i].hero].hp = 0;
        }
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "ICC_810" => Card::script(|g, Play { i, .. }| {
            let options = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "minion" && g.e[x].has(DRAIN))
                .collect();
            if let Some(x) = g.pick_from(options, 1).pop() {
                g.buff(x, 2, 2);
            }
            Ok(())
        }),
        "ICC_912" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let flags = g.p[i]
                    .deck
                    .iter()
                    .filter(|&&x| g.e[x].f.kind == "minion")
                    .fold(0, |v, &x| v | g.e[x].flags);
                g.e[id].flags |= flags & (TAUNT | SHIELD | DRAIN | WIND);
            }
            Ok(())
        }),
        "ICC_481" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                g.change_tier(x, 2)?;
            }
            Ok(())
        }),
        "ICC_481p" => {
            Card::script(|g, Play { t, .. }| g.change_tier(t, 1)).target(Target::FriendlyMinion)
        }
        "ICC_828" => Card::play(EnemyDamage(2, false)),
        "ICC_828p" => Card::script(|g, Play { id, .. }| {
            let options = g.pick("zombie_first", 3, false)?;
            g.names(Choice::CraftFirst(craft::BEAST, 0), id, options);
            Ok(())
        }),
        "ICC_829" => Card::play(Equip("ICC_829t")),
        "ICC_829p" => Card {
            needs_area: true,
            ..Card::script(|g, Play { i, .. }| {
                let pool = RIDERS
                    .into_iter()
                    .filter(|&c| !g.rider_present(i, c))
                    .collect();
                if let Some(c) = g.pick_from(pool, 1).pop() {
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
                Ok(())
            })
        },
        "ICC_830" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if g.attack(g.side(x), x) >= 5 {
                    g.destroy_by(id, x);
                }
            }
            g.deaths()
        }),
        "ICC_830p" | "ICC_831p" | "ICC_833h" => Card::script(|g, Play { i, id, t, .. }| {
            let name = g.rule_name(id);
            let summon = name == "ICC_833h" && g.e[t].f.kind == "minion" && g.e[t].hp > 0;
            g.ability_damage(
                i,
                id,
                t,
                match name {
                    "ICC_830p" => 2,
                    "ICC_831p" => 3,
                    _ => 1,
                },
            );
            let killed = summon && g.e[t].hp <= 0;
            g.deaths()?;
            if killed {
                g.spawn_by_card(i, i, "ICC_833t", usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "ICC_833" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().elemental_drain = true;
            g.spawn_by_card(i, i, "ICC_833t", usize::MAX)
        }),
        "ICC_834" => Card::play(Equip("ICC_834w")),
        "ICC_834h" => Card::play(OthersDamage(1)),
        "ICC_829t" | "ICC_834w" | "ICC_833t" | "ICC_829t2" | "ICC_829t3" | "ICC_829t4"
        | "ICC_829t5" => Card::default(),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn hero(c: Name, role: usize) -> Duel {
        let mut g = fixture(&[c]);
        play(&mut g, 1, 0);
        assert_eq!(g.role(0), role);
        assert_eq!(g.p[0].armor, 5);
        g.p[0].mana = 10;
        g
    }
    #[test]
    fn knights_steal_health_and_buff_live_keywords() {
        let mut g = fixture(&["ICC_810", "ICC_912", "ICC_829t", "CS2_171"]);
        g.e[g.p[0].hand[3]].flags |= DRAIN;
        play(&mut g, 1, 0);
        let x = g.p[0].hand[2];
        assert_eq!((g.e[x].atk, g.e[x].hp), (3, 3));
        g.p[0].deck.clear();
        g.p[0].hand.pop();
        g.p[0].deck.push(x);
        play(&mut g, 1, 0);
        let y = g.p[0].board[1];
        assert!(g.e[y].has(DRAIN));
        assert!(!g.e[y].has(CHARGE));
    }
    #[test]
    fn knights_rexxar_damages_minions_then_builds_beast() {
        let mut g = fixture(&["ICC_828"]);
        let target = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[target].hp, 3);
        assert_eq!(g.role(0), 5);
        g.apply([3, 0, 0, 0]).unwrap();
        for _ in 0..2 {
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert!(g.e[g.p[0].hand[0]].tribe("beast"));
    }
    #[test]
    fn knights_guldan_resurrects_each_demon_and_drains() {
        let mut g = fixture(&["ICC_831"]);
        g.p[0].deaths.extend([&book().faces["EX1_tk34"]; 4]);
        g.e[g.p[0].hero].hp = 17;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 4);
        g.p[0].mana = 2;
        g.apply([3, 0, 2, 0]).unwrap();
        assert_eq!(g.e[g.p[0].hero].hp, 20);
    }
    #[test]
    fn knights_horsemen_require_distinct_living_riders() {
        let mut g = hero("ICC_829", 4);
        assert!(g.e[g.p[0].weapon].has(DRAIN));
        for c in &RIDERS[..3] {
            g.spawn(0, c, 0).unwrap();
        }
        g.spawn(0, RIDERS[0], 0).unwrap();
        assert!(g.e[g.p[1].hero].hp > 0);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 0);
    }
    #[test]
    fn knights_jaina_summons_on_kill_and_keeps_aura_after_replacement() {
        let mut g = hero("ICC_833", 8);
        g.spawn(1, "CS2_171", 0).unwrap();
        g.apply([3, 0, 20, 0]).unwrap();
        assert_eq!(g.p[0].board.len(), 2);
        g.gain(0, "ICC_834").unwrap();
        play(&mut g, 1, 0);
        assert!(g.e[g.p[0].weapon].f.cleave);
        g.p[0].mana = 2;
        g.apply([3, 0, 0, 0]).unwrap();
        for &x in &g.p[0].board {
            assert_ne!(g.board_flags(0, x) & DRAIN, 0);
            assert_eq!(g.e[x].hp, 5);
        }
    }
    #[test]
    fn knights_anduin_refresh_and_thrall_tiers() {
        let mut g = hero("ICC_830", 0);
        g.apply([3, 0, 2, 0]).unwrap();
        assert!(!g.legal(0).contains(&[3, 0, 2, 0]));
        g.gain(0, "CS2_171").unwrap();
        play(&mut g, 1, 0);
        g.apply([3, 0, 2, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 26);
        g.gain(0, "ICC_481").unwrap();
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!(g.e[x].f.cost, 3);
        g.p[0].mana = 2;
        g.apply([3, 0, 10, 0]).unwrap();
        assert_eq!(g.e[x].f.cost, 4);
    }
}
