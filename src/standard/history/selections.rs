use super::*;
#[derive(Clone)]
pub(in crate::standard) enum Menu {
    Wrangler,
    Scoundrel,
    Lock,
    Plan(usize),
    Small,
    Armor,
    Mystery,
    Cast,
}
impl Duel {
    fn plan_next(&mut self, i: Seat, id: Id, n: usize) {
        let cards = self.p[i].deck[n..].to_vec();
        let opts = self
            .sample(&cards, 3)
            .into_iter()
            .map(|x| (self.e[x].name(), x))
            .collect();
        self.offer_for(i, Choice::Selection(Menu::Plan(n)), id, opts);
    }
    pub(in crate::standard) fn resolve_selection(
        &mut self,
        i: Seat,
        id: Id,
        menu: Menu,
        c: Name,
        x: Id,
    ) -> Checked<Option<Id>> {
        use Menu::*;
        let j = 1 - i;
        Ok(match menu {
            Plan(n) => {
                if let Some(k) = self.p[i].deck.iter().position(|&v| v == x) {
                    let deck = &mut self.p[i].deck;
                    deck.remove(k);
                    deck.insert(n, x);
                    if n < 2 && deck.len() > n + 1 {
                        self.plan_next(i, id, n + 1);
                    }
                }
                None
            }
            Lock => {
                if self.p[j].hand.contains(&x) {
                    self.e[x].locked_until[j] = self.p[j].turns_started + 2;
                }
                None
            }
            Wrangler => {
                if self.p[i].deck.contains(&x) {
                    self.p[i].deck.retain(|&v| v != x);
                    self.draw_id(i, x);
                    let p = &self.p[i];
                    let copies: Vec<_> = p
                        .board
                        .iter()
                        .chain(&p.hand)
                        .chain(&p.deck)
                        .copied()
                        .filter(|&v| self.e[v].name() == c)
                        .collect();
                    for v in copies {
                        self.buff(v, 2, 1);
                    }
                }
                Some(x)
            }
            Scoundrel => {
                let y = self.copy_to_hand(i, x)?;
                if self.p[j].deck.contains(&x) {
                    self.p[j].deck.retain(|&v| v != x);
                    self.draw_id(j, x);
                }
                Some(y)
            }
            Small => {
                let y = self.alloc(c)?;
                self.set_stats(y, 1, 1);
                self.e[y].set_cost(1);
                self.give(i, y);
                Some(y)
            }
            Armor => {
                let y = self.gain(i, c)?;
                self.gain_armor(i, self.e[y].f.cost);
                Some(y)
            }
            Mystery => {
                let actual = if c == "ULD_209t" {
                    self.pick("any_spell", 1, true)?[0]
                } else {
                    c
                };
                Some(self.gain(i, actual)?)
            }
            Cast => {
                if self.p[i].deck.contains(&x) {
                    self.p[i].deck.retain(|&v| v != x);
                    self.automatic_spell(i, x)?;
                }
                Some(0)
            }
        })
    }
}
fn offer(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let c = g.rule_name(id);
    let mut kind = Choice::Gain(0, false);
    let opts = match c {
        "BAR_037" | "ULD_236" => {
            let beast = c == "BAR_037";
            kind = Choice::Selection(if beast { Menu::Wrangler } else { Menu::Cast });
            let eligible: Vec<_> = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| {
                    if beast {
                        g.e[x].tribe("beast")
                    } else {
                        g.e[x].f.kind == "spell"
                    }
                })
                .collect();
            g.distinct_copies(&eligible, false)
        }
        "BAR_081" => {
            kind = Choice::Selection(Menu::Scoundrel);
            g.deck_copy_options(1 - i, false)
        }
        "REV_959" | "TID_744" => {
            if c == "REV_959" && g.p[i].secrets.is_empty() {
                return Ok(());
            }
            kind = if c == "REV_959" {
                Choice::Vault(super::vault::Menu::Inspect)
            } else {
                Choice::Selection(Menu::Lock)
            };
            g.sample(&g.p[1 - i].hand.clone(), 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect()
        }
        "TTN_484" | "WW_428" => {
            let priest = c == "TTN_484";
            if !priest && g.p[i].previous_elementals == 0 {
                return Ok(());
            }
            let pool = if priest {
                "past_priest_legends"
            } else {
                "past_elementals"
            };
            g.pick(pool, 3, false)?
                .into_iter()
                .map(|v| (v, 0))
                .collect()
        }
        _ => {
            let mut names = match c {
                "VAC_432" => g.class_picks(i, "ungoro_path", |f| book().latest.contains(f.name))?,
                // The headless simulator uses the Cataclysm board (Year of the Scarab).
                "SCH_199" | "SCH_199t38" => g.class_picks(i, "ungoro_path", |f| {
                    matches!(
                        f.name.split('_').next(),
                        Some("BE" | "CATA" | "JAIL" | "MEND" | "CAP")
                    )
                })?,
                "WON_116" => {
                    kind = Choice::Selection(Menu::Armor);
                    g.class_picks(i, "ungoro_path", |f| {
                        f.kind == "minion" && f.flags & TAUNT != 0
                    })?
                }
                "TRL_077" => {
                    kind = Choice::Selection(Menu::Small);
                    g.class_picks(i, "ungoro_path", |f| f.kind == "minion" && f.cry)?
                }
                "REV_006" => {
                    kind = Choice::Vault(super::vault::Menu::Peddler);
                    g.class_picks(i, "ungoro_path", |f| f.kind == "weapon")?
                }
                "ULD_209" => {
                    kind = Choice::Selection(Menu::Mystery);
                    g.pick(g.class_pool(i, "elise")?, 3, false)?
                }
                _ => return Err(5),
            };
            if c == "ULD_209" {
                names.push("ULD_209t");
            }
            names.into_iter().map(|v| (v, 0)).collect()
        }
    };
    g.offer_for(i, kind, id, opts);
    Ok(())
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "BAR_037" | "BAR_081" | "ULD_236" | "REV_959" | "TID_744" | "TTN_484" | "WW_428"
        | "VAC_432" | "SCH_199" | "SCH_199t38" | "WON_116" | "TRL_077" | "REV_006" | "ULD_209" => {
            Card::script(offer)
        }
        "VAC_444" => Card::script(|g, Play { i, id, .. }| {
            g.plan_next(i, id, 0);
            Ok(())
        }),
        "ULD_209t" => Card::play(GainRandom("any_spell")),
        "VAC_523" => Card::script(|g, Play { i, id, .. }| {
            g.offer_ingredients(i, id, "VAC_523", Option::None)
        }),
        "REV_370" => Card::script(|g, Play { i, t, .. }| {
            if t == 0 || g.p[i].board.len() == 7 {
                return Ok(());
            }
            if let Some(x) = g.random_hand_minion(i) {
                g.p[i].hand.retain(|&v| v != x);
                g.retire_hand_entry(i, x);
                g.recruit(i, i, x, usize::MAX)?;
                if g.living(i, x) && g.e[x].dormant == 0 {
                    g.e[x].attacks += 1;
                    g.reactions.push_back(Reaction::StrikeEnemy(
                        i,
                        x,
                        g.e[x].order,
                        t,
                        g.e[t].order,
                    ));
                }
            }
            Ok(())
        })
        .target(Target::EnemyIfAny),
        "WON_026" | "WON_077" => Card::default(),
        "WORK_006" => Card::script(|g, Play { i, id, .. }| {
            for n in g.e[id].extra().digits.unwrap_or([8; 3]) {
                g.tutor_matching(i, false, |e| e.local_cost() == n);
            }
            Ok(())
        }),
        "TSC_039" | "TSC_776" => Card::script(|g, Play { i, id, .. }| {
            let c = if g.rule_name(id) == "TSC_039" {
                "TSC_039t"
            } else {
                "TSC_776t"
            };
            if g.p[i].deck.len() < 99 {
                let x = g.alloc(c)?;
                g.p[i].deck.push(x);
            }
            Ok(())
        }),
        "TSC_039t" => Card::script(|g, Play { i, id, .. }| {
            let p = &g.p[i];
            let targets: Vec<_> = p
                .deck
                .iter()
                .chain(&p.hand)
                .chain(&p.board)
                .copied()
                .filter(|&x| x != id && g.e[x].tribe("murloc"))
                .collect();
            for x in targets {
                g.buff(x, 1, 1);
            }
            Ok(())
        }),
        "TSC_776t" => Card::script(|g, Play { i, .. }| {
            let pool: Vec<_> = book()
                .roots
                .iter()
                .copied()
                .filter(|c| {
                    let f = book().faces[c];
                    f.kind == "minion" && f.tribes.split(',').any(|t| matches!(t, "mech" | "all"))
                })
                .collect();
            for _ in 0..3 {
                let c = pool[g.rng.below(pool.len())];
                let x = g.gain(i, c)?;
                g.e[x].discount += 1;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn selections_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [21, 4]);
    }
    #[test]
    fn selections_plan_order_and_opponent_draw() {
        let mut g = fixture(&["VAC_444"]);
        play(&mut g, 1, 0);
        let mut selected = vec![];
        for _ in 0..3 {
            let opts = &g.wait.as_ref().unwrap().options;
            assert!(opts.iter().all(|&(_, x)| !selected.contains(&x)));
            selected.push(opts[0].1);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        assert_eq!(&g.p[0].deck[..3], selected.as_slice());
        let mut g = fixture(&["BAR_081"]);
        play(&mut g, 1, 0);
        let x = g.wait.as_ref().unwrap().options[0].1;
        g.apply([5, 0, 0, 1]).unwrap();
        assert!(g.p[1].hand.contains(&x));
        assert_ne!(x, g.p[0].hand[0]);
    }
    #[test]
    fn selections_mixologist_and_menus() {
        let mut g = fixture(&["VAC_523"]);
        play(&mut g, 1, 0);
        for _ in 0..2 {
            g.apply([5, 0, 0, 1]).unwrap();
        }
        let name = g.e[g.p[0].hand[0]].name();
        assert!(book()
            .potions
            .iter()
            .any(|(&(base, _, _), &c)| base == "VAC_523t" && c == name));
        for c in [
            "TTN_484", "WW_428", "VAC_432", "SCH_199", "TRL_077", "WON_116",
        ] {
            let mut g = fixture(&[c]);
            g.p[0].previous_elementals = 1;
            play(&mut g, 1, 0);
            let choices = &g.wait.as_ref().unwrap().options;
            assert_eq!(choices.len(), 3, "{c}");
            for &(v, _) in choices {
                let f = book().face(v).unwrap();
                assert!(f.card.playable());
                match c {
                    "TTN_484" => assert!(f.legend && book().card_roles[v] & 1 != 0),
                    "WW_428" => assert!(Piece::new(f).tribe("elemental")),
                    "VAC_432" => assert!(book().latest.contains(v)),
                    _ => {}
                }
            }
            g.apply([5, 0, 0, 1]).unwrap();
            let x = g.p[0].hand[0];
            if c == "TRL_077" {
                assert_eq!((g.e[x].atk, g.e[x].hp, g.cost(0, x)), (1, 1, 1));
            }
        }
    }
    #[test]
    fn selections_shift_roll_and_throw() {
        let mut g = fixture(&["WON_026", "WON_077", "WORK_006"]);
        let hand = g.p[0].hand.clone();
        g.hand_start(0);
        assert_eq!(g.e[hand[0]].f.cost, 3);
        assert!(g.e[hand[0]].has(POISON));
        assert_eq!(g.e[hand[1]].f.cost, 4);
        assert!(g.e[hand[1]].has(STEALTH));
        assert!(g.e[hand[2]]
            .extra()
            .digits
            .unwrap()
            .iter()
            .all(|&n| (0..10).contains(&n)));
        let mut g = fixture(&["REV_370", "CS2_182"]);
        let x = g.p[0].hand[1];
        g.spawn(1, "CS2_231", 0).unwrap();
        play(&mut g, 1, 20);
        assert!(g.p[0].board.contains(&x));
        assert_eq!(g.e[x].hp, 4);
        assert!(g.p[1].board.is_empty());
    }
}
