use super::combat::strike;
use super::*;

impl Duel {
    pub(in crate::standard) fn lowest_enemy(&mut self, i: Seat) -> Option<Id> {
        let mut candidates = self.characters(1 - i);
        candidates.retain(|&x| self.e[x].hp > 0);
        if let Some(low) = candidates.iter().map(|&x| self.e[x].hp).min() {
            candidates.retain(|&x| self.e[x].hp == low);
            candidates.sort_unstable();
            return Some(candidates[self.rng.below(candidates.len())]);
        }
        None
    }
    pub(in crate::standard) fn sludge(&mut self, i: Seat, id: Id, spell: bool) {
        if let Some(t) = self.lowest_enemy(i) {
            if spell {
                self.ability_damage(i, id, t, self.spell(i, 4));
            } else {
                let dealt = self.source_damage(i, id, t, 4, battle::DamageKind::Effect);
                self.lifesteal(i, id, dealt);
            }
        }
    }

    pub(in crate::standard) fn mill(&mut self, i: Seat, n: usize, bottom: bool) {
        let p = &mut self.p[i];
        for _ in 0..n.min(p.deck.len()) {
            let pos = if bottom { p.deck.len() - 1 } else { 0 };
            let x = p.deck.remove(pos);
            p.bury_destroyed(x);
            if self.e[x].name() == "WW_044t" {
                self.reactions
                    .push_back(Reaction::Effect(i, x, Effect::Sludge));
            }
        }
    }
}

impl Piece {
    pub(in crate::standard) fn empower_lackey(&mut self) {
        if self.f.kind == "minion"
            && !self.crystal_base
            && !self.extra().lackey_base
            && book().pools["lackey"].contains(&self.name())
        {
            self.extra_mut().lackey_base = true;
            self.atk += 4 - self.f.atk;
            self.hp += 4 - self.f.hp;
            self.max += 4 - self.f.hp;
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "WC_028" => Card::default().on(End, GainRandom("adventurer")),
        "WC_034t" | "WC_034t2" | "WC_034t3" | "WC_034t4" | "WC_034t5" | "WC_034t6" | "WC_034t7"
        | "WC_034t8" => Card::default(),
        "GVG_082" => Card::default().on(Death, GainRandom("spare")),
        "PART_001" | "PART_003" | "PART_005" | "PART_006" | "PART_007" => {
            Card::script(|g, Play { id, t, .. }| {
                match g.e[id].name() {
                    "PART_001" => g.buff(t, 0, 1),
                    "PART_003" => g.e[t].flags |= TAUNT,
                    "PART_005" => g.apply_freeze(t),
                    "PART_006" => g.perform(g.side(t), t, SwapStats, usize::MAX)?,
                    _ => g.buff(t, 1, 0),
                }
                Ok(())
            })
            .target(Target::SpellMinion)
        }
        "PART_002" => Card::script(|g, Play { i, t, .. }| g.return_minion(i, t, i, 0))
            .target(Target::FriendlySpellMinion),
        "PART_004" => Card::script(|g, Play { t, .. }| {
            if !g.e[t].has(STEALTH) {
                g.e[t].flags |= STEALTH;
                g.e[t].hide_until_start = true;
            }
            Ok(())
        })
        .target(Target::FriendlySpellMinion),
        "DAL_433" => Card::script(|g, Play { i, id, .. }| {
            g.overload(i, 1);
            g.perform(i, id, GainRandom("lackey"), usize::MAX)
        }),
        "DAL_613" => Card::play(SummonTier(2, 1)),
        "DAL_614" => Card::script(strike::<2>).target(Target::Character),
        "DAL_615" | "DAL_739" | "ULD_616" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                match g.rule_name(id) {
                    "DAL_615" => g.change_tier(t, 1)?,
                    "DAL_739" => {
                        g.buff(t, 1, 0);
                        g.e[t].flags |= RUSH;
                    }
                    _ => {
                        g.buff(t, 0, 2);
                        g.e[t].flags |= TAUNT;
                    }
                }
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "DAL_741" => Card::play(ClassDiscover("key_spells")),
        "DRG_052" => Card::play(ClassDiscover("old_egg")),
        "ULD_168" => Card::script(|g, Play { i, .. }| {
            g.p[i].extra_mut().lackeys = true;
            for &x in g.p[i].deck.iter().chain(&g.p[i].hand).chain(&g.p[i].board) {
                g.e[x].empower_lackey();
            }
            Ok(())
        }),
        "ETC_382" => Card::play(PowerArmor).on(Death, PowerArmor),
        "AT_132" => Card::script(|g, Play { i, .. }| {
            let c = g.e[g.p[i].power].name();
            if book().classes.iter().any(|class| class.power == c) {
                let power = book().faces.get(format!("{c}2").as_str()).ok_or(5)?.name;
                g.install(i, power)?;
            }
            Ok(())
        }),
        "WW_044" => Card::default().on(Death, Gain("WW_044t")),
        "WW_044t" => Card::script(|g, Play { i, id, .. }| {
            g.sludge(i, id, true);
            Ok(())
        }),
        _ => return Option::None,
    })
}
