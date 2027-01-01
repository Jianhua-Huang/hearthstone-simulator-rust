//! Historical spell choices, with delivery and subsequent casts separated
//! so a discovery listener can resolve before the next offer.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    Some(match name {
        "LOOT_104" => Card {
            manual_locked: true,
            ..Card::default()
        },
        "ETC_532" => Card::script(|g, Play { i, id, .. }| {
            let mut history = Vec::new();
            for &(source, c, done) in &g.p[i].cast_history {
                if done && c != "ETC_532" && !history.iter().any(|&(name, _)| name == c) {
                    history.push((c, source));
                }
            }
            let picks = g.sample(&history, 3);
            g.offer(Choice::PastCast, id, picks);
            Ok(())
        }),
        "DMF_105" | "DMF_105t" | "ETC_206" | "RLK_546" | "YOG_507" | "GDB_133" => {
            Card::script(offer)
        }
        "NX2_001" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("tear_mage", 2, true)? {
                let x = g.alloc(c)?;
                g.e[x].discount = 2;
                g.give(i, x);
            }
            Ok(())
        }),
        "DAL_177" | "DAL_177ts" => Card::script(|g, Play { id, t, .. }| {
            let owner = g.side(t);
            let tier = g.e[t].local_cost();
            g.destroy_by(id, t);
            g.deaths()?;
            for _ in 0..2 {
                g.reactions
                    .push_back(Reaction::Mage(owner, id, mage_chains::Follow::Tier(tier)));
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "ETC_205" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 3, draws::Reward::Spells(g.p[i].mana == 0))
        }),
        "WORK_026" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 3, draws::Reward::Burndown)
        }),
        "LOOT_106" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, i, (0..5).map(|_| ("LOOT_106t", None)))
        }),
        "LOOT_106t" => Card::script(|g, Play { i, .. }| g.cast_pool_sequence(i, "any_spell", 1)),
        "DMF_108" => Card::script(lunacy),
        _ => return None,
    })
}

fn lunacy(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    for &x in &g.p[i].deck {
        let e = &mut g.e[x];
        if e.f.kind != "spell" {
            continue;
        }
        let cost = e.local_cost();
        let tier = cost.saturating_add(3).min(10);
        if let Some(pool) = book().spell_tier(tier.into()) {
            let face = book().face(pool[g.rng.below(pool.len())])?;
            g.order += 1;
            *e = Piece {
                fixed: Some(cost),
                starting_owner: e.starting_owner,
                face_replaced: true,
                cost_origin: g.order,
                residence: g.order,
                ..Piece::new(face)
            };
        }
    }
    Ok(())
}
fn spell_menu(g: &mut Duel, i: Seat, pool: Name) -> Checked<Vec<Name>> {
    if pool == "toki_pair" {
        return g.class_picks(i, "elise", |f| f.cost <= 3);
    }
    if pool == "toki_toss" && g.class_name(i) == "hunter" {
        return g.pick("perjury_mage", 3, false);
    }
    g.pick(pool, 3, false)
}
fn offer(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.e[id].name();
    let (pool, choice) = match c {
        "ETC_206" => {
            if g.p[i].mana == 0 && g.p[i].grave.contains(&id) {
                g.p[i].eternal.push(id);
            }
            (g.class_pool(i, "elise")?, Choice::Gain(1, false))
        }
        "DMF_105" | "DMF_105t" => ("toki_toss", Choice::Ring(c == "DMF_105t")),
        "RLK_546" => ("toki_pair", Choice::SwapSpells(None)),
        "GDB_133" => (g.class_pool(i, "elise")?, Choice::SeenSpells(Vec::new())),
        "YOG_507" => (g.class_pool(i, "elise")?, Choice::Scripture),
        _ => return Err(5),
    };
    let picks = spell_menu(g, i, pool)?;
    g.names(choice, id, picks);
    Ok(())
}
#[derive(Clone)]
pub(super) enum More {
    Seen(Vec<Name>),
    Pair(Id, i32, Name),
    Toss,
    Tavish,
    Scripture(Id, i32, Name),
}
impl More {
    pub(super) fn resume(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        let (pool, choice) = match self {
            Self::Seen(seen) => (g.class_pool(i, "elise")?, Choice::SeenSpells(seen)),
            Self::Pair(x, entry, c) => ("toki_pair", Choice::SwapSpells(Some((x, entry, c)))),
            Self::Toss => ("toki_toss", Choice::Ring(false)),
            Self::Tavish => {
                g.improved_traps(i, id, false);
                return Ok(());
            }
            Self::Scripture(x, entry, c) => {
                let live =
                    g.p[i].hand.contains(&x) && g.e[x].residence == entry && g.e[x].name() == c;
                let cost = if live {
                    g.cost(i, x)
                } else {
                    g.generated_cost(i, book().face(c)?, 0)
                };
                if g.p[i].mana >= cost {
                    let child = g.alloc(c)?;
                    if live {
                        g.e[child] = g.e[x].physical_copy();
                        g.e[child].cost_origin = g.order;
                    }
                    g.cast_random_target(i, child, casting::Preference::Enemy)?;
                }
                return Ok(());
            }
        };
        let opts = spell_menu(g, i, pool)?;
        g.names(choice, id, opts);
        Ok(())
    }
}
