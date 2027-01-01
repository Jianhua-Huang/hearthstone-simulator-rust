use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "CFM_095" => Card::default().on(Death, ShuffleToOpponent),
        "TOY_803" => Card::default().on(Death, JadeDisplay),
        "BAR_031" => Card::default(), // Frenzy in damage receipt
        "TSC_653" => Card::default().on(Death, GrowingCopy(true)),
        "TOY_866" | "TSC_657" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::default()
        },
        "ETC_831" => Card::script(|g, Play { i, .. }| {
            if g.p[i].mana == 0 {
                g.p[i].extra_mut().next_beasts += 1;
            }
            Ok(())
        }),
        "REV_242" => Card {
            attack_bonus: cards::AttackBonus::FriendlyImps,
            ..Card::default()
        },
        "TTN_401" | "ICC_841" => Card::default(), // continuous stats
        "RLK_550" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id {
                    g.e[x].extra_mut().granted_rattles.push(BuffAllied(1));
                }
            }
            Ok(())
        }),
        "RLK_912" => Card::default(), // repeat granted deathrattles only
        "ICC_257" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                g.e[t].extra_mut().granted_rattles.push(ResummonBase);
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "GDB_340" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::EnemyShip)
        .hand(HandAction::Trade),
        _ => return Option::None,
    })
}

impl Piece {
    pub(in crate::standard) fn imprint_growth(&mut self, stats: Option<(i64, i64)>) {
        if let Some((a, h)) = stats {
            self.extra_mut().printed_growth = stats;
            self.atk = a;
            self.hp = h;
            self.max = h;
        }
    }

    pub(in crate::standard) fn persistent_bonus(&self, p: &Side) -> (i64, i64) {
        match self.name() {
            "TOY_803" => {
                let n = p.extra().jade_displays;
                (n, n)
            }
            "ICC_841" if !self.silent => (i64::from(p.discards), 0),
            "ONY_005ta11" | "VAC_464t11" if !self.silent => {
                let n = p.cast_history.len() as i64;
                (n, n)
            }
            _ => (0, 0),
        }
    }
}

impl Duel {
    pub(in crate::standard) fn grow_into_deck(&mut self, i: Seat, id: Id, bottom: bool) -> Checked {
        let p = &self.p[i];
        if p.deck.len() >= 99 {
            return Ok(());
        }
        let (a, h) = self.e[id].innate_stats();
        let x = self.alloc(self.e[id].name())?;
        self.e[x].imprint_growth(Some((a + 2, h + if bottom { 2 } else { 1 })));
        self.e[x].copied = true;
        if bottom {
            self.p[i].deck.push(x);
        } else {
            self.insert_shuffled(i, i, x, false);
        }
        Ok(())
    }
    pub(in crate::standard) fn count_sleepers(&mut self, i: Seat, name: Name, n: i32, goal: i32) {
        for &x in &self.p[i].board {
            let e = &mut self.e[x];
            if e.dormant == INDEFINITE_DORMANCY && e.name() == name && !e.silent && e.hp > 0 {
                let progress = &mut e.extra_mut().sleep_progress;
                *progress = progress.saturating_add(n);
                if *progress >= goal {
                    self.reactions
                        .push_back(Reaction::Effect(i, x, Effect::Wake));
                }
            }
        }
    }
}
