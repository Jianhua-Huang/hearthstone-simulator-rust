//! Osk keeps the root's physical identity. A held form supplies only the
//! Battlecry, its targets and its visible label.
use super::*;

pub(super) fn target(form: Name) -> Target {
    match form {
        "TLC_452t1" | "TLC_452t35" => Target::EnemyIfAny,
        "TLC_452t13" => Target::Character,
        "TLC_452t19" | "TLC_452t26" => Target::AnyMinionIfAvailable,
        _ => Target::None,
    }
}

impl Duel {
    pub(super) fn sync_osk(&mut self, i: Seat, refresh: bool) {
        for &x in &self.p[i].hand {
            let e = &mut self.e[x];
            if e.name() == "TLC_452" && !e.silent && (refresh || e.extra().held_cry.is_none()) {
                let forms = &book().osk;
                e.extra_mut().held_cry = Some(forms[self.rng.below(forms.len())]);
            }
        }
    }

    pub(super) fn exile_group(&mut self, ids: &[Id]) {
        for i in 0..2 {
            self.p[i].board.retain(|x| !ids.contains(x));
        }
        for i in 0..2 {
            self.refresh_team(i);
        }
        self.check_area_quests(0);
        self.check_area_quests(1);
    }

    pub(super) fn claim_spell_bonus(&mut self, i: Seat, id: Id) {
        let mut bonus = 0;
        self.p[i].prices.retain(|&(_, p)| {
            if p == Price::TitanSpell {
                bonus += 3;
                false
            } else {
                true
            }
        });
        let extra = self.p[i].extra();
        if extra.next_spell_power.0 == self.turn && extra.next_spell_power.1 > 0 {
            bonus += std::mem::take(&mut self.p[i].extra_mut().next_spell_power.1);
        }
        if self.e[id].f.school == "fire" && self.p[i].extra().next_fire_power > 0 {
            bonus += std::mem::take(&mut self.p[i].extra_mut().next_fire_power);
        }
        self.e[id].cast_bonus = bonus;
    }
}

pub(super) fn tentacle(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let n = (g.p[i].tendrils + 1).min(10);
    g.cast_spell_tier(i, n, 1)?;
    g.p[i].tendrils = n;
    Ok(())
}

pub(super) fn use_form(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    let name = if g.e[id].name() == "TLC_452" {
        let Some(c) = g.e[id].extra().held_cry else {
            return Ok(());
        };
        c
    } else {
        g.e[id].name()
    };
    skill_body(g, i, id, t, name)
}
pub(super) fn skill_body(g: &mut Duel, i: Seat, id: Id, t: Id, name: Name) -> Checked {
    let j = 1 - i;
    let hero = g.p[i].hero;
    match name {
        "TLC_452t1" => {
            if t != 0 && g.living(j, t) {
                let health = g.e[t].hp;
                g.destroy_by(id, t);
                if g.living(i, id) {
                    g.buff(id, 0, health);
                }
                g.buff(hero, 0, health);
            }
        }
        "TLC_452t2" => g.add_price(i, Price::TitanSpell),
        "TLC_452t3" => g.summon_then(i, "TTN_737t2", 2, reactions::GroupReward::None),
        "TLC_452t4" => {
            let names = g.pick("osk_rattle", 3, false)?;
            g.names(Choice::Gain(3, false), id, names);
        }
        "TLC_452t5" => {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "minion" {
                    g.e[x].discount += 2;
                }
            }
        }
        "TLC_452t6" => g.summon_then(i, "TTN_862t4", 4, reactions::GroupReward::None),
        "TLC_452t7" => g.draw_sequence(i, g.p[i].hand_space() as i64)?,
        "TLC_452t8" => g.heal_from(i, id, hero, g.e[hero].max),
        "TLC_452t9" => {
            let n = g.p[i].max;
            g.p[i].refresh_mana(n);
        }
        "TLC_452t13" | "TLC_452t26" => {
            if t != 0 {
                g.ability_damage(i, id, t, if name == "TLC_452t13" { 5 } else { 20 });
            }
        }
        "TLC_452t14" => g.cast_pool_sequence(i, "osk_secret", 1)?,
        "TLC_452t15" => g.p[j].next_play_tax[0] += 1,
        "TLC_452t16" => {
            for x in g.minions(j) {
                g.set_stats(x, 2, 2);
            }
        }
        "TLC_452t17" => {
            for x in g.minions(i) {
                if x != id {
                    g.buff(x, 2, 2);
                }
            }
        }
        "TLC_452t18" => draws::Group::start(g, i, id, 2, draws::Reward::MinionsAtTwo)?,
        "TLC_452t19" => {
            if t != 0 && g.living(g.side(t), t) {
                g.copy_group(i, t, usize::MAX, |g, x| g.buff(x, 2, 2))?;
            }
        }
        "TLC_452t20" => {
            if g.p[i].board.len() < 7 {
                let c = g.pick(
                    if g.e[id].name() == "TTN_429" {
                        "aman_six"
                    } else {
                        "osk_six"
                    },
                    1,
                    true,
                )?[0];
                let x = g.alloc(c)?;
                g.e[x].flags |= TAUNT | DRAIN;
                g.recruit(i, i, x, usize::MAX)?;
            }
        }
        "TLC_452t21" => {
            let options: Vec<_> = g
                .targets(i, false)
                .into_iter()
                .filter(|&slot| owner(slot) == j)
                .map(|slot| {
                    let x = g.at(slot);
                    (g.e[x].name(), x)
                })
                .collect();
            g.offer_for(i, Choice::Exile(options.len().min(2) as u32), id, options);
        }
        "TLC_452t22" => {
            if g.living(i, id) {
                g.buff(id, 2, 1);
            }
            g.perform(i, id, Effect::RandomEnemy(4), usize::MAX)?;
        }
        "TLC_452t23" => {
            if g.living(i, id) {
                g.buff(id, 1, 2);
            }
            g.draw(i);
        }
        "TLC_452t24" => {
            if g.living(i, id) {
                g.buff(id, 0, 3);
                g.e[id].flags |= ELUSIVE;
            }
        }
        "TLC_452t27" => {
            for x in g.characters(j) {
                g.ability_damage(i, id, x, 3);
            }
            g.deaths()?;
            g.heal_group(i, g.characters(i), 6, false);
        }
        "TLC_452t28" => g.summon_then(i, "TTN_960t5", 2, reactions::GroupReward::None),
        "TLC_452t29" => {
            let ids: Vec<_> =
                g.p.iter()
                    .flat_map(|p| p.board.iter().copied())
                    .filter(|&x| x != id && g.e[x].f.kind == "minion")
                    .collect();
            g.exile_group(&ids);
        }
        "TLC_452t30" => {
            if g.living(i, id) {
                g.buff(id, 0, 5);
            }
            g.gain_armor(i, 5);
        }
        "TLC_452t31" => {
            if g.living(i, id) {
                g.buff(id, 5, 0);
            }
            g.e[hero].turn_bonus += 5;
        }
        "TLC_452t32" => {
            if g.living(i, id) {
                g.buff(id, 2, 2);
            }
            g.tutor_matching(i, false, |e| e.f.kind == "weapon");
        }
        "TLC_452t33" => {
            for _ in 0..g.p[i].hand_space() {
                g.gain(i, "YOG_514")?;
            }
        }
        "TLC_452t34" => {
            for x in g.minions(j) {
                g.reactions.push_back(Reaction::Infight(j, x, g.e[x].order));
            }
        }
        "TLC_452t35" => {
            if t != 0 && g.living(j, t) {
                g.take_control(i, t);
            }
        }
        _ => return Err(5),
    }
    Ok(())
}
