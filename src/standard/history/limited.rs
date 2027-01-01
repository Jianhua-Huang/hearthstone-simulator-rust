use super::combat::strike;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "GVG_080t" | "LOOT_150t1" | "TRL_341t" | "REV_373t" => Card::default(),
        "BAR_848" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && g.p[i].previous_elementals > 0 {
                g.transform_into(t, "hexfrog")?;
            }
            Ok(())
        })
        .target(Target::ElementalEnemy),
        "GVG_080" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.minions(i).iter().any(|&x| g.e[x].tribe("beast")) {
                g.transform_into(id, "GVG_080t")?;
            }
            Ok(())
        }),
        "LOOT_150" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.transform_into(t, "LOOT_150t1")?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "TRL_341" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                if book().treant_family.contains(g.e[x].name()) {
                    g.transform_into(x, "TRL_341t")?;
                }
            }
            Ok(())
        }),
        "GIL_694" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].deck.clone() {
                if g.e[x].local_cost() == 1 {
                    let c = g.pick("legend", 1, true)?[0];
                    g.e[x] = Piece {
                        face_replaced: true,
                        starting_owner: g.e[x].starting_owner,
                        cost_origin: g.order,
                        ..Piece::new(book().face(c)?)
                    };
                    if g.p[i].crystal_core {
                        g.e[x].apply_crystal_base();
                    }
                }
            }
            Ok(())
        }),
        "TOY_806" => Card::script(|g, Play { i, .. }| {
            let names = g.pick("legend", 10, true)?;
            for c in names {
                if g.p[i].deck.len() >= 99 {
                    break;
                }
                let x = g.alloc(c)?;
                g.e[x].set_cost(1);
                if g.p[i].crystal_core {
                    g.e[x].apply_crystal_base();
                }
                let k = g.rng.below(g.p[i].deck.len() + 1);
                g.p[i].deck.insert(k, x);
                g.shuffled_card(i, x);
            }
            g.rng.shuffle(&mut g.p[i].deck);
            g.note_shuffle(i);
            Ok(())
        }),
        "MAW_028" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].armor >= 4 && g.living(i, id) {
                g.buff(id, 4, 4);
            }
            Ok(())
        }),
        "KAR_702" => Card::script(|g, Play { i, .. }| {
            for tribe in ["beast", "dragon", "murloc"] {
                let mut v = g.minions(i);
                v.retain(|&x| g.e[x].tribe(tribe));
                v.sort_unstable();
                if !v.is_empty() {
                    let x = v[g.rng.below(v.len())];
                    g.buff(x, 2, 2);
                }
            }
            Ok(())
        }),
        "WON_142" => Card::script(|g, Play { i, .. }| {
            g.buff_tribes(i, 3, 2);
            Ok(())
        }),
        "REV_961" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = g.p[i]
                    .hand
                    .iter()
                    .filter(|&&x| book().paladin.contains(g.e[x].name()))
                    .count();
                let mut flags = vec![SHIELD, DRAIN, RUSH, TAUNT];
                flags.retain(|&f| !g.e[id].has(f));
                for _ in 0..n.min(flags.len()) {
                    let k = g.rng.below(flags.len());
                    g.e[id].flags |= flags.remove(k);
                }
            }
            Ok(())
        }),
        "MIS_314" => Card::default().on(Window::Death, SummonTier(1, 3)),
        "YOG_515" => Card::play(GivePair("YOG_514", false)),
        "OG_087" | "WON_036" => {
            Card::script(|g, Play { i, .. }| g.cast_pool_sequence(i, "lesson_large", 1))
        }
        "ULD_327" => Card::script(|g, Play { i, .. }| {
            let key = g.class_pool(i, "old_foreign_minion")?;
            for c in g.pick(key, 1, true)? {
                g.gain(i, c)?;
            }
            Ok(())
        }),
        "JAM_032" => Card::script(|g, Play { i, .. }| {
            for key in ["old_fire_mage", "old_fire_warlock"] {
                for c in g.pick(key, 1, true)? {
                    g.gain(i, c)?;
                }
            }
            Ok(())
        }),
        "REV_373" => Card::script(|g, Play { i, .. }| {
            let last = g.p[i].cast_history.iter().rev().find_map(|&(x, c, done)| {
                (done && book().face(c).is_ok_and(|f| f.school == "shadow"))
                    .then(|| g.e[x].recast_effect(x, c))
            });
            for _ in 0..2 {
                g.spawn_group(i, i, "REV_373t", usize::MAX, |g, x| {
                    if let Some(c) = last {
                        g.e[x].extra_mut().granted_rattles.push(c);
                    }
                    Ok(())
                })?;
            }
            Ok(())
        }),
        "ETC_088" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].mana == 0 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, ClassDiscover("key_spells")));
            }
            let key = g.class_pool(i, "key_spells")?;
            g.discover(i, id, key)
        }),
        "SCH_245" => Card::play(ClassDiscover("key_spells")),
        "GDB_136" => Card::play(DiscountAndRepeat),
        "GDB_132" => Card::script(|g, p| {
            let Play { i, id, t, .. } = p;
            if t != 0 && g.e[t].hp > 0 {
                strike::<2>(g, p)?;
                if g.e[t].hp <= 0 {
                    g.deaths()?;
                    g.reactions
                        .push_back(Reaction::Effect(i, id, ClassDiscover("gift_demon")));
                }
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "UNG_816" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].previous_elementals > 0 {
                let key = g.class_pool(i, "old_elementals")?;
                g.discover(i, id, key)?;
            }
            Ok(())
        }),
        "DRG_086" => Card::script(|g, Play { i, id, .. }| {
            let key = g.class_pool(i, "old_egg")?;
            let cards = g.pick(key, 3, false)?;
            g.names(Choice::DragonEgg(g.e[id].residence), id, cards);
            Ok(())
        })
        .on(Window::Death, SummonDiscoveries),
        _ => return Option::None,
    })
}
