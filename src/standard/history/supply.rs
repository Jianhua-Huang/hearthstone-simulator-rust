//! Historical cards that move existing deck entries or create new cards.
use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    SecretFromDeck(bool),
    SecretKeeper,
    ThreeRecruits,
    SummonPygmies,
    RecruitBeast,
    RecruitEight,
    ElementalAndBeast,
    ReturnFriend,
    HealSelf,
    ShuffleBack,
    Survived,
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        match self {
            Self::SecretFromDeck(cast) => {
                let candidates: Vec<_> = g.p[i]
                    .deck
                    .iter()
                    .filter_map(|&x| match g.e[x].f.card.play {
                        Effect::Secret(s) if g.can_set(i, s) => Some((x, s)),
                        _ => None,
                    })
                    .collect();
                if !candidates.is_empty() {
                    let (x, s) = candidates[g.rng.below(candidates.len())];
                    g.p[i].deck.retain(|&y| y != x);
                    if cast {
                        g.automatic_spell(i, x)?;
                    } else {
                        g.set_secret(i, x, s);
                    }
                }
            }
            Self::SecretKeeper => {
                if g.living(i, id) && !g.p[i].secrets.is_empty() {
                    g.buff(id, 2, 2);
                }
            }
            Self::ThreeRecruits => {
                for _ in 0..3 {
                    g.gain(i, "CS2_101t")?;
                }
            }
            Self::SummonPygmies => {
                for (offset, c) in ["LOE_089t", "LOE_089t2", "LOE_089t3"]
                    .into_iter()
                    .enumerate()
                {
                    g.spawn_by_card(i, i, c, k.saturating_add(offset))?;
                }
            }
            Self::RecruitBeast | Self::RecruitEight | Self::ElementalAndBeast => {
                let mut recruit = |accept: fn(&Piece) -> bool, pos: usize| -> Checked {
                    if g.p[i].board.len() < 7 {
                        if let Some(x) =
                            g.select_tutor(i, None, |e| e.f.kind == "minion" && accept(e))
                        {
                            g.recruit(i, i, x, pos)?;
                        }
                    }
                    Ok(())
                };
                match self {
                    Self::RecruitEight => recruit(|e| e.local_cost() == 8, k)?,
                    Self::RecruitBeast => recruit(|e| e.tribe("beast"), k)?,
                    _ => {
                        recruit(|e| e.tribe("elemental"), k)?;
                        recruit(|e| e.tribe("beast"), k.saturating_add(1))?;
                    }
                }
            }
            Self::ReturnFriend => {
                if let Some(x) = g.random_minion(i, id) {
                    g.return_minion(i, x, i, 0)?;
                }
            }
            Self::HealSelf => {
                if g.living(i, id) {
                    g.heal(i, id, 2);
                }
            }
            Self::ShuffleBack => {
                if g.living(i, id) {
                    g.shuffle_minion_into(i, id, i);
                }
            }
            Self::Survived => {
                if g.living(i, id) {
                    g.draw(i);
                }
            }
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    let reward = |r| Historical(Ability::Supply(r));
    let death = |b| passive.on(Death, b);
    Some(match name {
        "DMF_521t" | "EX1_398t" | "KAR_094a" | "DAL_146t" | "DMF_100t" | "DRG_071t"
        | "SCH_705t" | "KAR_030" | "LOE_089t" | "LOE_089t2" | "LOE_089t3" => passive,
        "AV_260" => Card::play(Gain("AV_266")),
        "AV_266" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.freeze_target(t);
                g.draw(i);
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "ICC_069" => Card::play(Gain("CS2_027")),
        "DAL_146" => death(GivePair("DAL_146t", false)),
        "DMF_100" => Card::play(GivePair("DMF_100t", false)),
        "DMF_065" => Card::script(|g, Play { i, .. }| {
            for side in [i, 1 - i] {
                for _ in 0..2 {
                    g.gain(side, "EX1_014t")?;
                }
            }
            Ok(())
        }),
        "DMF_733" => Card::script(|g, Play { i, .. }| {
            g.gain(i, "DMF_058")?;
            g.gain(i, "DMF_057")?;
            Ok(())
        }),
        "LOOT_363" => death(reward(Reward::ThreeRecruits)),
        "TRL_328" => Card::script(|g, Play { i, .. }| {
            for x in g.p[i].hand.clone() {
                if g.e[x].f.kind == "minion" && g.e[x].tribe("dragon") {
                    g.copy_to_hand(i, x)?;
                }
            }
            Ok(())
        }),
        "KAR_030a" => Card::play(Summon("KAR_030")),
        "LOE_089" => death(reward(Reward::SummonPygmies)),
        "ULD_719" => Card::play(SummonMany("ULD_719", 2)),
        "SCH_705" => Card::play(SummonMany("SCH_705t", 2)).when(Condition::Outcast),

        "BT_019" => death(ShuffleCopies("BT_019t", 1, false)),
        "BT_028" => death(ShuffleCopies("BT_028t", 1, false)),
        "BT_109" => death(ShuffleCopies("BT_109t", 1, false)),
        "BT_210" => death(ShuffleCopies("BT_210t", 1, false)),
        "LOOT_056" => death(ShuffleCopies("LOOT_056", 1, false)),
        "DRG_071" => death(ShuffleCopies("DRG_071t", 2, true)),
        "ULD_198" => passive.on(Start, reward(Reward::ShuffleBack)),
        "BOT_288" | "CFM_660" | "GIL_815" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                let n = if g.rule_name(id) == "BOT_288" { 3 } else { 1 };
                g.perform(i, id, ShuffleCopies(g.e[t].name(), n, false), usize::MAX)?;
            }
            Ok(())
        })
        .target(Target::FriendlyIfAny),
        "FP1_026" => death(reward(Reward::ReturnFriend)),
        "LOOT_184" => death(reward(Reward::RecruitEight)),
        "WW_440" => death(reward(Reward::ElementalAndBeast)),
        "LOOT_511" => {
            Card::script(|g, Play { i, .. }| g.pull_from_deck(i, |e| e.tribe("beast"), 0))
                .on(Death, reward(Reward::RecruitBeast))
        }
        "LOOT_521" => Card::script(|g, Play { i, .. }| {
            for n in 1..=3 {
                g.pull_from_deck(i, |e| e.atk == n, 0)?;
            }
            Ok(())
        }),
        "YOD_028" => {
            Card::script(|g, Play { i, .. }| g.pull_from_deck(i, |e| e.local_cost() == 1, 0))
        }

        "DMF_521" => Card::play(Equip("DMF_521t")),
        "EX1_398" => Card::play(Equip("EX1_398t")),
        "KAR_094" => death(Gain("KAR_094a")),
        "WC_029" => Card::script(|g, Play { i, .. }| {
            if let Some(w) = g.select_tutor(i, Option::None, |e| e.f.kind == "weapon") {
                let old = g.install_weapon(i, w);
                g.retire_weapon(i, old);
            }
            Ok(())
        }),
        "WC_024" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].weapon != 0 && g.living(i, id) {
                g.buff(id, 1, 1);
            }
            Ok(())
        }),

        "FP1_004" => death(reward(Reward::SecretFromDeck(false))),
        "GIL_634" => Card::play(reward(Reward::SecretFromDeck(false)))
            .on(Death, reward(Reward::SecretFromDeck(false))),
        "DMF_079" => Card::play(reward(Reward::SecretFromDeck(true))),
        "DRG_252" => passive.on(ManualPower, reward(Reward::SecretFromDeck(true))),
        "EX1_274" => passive.on(End, reward(Reward::SecretKeeper)),
        "KAR_092" => Card::script(super::combat::strike::<3>).target(Target::SecretCharacter),
        "AV_335" | "DAL_086" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].secrets.is_empty() && g.living(i, id) {
                g.buff(id, 1, 1);
                if g.rule_name(id) == "AV_335" {
                    g.e[id].flags |= STEALTH;
                }
            }
            Ok(())
        }),
        "DMF_106" => Card::script(|g, Play { i, id, .. }| {
            if !g.p[i].secrets.is_empty() && g.living(i, id) {
                g.copy_current(i, id, usize::MAX)?;
            }
            Ok(())
        }),
        "BAR_430" => Card::script(|g, Play { i, .. }| {
            for (x, s) in g.p[1 - i].secrets.clone() {
                if g.can_set(i, s) {
                    let y = g.alloc(g.e[x].name())?;
                    g.set_secret(i, y, s);
                }
            }
            Ok(())
        }),
        "EX1_186" => Card::script(|g, Play { i, .. }| {
            let secrets = &g.p[1 - i].secrets;
            if !secrets.is_empty() {
                let x = secrets[g.rng.below(secrets.len())].0;
                g.remove_secret(1 - i, x);
            }
            Ok(())
        }),
        "GVG_074" => Card::script(|g, Play { i, .. }| {
            let choices: Vec<_> = g.p[1 - i]
                .secrets
                .iter()
                .copied()
                .filter(|&(_, s)| g.can_set(i, s))
                .collect();
            if !choices.is_empty() {
                let (x, s) = choices[g.rng.below(choices.len())];
                g.p[1 - i].secrets.retain(|&(y, _)| y != x);
                g.set_secret(i, x, s);
            }
            Ok(())
        }),
        "WW_432" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].extra().digs >= 2 {
                for _ in 0..2 {
                    g.perform(i, id, CastMageSecret, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "WW_417" => Card::script(|g, Play { i, id, .. }| {
            g.excavate(i)?;
            if g.e[id].hand_entry_turn == g.turn {
                g.excavate(i)?;
            }
            Ok(())
        })
        .on(Death, Excavate),
        "JAM_005" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                for _ in 0..2 {
                    g.reactions
                        .push_back(Reaction::TriggerRattle(i, t, g.e[t].order));
                }
            }
            Ok(())
        })
        .target(Target::FriendlyRattleIfAny),

        "DMF_115" => Card::script(|g, Play { i, id, .. }| {
            for side in [i, 1 - i] {
                g.perform(side, id, LoseCrystal, usize::MAX)?;
            }
            Ok(())
        }),
        "CFM_061" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                g.heal(i, t, 6);
            }
            g.overload(i, 1);
            Ok(())
        })
        .target(Target::Character),
        "BRM_012" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                let n = 1 + g.rng.below(4) as i32;
                g.buff(id, n, 0);
            }
            g.overload(i, 1);
            Ok(())
        }),
        "ULD_158" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, EnemyDamage(1, false), usize::MAX)?;
            g.overload(i, 1);
            Ok(())
        }),
        "TRL_508" => passive.on(Start, reward(Reward::HealSelf)),
        "CFM_025" => passive.on(AttackedMinion, reward(Reward::Survived)),
        "BT_710" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| x != id && g.board_flags(i, x) & STEALTH != 0)
            {
                g.perform(i, id, Draw(2), usize::MAX)?;
            }
            Ok(())
        }),
        "CFM_809" => Card::script(|g, Play { i, id, .. }| {
            if g.p[1 - i].hand.is_empty() && g.living(i, id) {
                g.e[id].flags |= CHARGE;
            }
            Ok(())
        }),
        "LOE_073" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id)
                && g.minions(i)
                    .iter()
                    .any(|&x| x != id && g.e[x].tribe("beast"))
            {
                g.e[id].flags |= TAUNT;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::{
        history_tests::verify_history_plays,
        reaction_tests::{fixture, play},
    };

    #[test]
    fn generated_minions_spells_and_weapons() {
        verify_history_plays(definition, [57, 12]);
    }

    #[test]
    fn a_secret_moved_from_deck_is_not_a_cast() {
        for (source, cast) in [("GIL_634", false), ("DMF_079", true)] {
            let mut g = fixture(&[source]);
            let watcher = g.spawn(0, "NEW1_012", 0).unwrap();
            let secret = g.alloc("EX1_289").unwrap();
            g.p[0].deck = vec![secret];
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].secrets[0].0, secret, "{source}");
            assert!(g.p[0].deck.is_empty());
            assert_eq!(g.e[watcher].atk, 1 + i64::from(cast), "{source}");
            if !cast {
                let dupe = g.alloc("CORE_EX1_289").unwrap();
                g.p[0].deck.push(dupe);
                let x = g.p[0].board[1];
                g.e[x].hp = 0;
                g.deaths().unwrap();
                g.flush().unwrap();
                assert_eq!(g.p[0].deck, [dupe]);
                assert_eq!(g.p[0].secrets.len(), 1);
            }
        }
    }

    #[test]
    fn weapon_and_recruitment_keep_the_selected_piece() {
        let mut g = fixture(&["EX1_398", "WC_029"]);
        let w = g.alloc("DMF_521t").unwrap();
        let top = g.alloc("CS2_182").unwrap();
        g.p[0].deck = vec![top, w];
        play(&mut g, 1, 0);
        let first = g.p[0].weapon;
        assert_eq!(g.e[first].name(), "EX1_398t");
        g.end().unwrap();
        g.end().unwrap();
        g.p[0].mana = 10;
        play(&mut g, 1, 0);
        assert!(g.p[0].grave.contains(&first));
        assert_eq!(g.p[0].weapon, w);
        assert_eq!((g.e[w].atk, g.e[w].dur), (3, 2));
        let mut g = fixture(&["LOOT_521"]);
        let ids = ["EX1_012", "CS2_141", "AV_260"].map(|c| g.alloc(c).unwrap());
        g.p[0].deck = ids.into_iter().rev().collect();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board[1..], ids);
        assert!(g.p[0].hand.is_empty() && g.p[0].deck.is_empty());
    }

    #[test]
    fn shuffled_cards_keep_their_printing_and_owner() {
        for (source, expected, side, n) in [
            ("BT_019", "BT_019t", 0, 1),
            ("BT_028", "BT_028t", 0, 1),
            ("BT_109", "BT_109t", 0, 1),
            ("BT_210", "BT_210t", 0, 1),
            ("DRG_071", "DRG_071t", 1, 2),
            ("LOOT_056", "LOOT_056", 0, 1),
        ] {
            let mut g = fixture(&[]);
            for p in &mut g.p {
                p.deck.clear();
            }
            let x = g.spawn(0, source, 0).unwrap();
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert!(g.p[1 - side].deck.is_empty());
            assert_eq!(g.p[side].deck.len(), n, "{source}");
            for &z in &g.p[side].deck {
                assert!(
                    z != x && g.e[z].name() == expected && g.e[z].f.card.playable(),
                    "{source}"
                );
            }
        }
    }

    #[test]
    fn excavate_quickdraw_and_manual_deathrattle() {
        for quick in [false, true] {
            let mut g = fixture(&["WW_417"]);
            let x = g.p[0].hand[0];
            if !quick {
                g.e[x].hand_entry_turn = g.turn - 1;
            }
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].extra().digs, if quick { 2 } else { 1 });
            g.e[x].hp = 0;
            g.deaths().unwrap();
            g.flush().unwrap();
            assert_eq!(g.p[0].extra().digs, if quick { 3 } else { 2 });
        }
        let mut g = fixture(&["JAM_005"]);
        let x = g.spawn(0, "LOOT_534", 0).unwrap();
        play(&mut g, 1, 10);
        assert!(g.living(0, x));
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&y| g.e[y].name() == "GAME_005"));
    }

    #[test]
    fn frost_spell_created_by_battlecry_can_be_cast() {
        let mut g = fixture(&["AV_260"]);
        let x = g.spawn(1, "CS2_182", 0).unwrap();
        let top = g.alloc("CS2_231").unwrap();
        g.p[0].deck = vec![top];
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "AV_266");
        play(&mut g, 1, 20);
        assert!(g.e[x].freeze);
        assert_eq!(g.p[0].hand, [top]);
    }
}
