use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Eat,
    Honor,
    Neighbor,
    Demon,
    Weapon,
    DeckCopy,
    Decay,
    Alone,
    Jeeves,
    Chest,
    TutorTen,
    Cook,
    Students,
    Trick,
    Investor,
    Split,
    Overload,
    Sleep,
    Cheese,
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        use Reward::*;
        let j = 1 - i;
        match self {
            Eat => {
                if g.living(i, id) {
                    if let Some(t) = g.random_minion(j, id) {
                        let (a, h) = (g.attack(j, t).max(0), g.e[t].hp);
                        g.destroy_by(id, t);
                        g.buff(id, a, h);
                        g.deaths()?;
                    }
                }
            }
            Honor => {
                let mut exact = 0;
                for x in g.characters(j) {
                    let hp = g.e[x].hp;
                    g.ability_damage(i, id, x, 2);
                    if g.e[x].f.kind == "minion" && hp > 0 && g.e[x].hp == 0 {
                        exact += 1;
                    }
                }
                for _ in 0..exact {
                    g.heal(i, g.p[i].hero, 4);
                }
                g.deaths()?;
            }
            Neighbor => {
                if let Some(pos) = g.p[i].board.iter().position(|&x| x == id) {
                    let targets = g
                        .neighbors(i, pos)
                        .into_iter()
                        .filter(|&x| {
                            x != 0
                                && g.e[x].f.kind == "minion"
                                && g.e[x].dormant == 0
                                && g.living(i, x)
                        })
                        .collect();
                    if let Some(x) = g.pick_from(targets, 1).pop() {
                        g.transform_material(x, g.e[id].name(), Some(id))?;
                    }
                }
            }
            Demon => {
                let pool = book()
                    .roots
                    .iter()
                    .copied()
                    .filter(|c| {
                        let f = &book().faces[c];
                        f.kind == "minion"
                            && f.tribes.split(',').any(|t| matches!(t, "demon" | "all"))
                    })
                    .collect();
                if let Some(c) = g.pick_from(pool, 1).pop() {
                    g.gain(i, c)?;
                }
            }
            Weapon => {
                let w = g.p[i].weapon;
                if w != 0 {
                    let cost = g.e[w].f.cost + 1;
                    let pool = book()
                        .roots
                        .iter()
                        .copied()
                        .filter(|c| {
                            let f = &book().faces[c];
                            f.kind == "weapon" && f.cost == cost
                        })
                        .collect();
                    if let Some(c) = g.pick_from(pool, 1).pop() {
                        g.e[w] = Piece {
                            face_replaced: true,
                            order: g.e[w].order,
                            cost_origin: g.order,
                            ..Piece::new(&book().faces[c])
                        };
                    }
                }
            }
            DeckCopy => {
                if g.p[i].board.len() < 7 {
                    let pool = g.p[i]
                        .deck
                        .iter()
                        .copied()
                        .filter(|&x| g.e[x].f.kind == "minion")
                        .collect();
                    if let Some(x) = g.pick_from(pool, 1).pop() {
                        g.copy_group(i, x, usize::MAX, |g, y| g.set_stats(y, 5, 5))?;
                    }
                }
            }
            Decay => {
                if g.living(i, id) {
                    if g.rng.below(2) == 0 {
                        g.buff(id, -1, 0);
                    } else {
                        g.buff(id, 0, -1);
                        g.deaths()?;
                    }
                }
            }
            Alone => {
                if g.living(i, id) && g.minions(i).len() == 1 {
                    g.destroy_by(id, id);
                    g.deaths()?;
                }
            }
            Jeeves => g.perform(g.active, id, Effect::DrawToThree, usize::MAX)?,
            Chest => {
                if g.living(i, id) {
                    g.e[id].atk = 4;
                }
            }
            TutorTen => {
                g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.local_cost() == 10);
            }
            Cook => {
                if g.p[j].hero_hit_turn == g.turn && g.p[j].hero_damage >= 3 {
                    g.draw(i);
                }
            }
            Students => {
                for _ in 0..2 {
                    g.spawn_group(i, i, "SCH_337t", usize::MAX, |g, x| {
                        g.reactions
                            .push_back(Reaction::RandomAttack(i, x, g.e[x].order));
                        Ok(())
                    })?;
                }
            }
            Trick => {
                let pool = book().pools["any_spell"]
                    .iter()
                    .copied()
                    .filter(|c| book().faces[c].cost <= 3)
                    .collect();
                if let Some(c) = g.pick_from(pool, 1).pop() {
                    g.cast_stored(i, c)?;
                }
            }
            Investor | Overload => {
                let pool = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| self == Investor || book().overload_ids.contains(g.e[x].name()))
                    .collect();
                if let Some(x) = g.pick_from(pool, 1).pop() {
                    g.e[x].discount += if self == Investor && g.rng.below(2) == 0 {
                        -1
                    } else {
                        1
                    };
                }
            }
            Split => {
                let n = g.attack(i, id).clamp(0, i64::from(i32::MAX));
                g.split_hits(i, id, n as i32)?;
            }
            Sleep => {
                if g.living(i, id) && g.rng.below(2) == 0 {
                    g.e[id].entered = g.turn;
                }
            }
            Cheese => {
                if g.living(i, id) {
                    g.summon_sized(i, "VAC_339t", g.attack(i, id), g.e[id].hp)?;
                }
            }
        }
        Ok(())
    }
}
fn pack(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let n = g.p[i].deck.len().min(2);
    if n == 0 {
        return Ok(());
    }
    let ids: Vec<_> = g.p[i].deck.drain(..n).collect();
    for &x in &ids {
        for reward in &mut g.p[i].trail_rewards {
            reward.left_deck(x);
        }
    }
    g.check_parity();
    let case = g.alloc(if n == 2 { "VAC_935t" } else { "VAC_935t2" })?;
    g.e[case].extra_mut().stored_deck_cards = ids;
    g.give(i, case);
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let on = |window, body| Card::default().on(window, body);
    let reward = |r| Historical(Ability::Upkeep(r));
    Some(match c {
        "VAC_935" => Card::script(pack),
        "VAC_935t" | "VAC_935t2" => Card::script(|g, Play { i, id, .. }| {
            for x in g.e[id].extra().stored_deck_cards.clone() {
                g.copy_to_hand(i, x)?;
            }
            Ok(())
        }),
        "WON_104" => Card::script(|g, Play { i, .. }| {
            for _ in 0..7 {
                if g.p[i].board.len() == 7 {
                    break;
                }
                g.spawn_by_card(i, i, "CS2_065", usize::MAX)?;
                if g.minions(1 - i).len() <= g.minions(i).len() {
                    break;
                }
            }
            Ok(())
        }),
        "LOE_009t" | "ULD_215t" | "SCH_337t" | "VAC_339t" | "CFM_697" => Card::default(),
        "AV_139" => on(End, reward(Reward::Eat)),
        "AV_340" => on(End, reward(Reward::Honor)),
        "BOT_423" => on(End, DiscountHandMinion(7)),
        "BT_190" => on(End, reward(Reward::Neighbor)),
        "BT_256" => on(End, BuffAnother(2)),
        "CFM_663" => on(End, reward(Reward::Demon)),
        "CFM_754" | "WON_108" => on(End, BuffRandomHand(2, 2)),
        "DED_511" => on(End, reward(Reward::Weapon)),
        "DMF_053" => on(End, reward(Reward::DeckCopy)),
        "ETC_089" => on(EitherStart, reward(Reward::Decay)),
        "GVG_077" => on(EitherEnd, reward(Reward::Alone)),
        "GVG_094" => on(EitherEnd, reward(Reward::Jeeves)),
        "LOE_009" => on(End, Summon("LOE_009t")),
        "LOOT_041" => on(Start, AttackRandom(false)),
        "LOOT_134" => on(Start, reward(Reward::Chest)),
        "LOOT_394" => on(End, SummonTier(1, 1)),
        "OG_290" => on(Start, reward(Reward::TutorTen)),
        "REV_016" => on(End, reward(Reward::Cook)),
        "SCH_337" => on(End, reward(Reward::Students)),
        "SCH_537" => on(End, reward(Reward::Trick)),
        "SW_036" => on(End, reward(Reward::Investor)),
        "TOY_824" => on(End, reward(Reward::Split)),
        "TTN_833" => on(End, reward(Reward::Overload)),
        "ULD_180" => on(Start, reward(Reward::Sleep)),
        "ULD_215" => on(End, Summon("ULD_215t")),
        "VAC_339" => on(End, reward(Reward::Cheese)),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn upkeep_pack_moves_top_and_restores_material_without_draw() {
        for n in 0..=3 {
            let mut g = fixture(&["VAC_935"]);
            g.p[0].deck.clear();
            for c in ["CS2_182", "CS2_171", "CS2_029"].into_iter().take(n) {
                let x = g.alloc(c).unwrap();
                g.e[x].discount = 1;
                g.p[0].deck.push(x);
            }
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].deck.len(), n.saturating_sub(2));
            if n != 0 {
                play(&mut g, 1, 0);
            }
            assert_eq!(g.p[0].hand.len(), n.min(2));
            for &x in &g.p[0].hand {
                assert_eq!(g.e[x].discount, 1);
            }
        }
    }
    #[test]
    fn upkeep_hero_strike_and_repeat_until_equal() {
        let mut g = fixture(&["WON_104"]);
        for _ in 0..5 {
            g.spawn(1, "CS2_182", 0).unwrap();
        }
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 5);
        let x = g.spawn(0, "CFM_697", 0).unwrap();
        g.combat(0, x, g.p[1].hero).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[x].f.cost, 6);
    }
    #[test]
    fn upkeep_each_end_and_start_is_reachable() {
        for c in [
            "AV_139", "AV_340", "BOT_423", "BT_190", "BT_256", "CFM_663", "CFM_754", "DED_511",
            "DMF_053", "ETC_089", "GVG_077", "GVG_094", "LOE_009", "LOOT_041", "LOOT_134",
            "LOOT_394", "OG_290", "REV_016", "SCH_337", "SCH_537", "SW_036", "TOY_824", "TTN_833",
            "ULD_180", "ULD_215", "VAC_339", "WON_108",
        ] {
            let mut g = fixture(&["WW_382"]);
            let x = g.spawn(0, c, 0).unwrap();
            if c != "GVG_077" {
                g.spawn(0, "CS2_182", 1).unwrap();
            }
            let w = g.alloc("CS2_080").unwrap();
            g.install_weapon(0, w);
            let y = g.spawn(1, "CS2_172", 0).unwrap();
            g.damage(g.p[1].hero, 3);
            g.apply([1, 0, 0, 0]).unwrap_or_else(|e| panic!("{c} {e}"));
            match c {
                "AV_139" => {
                    assert!(!g.p[1].board.contains(&y));
                    assert_eq!(g.e[x].atk, 6);
                }
                "AV_340" => assert!(!g.p[1].board.contains(&y)),
                "BT_190" => assert_eq!(g.e[g.p[0].board[1]].name(), c),
                "BOT_423" => assert_eq!(g.e[g.p[0].hand[0]].discount, 7),
                "TTN_833" => assert_eq!(g.e[g.p[0].hand[0]].discount, 1),
                "GVG_077" => assert!(g.p[0].board.is_empty()),
                "GVG_094" => assert_eq!(g.p[0].hand.len(), 3),
                "REV_016" => assert_eq!(g.p[0].hand.len(), 2),
                "VAC_339" => assert!(g.controlled(0, "VAC_339t")),
                _ => {}
            }
            if matches!(
                c,
                "ETC_089" | "LOOT_041" | "LOOT_134" | "OG_290" | "ULD_180"
            ) {
                g.apply([1, 0, 0, 0]).unwrap();
            }
            if c == "LOOT_134" {
                assert_eq!(g.e[x].atk, 4);
            }
        }
    }
}
