use super::*;

impl Duel {
    pub(super) fn joust_cost(&mut self, i: Seat) -> Option<i32> {
        self.joust_entry(i, "minion")
            .map(|x| self.e[x].local_cost())
    }
    pub(super) fn joust_entry(&mut self, i: Seat, kind: Name) -> Option<Id> {
        let candidates: Vec<_> = self.p[i]
            .deck
            .iter()
            .copied()
            .filter(|&x| self.e[x].f.kind == kind)
            .collect();
        (!candidates.is_empty()).then(|| candidates[self.rng.below(candidates.len())])
    }
}
pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Target::{FriendlySpellMinion, SpellCharacter, SpellMinion};
    Some(match name {
        "AT_048" | "WON_320" => Card::script(|g, Play { i, t, .. }| {
            let own = g.joust_cost(i);
            let other = g.joust_cost(1 - i);
            g.heal_spell(i, t, if own > other { 16 } else { 8 });
            Ok(())
        })
        .target(SpellCharacter),
        "BOT_245" | "OG_027" | "CFM_696" | "REV_924" => Card::script(|g, Play { i, id, .. }| {
            let cid = g.rule_name(id);
            if matches!(cid, "CFM_696" | "REV_924") {
                for x in g.minions(1 - i) {
                    g.change_tier(x, -1)?;
                }
            }
            if cid != "CFM_696" {
                for x in g.minions(i) {
                    if cid == "BOT_245" {
                        g.transform_from(x, "legend")?;
                    } else {
                        g.change_tier(x, 1)?;
                    }
                }
            }
            Ok(())
        }),
        "DAL_071" | "LOOT_504" => {
            Card::script(|g, Play { t, .. }| g.change_tier(t, 1)).target(FriendlySpellMinion)
        }
        "YOD_020" => Card::script(|g, Play { t, .. }| g.change_tier(t, 3)).target(SpellMinion),
        "AT_044" => Card::script(|g, Play { i, id, t, .. }| {
            g.destroy_by(id, t);
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(1 - i, id, GainRandom("portal")));
            Ok(())
        })
        .target(SpellMinion),
        "OG_045" | "UNG_956" => Card::script(|g, Play { i, id, .. }| {
            let rattle = if g.e[id].name() == "OG_045" {
                GainRandom("webspinner")
            } else {
                SpiritEcho
            };
            for x in g.minions(i) {
                g.e[x].extra_mut().granted_rattles.push(rattle);
            }
            Ok(())
        }),
        "LOOT_077t" => Card::default(),
        "LOOT_080" => Card::play(SummonMany("LOOT_077t", 2)),
        "LOOT_080t2" => Card::play(SummonMany("LOOT_077t", 3)),
        "LOOT_080t3" => Card::play(SummonMany("LOOT_077t", 4)),
        "UNG_103" => Card::script(|g, Play { i, id, .. }| {
            let group: Vec<_> = g
                .minions(i)
                .iter()
                .map(|&x| (x, g.e[x].residence))
                .collect();
            if !group.is_empty() {
                let options = g.sample(&adapt::OPTIONS, 3);
                g.names(Choice::AdaptTeam(group), id, options);
            }
            Ok(())
        }),
        "UNG_111" => Card::script(|g, Play { i, .. }| {
            let p = &mut g.p[i];
            let count = (7 - p.board.len()).min(p.max as usize);
            if count > 0 {
                p.max -= count as i32;
                p.mana = p.mana.min(p.max + p.temp);
                g.summon_then(i, "UNG_111t1", count as u8, reactions::GroupReward::None);
            }
            Ok(())
        }),
        "UNG_111t1" => Card::default().on(Window::Death, RefundCrystal),
        "YOP_015" | "YOP_015t" => Card::script(|g, Play { i, id, t, .. }| {
            g.buff(t, 2, 0);
            if g.e[id].name() == "YOP_015t" && g.p[i].weapon != 0 {
                g.e[g.p[i].weapon].atk += 2;
            }
            Ok(())
        })
        .target(SpellMinion),
        "DMF_701" | "DMF_701t" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(i, id, t, g.spell(i, 4));
            if g.e[id].name() == "DMF_701t" {
                g.deaths()?;
                g.reactions
                    .push_back(Reaction::Effect(i, id, EnemyMinionWave(2)));
            }
            Ok(())
        })
        .target(SpellCharacter),
        "GDB_445" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, AllSpellDamage(5), usize::MAX)?;
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, ShuffleCopies("GDB_430", 5, false)));
            Ok(())
        }),
        "GDB_430" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, 2 + g.p[i].extra().asteroid_bonus);
            g.perform(i, id, RandomEnemy(n), usize::MAX)
        }),
        "TTN_830" => Card::script(|g, Play { i, .. }| {
            g.draw(i);
            g.p[i].extra_mut().next_nature += 1;
            Ok(())
        }),
        "SW_110" => Card::script(|g, Play { i, id, t, .. }| {
            let n = g.e[id].spell_base_value.unwrap_or(2);
            g.ability_damage(i, id, t, g.spell(i, n));
            g.deaths()?;
            g.reactions
                .push_back(Reaction::Effect(i, id, ShuffleIgnite(n + 1)));
            Ok(())
        })
        .target(SpellCharacter),
        "TOY_506" => Card::script(|g, Play { i, id, .. }| {
            for key in [
                "small_beast",
                "emerald3",
                "toki_elemental3",
                "old_three_murloc",
            ] {
                g.reactions
                    .push_back(Reaction::Effect(i, id, FromPool(key)));
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
