use super::*;
#[test]
fn classic_beasts_check_presence_and_live_attack() {
    let mut g = fixture(&["AT_010", "AT_010"]);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].board.len(), 1);
    g.spawn(0, "TSC_639t", 1).unwrap();
    play(&mut g, 1, 0);
    assert!(g.e[g.p[0].board[3]].tribe("beast"));
    for c in ["WW_814", "SCH_244"] {
        let mut g = fixture(&[c]);
        let id = g.p[0].hand[0];
        play(&mut g, 1, 0);
        if c == "WW_814" {
            let y = g.p[0].board[1];
            assert_eq!(g.e[y].f.cost, 2);
            g.buff(id, 1, 0);
        }
        g.e[id].hp = 0;
        g.deaths().unwrap();
        let y = g.p[0].board[0];
        assert_eq!(g.e[y].f.cost, 3);
        assert!(g.e[y].tribe("beast"));
    }
}
#[test]
fn classic_myra_inherits_printed_donors_in_the_actual_pool() {
    let mut g = fixture(&["BOT_243"]);
    let x = g.p[0].hand[0];
    let h = g.p[1].hero;
    g.spawn(0, "AT_101", 0).unwrap();
    let donors = &book().pools["composed_rattles"];
    assert_eq!(donors.len(), 140);
    let t = g.p[0].board[0];
    let mut missing = vec![];
    for &c in donors {
        if g.inherit_printed(0, t, book().face(c).unwrap(), false)
            .is_err()
        {
            missing.push(c);
        }
        g.e[t].extra_mut().granted_rattles.clear();
    }
    assert!(missing.is_empty(), "{missing:?}");
    play(&mut g, 1, 0);
    let c = g.wait.as_ref().unwrap().options[0].0;
    g.apply([5, 0, 0, 1]).unwrap();
    assert_eq!(g.e[g.p[0].hand[0]].name(), c);
    assert_eq!(g.e[h].hp, 30);
    assert!(g.living(0, x));
}
