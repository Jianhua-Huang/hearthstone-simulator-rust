//! Champions of Azeroth and the two faction inventories.
use super::*;
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "WON_113" => Card::script(|g, Play { id, .. }| {
            g.names(Choice::Champions, id, vec!["WON_113a", "WON_113b"]);
            Ok(())
        }),
        "AT_072" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions
                    .push_back(Reaction::Effect(i, id, Effect::RecruitTopOrDraw));
            }
            Ok(())
        }),
        "BAR_080" => Card::script(|g, Play { i, t, .. }| {
            if t == 0 {
                return Ok(());
            }
            let side = g.side(t);
            let Some(k) = g.p[side].board.iter().position(|&x| x == t) else {
                return Ok(());
            };
            if !g.living(side, t) || g.e[t].dormant != 0 {
                return Ok(());
            }
            if let Some(x) = g.random_hand_minion(side) {
                g.p[side].hand.retain(|&z| z != x);
                g.retire_hand_entry(side, x);
                g.return_minion(side, t, side, 0)?;
                g.recruit(i, side, x, k)?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "EX1_350" => Card::default(),
        "EX1_016" => Card::default().on(Window::Death, Effect::TakeRandomEnemy),
        "EX1_110" => Card::default().on(Window::Death, Effect::SummonAtSource("EX1_110t")),
        "EX1_559" => Card::default().on(Window::SpellStart, Effect::Gain("CS2_029")),
        "RLK_593" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].deck {
                let e = &mut g.e[x];
                if e.f.kind == "minion" {
                    e.gain_stats(e.atk, e.hp);
                }
            }
            Ok(())
        }),
        _ => return None,
    })
}
impl Duel {
    pub(super) fn power_factor(&self, i: Seat) -> i32 {
        self.velen_factor(i)
            << self.p[i]
                .board
                .iter()
                .filter(|&&x| {
                    let e = &self.e[x];
                    e.name() == "GIL_646" && !e.silent && e.dormant == 0 && e.hp > 0
                })
                .count()
    }
    pub(super) fn velen_factor(&self, i: Seat) -> i32 {
        1 << self.p[i]
            .board
            .iter()
            .filter(|&&x| {
                let e = &self.e[x];
                e.name() == "EX1_350" && !e.silent && e.dormant == 0 && e.hp > 0
            })
            .count()
    }
    pub(super) fn spell_factor(&self, i: Seat) -> i32 {
        self.velen_factor(i)
            * if self.controlled(i, "TIME_890t") {
                2
            } else {
                1
            }
    }
}
