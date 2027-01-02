use super::combat::strike;
use super::*;
use reactions::HitTargets;

// One table for hand upgrades, cost reductions and replay history.
const CORRUPT: &[(Name, Name)] = &[
    ("DMF_117t", "DMF_117t2"),
    ("DMF_124", "DMF_124t"),
    ("DMF_124t", "DMF_124t"),
    ("DMF_248", "DMF_248t"),
    ("DMF_073", "DMF_073t"),
    ("DMF_078", "DMF_078t"),
    ("DMF_082", "DMF_082t"),
    ("DMF_083", "DMF_083t"),
    ("DMF_163", "DMF_163t"),
    ("DMF_174", "DMF_174t"),
    ("DMF_184", "DMF_184t"),
    ("DMF_517", "DMF_517a"),
    ("DMF_703", "DMF_703t"),
    ("YOP_003", "YOP_003t"),
    ("YOP_025", "YOP_025t"),
    ("DMF_061", "DMF_061t"),
    ("DMF_064", "DMF_064t"),
    ("DMF_080", "DMF_080t"),
    ("DMF_101", "DMF_101t"),
    ("DMF_105", "DMF_105t"),
    ("DMF_118", "DMF_118t"),
    ("DMF_247", "DMF_247t"),
    ("DMF_701", "DMF_701t"),
    ("YOP_015", "YOP_015t"),
    ("YOP_011", "YOP_011t"),
];
impl Piece {
    pub(in crate::standard) fn corrupt_form(&self) -> Option<Name> {
        CORRUPT
            .iter()
            .find(|&&(a, _)| a == self.name())
            .map(|&(_, b)| b)
    }
}
pub(in crate::standard) fn is_corrupted(c: Name) -> bool {
    book().pools["corrupted_past"].contains(&c)
}

impl Duel {
    pub(in crate::standard) fn flurry_wave(
        &mut self,
        i: Seat,
        id: Id,
        damage: u8,
        left: u8,
    ) -> Checked {
        let mut victims = self.all();
        victims.retain(|&x| x != id && self.e[x].hp > 0);
        // Defile recalculates the spell bonus after each death window. Its
        // additional waves do not count as new spell plays.
        let amount = if self.e[id].name() == "ICC_041" {
            self.spell_base(i, id, damage.into()) * self.spell_factor(i)
        } else {
            damage.into()
        };
        let mut killed = false;
        for x in victims {
            let n = self.deal_from(i, id, x, amount);
            killed |= n > 0 && self.e[x].hp <= 0;
            self.lifesteal(i, id, n);
        }
        self.deaths()?;
        if killed && left > 1 {
            self.reactions.push_back(Reaction::Effect(
                i,
                id,
                Effect::RepeatFlurry(damage, left - 1),
            ));
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "DMF_054t" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor(i, Option::None, false) {
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "DMF_090t" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].tribe("beast") {
                    g.e[x].gain_stats(2, 2);
                }
            }
            Ok(())
        }),
        "DMF_117t" | "DMF_117t2" => Card::script(|g, Play { i, id, .. }| {
            let n = if g.rule_name(id) == "DMF_117t" { 2 } else { 3 };
            let targets = g.minions(1 - i);
            for x in g.sample(&targets, n) {
                g.destroy_by(id, x);
            }
            g.deaths()
        }),
        "DMF_186a" => Card::play(FromPool("cycle7")),
        "DMF_244t" => Card::play(SummonMany("CS2_101t", 5)),
        "DMF_526a" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor_matching(i, false, |e| e.f.kind == "minion" && e.has(RUSH)) {
                g.buff(x, 2, 1);
            }
            Ok(())
        }),
        "DMF_730t" => Card::script(|g, Play { i, .. }| {
            g.e[g.p[i].hero].turn_bonus += 4;
            g.gain_armor(i, 6);
            Ok(())
        }),
        "DMF_080" | "DMF_080t" | "REV_013" => Card::default(), // hand upgrades
        "DMF_101" => Card::script(strike::<3>).target(Target::AnyMinionIfAvailable),
        "DMF_101t" => Card::script(strike::<12>).target(Target::AnyMinionIfAvailable),
        "REV_013t" => Card::script(strike::<5>).target(Target::Character),
        "TTN_458" => Card::play(SplitEnemyMinions(5)).hand(HandAction::Forge("TTN_458t")),
        "TTN_458t" => Card::play(SplitEnemyMinions(5)),
        "YOP_007" => Card::script(|g, Play { i, .. }| {
            for &x in g.p[i].hand.iter().chain(&g.p[i].deck) {
                let e = &mut g.e[x];
                if e.corrupt_form().is_some()
                    || is_corrupted(e.name())
                    || matches!(e.name(), "DMF_073" | "DMF_124" | "DMF_248" | "YOP_025")
                {
                    e.discount += 2;
                }
            }
            Ok(())
        }),
        "TOY_103" | "DMF_087" => Card::default(), // attack_rewards and excess after lethal damage
        "BOT_104" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 5, HitTargets::NonMechs))
        }
        "BOT_544" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 6, HitTargets::OtherAllies))
        }
        "GVG_090" => {
            Card::script(|g, Play { i, id, .. }| g.split_damage(i, id, 6, HitTargets::Others))
        }
        "YOG_519" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].previous_elementals > 0 {
                g.split_hits(i, id, 7)?;
            }
            Ok(())
        }),
        "AV_222" | "ICC_041" => Card::play(RepeatFlurry(1, 14)),
        "NEW1_041" => Card::script(|g, Play { i, id, .. }| {
            let mut options = g.minions(1 - i);
            options.retain(|&x| g.attack(1 - i, x) <= 2);
            options.sort_unstable();
            if !options.is_empty() {
                let x = options[g.rng.below(options.len())];
                g.destroy_by(id, x);
            }
            Ok(())
        }),
        "BT_729" => Card::script(|g, Play { i, id, t, .. }| {
            if t == 0 {
                return Ok(());
            }
            let victims = g
                .all()
                .into_iter()
                .filter(|&x| {
                    x == t
                        || (g.e[x].typed()
                            && g.e[t]
                                .tribes()
                                .any(|kind| kind == "all" || g.e[x].tribe(kind)))
                })
                .collect::<Vec<_>>();
            let damage = victims
                .into_iter()
                .map(|x| g.deal_from(i, id, x, 3))
                .collect::<Vec<_>>();
            if g.board_flags(i, id) & DRAIN != 0 {
                g.drain_group(i, id, damage);
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "RLK_658" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 && t != id && g.living(i, t) && g.e[t].tribe("undead") {
                let n = g.attack(i, t);
                g.destroy_by(id, t);
                g.deaths()?;
                if n > 0 {
                    g.reactions
                        .push_back(Reaction::Effect(i, id, TeamAttack(n)));
                }
            }
            Ok(())
        })
        .target(Target::FriendlyTribeIfAny("undead")),
        "SC_413" => Card::play(RandomHit(10)),
        "SC_413t" => Card::script(|g, Play { i, id, .. }| {
            let mut options = g.minions(1 - i);
            options.sort_unstable();
            if !options.is_empty() {
                let x = options[g.rng.below(options.len())];
                let taken = g.e[x].hp.clamp(0, 10);
                g.ability_damage(i, id, x, taken);
                if taken < 10 {
                    g.ability_damage(i, id, g.p[1 - i].hero, 10 - taken);
                }
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
