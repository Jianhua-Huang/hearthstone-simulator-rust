//! Minion-type matching and effects shared by the amalgams.
use super::*;

pub(super) const TYPES: [Name; 12] = [
    "beast",
    "demon",
    "draenei",
    "dragon",
    "elemental",
    "mech",
    "murloc",
    "naga",
    "pirate",
    "quilboar",
    "totem",
    "undead",
];

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "TSC_069" => Card::script(|g, Play { i, id, t, .. }| {
            if t == 0 {
                return Ok(());
            }
            let cards = book().pools[format!("amalgam{}", g.role(i) + 1).as_str()]
                .iter()
                .copied()
                .filter(|&c| {
                    let f = &book().faces[c];
                    f.tribes != "-"
                        && (f.tribes == "all" || f.tribes.split(',').any(|kind| g.e[t].tribe(kind)))
                })
                .collect();
            let menu = g.pick_from(cards, 3);
            g.names(Choice::Gain(0, false), id, menu);
            Ok(())
        })
        .target(Target::FriendlyTyped),
        "ETC_409" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..distinct_types(&g.p[i].completed_types) {
                g.grant_bonus(i, id);
            }
            Ok(())
        }),
        "GDB_321" => Card::default().on(Damaged, RandomBonus),
        "VAC_958" => Card::default().on(Death, ShuffleSelf),
        "WON_143" => Card {
            spellburst: FromPool("amalgam_one"),
            ..Card::default().on(ManualPower, FromPool("amalgam_one"))
        },
        _ => return Option::None,
    })
}

// An all-type or dual-type play can supply one slot only. Reassign an
// earlier match when a later single-type play needs its slot.
pub(super) fn distinct_types(plays: &[(Name, Option<Name>)]) -> usize {
    distinct_indices(plays).take(8).count()
}

pub(super) fn distinct_indices(plays: &[(Name, Option<Name>)]) -> impl Iterator<Item = usize> + '_ {
    fn assign(
        plays: &[(Name, Option<Name>)],
        index: usize,
        owners: &mut [Option<usize>; 12],
        seen: &mut u16,
    ) -> bool {
        for (k, &kind) in TYPES.iter().enumerate() {
            if *seen & (1 << k) != 0
                || !plays[index]
                    .0
                    .split(',')
                    .chain(plays[index].1)
                    .any(|t| t == "all" || t == kind)
            {
                continue;
            }
            *seen |= 1 << k;
            if owners[k].is_none_or(|old| assign(plays, old, owners, seen)) {
                owners[k] = Some(index);
                return true;
            }
        }
        false
    }
    let mut owners = [None; 12];
    (0..plays.len()).filter(move |&index| assign(plays, index, &mut owners, &mut 0))
}

impl Duel {
    pub(super) fn grant_bonus(&mut self, i: Seat, x: Id) {
        let e = &self.e[x];
        if !self.p[i].board.contains(&x) || e.hp <= 0 || e.dormant != 0 {
            return;
        }
        let flags = self.board_flags(i, x);
        let rush =
            self.active == i && e.attacks == 0 && e.entered == self.turn && flags & CHARGE == 0;
        let options: Vec<_> = [TAUNT, SHIELD, ELUSIVE, DRAIN, POISON, REBORN, RUSH, WIND]
            .into_iter()
            .filter(|&k| flags & k == 0 && (k != RUSH || rush))
            .collect();
        if !options.is_empty() {
            self.e[x].flags |= options[self.rng.below(options.len())];
        }
    }

    pub(super) fn shuffle_amalgam(&mut self, i: Seat, id: Id) {
        let p = &mut self.p[i];
        if !p.grave.contains(&id) && !p.board.contains(&id) {
            return;
        }
        if p.deck.len() >= 99 {
            self.e[id].hp = 0;
            return;
        }
        p.grave.retain(|&x| x != id);
        p.board.retain(|&x| x != id);
        let e = &mut self.e[id];
        e.max -= e.aura_health;
        e.hp = e.max;
        e.aura_health = 0;
        e.aura_attack = 0;
        e.attacks = 0;
        e.freeze = false;
        e.order = 0;
        e.entered = 0;
        e.known = false;
        e.played_by = None;
        e.end_copies = 0;
        e.penalty = 0;
        let k = self.rng.below(p.deck.len() + 1);
        p.deck.insert(k, id);
        self.shuffled_card(i, id);
        self.note_shuffle(i);
        self.refresh_team(i);
    }
}
