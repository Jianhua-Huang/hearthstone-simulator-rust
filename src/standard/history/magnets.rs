//! Magnetic components share the host's identity while attached.
use super::*;

impl Duel {
    pub(in crate::standard) fn capture_magnets(&mut self, i: Seat, id: Id, window: Window) {
        for &c in &self.e[id].extra().magnets {
            if let Some((when, body)) = book().faces[c].card.trigger {
                if when == window {
                    self.reactions.push_back(Reaction::Effect(i, id, body));
                }
            }
        }
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "TTN_716" => Card::script(|g, Play { i, .. }| {
            for c in g.pick("magnetic_mechs", 2, true)? {
                let x = g.gain(i, c)?;
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "BOT_021" => passive, // Magnetic and Taunt
        "BOT_107" => passive.on(End, OtherCharactersDamage(1)),
        "BOT_312" => passive.on(Death, SummonMany("BOT_312t", 3)),
        "TTN_077" | "GVG_002" | "AV_133" => passive, // damage_to
        "TTN_471" | "JAM_004" => passive, // cleave on the printed card or attached component
        "TTN_700" => passive.on(Death, FromPool("cycle8")),
        "TTN_730" => passive
            .on(End, CopySelf)
            .hand(HandAction::Forge("TTN_730t")),
        "TTN_730t" => passive.on(End, CopySelf),
        "TTN_732" => passive, // attach_magnet
        "TTN_734" => passive.on(Death, Pass(Passing::Mech, 1)),
        "TTN_921" => passive.on(Declared, Gain("GAME_005")),
        "TTN_923" => passive,            // hide_until_start
        "AT_088" | "GVG_065" => passive, // attack_redirect
        "GVG_066" => Card::script(|g, Play { i, .. }| {
            g.overload(i, 1);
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
    fn magnets_historical_pool_and_discounted_delivery() {
        crate::standard::history_tests::verify_history_plays(definition, [18, 1]);
        let pool = &book().pools["magnetic_mechs"];
        assert_eq!(pool.len(), 20);
        for &c in pool {
            let mut g = fixture(&[c]);
            let host = g.spawn(0, "BOT_603", 0).unwrap();
            assert!(g.e[g.p[0].hand[0]].tribe("mech"));
            g.apply([2, 1, 0, 0]).unwrap();
            assert_eq!(g.p[0].board, [host], "{c}");
            assert_eq!(g.e[host].extra().magnets, [c]);
        }
        let mut g = fixture(&["TTN_716"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 2);
        for &x in &g.p[0].hand {
            assert!(pool.contains(&g.e[x].name()));
            assert_eq!(g.cost(0, x), (g.e[x].f.cost - 2).max(0));
        }
        let mut g = fixture(&["GVG_066"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].owed, 1);
    }
    #[test]
    fn magnets_furnace_freeze_and_coin_apply_to_one_host() {
        let mut g = fixture(&["TTN_471", "TTN_077", "TTN_921"]);
        let host = g.spawn(0, "BOT_603", 0).unwrap();
        let targets = [0, 1, 2].map(|k| {
            let x = g.spawn(1, "CS2_182", k).unwrap();
            g.set_stats(x, 0, 30);
            x
        });
        for _ in 0..3 {
            g.apply([2, 1, 0, 0]).unwrap();
        }
        let damage = g.attack(0, host);
        g.e[targets[0]].flags |= SHIELD;
        g.fight(0, host, targets[1]).unwrap();
        assert!(!g.e[targets[0]].freeze);
        for t in &targets[1..] {
            assert!(g.e[*t].freeze);
            assert_eq!(g.e[*t].hp, 30 - damage);
        }
        assert_eq!(g.p[0].hand.len(), 1);
        assert_eq!(g.e[g.p[0].hand[0]].name(), "GAME_005");
        g.silence_minion(host);
        assert!(g.e[host].extra().magnets.is_empty());
    }
    #[test]
    fn magnets_end_copy_and_damage_remain_attached_until_silenced() {
        let mut g = fixture(&["TTN_730"]);
        let host = g.spawn(0, "BOT_603", 0).unwrap();
        g.apply([6, 1, 0, 2]).unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!(g.e[host].extra().magnets, ["TTN_730t"]);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].board.len(), 2);
        let copy = g.p[0].board[1];
        assert_ne!(host, copy);
        assert_eq!(g.e[copy].extra().magnets, ["TTN_730t"]);
        for silent in [true, false] {
            let mut g = fixture(&["BOT_107"]);
            let host = g.spawn(0, "BOT_603", 0).unwrap();
            g.apply([2, 1, 0, 0]).unwrap();
            if silent {
                g.silence_minion(host);
            }
            let hp = g.e[host].hp;
            g.apply([1, 0, 0, 0]).unwrap();
            assert_eq!(g.e[host].hp, hp);
            for p in &g.p {
                assert_eq!(g.e[p.hero].hp, if silent { 30 } else { 29 });
            }
        }
    }
    #[test]
    fn magnets_frog_passes_only_to_mechs_and_survives_copy() {
        let mut g = fixture(&["TTN_734"]);
        let host = g.spawn(0, "BOT_603", 0).unwrap();
        let other = g.spawn(0, "CS2_182", 1).unwrap();
        let mech = g.spawn(0, "ETC_106", 2).unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        g.e[host].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[other].atk, 4);
        assert_eq!((g.e[mech].atk, g.e[mech].hp), (4, 3));
        assert_eq!(
            g.e[mech].extra().granted_rattles,
            [Effect::Pass(Passing::Mech, 1)]
        );
        let copy = g.copy_current(0, mech, usize::MAX).unwrap();
        g.e[mech].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(
            g.e[copy].extra().granted_rattles,
            [Effect::Pass(Passing::Mech, 2)]
        );
    }
    #[test]
    fn magnets_inventor_counts_attached_plays_and_stealth_expires() {
        let mut g = fixture(&["TTN_923", "TTN_923"]);
        let host = g.spawn(0, "TTN_732", 0).unwrap();
        g.apply([2, 1, 0, 0]).unwrap();
        assert_eq!((g.e[host].atk, g.e[host].hp), (6, 8));
        play(&mut g, 1, 0);
        let other = g.p[0].board[1];
        assert_eq!(g.e[other].atk, 3);
        for x in [host, other] {
            assert!(g.e[x].has(STEALTH));
        }
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        for x in [host, other] {
            assert!(!g.e[x].has(STEALTH));
        }
    }
}
