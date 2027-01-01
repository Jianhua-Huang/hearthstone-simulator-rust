use super::*;

impl Duel {
    fn swap_foreign_minions(&mut self, i: Seat) -> Checked {
        let pool = self.class_pool(i, "old_foreign_minion")?;
        let hand = self.p[i].hand.clone();
        for x in hand.into_iter().chain(self.p[i].deck.clone()) {
            if self.e[x].f.kind != "minion" {
                continue;
            }
            let c = self.pick(pool, 1, true)?[0];
            let f = book().face(c)?;
            if !f.card.playable() {
                return Err(5);
            }
            self.order += 1;
            self.e[x] = Piece {
                face_replaced: true,
                starting_owner: self.e[x].starting_owner,
                residence: self.order,
                cost_origin: self.order,
                hand_entry_turn: self.e[x].hand_entry_turn,
                discount: 2,
                ..Piece::new(f)
            };
            if self.p[i].crystal_core {
                self.e[x].apply_crystal_base();
            }
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "AV_403" => Card::script(|g, Play { i, .. }| g.swap_foreign_minions(i)),
        "KAR_070" => Card::script(|g, Play { i, .. }| {
            let role = 1 << g.role(i);
            for &x in &g.p[i].hand {
                if book()
                    .card_roles
                    .get(g.e[x].name())
                    .is_some_and(|mask| mask & role == 0)
                {
                    g.e[x].discount += 2;
                }
            }
            Ok(())
        }),
        "BOT_566" => Card {
            aura: Aura::Experimenter,
            ..Card::default()
        },
        "WW_429" => Card::script(|g, Play { i, .. }| {
            if let Some(x) = g.tutor(i, Some("elemental"), false) {
                g.split_minion(i, x)?;
            }
            Ok(())
        }),
        "WW_415" => Card::default().on(Window::CoinPlayed, WishLegend),
        "YOP_018" => Card {
            spellburst: CopyDualSpell,
            ..Card::script(|g, Play { i, id, .. }| {
                let rows = g.pick("dual_spells", 3, false)?;
                g.offer_for(
                    i,
                    Choice::DualSpell(g.e[id].residence),
                    id,
                    rows.into_iter().map(|c| (c, 0)).collect(),
                );
                Ok(())
            })
        },
        "TID_709" => Card::default(), // progress_cast handles the three schools
        "TID_709t" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.kind == "spell" {
                    g.e[x].discount += 1;
                }
            }
            Ok(())
        }),
        "TID_709t2" => Card::script(|g, Play { i, id, t, .. }| {
            if let Some(pos) = g.p[1 - i].board.iter().position(|&x| x == t) {
                let adjacent = g.neighbors(1 - i, pos);
                for (x, n) in [(t, 5), (adjacent[0], 2), (adjacent[1], 2)] {
                    if x != 0 && g.e[x].f.kind == "minion" && g.e[x].dormant == 0 && g.e[x].hp > 0 {
                        g.ability_damage(i, id, x, n);
                    }
                }
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "TID_709t3" => Card::play(Armor(8)),
        "ETC_078" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, Equip("ETC_078t2"), usize::MAX)?;
            g.reactions
                .push_back(Reaction::Effect(1 - i, id, Equip("ETC_078t")));
            Ok(())
        }),
        "REV_940" => Card::script(|g, Play { i, .. }| {
            let x = g.alloc("REV_940t")?;
            g.e[x].atk = i64::from(g.p[i].played.clamp(1, 10));
            let old = g.install_weapon(i, x);
            g.retire_weapon(i, old);
            Ok(())
        }),
        "WW_010" => Card::script(|g, Play { i, id, .. }| {
            if g.singleton_opening(i) {
                g.perform(i, id, Equip("WW_010t"), usize::MAX)?;
            }
            Ok(())
        }),
        "WW_010t" => Card::default().on(Window::AfterAttack, GrowingFrog),
        "WW_010hexfrog" | "ETC_078t" | "ETC_078t2" | "REV_940t" => Card::default(),
        _ => return Option::None,
    })
}
