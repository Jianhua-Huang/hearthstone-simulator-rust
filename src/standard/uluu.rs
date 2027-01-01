//! Held options are rolled once per owner start, never by action enumeration.
use super::*;
pub(super) const OPTIONS: [(Name, [Name; 2]); 20] = [
    ("CORE_AT_037", ["AT_037a", "AT_037b"]),
    ("CORE_EX1_154", ["EX1_154a", "EX1_154b"]),
    ("CORE_EX1_160", ["EX1_160b", "EX1_160a"]),
    ("CORE_OG_047", ["OG_047a", "OG_047b"]),
    ("CORE_ONY_018", ["ONY_018t", "ONY_018t2"]),
    ("CORE_TSC_650", ["TSC_650a", "TSC_650d"]),
    ("Core_LOE_115", ["LOE_115a", "LOE_115b"]),
    ("EDR_233", ["EDR_233a", "EDR_233b"]),
    ("EDR_257", ["EDR_257a", "EDR_257b"]),
    ("EDR_263", ["EDR_263a", "EDR_263b"]),
    ("EDR_463", ["EDR_463a", "EDR_463b"]),
    ("EDR_490", ["EDR_490a", "EDR_490b"]),
    ("EDR_525", ["EDR_525A", "EDR_525B"]),
    ("EDR_570", ["EDR_570A", "EDR_570B"]),
    ("EDR_813", ["EDR_813a", "EDR_813b"]),
    ("EDR_820", ["EDR_820a", "EDR_820b"]),
    ("EDR_843", ["EDR_843a", "EDR_843b"]),
    ("EDR_872", ["EDR_872A", "EDR_872B"]),
    ("END_010", ["END_010a", "END_010b"]),
    ("JAIL_201", ["JAIL_201a", "JAIL_201b"]),
];
pub(super) fn label(part: u8) -> Name {
    OPTIONS[usize::from(part / 2)].1[usize::from(part % 2)]
}
pub(super) fn aim(part: u8) -> Target {
    match label(part) {
        "AT_037a" | "ONY_018t2" => Target::Character,
        "EX1_154a" | "EX1_154b" | "EDR_813b" => Target::ChooseMinion,
        "EDR_463a" => Target::SmallOrSummon,
        "EDR_490b" => Target::EnemyIfAny,
        "EDR_570B" => Target::DamagedMinion,
        _ => Target::None,
    }
}
impl Duel {
    pub(super) fn roll_uluu(&mut self, id: Id) {
        let n = (2 * OPTIONS.len()) as u8;
        let a = self.rng.below(n as usize) as u8;
        let free = aim(a) == Target::None;
        let remaining: Vec<_> = (0..n)
            .filter(|&b| a != b && (free || aim(b) == Target::None))
            .collect();
        let b = remaining[self.rng.below(remaining.len())];
        self.e[id].extra_mut().uluu = Some([a, b]);
    }
}

pub(super) fn play(g: &mut Duel, p: Play) -> Checked {
    if let Some(pair) = g.e[p.id].extra().uluu {
        for part in pair {
            if p.both || p.arg == branch(label(part), p.pos as i32) {
                g.reactions.push_back(Reaction::Uluu(p, part));
            }
        }
    }
    Ok(())
}
pub(super) fn resolve(g: &mut Duel, p: Play, part: u8) -> Checked {
    let Play { i, id, t, .. } = p;
    let target = aim(part);
    if target != Target::None && (t == 0 || g.e[t].hp <= 0 || !g.characters(g.side(t)).contains(&t))
    {
        return Ok(());
    }
    let name = label(part);
    let effect = match name {
        "AT_037a" | "EX1_154a" | "EX1_154b" | "EDR_813b" => {
            let damage = match name {
                "AT_037a" => 2,
                "EX1_154a" => 3,
                "EX1_154b" => 1,
                _ if g.spend_corpses(i, 2) => 4,
                _ => return Ok(()),
            };
            g.ability_damage(i, id, t, damage);
            if name == "EX1_154b" {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Draw(1)));
            }
            return Ok(());
        }
        "EDR_263a" => {
            g.ability_damage(i, id, g.p[1 - i].hero, 4);
            return Ok(());
        }
        "EDR_570A" => Effect::AllDamage(1),
        "EDR_820b" => Effect::AllDamage(2),
        "EDR_813a" => Effect::SummonMany("EDR_813at", 2),
        "EDR_525A" => {
            if g.living(i, id) {
                g.e[id].extra_mut().poison_turn = Some(g.turn);
            }
            return Ok(());
        }
        "EDR_525B" => {
            if g.living(i, id) {
                g.e[id]
                    .extra_mut()
                    .granted_rattles
                    .push(Effect::EnemyDamage(2, true));
            }
            return Ok(());
        }
        "EDR_872A" | "EDR_872B" => Effect::Discover(name),
        "JAIL_201a" => Effect::HeroAttack(2),
        _ => {
            let c = OPTIONS[usize::from(part / 2)].0;
            let f = book().face(c)?;
            return g.run_body(
                Play {
                    first: part % 2 == 0,
                    both: false,
                    t: if target == Target::None { 0 } else { t },
                    ..p
                },
                f,
            );
        }
    };
    g.perform(i, id, effect, usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::fixture;
    #[test]
    fn uluu_all_standard_options_are_real_plays() {
        assert_eq!(book().pools["bribe"], OPTIONS.map(|row| row.0));
        for part in 0..40 {
            let mut g = fixture(&["GDB_854"]);
            let x = g.p[0].hand[0];
            let buddy = if part == 6 { 7 } else { 6 };
            g.e[x].extra_mut().uluu = Some([part, buddy]);
            let enemy = g.spawn(1, "CS2_182", 0).unwrap();
            g.e[enemy].hp -= 1;
            g.e[enemy].atk = 2;
            g.p[0].corpses = 2;
            let a = g
                .legal(0)
                .into_iter()
                .find(|a| {
                    a[0] == 2
                        && a[3] == branch(label(part), 0)
                        && a[2] == if aim(part) == Target::None { 0 } else { 20 }
                })
                .unwrap_or_else(|| panic!("{} not offered", label(part)));
            g.apply(a)
                .unwrap_or_else(|e| panic!("{} play {e}", label(part)));
            if g.wait.is_some() {
                g.apply([5, 0, 0, 1]).unwrap();
            }
            assert!(g.wait.is_none(), "{}", label(part));
        }
    }
    #[test]
    fn uluu_bounce_waits_and_keeps_choices_private() {
        let mut g = fixture(&[]);
        let x = g.spawn(0, "GDB_854", 0).unwrap();
        g.return_minion(0, x, 0, 0).unwrap();
        assert!(g.legal(0).contains(&[2, 1, 0, 0]));
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        let hidden = g.training_view(1);
        for _ in 0..64 {
            let [a, b] = g.e[x].extra().uluu.unwrap();
            assert_ne!(a, b);
            assert!(aim(a) == Target::None || aim(b) == Target::None);
            assert_eq!(g.training_view(1), hidden);
            assert_eq!(g.legal(0), g.legal(0));
            g.roll_uluu(x);
        }
    }
    #[test]
    fn uluu_combined_targets_and_no_spell_bonus() {
        let mut g = fixture(&["GDB_854"]);
        let x = g.p[0].hand[0];
        g.e[x].extra_mut().uluu = Some([7, 0]);
        g.spawn(0, "CORE_OG_044", 0).unwrap();
        g.spawn(0, "CS2_142", 1).unwrap();
        let a = [2, 1, 2, branch("GDB_854:combined", 2)];
        assert!(g.legal(0).contains(&a));
        g.apply(a).unwrap();
        assert_eq!((g.p[0].armor, g.e[g.p[1].hero].hp), (8, 28));
    }
}
