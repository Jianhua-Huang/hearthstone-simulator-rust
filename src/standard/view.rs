//! Player-visible state only. The private audit is deliberately separate.
use super::*;
impl Duel {
    // v5 keeps the complete v4 body, followed by a length-delimited
    // player-only suffix. No deck order, private entity IDs or audit data.
    pub fn training_view(&self, i: Seat) -> Vec<i64> {
        let mut v = self.view(i);
        v[0] = 5;
        let start = v.len();
        let p = &self.p[i];
        v.extend([
            self.quoted_cost(i, p.power),
            i64::from(p.imbue_applied),
            p.hand.len() as i64,
        ]);
        for &x in &p.hand {
            let e = &self.e[x];
            let (a, h) = e.persistent_bonus(p);
            v.extend([
                e.atk + a,
                e.hp + h,
                e.max + h,
                i64::from(e.flags),
                i64::from(e.dur),
            ]);
        }
        if let Some(Pending {
            kind: Choice::Gift(gifts, _),
            options,
            player,
            ..
        }) = &self.wait
        {
            if *player == i {
                v.push(options.len() as i64);
                v.extend(gifts[..options.len()].iter().map(|&x| i64::from(x)));
            } else {
                v.push(0);
            }
        } else {
            v.push(0);
        }
        // A known enemy hand identity does not reveal subsequent attachments.
        for (k, &x) in p.hand.iter().enumerate() {
            self.append_gifts(hand_slot(i, k), x, &mut v);
        }
        for (seat, side) in self.p.iter().enumerate() {
            for (k, &x) in side.board.iter().enumerate() {
                self.append_gifts(slot(seat, k), x, &mut v);
            }
        }
        v.push((v.len() - start) as i64);
        v
    }

    fn append_gifts(&self, slot: i32, x: Id, v: &mut Vec<i64>) {
        let gifts = &self.e[x].extra().dark_gifts;
        if !gifts.is_empty() {
            v.extend([i64::from(slot), gifts.len() as i64]);
            v.extend(gifts.iter().copied().map(i64::from));
        }
    }
    pub fn view(&self, i: Seat) -> Vec<i64> {
        let actor = if self.winner == 0 {
            self.actor() as i32 + 1
        } else {
            0
        };
        let mut v = Vec::with_capacity(224);
        v.extend([
            4,
            self.turn as i64,
            self.active as i64 + 1,
            actor as i64,
            self.winner as i64,
            if self.wait.is_none() { 0 } else { actor as i64 },
            0,
        ]);
        if let Some(w) = self.wait.as_ref().filter(|_| i == self.actor()) {
            v[6] = w.options.len() as i64;
            for &(c, id) in &w.options {
                // A deck offer reveals a name, never a slot acquired by that entity later.
                let slot = if matches!(w.kind, Choice::RemainingOffer { .. } | Choice::PastCast) {
                    0
                } else {
                    self.public_slot(i, id)
                };
                v.extend([code(c), slot].map(i64::from))
            }
        }
        for (j, p) in self.p.iter().enumerate() {
            let h = &self.e[p.hero];
            let w = &self.e[p.weapon];
            v.extend([
                code(h.name()) as i64,
                h.hp,
                p.armor as i64,
                self.attack(j, p.hero),
            ]);
            v.extend(
                [
                    h.attacks,
                    code(self.e[p.power].name()),
                    p.used,
                    p.mana,
                    p.max,
                    p.temp,
                    p.owed,
                    p.locked,
                    p.herald,
                    p.imbue,
                    if p.weapon == 0 { 0 } else { code(w.name()) },
                    w.dur,
                    p.deck.len() as i32,
                    p.hand.len() as i32,
                ]
                .map(i64::from),
            );
            for &id in &p.hand {
                let e = &self.e[id];
                v.extend(if i == j {
                    [
                        i64::from(code(e.name())),
                        self.quoted_cost(j, id),
                        i64::from(e.prepared),
                        i64::from(e.temporary),
                        i64::from(e.progress),
                    ]
                } else {
                    [
                        if e.known {
                            i64::from(code(e.name()))
                        } else {
                            0
                        },
                        -1,
                        0,
                        0,
                        0,
                    ]
                })
            }
            v.push(p.board.len() as i64);
            for &id in &p.board {
                let e = &self.e[id];
                if e.name() == "TTN_960t" {
                    v.extend([
                        i64::from(code(e.name())),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        -3,
                        0,
                        i64::from(e.progress),
                    ]);
                    continue;
                }
                if e.name() == "TLC_446t1" {
                    v.extend([
                        i64::from(code(e.name())),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        -2,
                        0,
                        i64::from(e.used),
                    ]);
                    continue;
                }
                v.extend([code(e.name()) as i64, self.attack(j, id), e.hp, e.max]);
                v.extend(
                    [
                        self.board_flags(j, id),
                        e.silent as i32,
                        (e.entered == self.turn) as i32,
                        e.attacks,
                        e.dur,
                        match e.dormant {
                            _ if e.building() => 0,
                            INDEFINITE_DORMANCY => -1,
                            0 => e.cooldown,
                            n => n,
                        },
                        e.freeze as i32,
                        e.used,
                    ]
                    .map(i64::from),
                )
            }
        }
        v.extend(self.p.iter().map(|p| i64::from(p.corpses)));
        if self.p.iter().any(|p| !p.secrets.is_empty()) {
            for (j, p) in self.p.iter().enumerate() {
                v.push(p.secrets.len() as i64);
                for &(id, secret) in &p.secrets {
                    v.push(if i == j {
                        i64::from(code(self.e[id].name()))
                    } else {
                        0
                    });
                    v.push(i64::from(code(secret.class())));
                }
            }
        }
        if self.p.iter().any(|p| p.eternal_lives != 0) {
            v.extend([
                -2,
                self.p[0].eternal_lives.into(),
                self.p[1].eternal_lives.into(),
            ]);
        }
        if self.p.iter().any(|p| p.extra_power.is_some()) {
            v.push(-3);
            for (seat, p) in self.p.iter().enumerate() {
                v.extend([
                    self.e[p.power].used as i64,
                    i64::from(p.extra_power.is_some()),
                ]);
                if let Some(x) = p.extra_power {
                    v.extend([
                        i64::from(code(self.e[x].name())),
                        self.e[x].used as i64,
                        i64::from(self.cost(seat, x)),
                    ]);
                }
            }
        }
        if self.has_reserve {
            let start = v.len();
            for (j, p) in self.p.iter().enumerate() {
                for (k, &x) in p.board.iter().enumerate() {
                    let e = &self.e[x];
                    if e.name() == "CATA_550" && !e.silent {
                        if v.len() == start {
                            v.extend([-4, 0]);
                        }
                        v[start + 1] += 1;
                        v.extend([i64::from(slot(j, k)), i64::from(e.remaining)]);
                    }
                }
            }
        }
        if let Some(Pending {
            kind: Choice::Watfin(offer),
            options,
            player,
            ..
        }) = &self.wait
        {
            if *player == i {
                v.push(-5);
                for (k, &(name, _)) in options.iter().enumerate() {
                    offer.present(k, name, &mut v);
                }
            }
        }
        if self.p.iter().any(|p| p.mana_cap != 10) {
            v.extend([
                -6,
                i64::from(self.p[0].mana_cap),
                i64::from(self.p[1].mana_cap),
            ]);
        }
        if self.p.iter().any(Side::has_aura) {
            v.push(-7);
            for p in &self.p {
                let active = p.timers.iter().filter(|t| t.is_aura());
                v.push(active.clone().count() as i64);
                for t in active {
                    v.extend([
                        i64::from(code(self.e[t.source].name())),
                        i64::from(t.remaining),
                    ]);
                }
            }
        }
        if self.p.iter().any(|p| !p.quests.is_empty()) {
            v.push(-8);
            for p in &self.p {
                v.push(p.quests.len() as i64);
                for &x in &p.quests {
                    let e = &self.e[x];
                    v.extend(
                        [
                            code(e.name()),
                            1,
                            e.progress,
                            e.f.quest_goal(),
                            i32::from(e.progress == e.f.quest_goal()),
                        ]
                        .map(i64::from),
                    );
                }
            }
        }
        let bonuses = self.p[i].hand.iter().enumerate().filter_map(|(slot, &x)| {
            self.e[x]
                .extra()
                .stat_bonus
                .map(|(a, h)| [i64::from(hand_slot(i, slot)), a, h])
        });
        let count = bonuses.clone().count();
        if count > 0 {
            v.extend([-9, count as i64]);
            v.extend(bonuses.flatten());
        }
        let start = v.len();
        for (j, p) in self.p.iter().enumerate() {
            for (slot, x) in (p.weapon != 0)
                .then_some((5 + j as i32, p.weapon))
                .into_iter()
                .chain(
                    p.hand
                        .iter()
                        .enumerate()
                        .filter(|_| j == i)
                        .map(|(k, &x)| (hand_slot(j, k), x)),
                )
                .chain(p.board.iter().enumerate().map(|(k, &x)| (slot(j, k), x)))
            {
                for spell in self.e[x].taught_spells() {
                    if v.len() == start {
                        v.extend([-10, 0]);
                    }
                    v[start + 1] += 1;
                    v.extend([i64::from(slot), i64::from(code(spell))]);
                }
            }
        }
        let start = v.len();
        for (j, p) in self.p.iter().enumerate() {
            let held = p
                .hand
                .iter()
                .enumerate()
                .filter(|_| i == j)
                .map(|(k, &x)| (hand_slot(j, k), x));
            let board = p.board.iter().enumerate().map(|(k, &x)| (slot(j, k), x));
            for (slot, x) in held.chain(board) {
                if let Some(form) = self.e[x].extra().held_cry {
                    if v.len() == start {
                        v.extend([-11, 0]);
                    }
                    v[start + 1] += 1;
                    v.extend([i64::from(slot), i64::from(code(form))]);
                }
            }
        }
        let start = v.len();
        for (j, p) in self.p.iter().enumerate() {
            for (k, &x) in p.board.iter().enumerate() {
                let e = &self.e[x];
                let parts = &e.extra().ship_parts;
                if parts.is_empty() {
                    continue;
                }
                if v.len() == start {
                    v.extend([-12, 0]);
                }
                v[start + 1] += 1;
                v.extend([
                    i64::from(slot(j, k)),
                    if e.building() {
                        p.launch_fee() as i64
                    } else {
                        -1
                    },
                    parts.len() as i64,
                ]);
                v.extend(parts.iter().map(|&name| i64::from(code(name))));
            }
        }
        if self.winner == 0 {
            if let Some(ms) = self.p.iter().flat_map(|p| &p.board).find_map(|&x| {
                let e = &self.e[x];
                let limit = e.f.card.turn_limit_ms;
                (limit > 0 && !e.silent && e.dormant == 0).then_some(limit)
            }) {
                v.extend([
                    -1,
                    self.active as i64 + 1,
                    ms as i64,
                    i64::from(self.actor() != self.active),
                ]);
            }
        }
        v
    }
    fn public_slot(&self, i: Seat, id: Id) -> i32 {
        if id != 0 {
            if let Some(k) = self.p[i].hand.iter().position(|&x| id == x) {
                return hand_slot(i, k);
            }
            if self.e[id].known {
                if let Some(k) = self.p[1 - i].hand.iter().position(|&x| x == id) {
                    return hand_slot(1 - i, k);
                }
            }
            for j in 0..2 {
                if let Some(k) = self.p[j].board.iter().position(|&x| x == id) {
                    return slot(j, k);
                }
            }
        }
        0
    }
}
