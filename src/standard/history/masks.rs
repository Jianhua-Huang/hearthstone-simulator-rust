use super::*;

// Frozen historical printings. Galakrond is excluded since patch 31.2.
// Neutral and class-preserving crossover heroes retain the player's role.
const HEROES: &[Name] = &[
    "AV_113", "AV_200", "AV_202", "AV_203", "AV_204", "AV_205", "AV_206", "AV_207", "AV_258",
    "AV_316", "BOT_238", "EX1_323", "GIL_504", "ICC_481", "ICC_827", "ICC_828", "ICC_829",
    "ICC_830", "ICC_831", "ICC_832", "ICC_833", "ICC_834", "SC_004", "SC_400", "SC_754", "TOY_829",
    "TRL_065", "WON_092h", "WW_0700", "YOD_009",
];
fn eligible(role: usize) -> Vec<Name> {
    HEROES
        .iter()
        .copied()
        .filter(|c| {
            book()
                .card_roles
                .get(c)
                .is_none_or(|mask| mask & (1 << role) == 0)
        })
        .collect()
}
fn terran(c: Name) -> bool {
    matches!(
        c,
        "SC_401"
            | "SC_403t"
            | "SC_405"
            | "SC_406"
            | "SC_408"
            | "SC_409"
            | "SC_412"
            | "SC_412t"
            | "SC_413"
            | "SC_413t"
            | "SC_414"
            | "SC_414t"
            | "SC_999t"
    )
}
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    Some(match c {
        "VAC_336" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.pick_from(eligible(g.role(i)), 3);
            g.names(Choice::Gain(0, false), id, cards);
            Ok(())
        }),
        "KAR_035" => Card::default().on(Window::SpellStart, HealHero(3)),
        "TRL_312" | "SCH_707t" | "SC_403t" => Card::default(),
        "SCH_707" => Card::default().on(Window::Death, Gain("SCH_707t")),
        "SC_004" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, SummonMany("SC_003", 2), usize::MAX)?;
            g.perform(i, id, EnemyDamage(3, true), 0)
        }),
        "SC_004hp" => Card::script(|g, Play { i, id, .. }| {
            let n = g.minions(i).iter().filter(|&&x| g.e[x].zerg()).count() as i32;
            g.split_hits(i, id, 3 + n)
        }),
        "SC_754" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..2 {
                g.add_price(i, Price::ProtossMinions);
            }
            g.perform(i, id, SummonMany("SC_751t", 2), usize::MAX)
        }),
        "SC_754p" => Card::script(|g, Play { i, t, .. }| {
            for x in [g.p[i].hero, t] {
                if x != 0 {
                    g.e[x].flags |= SHIELD;
                    g.e[x].turn_bonus += 1;
                }
            }
            Ok(())
        })
        .target(Target::FriendlyMinion),
        "SC_400" => Card::script(|g, Play { i, .. }| {
            for k in 0..g.p[i].extra().launched_ships.len() {
                g.reactions.push_back(Reaction::Relaunch(i, k));
            }
            Ok(())
        }),
        "SC_400p" => Card::script(|g, Play { i, .. }| {
            g.spawn_by_card(i, i, "SC_403t", usize::MAX)?;
            for x in g.minions(i) {
                if terran(g.e[x].name()) {
                    g.buff(x, 2, 0);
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
    #[test]
    fn masks_every_hero_has_battlecry_and_power() {
        for &c in HEROES {
            let mut g = fixture(&[c]);
            let role = g.role(0);
            let action = g
                .legal(0)
                .into_iter()
                .find(|a| a[0] == 2 && a[1] == 1)
                .unwrap_or_else(|| panic!("{c}"));
            g.apply(action).unwrap_or_else(|e| panic!("{c} {e}"));
            let p = &g.p[0];
            assert_eq!(g.e[p.hero].name(), c);
            assert!(g.e[p.power].f.card.playable(), "{c}");
            if c.starts_with("SC_") || c == "WW_0700" {
                assert_eq!(g.role(0), role);
            }
        }
    }
    #[test]
    fn masks_bounced_maestra_excludes_current_class_and_galakrond() {
        for role in 0..11 {
            let mut g = fixture(&[]);
            g.p[0].role = role;
            let x = g.spawn(0, "VAC_336", 0).unwrap();
            g.return_minion(0, x, 0, 0).unwrap();
            play(&mut g, 1, 0);
            let opts = &g.wait.as_ref().unwrap().options;
            assert_eq!(opts.len(), 3);
            for &(c, _) in opts {
                assert!(!c.starts_with("DRG_"));
                assert!(book()
                    .card_roles
                    .get(c)
                    .is_none_or(|m| m & (1 << role) == 0));
            }
            let c = opts[0].0;
            g.apply([5, 0, 0, 1]).unwrap();
            assert_eq!(g.e[g.p[0].hand[0]].name(), c);
        }
    }
    #[test]
    fn masks_raynor_reuses_only_original_launch_material() {
        let mut g = fixture(&["SC_400", "SC_400"]);
        g.p[0].mana = 30;
        let x = g.spawn(0, "SC_409", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        let ship = g.construction(0).unwrap();
        g.launch(0, ship).unwrap();
        g.flush().unwrap();
        let hp = g.e[g.p[1].hero].hp;
        for n in 1..=2 {
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].board.len(), 1 + n);
            assert_eq!(g.e[g.p[1].hero].hp, hp - n as i64);
            assert_eq!(g.p[0].extra().launched_ships.len(), 1);
        }
        g.apply([3, 0, 0, 0]).unwrap();
        let marine = *g.p[0].board.last().unwrap();
        assert_eq!(g.e[marine].atk, 4);
    }
    #[test]
    fn masks_faction_powers() {
        let mut g = fixture(&["SC_004"]);
        play(&mut g, 1, 0);
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, 22);
        let mut g = fixture(&["SC_754", "SC_756"]);
        let x = g.p[0].hand[1];
        let base = g.cost(0, x);
        play(&mut g, 1, 0);
        assert_eq!(g.cost(0, x), (base - 2).max(0));
        g.apply([3, 0, 10, 0]).unwrap();
        assert!(g.e[g.p[0].hero].has(SHIELD) && g.e[g.p[0].board[0]].has(SHIELD));
    }
    #[test]
    fn masks_followup_cards() {
        let mut g = fixture(&["GAME_005"]);
        let h = g.p[0].hero;
        g.e[h].hp = 20;
        g.spawn(0, "KAR_035", 0).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[h].hp, 23);
        let x = g.spawn(0, "TRL_312", 0).unwrap();
        g.damage(x, 1);
        assert_eq!(g.board_spell_damage(0), 2);
        g.silence_minion(x);
        assert_eq!(g.board_spell_damage(0), 0);
        let x = g.spawn(0, "SCH_707", 0).unwrap();
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "SCH_707t");
    }
}
