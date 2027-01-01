//! Playable contents of Elise's sealed pack.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::{Death, End};
    Some(match name {
        "UNG_851" => Card::script(|g, Play { i, .. }| {
            let pack = g.alloc("UNG_851t1")?;
            if g.insert_shuffled(i, i, pack, false) && super::rewards::unique(g, i) {
                g.p[i].deck.retain(|&x| x != pack);
                g.draw_id(i, pack);
            }
            Ok(())
        }),
        "UNG_851t1" => Card::script(open_pack),
        "UNG_034" | "UNG_061" | "UNG_075" | "UNG_843" => Card::default(), // live quotes, attack and extra spell bodies
        "UNG_065" => Card::default().on(Death, Seed),
        "UNG_065t" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::default()
        },
        "UNG_831" => Card::script(|g, Play { .. }| {
            for x in g.all() {
                let old = g.e[x].doom;
                if old == 0 || old > g.turn + 2 {
                    g.e[x].doom = g.turn + 2;
                }
            }
            Ok(())
        }),
        "UNG_832" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().bloodbloom = Some(g.turn);
            Ok(())
        }),
        "UNG_916" => Card::script(|g, Play { i, .. }| {
            let (turn, n) = g.p[i].extra().stampede;
            g.p[i].extra_mut().stampede = (g.turn, if turn == g.turn { n + 1 } else { 1 });
            Ok(())
        }),
        "UNG_917" => Card::script(|g, Play { i, .. }| g.install(i, "UNG_917t1")),
        "UNG_917t1" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 3, 3);
            Ok(())
        })
        .target(Target::AnyTribeIfAny("beast")),
        "UNG_950" => Card::default().on(Window::AfterAttack, SummonMany("CS2_101t", 2)),
        "UNG_019" | "UNG_071" | "UNG_812" | "UNG_813" | "UNG_027t4" | "UNG_076t1" | "UNG_083t1"
        | "UNG_201t" | "UNG_211aa" | "UNG_834t1" => Card::default(),
        "UNG_844" => Card {
            cannot_attack: true,
            ..Card::default()
        },
        "UNG_838" => Card {
            attack_bonus: cards::AttackBonus::EnemyTurn(4),
            ..Card::default()
        },
        "UNG_072" => cards::definition("Core_UNG_072"),
        "UNG_084" => cards::definition("CORE_UNG_084"),
        "UNG_205" => cards::definition("CORE_UNG_205"),
        "UNG_800" => cards::definition("OG_309"),
        "UNG_809" => cards::definition("CORE_UNG_809"),
        "UNG_928" => cards::definition("CORE_UNG_928"),
        "UNG_952" => cards::definition("CORE_UNG_952"),
        "UNG_010" => Card::default().on(Death, SummonMany("UNG_201t", 3)),
        "UNG_027" => Card::default().on(Death, Gain("UNG_027t2")),
        "UNG_027t2" => Card::default().on(Death, Gain("UNG_027t4")),
        "UNG_037" => Card::default().on(Death, BuffRandomAlly),
        "UNG_058" => Card::play(Gain("UNG_057t1")),
        "UNG_076" => Card::default().on(Death, SummonMany("UNG_076t1", 2)),
        "UNG_083" => Card::default().on(Death, Summon("UNG_083t1")),
        "UNG_086" => Card::default().on(Death, RecruitStrong),
        "UNG_201" => Card::default().on(End, Summon("UNG_201t")),
        "UNG_803" => Card::play(BothHeroesDamage(1)),
        "UNG_818" => Card::default().on(Death, HitMinions(1, 3)),
        "UNG_845" => Card::default().on(Death, GivePair("UNG_809t1", false)),
        "UNG_923" => Card::play(Armor(5)),
        "UNG_960" => Card::play(SummonMany("CS2_101t", 2)),
        "UNG_926" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, OpponentToken("UNG_076t1")));
            }
            Ok(())
        }),
        "UNG_001" | "UNG_002" | "UNG_009" | "UNG_047" | "UNG_082" | "UNG_109" | "UNG_915"
        | "UNG_925" | "UNG_961" => Card::script(evolve).target(match name {
            "UNG_047" => Target::FriendlyIfAny,
            "UNG_915" => Target::FriendlyTribeIfAny("beast"),
            "UNG_961" => Target::FriendlySpellMinion,
            _ => Target::None,
        }),
        "UNG_089" | "UNG_962" | "UNG_834" => {
            Card::script(evolve_group).target(if name == "UNG_834" {
                Target::SpellMinion
            } else {
                Target::None
            })
        }
        "UNG_004" => Card::script(|g, Play { t, .. }| {
            g.mask_stats(t, 7, 14);
            Ok(())
        })
        .target(Target::SpellMinion),
        "UNG_015" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if x != id && g.e[x].hp > 0 {
                    g.mask_stats(x, 3, 3);
                }
            }
            Ok(())
        }),
        "UNG_020" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 1, draws::Reward::DistinctSecrets)
        }),
        "UNG_113" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 1, draws::Reward::SetCost(5))
        }),
        "UNG_913" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 2, draws::Reward::OneCostMinion)
        }),
        "UNG_021" | "UNG_070" | "UNG_907" => Card::script(|g, Play { i, id, .. }| {
            let n = g.p[i].previous_elementals;
            if n > 0 {
                match g.rule_name(id) {
                    "UNG_021" => {
                        g.gain(i, "UNG_018")?;
                    }
                    "UNG_070" => g.e[id].flags |= TAUNT | SHIELD,
                    _ => g.buff(id, 0, 5 * i64::from(n)),
                }
            }
            Ok(())
        }),
        "UNG_022" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.copy_group(i, t, usize::MAX, |g, y| g.mask_stats(y, 1, 1))?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "UNG_025" => Card::script(|g, Play { i, id, .. }| {
            g.split_damage(i, id, g.spell(i, 15), HitTargets::OtherMinions)?;
            g.overload(i, 1);
            Ok(())
        }),
        "UNG_030" => Card::script(|g, Play { i, t, .. }| {
            g.heal_spell(i, g.p[i].hero, 5);
            g.heal_spell(i, t, 5);
            Ok(())
        })
        .target(Target::SpellMinion),
        "UNG_063" => Card::script(|g, Play { i, id, .. }| {
            let n = (g.p[i].played - 1).max(0);
            g.buff(id, n, n);
            Ok(())
        }),
        "UNG_073" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.buff(t, 1, 1);
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("murloc")),
        "UNG_099" => Card::script(|g, Play { id, .. }| {
            g.e[id].cannot_hit_hero_turn = g.turn;
            Ok(())
        }),
        "UNG_202" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].tribe("elemental") {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "UNG_807" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
                g.buff(id, 1, 1);
            }
            Ok(())
        })
        .target(Target::AnyTribeIfAny("pirate")),
        "UNG_840" => Card::script(|g, Play { i, .. }| {
            g.destroy_stored_for(i, false, |e| e.local_cost() <= 3);
            Ok(())
        }),
        "UNG_847" => Card::script(super::combat::strike::<5>).target(Target::ElementalCharacter),
        "UNG_933" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if g.e[x].hp < g.e[x].max {
                    g.destroy_by(id, x);
                }
            }
            Ok(())
        }),
        "UNG_938" => Card::script(|g, Play { i, t, .. }| {
            g.heal(i, t, 3);
            Ok(())
        })
        .target(Target::Character),
        "UNG_946" => Card::script(|g, Play { i, .. }| {
            let n = g.weapon_attack(1 - i);
            if g.p[1 - i].weapon != 0 {
                g.break_weapon(1 - i);
                g.gain_armor(i, n.clamp(0, i64::from(i32::MAX)) as i32);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

// The rarity guarantee is known, the server weights are not. Sample one
// guaranteed slot and four unrestricted ones, then randomize delivery order
// so hand capacity cannot privilege the guaranteed card.
fn open_pack(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let b = book();
    let pool = &b.pools["ungoro_pack"];
    let premium: Vec<_> = pool
        .iter()
        .copied()
        .filter(|c| matches!(b.rarities[c], "legendary" | "epic"))
        .collect();
    let mut cards = vec![premium[g.rng.below(premium.len())]];
    cards.extend(g.pick("ungoro_pack", 4, true)?);
    g.rng.shuffle(&mut cards);
    for c in cards {
        g.gain(i, c)?;
    }
    Ok(())
}

impl Duel {
    pub(in crate::standard) fn seed_flower(&mut self, i: Seat, id: Id, k: usize) -> Checked {
        if self.living(i, id) {
            return self.transform_into(id, "UNG_065t");
        }
        if self.p[i].board.len() == 7 {
            return Ok(());
        }
        let x = self.alloc("UNG_065t")?;
        self.order += 1;
        let e = &mut self.e[x];
        e.dormant = INDEFINITE_DORMANCY;
        e.order = self.order;
        e.residence = self.order;
        let k = k.min(self.p[i].board.len());
        self.p[i].board.insert(k, x);
        self.refresh_team(i);
        Ok(())
    }
}

fn evolve(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let x = match c {
        "UNG_915" | "UNG_961" => t,
        "UNG_047" if t != 0 => {
            g.destroy_by(id, t);
            id
        }
        "UNG_047" => return Ok(()),
        "UNG_009"
            if g.minions(i)
                .iter()
                .filter(|&&x| x != id && g.e[x].hp > 0)
                .count()
                < 2 =>
        {
            return Ok(())
        }
        "UNG_082" if g.p[i].previous_elementals == 0 => return Ok(()),
        "UNG_109"
            if !g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.e[x].atk >= 5) =>
        {
            return Ok(())
        }
        _ => id,
    };
    if x != 0 && g.living(i, x) {
        g.adapt_offer(
            i,
            x,
            g.e[x].residence,
            if matches!(c, "UNG_002" | "UNG_047") {
                2
            } else {
                1
            },
            None,
        );
    }
    Ok(())
}

fn evolve_group(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let mut group = Vec::new();
    if c == "UNG_834" {
        g.ability_damage(i, id, t, g.spell(i, 3));
        for _ in 0..3 {
            g.spawn_group(i, i, "UNG_834t1", usize::MAX, |g, x| {
                group.push((x, g.e[x].residence));
                Ok(())
            })?;
        }
    } else {
        for x in g.minions(i) {
            if (c == "UNG_089" && g.e[x].tribe("murloc"))
                || (c == "UNG_962" && g.e[x].name() == "CS2_101t")
            {
                group.push((x, g.e[x].residence));
            }
        }
    }
    if !group.is_empty() {
        let opts = g.sample(&adapt::OPTIONS, 3);
        g.names(Choice::AdaptTeam(group), id, opts);
    }
    Ok(())
}
