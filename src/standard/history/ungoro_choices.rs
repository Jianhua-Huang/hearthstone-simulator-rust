//! Discoveries with different destinations and the four elemental invocations.
use super::*;

fn glimmer(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let j = 1 - i;
    let deck = &g.p[j].original_deck;
    let pool = &book().pools[g.class_pool(j, "ungoro_path")?];
    let class = deck
        .iter()
        .any(|c| pool.contains(c) && !book().faces[c].neutral);
    let valid = |c: &Name| book().faces[c].neutral != class;
    let from: Vec<_> = deck
        .iter()
        .copied()
        .filter(|c| pool.contains(c) && valid(c))
        .collect();
    if from.is_empty() {
        return Ok(());
    }
    let real = from[g.rng.below(from.len())];
    let outside: Vec<_> = pool
        .iter()
        .copied()
        .filter(|c| valid(c) && !deck.contains(c))
        .collect();
    let mut opts = g.sample(&outside, 2);
    opts.push(real);
    g.rng.shuffle(&mut opts);
    g.names(Choice::Glimmer(real), id, opts);
    Ok(())
}

fn discover(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let (kind, rows) = match c {
        "UNG_011" => {
            let mask = 1 << g.role(i);
            let pool = book().pools["secret_pair"]
                .iter()
                .copied()
                .filter(|c| book().card_roles.get(c).is_some_and(|m| m & mask != 0))
                .collect();
            (Choice::DiscoverCast, pool)
        }
        "UNG_088" | "UNG_835" => {
            let kind = if c == "UNG_088" {
                Choice::DiscoverCast
            } else {
                Choice::PainfulChoice
            };
            (kind, book().pools[g.class_pool(i, "elise")?].clone())
        }
        "UNG_854" => {
            let rows = book().pools[g.class_pool(i, "amalgam")?]
                .iter()
                .copied()
                .filter(|c| book().faces[c].cost >= 8)
                .collect();
            (Choice::SummonSelection, rows)
        }
        "UNG_937" => {
            if !g
                .minions(i)
                .iter()
                .any(|&x| x != id && g.e[x].hp > 0 && g.e[x].tribe("murloc"))
            {
                return Ok(());
            }
            let pool = book().pools[g.class_pool(i, "amalgam")?]
                .iter()
                .copied()
                .filter(|c| book().pools["megafin"].contains(c))
                .collect();
            (Choice::Gain(0, false), pool)
        }
        "UNG_922t1" => return g.discover(i, id, g.class_pool(i, "ungoro_path")?),
        _ => return Err(5),
    };
    let opts = g.pick_from(rows, 3);
    g.offer_for(i, kind, id, opts.into_iter().map(|c| (c, 0)).collect());
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "UNG_011" | "UNG_088" | "UNG_835" | "UNG_854" | "UNG_937" | "UNG_922t1" => {
            Card::script(discover)
        }
        "UNG_035" => Card::script(glimmer),
        "UNG_029" | "YOD_013" => Card::script(|g, Play { i, id, .. }| {
            if g.rule_name(id) == "YOD_013" && !g.p[i].hand.iter().any(|&x| g.e[x].tribe("dragon"))
            {
                return Ok(());
            }
            let spells: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| g.e[x].f.kind == "spell")
                .collect();
            let opts = g.distinct_copies(&spells, false);
            g.offer_for(i, Choice::ShadowVisions, id, opts);
            Ok(())
        }),
        "UNG_078" => Card::script(|g, Play { i, .. }| {
            let choices: Vec<_> = book().pools["toki_minions"]
                .iter()
                .copied()
                .filter(|c| book().faces[c].atk >= 5)
                .collect();
            if !choices.is_empty() {
                let c = choices[g.rng.below(choices.len())];
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "UNG_211" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].previous_elementals > 0 {
                g.offer_for(
                    i,
                    Choice::Invocation,
                    id,
                    vec![
                        ("UNG_211a", 0),
                        ("UNG_211b", 0),
                        ("UNG_211c", 0),
                        ("UNG_211d", 0),
                    ],
                );
            }
            Ok(())
        }),
        "UNG_211a" => Card::play(SummonMany("UNG_211aa", 7)),
        "UNG_211b" => Card::play(HealHero(12)),
        "UNG_211c" => Card::play(DamageHero(6)),
        "UNG_211d" => Card::play(EnemyDamage(3, false)),
        "UNG_836" => Card::default(), // discard_hand_card returns the buffed entity
        "UNG_846" => Card::play(GainRandom("mage_spells")),
        "UNG_922" => Card::script(|g, Play { i, .. }| {
            for k in 0..g.p[i].deck.len() {
                let x = g.alloc("UNG_922t1")?;
                g.p[i].deck[k] = x;
            }
            Ok(())
        }),
        "UNG_963" => Card::default().on(Window::SpellStart, GainRandom("moon_spell")),
        _ => return Option::None,
    })
}
