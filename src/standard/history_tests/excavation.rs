use super::*;

#[test]
fn excavation_by_current_class_and_previous_cycle() {
    for role in 0..11 {
        let mut g = fixture(&[]);
        g.p[0].role = role;
        let key = format!("excavate_{}", g.class_name(0));
        let class = book().pools.get(key.as_str());
        let max = if class.is_some() { 4 } else { 3 };
        for n in 0..9 {
            g.excavate(0).unwrap();
            let tier = n % max + 1;
            let pool = if tier == 4 {
                class.unwrap()
            } else {
                &book().pools[format!("excavate_tier{tier}").as_str()]
            };
            assert!(pool.contains(&g.e[g.p[0].hand[n]].name()));
        }
        assert_eq!(g.p[0].extra().digs, 9);
    }
    let mut g = fixture(&[]);
    for _ in 0..3 {
        g.excavate(0).unwrap();
    }
    g.p[0].role = 1;
    g.excavate(0).unwrap();
    assert_eq!(g.p[0].extra().dig_depth, 1);
    for _ in 0..2 {
        g.excavate(0).unwrap();
    }
    g.p[0].role = 0;
    g.excavate(0).unwrap();
    assert_eq!(g.p[0].extra().dig_depth, 1);
}

#[test]
fn excavation_weapon_delivery_and_death() {
    let mut g = fixture(&["WW_002", "WW_442"]);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].extra().digs, 1);
    let x = g.p[0].board[1];
    g.damage(x, 5);
    g.deaths().unwrap();
    assert_eq!(g.p[0].extra().digs, 2);
    assert_eq!(g.p[0].hand.len(), 2);
    for _ in 0..8 {
        g.gain(0, "GAME_005").unwrap();
    }
    g.excavate(0).unwrap();
    assert_eq!(g.p[0].hand.len(), 10);
    assert_eq!(g.p[0].extra().digs, 3);
}

#[test]
fn excavation_stored_cost_and_health_transfer() {
    let mut g = fixture(&["WW_001t25"]);
    let enemy = g.p[1].hero;
    let own = g.p[0].hero;
    g.p[1].armor = 13;
    g.damage(own, 3);
    play(&mut g, 1, 0);
    assert_eq!((g.e[enemy].hp, g.e[enemy].max, g.p[1].armor), (20, 20, 13));
    assert_eq!((g.e[own].hp, g.e[own].max), (37, 40));
    let mut g = fixture(&["WW_001t23"]);
    g.p[0].extra_mut().digs = 6;
    play(&mut g, 1, 0);
    assert_eq!(g.p[0].hand.len(), 4);
    for &x in &g.p[0].hand {
        assert_eq!(g.cost(0, x), (g.e[x].f.cost - 6).max(1));
    }
}
