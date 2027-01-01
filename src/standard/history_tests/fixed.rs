use super::*;

#[test]
fn fixed_lackey_base_and_power_bonus() {
    let mut g = fixture(&["ULD_168", "DAL_614"]);
    let x = g.spawn(0, "DAL_741", 0).unwrap();
    play(&mut g, 1, 0);
    assert_eq!((g.e[x].atk, g.e[x].hp), (4, 4));
    g.silence_minion(x);
    g.refresh_team(0);
    assert_eq!((g.e[x].atk, g.e[x].hp), (4, 4));
    let y = g.gain(0, "DAL_613").unwrap();
    assert_eq!(g.e[y].atk, 4);
    play(&mut g, 1, 2);
    assert_eq!(g.e[g.p[0].board[2]].atk, 4);
    for (power, armor) in [("HERO_01bp", 4), ("HERO_06bp", 3), ("HERO_01bp2", 6)] {
        let mut g = fixture(&["ETC_382"]);
        g.install(0, power).unwrap();
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        g.damage(x, 2);
        g.deaths().unwrap();
        g.apply([3, 0, 0, 0]).unwrap();
        assert_eq!(g.p[0].armor, armor);
    }
}

#[test]
fn fixed_sludge_loses_spell_bonus_outside_play() {
    for mode in 0..4 {
        let mut g = fixture(&["WW_044t"]);
        g.spawn(0, "CORE_EX1_012", 0).unwrap();
        let x = g.p[0].hand[0];
        match mode {
            0 => play(&mut g, 1, 0),
            1 => g.discard_hand_card(0, x),
            2 => {
                g.p[0].hand.clear();
                g.p[0].deck = vec![x];
                g.mill(0, 1, true);
            }
            _ => g.destroy_stored(true, |e| e.name() == "WW_044t"),
        }
        g.deaths().unwrap();
        assert_eq!(g.e[g.p[1].hero].hp, if mode == 0 { 25 } else { 26 });
    }
}
