//! Death-linked abilities, dormant forms and Infuse upgrades in historical pools.
use super::wave::Ability;
use super::*;
const RELICS: [Name; 3] = ["REV_508", "REV_834", "REV_943"];

impl Piece {
    pub(in crate::standard) fn infuse(&mut self, beast: bool, attack: i64) {
        let (limit, next) = match self.name() {
            "REV_835" => (5, "REV_835t"),
            "REV_019" => (4, "REV_019t"),
            "MAW_009" if beast => (3, "MAW_009t"),
            "REV_013" => (5, "REV_013t"),
            "REV_336" => (5, "REV_336t4"),
            "NX2_011" => (6, "NX2_011t"),
            "REV_244" => (3, "REV_244t"),
            "REV_601" => (3, "REV_601t"),
            "CORE_REV_906" | "REV_906" | "REV_906t" => {
                self.progress += 1;
                if self.progress == 2 {
                    self.infused_bonus += i32::from(self.name() == "REV_906t");
                    self.upgrade_hand("REV_906t", 0);
                }
                return;
            }
            "MAW_033" => (7, "MAW_033t"),
            "NX2_005" => (2, "NX2_005t"),
            "REV_017" => (5, "REV_017t"),
            "REV_352" => (3, "REV_352t"),
            "REV_353" => (4, "REV_353t"),
            "REV_353t" => (4, "REV_353t2"),
            "REV_843" => {
                self.extra_mut().infuse_attack += attack;
                (3, "REV_843t")
            }
            "REV_935" => (2, "REV_935t"),
            "REV_937" => (5, "REV_937t"),
            "REV_956" => (3, "REV_956t"),
            "REV_957" => (4, "REV_957t"),
            "REV_958" => (3, "REV_958t"),
            _ => return,
        };
        self.progress += 1;
        if self.progress == limit {
            self.upgrade_hand(next, if next == "REV_353t" { 0 } else { limit });
            if next == "REV_843t" {
                let n = std::mem::take(&mut self.extra_mut().infuse_attack);
                self.gain_stats(n, n);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Gorm,
    Flight,
    Sleep(Name),
    Hunt,
    ReturnClaim,
    Doll,
    Spirit,
    Discount,
    Totems(usize),
    Shaffar,
    Infection(Seat),
}
fn reward(r: Reward) -> Effect {
    Effect::Historical(Ability::Awakening(r))
}
pub(in crate::standard) fn hunt() -> Effect {
    reward(Reward::Hunt)
}

impl Duel {
    pub(in crate::standard) fn pass_shaffar(&mut self, i: Seat) {
        if let Some(x) = self.random_hand_minion(i) {
            if self.e[x].name() != "GDB_143" && !self.e[x].extra().shaffar {
                self.e[x].gain_stats(3, 3);
                self.e[x].extra_mut().shaffar = true;
            }
        }
    }
}

impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        match self {
            Self::Sleep(c) => {
                if g.living(i, id) {
                    g.e[id].dormant = INDEFINITE_DORMANCY;
                    g.e[id].extra_mut().sleep_progress = 0;
                    g.refresh_team(i);
                } else {
                    g.summon_dormant_group(i, c, k, INDEFINITE_DORMANCY)?;
                }
            }
            Self::Gorm => {
                if !g.living(i, id) || g.e[id].dormant == 0 {
                    return Ok(());
                }
                let pos = g.p[i].board.iter().position(|&x| x == id).unwrap();
                if let Some(&x) = g.p[i].board.get(pos + 1) {
                    if g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0 {
                        g.destroy_by(id, x);
                        for _ in 0..2 {
                            g.e[id].tick_dormancy(g.turn);
                        }
                        g.refresh_team(i);
                    }
                }
            }
            Self::Flight => {
                if let Some(route) = g.e[id].extra_mut().stored.take() {
                    flight_reward(g, i, id, route)?;
                }
            }
            Self::Hunt => {
                if g.p[i].board.len() < 7 {
                    if let Some(x) =
                        g.select_tutor(i, None, |e| e.f.kind == "minion" && e.tribe("beast"))
                    {
                        g.recruit_with(i, i, x, usize::MAX, |g, y| {
                            g.e[y].flags |= RUSH;
                            g.e[y].extra_mut().hunt = Some((i, g.turn));
                        })?;
                    }
                }
            }
            Self::ReturnClaim => {
                for &(x, entry) in &g.e[id].extra().claimed.clone() {
                    if g.living(i, x) && g.e[x].residence == entry {
                        g.restore_control(x, 1 - i);
                    }
                }
            }
            Self::Doll => {
                // The curse lives on the victim. Silence and re-entry remove it.
                let entry = g.e[id].residence;
                for x in g.all() {
                    if g.e[x].extra().cursed_by.contains(&(id, entry)) {
                        g.destroy_by(id, x);
                    }
                }
            }
            Self::Spirit => {
                if g.living(i, id) {
                    g.summon_sized(i, "BT_721t", g.attack(i, id), g.e[id].hp)?;
                }
            }
            Self::Discount => {
                let choices: Vec<_> = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "spell")
                    .collect();
                for x in g.sample(&choices, 2) {
                    g.e[x].discount += 1;
                }
            }
            Self::Totems(n) => {
                for _ in 0..n {
                    let c = TOTEMS[g.rng.below(TOTEMS.len())];
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            Self::Shaffar => g.pass_shaffar(i),
            Self::Infection(owner) => g.spawn_by_card(owner, owner, "RLK_118t3", usize::MAX)?,
        }
        Ok(())
    }
}

fn flight_reward(g: &mut Duel, i: Seat, id: Id, c: Name) -> Checked {
    match c {
        "SW_079t" => g.perform(i, id, Effect::FromPool("adventurer"), usize::MAX),
        "SW_079t2" => {
            g.heal(i, g.p[i].hero, 10);
            Ok(())
        }
        "SW_079t3" => g.split_hits(i, id, 12),
        _ => Err(5),
    }
}

fn abduct(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t != 0 && g.living(1 - i, t) {
        if g.p[i].board.len() == 7 {
            g.destroy_by(id, t);
            return g.deaths();
        }
        g.take_control(i, t);
        if g.rule_name(id) == "AV_331" && g.living(i, id) {
            let entry = g.e[t].residence;
            g.e[id].extra_mut().claimed.push((t, entry));
        }
    }
    Ok(())
}

fn devour(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t == 0 || !g.living(1 - i, t) {
        return Ok(());
    }
    let mut targets = vec![t];
    if g.rule_name(id) == "REV_017t" {
        let pos = g.p[1 - i].board.iter().position(|&x| x == t).unwrap();
        targets.extend(g.neighbors(1 - i, pos).into_iter().filter(|&x| {
            x != 0 && g.e[x].hp > 0 && g.e[x].dormant == 0 && g.e[x].f.kind == "minion"
        }));
    }
    let a: i64 = targets.iter().map(|&x| g.attack(1 - i, x)).sum();
    let h: i64 = targets.iter().map(|&x| g.e[x].hp).sum();
    for x in targets {
        g.destroy_by(id, x);
    }
    if g.living(i, id) {
        g.buff(id, a, h);
    }
    g.deaths()
}

fn relic(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let n = g.p[i].extra().relic_level + 1;
    g.p[i].extra_mut().relic_level = n;
    match g.e[id].name() {
        "REV_508" => draws::Group::start(g, i, id, 2, draws::Reward::RelicDiscount(n)),
        "REV_834" => {
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::RandomHit(g.spell(i, n))));
            }
            Ok(())
        }
        "REV_943" => {
            for _ in 0..2 {
                g.summon_sized(i, "REV_943t", n.into(), n.into())?;
            }
            Ok(())
        }
        _ => Err(5),
    }
}

fn reset_mana(g: &mut Duel, Play { id, .. }: Play) -> Checked {
    let cap = if g.rule_name(id) == "TRL_564" { 5 } else { 10 };
    for p in &mut g.p {
        p.max = cap.min(p.mana_cap);
        p.locked = p.locked.min(p.max);
        p.mana = p.mana.min(p.max - p.locked + p.temp);
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let death = |r| passive.on(Death, reward(r));
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "AV_331" => Card::script(abduct)
            .target(Target::EnemyIfAny)
            .on(Death, reward(Reward::ReturnClaim)),
        "MAW_033t" => Card::script(abduct).target(Target::EnemyIfAny),
        "MAW_033" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
                g.deaths()?;
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "GIL_614" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                let entry = g.e[id].residence;
                g.e[t].extra_mut().cursed_by.push((id, entry));
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable)
        .on(Death, reward(Reward::Doll)),
        "SCH_513" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && g.p[i].hero_changed_turn == g.turn {
                g.destroy_by(id, t);
                g.deaths()?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "ULD_720" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.living(i, t) && g.e[t].hp < g.e[t].max {
                g.copy_current(i, t, usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::WoundedAllyIfAny),
        "REV_017" | "REV_017t" => Card::script(devour).target(Target::EnemyIfAny),
        "REV_353" | "REV_353t" | "REV_353t2" => Card::script(|g, Play { i, id, .. }| {
            let count = match g.rule_name(id) {
                "REV_353" => 1,
                "REV_353t" => 2,
                _ => 3,
            };
            for c in g.sample(&["REV_353t3", "REV_353t4", "REV_353t5"], count) {
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "REV_353t4" => Card {
            friendly_attack: 1,
            ..passive
        },
        "REV_353t3" | "REV_353t5" | "BT_721t" | "REV_943t" => passive,
        "REV_937" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::DiscoverCast,
                id,
                RELICS.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "REV_937t" => Card::script(|g, Play { i, id, .. }| {
            let mut cards = RELICS;
            g.rng.shuffle(&mut cards);
            for c in cards {
                g.reactions.push_back(Reaction::Effect(i, id, CastNamed(c)));
            }
            Ok(())
        }),
        "REV_508" | "REV_834" | "REV_943" => Card::script(relic),
        "MAW_031" => aura(Aura::InfuseDeck),
        "NX2_005" | "NX2_005t" => Card::script(|g, Play { i, id, .. }| {
            let bonus = 2 * i64::from(g.e[id].combo_active) + 4 * i64::from(g.p[i].max >= 8);
            if bonus > 0 {
                g.buff(id, bonus, bonus);
            }
            Ok(())
        }),
        "REV_352" | "REV_352t" | "REV_843" | "REV_843t" | "REV_956" | "REV_956t" | "REV_957"
        | "REV_957t" => passive,
        "REV_935" => passive.on(End, reward(Reward::Totems(1))),
        "REV_935t" => passive.on(End, reward(Reward::Totems(2))),
        "REV_958" | "REV_958t" => Card::script(|g, Play { i, id, .. }| {
            let upgraded = g.rule_name(id) == "REV_958t";
            for _ in 0..2 {
                g.spawn_group(i, i, "CS2_101t", usize::MAX, |g, x| {
                    if upgraded {
                        g.buff(x, 2, 0);
                        g.e[x].flags |= SHIELD;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "DAL_357" | "RLK_604" | "WON_011" => death(Reward::Sleep(name)),
        "GDB_842" => Card {
            dormant_turns: 5,
            ..passive.on(End, reward(Reward::Gorm))
        },
        "LOOT_526" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::play(ShuffleCopies("LOOT_526t", 3, true))
        },
        "LOOT_526t" => Card::script(|g, Play { i, .. }| {
            g.count_sleepers(1 - i, "LOOT_526", 1, 3);
            Ok(())
        }),
        "SW_077" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..passive
        },
        "SW_079" => Card::script(|g, Play { i, id, .. }| {
            g.offer_for(
                i,
                Choice::Flight(g.e[id].residence),
                id,
                vec![("SW_079t", 0), ("SW_079t2", 0), ("SW_079t3", 0)],
            );
            Ok(())
        })
        .on(Awaken, reward(Reward::Flight)),
        "SW_079t" | "SW_079t2" | "SW_079t3" => {
            Card::script(|g, Play { i, id, .. }| flight_reward(g, i, id, g.rule_name(id)))
        }
        "AV_336" => Card::play(hunt()),
        "BT_721" => passive.on(End, reward(Reward::Spirit)),
        "ULD_268" => Card::script(|g, Play { i, .. }| {
            let n = g.p[i].deaths.len();
            if n > 0 && g.p[i].board.len() < 7 {
                let c = g.p[i].deaths[g.rng.below(n)].name;
                g.spawn_group(i, i, c, usize::MAX, |g, x| {
                    g.e[x].flags |= REBORN;
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "RLK_225" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                g.e[x]
                    .extra_mut()
                    .granted_rattles
                    .push(reward(Reward::Infection(i)));
            }
            Ok(())
        }),
        "DMF_189" => Card::play(BuffRandomHand(2, 2)),
        "TSC_217" => Card::script(|g, Play { i, id, .. }| {
            if g.e[id].outcast_active {
                let n = g.p[i].hand.len();
                if n > 0 {
                    g.e[g.p[i].hand[0]].discount += 1;
                }
                if n > 1 {
                    g.e[g.p[i].hand[n - 1]].discount += 1;
                }
            }
            Ok(())
        }),
        "TOY_390" => death(Reward::Discount),
        "REV_930" => Card {
            attack_bonus: cards::AttackBonus::Damaged(2),
            ..passive
        },
        "VAC_463" => aura(Aura::ForeignDiscount),
        "GIL_202" | "GIL_202t" | "DAL_434" | "VAC_328" => passive,
        "ICC_701" => Card::script(|g, _| {
            g.destroy_stored(true, |e| e.f.kind == "spell" && e.f.cost == 1);
            Ok(())
        }),
        "TRL_564" | "DRG_309" => Card::script(reset_mana),
        "GDB_143" => Card {
            spellburst: reward(Reward::Shaffar),
            ..passive
        },
        "REV_250" => aura(Aura::Pelagos),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};

    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }
    fn bury(g: &mut Duel, c: Name) {
        let x = g.spawn(0, c, usize::MAX).unwrap();
        kill(g, x);
    }
    fn turns(g: &mut Duel, n: usize) {
        for _ in 0..n {
            g.apply([1, 0, 0, 0]).unwrap();
        }
    }
    #[test]
    fn awakening_summon_return_play_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [40, 25]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            let deck = g.p[1].deck.clone();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(
                g.p[0].board == [x]
                    && g.wait.is_none()
                    && g.p[0].hand.is_empty()
                    && g.p[1].deck == deck,
                "{c}"
            );
            assert_eq!(g.e[x].dormant, book().faces[c].card.dormant_turns);
            n += 1;
        }
        assert_eq!(n, 16);
    }
    #[test]
    fn awakening_infuse_thresholds_and_deck_aura() {
        for (c, end, n) in [
            ("MAW_033", "MAW_033t", 7),
            ("REV_017", "REV_017t", 5),
            ("REV_352", "REV_352t", 3),
            ("REV_353", "REV_353t", 4),
            ("REV_353t", "REV_353t2", 4),
            ("REV_937", "REV_937t", 5),
            ("NX2_005", "NX2_005t", 2),
            ("REV_935", "REV_935t", 2),
            ("REV_956", "REV_956t", 3),
            ("REV_957", "REV_957t", 4),
            ("REV_958", "REV_958t", 3),
        ] {
            let mut g = fixture(&[c]);
            let x = g.p[0].hand[0];
            let y = g.alloc(c).unwrap();
            g.p[0].deck = vec![y];
            let aura = g.spawn(0, "MAW_031", 0).unwrap();
            for _ in 1..n {
                bury(&mut g, "CS2_231");
            }
            assert_eq!(g.e[x].name(), c);
            assert_eq!(g.e[y].name(), c);
            g.silence_minion(aura);
            bury(&mut g, "CS2_231");
            assert_eq!(g.e[x].name(), end);
            assert_eq!(g.e[y].name(), c);
            g.spawn(0, "MAW_031", 1).unwrap();
            bury(&mut g, "CS2_231");
            assert_eq!(g.e[y].name(), end);
        }
        let mut g = fixture(&["REV_843", "REV_353"]);
        for c in ["CS2_182", "CS2_120", "CS2_231"] {
            let x = g.spawn(0, c, 0).unwrap();
            g.buff(x, 1, 0);
            g.e[x].hp = 0;
        }
        g.deaths().unwrap();
        let golem = &g.e[g.p[0].hand[0]];
        assert_eq!((golem.name(), golem.atk, golem.hp), ("REV_843t", 12, 12));
        for _ in 0..5 {
            bury(&mut g, "CS2_231");
        }
        assert_eq!(g.e[g.p[0].hand[1]].name(), "REV_353t2");
        play(&mut g, 2, 0);
        assert_eq!(g.p[0].board.len(), 4);
        for c in ["REV_353t3", "REV_353t4", "REV_353t5"] {
            assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == c));
        }
    }
    #[test]
    fn awakening_relic_order_discovery_and_power_growth() {
        let mut g = fixture(&["REV_937"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        let k = g
            .wait
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|&(c, _)| c == "REV_834")
            .unwrap();
        g.apply([5, 0, 0, 1 << k]).unwrap();
        assert_eq!(g.e[x].hp, 3);
        assert_eq!(g.p[0].extra().relic_level, 1);
        g.p[0].mana = 10;
        g.gain(0, "REV_943").unwrap();
        play(&mut g, 1, 0);
        for &x in &g.p[0].board[1..] {
            assert_eq!((g.e[x].atk, g.e[x].hp), (2, 2));
        }
        g.gain(0, "REV_508").unwrap();
        g.p[0].deck = vec![g.alloc("CS2_182").unwrap(), g.alloc("CS2_200").unwrap()];
        play(&mut g, 1, 0);
        assert_eq!(
            g.p[0]
                .hand
                .iter()
                .map(|&x| g.cost(0, x))
                .collect::<Vec<_>>(),
            [1, 3]
        );
        let mut g = fixture(&["REV_937t"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].extra().relic_level, 3);
        assert_eq!(g.p[0].hand.len(), 2);
        assert_eq!(g.p[0].board.len(), 3);
        assert!(g.wait.is_none());
    }
    #[test]
    fn awakening_curses_and_control_use_physical_links() {
        for mode in 0..5 {
            let mut g = fixture(&["GIL_614"]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            let other = g.spawn(1, "CS2_182", 1).unwrap();
            play(&mut g, 1, 20);
            let doll = g.p[0].board[0];
            match mode {
                1 => {
                    g.silence_minion(x);
                }
                2 => {
                    g.silence_minion(doll);
                }
                3 => g.transform_into(x, "CS2_200").unwrap(),
                4 => {
                    g.return_minion(1, x, 1, 0).unwrap();
                    g.p[1].hand.retain(|&id| id != x);
                    g.summon(1, x, 0).unwrap();
                }
                _ => {}
            }
            kill(&mut g, doll);
            assert_eq!(g.living(1, x), mode != 0);
            assert!(g.living(1, other));
        }
        for silence in [true, false] {
            let mut g = fixture(&["AV_331"]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, 20);
            let source = g.p[0].board[0];
            assert!(g.living(0, x));
            if silence {
                g.silence_minion(source);
            }
            kill(&mut g, source);
            assert_eq!(g.living(0, x), silence);
            assert_eq!(g.living(1, x), !silence);
        }
    }
    #[test]
    fn awakening_infusion_changes_target_result_and_neighbor_sweep() {
        for c in ["MAW_033", "MAW_033t"] {
            let mut g = fixture(&[c]);
            let x = g.spawn(1, "CS2_182", 0).unwrap();
            play(&mut g, 1, 20);
            assert_eq!(g.living(0, x), c == "MAW_033t");
            assert_eq!(g.p[1].grave.contains(&x), c == "MAW_033");
        }
        let mut g = fixture(&["REV_017t"]);
        for c in ["CS2_231", "CS2_182", "CS2_120", "CS2_200"] {
            g.spawn(1, c, usize::MAX).unwrap();
        }
        play(&mut g, 1, 21);
        assert_eq!(g.p[1].board.len(), 1);
        let e = &g.e[g.p[0].board[0]];
        assert_eq!((e.atk, e.hp), (11, 13));
        let mut g = fixture(&["RLK_225"]);
        let a = g.spawn(1, "CS2_120", 0).unwrap();
        let b = g.spawn(1, "CS2_120", 1).unwrap();
        play(&mut g, 1, 0);
        g.silence_minion(a);
        kill(&mut g, a);
        assert_eq!(g.p[0].board.len(), 1);
        kill(&mut g, b);
        assert_eq!(g.e[g.p[0].board[1]].name(), "RLK_118t3");
    }
    #[test]
    fn awakening_sleepers_require_actual_healing_fire_or_beast_deaths() {
        let mut g = fixture(&["CORE_CS2_029", "CORE_CS2_029", "CORE_CS2_024"]);
        let h = g.p[0].hero;
        for c in ["DAL_357", "WON_011", "RLK_604"] {
            bury(&mut g, c);
        }
        g.heal(0, h, 8);
        g.flush().unwrap();
        assert!(g.minions(0).is_empty());
        g.damage(h, 6);
        g.heal(0, h, 4);
        g.flush().unwrap();
        assert!(g.minions(0).is_empty());
        g.heal(0, h, 1);
        g.flush().unwrap();
        assert_eq!(g.minions(0).len(), 1);
        play(&mut g, 3, 2);
        assert_eq!(g.minions(0).len(), 1);
        for _ in 0..2 {
            play(&mut g, 1, 2);
            let phoenix = *g.minions(0).last().unwrap();
            assert_eq!(g.e[phoenix].name(), "RLK_604");
            kill(&mut g, phoenix);
        }
        // Thori'belore is both an Elemental and a Beast.
        assert_eq!(g.minions(0).len(), 2);
        assert!(g.minions(0).iter().any(|&x| g.e[x].name() == "WON_011"));
        let mut g = fixture(&[]);
        bury(&mut g, "WON_011");
        bury(&mut g, "CS2_120");
        assert!(g.minions(0).is_empty());
        bury(&mut g, "CS2_120");
        assert_eq!(g.minions(0).len(), 1);
    }
    #[test]
    fn awakening_prisoner_and_darkness_skip_own_play_and_wrong_side() {
        let mut g = fixture(&["SW_077", "CS2_231", "CS2_231", "CS2_231"]);
        for _ in 0..3 {
            play(&mut g, 1, 0);
        }
        let x = g.p[0].board[0];
        assert!(g.e[x].dormant > 0);
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].dormant, 0);
        let mut g = fixture(&["LOOT_526", "LOOT_526t"]);
        g.p[1].deck.clear();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        assert_eq!(g.p[1].deck.len(), 3);
        assert_eq!(g.e[x].extra().sleep_progress, 0);
        let last = g.alloc("CS2_182").unwrap();
        g.p[1].deck.push(last);
        g.draw(1);
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[x].dormant, 0);
        assert!(g.p[1].hand.contains(&last));
    }
    #[test]
    fn awakening_dormant_turns_and_flight_paths() {
        let mut g = fixture(&["GDB_842"]);
        g.spawn(0, "CS2_182", 0).unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        let x = g.p[0].board[0];
        turns(&mut g, 1);
        assert_eq!(g.p[0].board, [x]);
        assert_eq!(g.e[x].dormant, 3);
        turns(&mut g, 1);
        assert_eq!(g.e[x].dormant, 2);
        let mut g = fixture(&["SW_079"]);
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        let pilot = g.p[0].board[0];
        assert_eq!(g.e[pilot].dormant, 1);
        turns(&mut g, 2);
        assert_eq!(g.e[pilot].dormant, 0);
        assert!(book().pools["adventurer"].contains(&g.e[g.p[0].board[1]].name()));
    }
    #[test]
    fn awakening_spellburst_transfers_and_balances_only_friendly_targets() {
        let mut g = fixture(&["GDB_143", "OG_080f", "CS2_182"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        let x = g.p[0].hand[0];
        assert_eq!((g.e[x].atk, g.e[x].hp), (7, 8));
        play(&mut g, 1, 0);
        g.gain(0, "OG_080f").unwrap();
        let y = g.gain(0, "CS2_120").unwrap();
        play(&mut g, 1, 2);
        assert_eq!(g.e[y].atk, 5);
        let mut g = fixture(&["REV_250", "OG_080d", "OG_080d"]);
        let a = g.spawn(0, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_182", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 10);
        play(&mut g, 1, 20);
        assert_eq!((g.e[a].hp, g.e[b].hp), (7, 5));
    }
    #[test]
    fn awakening_attack_locks_and_thawed_after_silence() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "REV_930", 0).unwrap();
        g.damage(x, 1);
        assert!(g.legal(0).contains(&[4, 10, 2, 0]));
        assert_eq!(g.attack(0, x), 3);
        g.heal(0, x, 1);
        assert!(!g.legal(0).contains(&[4, 10, 2, 0]));
        let frozen = g.spawn(0, "VAC_328", 1).unwrap();
        g.spawn(0, "DAL_434", 2).unwrap();
        turns(&mut g, 2);
        assert!(g.e[frozen].freeze);
        assert!(!g.legal(0).contains(&[4, 12, 2, 0]));
        g.spawn(0, "CS2_142", 3).unwrap();
        assert!(g.legal(0).contains(&[4, 12, 2, 0]));
        g.silence_minion(frozen);
        g.refresh_team(0);
        assert!(g.legal(0).contains(&[4, 11, 2, 0]));
    }
    #[test]
    fn awakening_stats_claim_and_attack_chain() {
        let mut g = fixture(&["AV_336"]);
        g.p[0].deck = vec![g.alloc("CS2_120").unwrap(), g.alloc("CS2_120").unwrap()];
        g.spawn(1, "CS2_231", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck.len(), 1);
        g.apply([4, 11, 20, 0]).unwrap();
        assert!(g.p[0].deck.is_empty());
        assert_eq!(g.p[0].board.len(), 3);
        let mut g = fixture(&["ULD_720"]);
        let x = g.spawn(0, "BT_721", 0).unwrap();
        g.buff(x, 3, 2);
        g.damage(x, 1);
        play(&mut g, 1, 10);
        turns(&mut g, 1);
        let ooze = g.p[0]
            .board
            .iter()
            .filter(|&&x| g.e[x].name() == "BT_721t")
            .count();
        assert_eq!(ooze, 2);
        assert!(g.p[0]
            .board
            .iter()
            .filter(|&&x| g.e[x].name() == "BT_721t")
            .all(|&x| g.e[x].atk == 4 && g.e[x].hp == 3));
    }
    #[test]
    fn awakening_mana_reset_and_stored_cost_filter() {
        for (c, cap) in [("TRL_564", 5), ("DRG_309", 10)] {
            let mut g = fixture(&[c]);
            g.p[0].max = 10;
            g.p[1].max = 3;
            g.p[1].mana = 2;
            g.p[1].owed = 2;
            play(&mut g, 1, 0);
            assert_eq!(
                (g.p[0].max, g.p[1].max, g.p[1].mana, g.p[1].owed),
                (cap, cap, 2, 2)
            );
            assert_eq!(g.p[0].mana, 10 - book().faces[c].cost);
        }
        let mut g = fixture(&["ICC_701", "OG_080f", "CORE_CS2_024"]);
        g.e[g.p[0].hand[2]].discount = 1;
        for side in 0..2 {
            let spell = g.alloc("OG_080f").unwrap();
            g.p[side].deck = vec![spell];
        }
        play(&mut g, 1, 0);
        assert!(g.p.iter().all(|p| p.deck.is_empty()));
        assert_eq!(g.p[0].hand.len(), 1);
    }
}
