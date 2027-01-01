//! Secret cards distinguish a play, a cast, moving a secret into play and a reveal.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Hanar(Name),
    Orion(Option<Secret>),
    Putricide,
    Halkias,
    Heal,
    Bartender,
    Deathlord,
}
fn reward(r: Reward) -> Effect {
    Effect::Historical(Ability::Mystery(r))
}

pub(in crate::standard) fn for_secret(body: Effect, s: Secret) -> Effect {
    if body == reward(Reward::Hanar("")) {
        reward(Reward::Hanar(s.class()))
    } else if body == reward(Reward::Orion(None)) {
        reward(Reward::Orion(Some(s)))
    } else {
        body
    }
}

impl Duel {
    pub(in crate::standard) fn after_secret_revealed(&mut self, i: Seat, id: Id) {
        let Effect::Secret(s) = self.e[id].f.card.play else {
            return;
        };
        if self.e[id].extra().halkias > 0 {
            let n = std::mem::take(&mut self.e[id].extra_mut().halkias);
            for _ in 0..n {
                self.reactions
                    .push_back(Reaction::Effect(i, id, Effect::Summon("REV_829")));
            }
        }
        for (_, x, body) in self.listeners(i, |w, _| w == Window::OwnSecretRevealed) {
            self.reactions
                .push_back(Reaction::Effect(i, x, for_secret(body, s)));
        }
    }

    fn secret_choices(&mut self, i: Seat, id: Id, class: Name, other: bool, choice: Choice) {
        let keys=book().pools["secret_pair"].iter().copied().filter(|c| {
            matches!(book().faces[c].card.play,Effect::Secret(s) if (s.class()!=class)==other)
        }).collect();
        let options = self.pick_from(keys, 3);
        self.offer_for(i, choice, id, options.into_iter().map(|c| (c, 0)).collect());
    }
    fn random_secret(&mut self, i: Seat, class: Name, exclude: Option<Secret>) -> Checked {
        let pool:Vec<_>=book().pools["secret_pair"].iter().copied().filter(|c| {
            matches!(book().faces[c].card.play,Effect::Secret(s) if s.class()==class && Some(s)!=exclude && self.can_set(i,s))
        }).collect();
        if !pool.is_empty() {
            let c = pool[self.rng.below(pool.len())];
            if class == "hunter" {
                self.perform(i, self.effect_source, Effect::RestoreSecret(c), usize::MAX)?;
            } else {
                self.cast_stored(i, c)?;
            }
        }
        Ok(())
    }
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        match self {
            Self::Hanar(class) => g.secret_choices(i, id, class, true, Choice::Gain(0, false)),
            Self::Orion(s) => {
                if g.living(i, id) && !g.e[id].silent {
                    g.random_secret(i, "mage", s)?;
                    if g.living(i, id) {
                        g.buff(id, 2, 2);
                    }
                }
            }
            Self::Putricide => g.random_secret(i, "hunter", None)?,
            Self::Halkias => {
                let p = &g.p[i];
                if !p.secrets.is_empty() {
                    let x = p.secrets[g.rng.below(p.secrets.len())].0;
                    g.e[x].extra_mut().halkias += 1;
                }
            }
            Self::Heal if !g.p[i].secrets.is_empty() => {
                g.perform(i, id, Effect::HealHero(4), usize::MAX)?
            }
            Self::Bartender if !g.p[i].secrets.is_empty() => {
                g.perform(i, id, Effect::EnemyDamage(2, true), usize::MAX)?
            }
            Self::Heal | Self::Bartender => {}
            Self::Deathlord => g.pull_from_deck(1 - i, |_| true, 0)?,
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let aura = |aura| Card { aura, ..passive };
    Some(match name {
        "BAR_890" => passive.on(OwnSecretRevealed, BuffSelf(2, 2)),
        "REV_515" => passive.on(OwnSecretRevealed, reward(Reward::Orion(Option::None))),
        "REV_829" => passive.on(Death, reward(Reward::Halkias)),
        "BT_188" => passive.on(OwnSecretPlayed, reward(Reward::Hanar(""))),
        "ICC_204" => passive.on(OwnSecretPlayed, reward(Reward::Putricide)),
        "BT_022" => passive.on(OwnSecretPlayed, ClassDiscover("sands")),
        "ULD_240" => passive.on(OwnSecretPlayed, EnemyDamage(2, false)),
        "GVG_089" => passive.on(End, reward(Reward::Heal)),
        "REV_513" => passive.on(End, reward(Reward::Bartender)),
        "ETC_028" => Card::script(|g, Play { i, id, .. }| {
            if !g.minions(i).iter().any(|&x| x != id) {
                g.secret_choices(i, id, g.class_name(i), false, Choice::DiscoverCast);
            }
            Ok(())
        }),
        "GIL_116" => Card::script(|g, Play { i, id, .. }| {
            g.secret_choices(i, id, g.class_name(i), false, Choice::SetSecret);
            Ok(())
        }),
        "REV_945" => Card::script(|g, Play { i, id, .. }| {
            g.secret_choices(i, id, g.class_name(i), true, Choice::Gain(0, false));
            Ok(())
        }),
        "TRL_530" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].secrets.is_empty() {
                super::supply::Reward::SecretFromDeck(true).resolve(g, i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "YOP_016" => Card::script(|g, Play { i, id, .. }| {
            let cards: Vec<_> = g.p[i]
                .hand
                .iter()
                .copied()
                .filter(|&x| matches!(g.e[x].f.card.play,Secret(s) if g.can_set(i,s)))
                .collect();
            if !cards.is_empty() {
                let x = cards[g.rng.below(cards.len())];
                g.p[i].hand.retain(|&y| y != x);
                g.retire_hand_entry(i, x);
                g.automatic_spell(i, x)?;
                g.reactions.push_back(Reaction::Effect(i, id, Draw(1)));
            }
            Ok(())
        }),
        "BT_711" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 && !g.p[i].secrets.is_empty() {
                let side = g.side(t);
                g.return_minion(side, t, g.e[t].original_controller.unwrap_or(side), -2)?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "REV_900" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].secrets.is_empty() && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "ULD_154" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].secrets.is_empty() {
                g.perform(i, id, SummonMany("ULD_154t", 2), usize::MAX)?;
            }
            Ok(())
        }),
        "CFM_760" | "WON_308" | "MAW_101" | "ULD_154t" => passive,
        "DMF_102" => aura(Aura::FirstSecretOne),
        "KAR_006" => aura(Aura::FreeSecrets),
        "MAW_032" => aura(Aura::BlockSecrets),
        "CFM_066" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextSecret(1, true));
            Ok(())
        }),
        "EX1_612" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextSecret(0, true));
            Ok(())
        }),
        "REV_841" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextSecret(0, false));
            Ok(())
        }),
        "FP1_009" => passive.on(Death, reward(Reward::Deathlord)),
        "RLK_731" => Card {
            corpse_price: 2,
            ..Card::play(BuffHand(2, 0))
        },
        "RLK_826" => Card::script(|g, Play { i, .. }| {
            for &x in &g.p[i].hand {
                if g.e[x].f.school == "arcane" {
                    g.e[x].spell_bonus += 1;
                }
            }
            Ok(())
        }),
        "LOE_047" => Card::script(|g, Play { i, id, .. }| {
            let options = g.class_picks(i, "amalgam", |f| {
                f.tribes.split(',').any(|t| matches!(t, "all" | "beast"))
            })?;
            g.names(Choice::Gain(0, false), id, options);
            Ok(())
        }),
        "AV_256" => Card::script(|g, _| {
            for p in &g.p {
                for &x in &p.hand {
                    let e = &mut g.e[x];
                    if e.f.kind == "minion" {
                        std::mem::swap(&mut e.atk, &mut e.hp);
                        e.max = e.hp;
                    }
                }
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
    fn install(g: &mut Duel, side: Seat, name: Name) -> Id {
        let x = g.alloc(name).unwrap();
        let Effect::Secret(s) = g.e[x].f.card.play else {
            panic!()
        };
        g.set_secret(side, x, s);
        x
    }
    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }
    #[test]
    fn mysteries_history_entry_play_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [31, 1]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(g.p[0].secrets.is_empty() && g.wait.is_none() && g.p[0].board == [x]);
            g.return_minion(0, x, 0, 0).unwrap();
            play(&mut g, 1, 0);
            n += 1;
        }
        assert_eq!(n, 4);
    }
    #[test]
    fn mysteries_play_only_and_hanar_excludes_played_class() {
        let mut g = fixture(&["CORE_EX1_289", "CFM_760", "MAW_101"]);
        g.p[0].role = 5;
        for c in ["BT_188", "ICC_204", "ULD_240"] {
            g.spawn(0, c, usize::MAX).unwrap();
        }
        g.spawn(1, "ICC_204", 0).unwrap();
        let victim = g.spawn(1, "CS2_182", 1).unwrap();
        play(&mut g, 1, 0);
        let options = &g.wait.as_ref().unwrap().options;
        assert_eq!(options.len(), 3);
        assert!(options.iter().all(
            |(c, _)| matches!(book().faces[c].card.play,Effect::Secret(s) if s.class()=="hunter")
        ));
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.p[0].secrets.len(), 2);
        assert_eq!(g.p[0].secrets[1].1.class(), "hunter");
        assert!(g.p[1].secrets.is_empty());
        assert_eq!(g.e[victim].hp, 3);
        assert_eq!(g.p[0].spells_finished, 1);
        let a = g.p[0].hand[0];
        let b = g.p[0].hand[1];
        assert_eq!((g.cost(0, a), g.cost(0, b)), (4, 0));
        g.remove_secret(0, g.p[0].secrets[0].0);
        assert_eq!((g.cost(0, a), g.cost(0, b)), (4, 3));
    }
    #[test]
    fn mysteries_halkias_and_orion_require_actual_reveal() {
        for reveal in [true, false] {
            let mut g = fixture(&["DS1_185"]);
            let secret = install(&mut g, 1, "CORE_EX1_287");
            let orion = g.spawn(1, "REV_515", 0).unwrap();
            let gossip = g.spawn(1, "BAR_890", 1).unwrap();
            let x = g.spawn(1, "REV_829", 2).unwrap();
            kill(&mut g, x);
            assert_eq!(g.e[secret].extra().halkias, 1);
            if !reveal {
                g.remove_secret(1, secret);
            }
            play(&mut g, 1, 2);
            assert_eq!(g.e[g.p[1].hero].hp, if reveal { 30 } else { 28 });
            assert_eq!(g.e[orion].atk, if reveal { 5 } else { 3 });
            assert_eq!(g.e[gossip].atk, if reveal { 6 } else { 4 });
            assert_eq!(g.p[1].secrets.len(), usize::from(reveal));
            assert_eq!(g.p[1].board.len(), if reveal { 3 } else { 2 });
            if reveal {
                let s = g.p[1].secrets[0].1;
                assert_eq!(s.class(), "mage");
                assert_ne!(s, Secret::Counter);
                assert_eq!(g.e[g.p[1].board[2]].name(), "REV_829");
                assert_eq!(g.p[1].spells_finished, 1);
            }
        }
    }

    #[test]
    fn mysteries_witness_blocks_direct_counter_and_attack_windows() {
        let mut g = fixture(&["DS1_185", "DS1_185"]);
        let x = g.spawn(0, "MAW_032", 0).unwrap();
        install(&mut g, 1, "CORE_EX1_287");
        install(&mut g, 1, "CORE_EX1_289");
        let attacker = g.spawn(0, "CS2_182", 1).unwrap();
        g.e[attacker].flags |= CHARGE;
        g.apply([4, 11, 2, 0]).unwrap();
        assert_eq!(g.p[1].armor, 0);
        play(&mut g, 1, 2);
        assert_eq!(g.p[1].secrets.len(), 2);
        assert_eq!(g.e[g.p[1].hero].hp, 24);
        g.silence_minion(x);
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 24);
        assert_eq!(g.p[1].secrets.len(), 1);
        assert_eq!(g.p[1].extra().triggered_secrets, ["CORE_EX1_287"]);
    }

    #[test]
    fn mysteries_secrets_are_cast_placed_or_played_separately() {
        for (c, role, casts) in [("GIL_116", 8, 0), ("ETC_028", 5, 1)] {
            let mut g = fixture(&[c]);
            g.p[0].role = role;
            play(&mut g, 1, 0);
            let first = g.wait.as_ref().unwrap().options[0].0;
            g.apply([5, 0, 0, 1]).unwrap();
            let (x, s) = g.p[0].secrets[0];
            assert_eq!(g.e[x].name(), first);
            assert_eq!(s.class(), g.class_name(0));
            assert_eq!(g.p[0].spells_finished, casts);
            assert_eq!(g.p[0].extra().secrets_played, 0);
        }
        let mut g = fixture(&["YOP_016", "CORE_EX1_289", "TRL_530"]);
        let x = g.p[0].hand[1];
        let y = g.alloc("CORE_EX1_287").unwrap();
        g.p[0].deck = vec![g.alloc("CS2_231").unwrap(), y];
        g.spawn(0, "ICC_204", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].secrets, [(x, Secret::Barrier), (y, Secret::Counter)]);
        assert_eq!(g.p[0].spells_finished, 2);
        assert_eq!(g.p[0].extra().secrets_played, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "CS2_231");
    }

    #[test]
    fn mysteries_secret_prices_expire_consume_and_follow_live_sources() {
        for (c, cost, later) in [("CFM_066", 1, 3), ("EX1_612", 0, 3), ("REV_841", 0, 0)] {
            let mut g = fixture(&[c, "DS1_185", "CORE_EX1_289", "CORE_EX1_287"]);
            play(&mut g, 1, 0);
            play(&mut g, 1, 2);
            let a = g.p[0].hand[0];
            let b = g.p[0].hand[1];
            assert_eq!(g.cost(0, a), cost);
            let mut next = g.clone();
            next.apply([1, 0, 0, 0]).unwrap();
            next.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(next.cost(0, a), later);
            play(&mut g, 1, 0);
            assert_eq!(g.cost(0, b), 3);
        }
        let mut g = fixture(&["CORE_EX1_289", "CORE_EX1_287"]);
        g.spawn(0, "DMF_102", 0).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[0]), 1);
        play(&mut g, 1, 0);
        let x = g.p[0].hand[0];
        assert_eq!(g.cost(0, x), 3);
        let provider = g.spawn(0, "KAR_006", 1).unwrap();
        assert_eq!(g.cost(0, x), 0);
        g.silence_minion(provider);
        assert_eq!(g.cost(0, x), 3);
    }

    #[test]
    fn mysteries_conditional_bounce_summons_and_end_turn() {
        let mut g = fixture(&["BT_711", "ULD_154", "REV_900"]);
        let t = g.spawn(1, "CS2_182", 0).unwrap();
        assert!(g.legal(0).contains(&[2, 1, 0, 0]));
        install(&mut g, 0, "CORE_EX1_289");
        play(&mut g, 1, 20);
        assert!(g.p[1].hand.contains(&t));
        assert_eq!(g.cost(1, t), 6);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 6);
        assert_eq!(g.e[g.p[0].board[2]].name(), "ULD_154t");
        let mut g = fixture(&[]);
        g.spawn(0, "GVG_089", 0).unwrap();
        g.spawn(0, "REV_513", 1).unwrap();
        let h = g.p[0].hero;
        g.e[h].hp = 21;
        install(&mut g, 0, "CORE_EX1_289");
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!((g.e[h].hp, g.e[g.p[1].hero].hp), (25, 28));
    }
    #[test]
    fn mysteries_training_deathlord_stats_corpses_arcane_and_beasts() {
        let mut g = fixture(&["AV_256", "RLK_731", "RLK_826", "DS1_185", "LOE_047"]);
        let y = g.alloc("CS2_182").unwrap();
        g.p[1].deck = vec![y];
        let x = g.spawn(0, "FP1_009", 0).unwrap();
        kill(&mut g, x);
        assert_eq!(g.p[1].board, [y]);
        let z = g.gain(1, "CS2_182").unwrap();
        play(&mut g, 1, 0);
        assert_eq!((g.e[z].atk, g.e[z].hp), (5, 4));
        g.p[0].corpses = 2;
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].corpses, 0);
        let a = g.p[0].hand[0];
        assert_eq!((g.e[a].atk, g.e[a].hp), (5, 2));
        play(&mut g, 1, 0);
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[1].hero].hp, 27);
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 1]).unwrap();
        assert!(g.e[g.p[0].hand[0]].tribe("beast"));
    }
}
