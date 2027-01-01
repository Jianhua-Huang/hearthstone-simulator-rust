use super::*;

#[test]
fn damage_and_discard_reactions() {
    for knight in ["AT_021", "WON_099"] {
        let mut g = fixture(&["AT_101"]);
        let left = g.spawn(0, knight, 0).unwrap();
        let imp = g.spawn(0, "KAR_089", 1).unwrap();
        let howler = g.spawn(0, "ICC_218", 2).unwrap();
        let original = g.p[0].hand[0];
        g.damage(howler, 1);
        g.deaths().unwrap();
        assert!(g.p[0].grave.contains(&original));
        assert_eq!(g.p[0].hand.len(), 1);
        assert_eq!((g.e[left].atk, g.e[left].hp), (5, 3));
        g.silence_minion(imp);
        g.damage(howler, 1);
        g.deaths().unwrap();
        assert!(g.p[0].hand.is_empty());
    }
    let mut g = fixture(&[]);
    let a = g.spawn(0, "AT_026", 0).unwrap();
    let b = g.spawn(0, "RLK_212", 1).unwrap();
    g.damage(a, 4);
    g.damage(b, 3);
    g.deaths().unwrap();
    assert_eq!((g.e[g.p[0].hero].hp, g.e[g.p[1].hero].hp), (26, 27));
    g.damage(b, 6);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[1].hero].hp, 27);
}

#[test]
fn pulls_preserve_entities_and_skip_battlecries() {
    let mut g = fixture(&["MIS_703", "CFM_343", "DAL_561"]);
    let giant = g.p[0].hand.pop().unwrap();
    let x = g.p[0].hand[0];
    let caller = g.spawn(0, "FP1_022", 0).unwrap();
    g.damage(caller, 4);
    g.deaths().unwrap();
    assert_eq!(g.p[0].board, [x]);
    assert_eq!(g.e[g.p[0].hero].hp, 30);
    assert_eq!(g.e[g.p[0].hand[0]].name(), "CFM_343");
    g.give(0, giant);
    g.damage(x, 6);
    g.deaths().unwrap();
    assert_eq!(g.cost(0, giant), 9);
    let mut g = fixture(&[]);
    g.p[0].deck.clear();
    let demon = g.alloc("MIS_703").unwrap();
    g.p[0].deck.push(demon);
    g.spawn(0, "BT_486", 0).unwrap();
    g.end().unwrap();
    assert!(g.p[0].board.contains(&demon));
    assert_eq!(g.e[g.p[0].hero].hp, 30);
    let mut g = fixture(&["MIS_703"]);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hero].hp, 15);
}

#[test]
fn draws_and_turn_costs() {
    let mut g = fixture(&["SW_043", "SW_037", "YOD_032"]);
    let (brute, bat) = (g.p[0].hand[1], g.p[0].hand[2]);
    let spell = g.alloc("CORE_BT_035").unwrap();
    g.p[0].deck = vec![spell];
    // The fixture has already drawn for the first turn.
    assert_eq!(g.p[0].successful_draws, 1);
    assert_eq!(g.cost(0, brute), 6);
    play(&mut g, 1, 0);
    assert_eq!(g.cost(0, spell), 0);
    assert_eq!(g.cost(0, brute), 5);
    let spider = g.alloc("DAL_185").unwrap();
    g.p[0].deck.push(spider);
    g.damage(g.p[0].hero, 6);
    g.draw(0);
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 28);
    assert_eq!(g.cost(0, brute), 4);
    g.damage(g.p[1].hero, 3);
    assert_eq!(g.cost(0, bat), 1);
    g.end().unwrap();
    assert_eq!((g.cost(0, brute), g.cost(0, bat)), (7, 4));
    let mut g = fixture(&["SW_092"]);
    let x = g.p[0].hand[0];
    for _ in 0..8 {
        g.gain(0, "CS2_065").unwrap();
    }
    assert_eq!(g.cost(0, x), 6);
    g.gain(0, "CS2_065").unwrap();
    assert_eq!(g.cost(0, x), 1);
    let mut g = fixture(&[]);
    g.spawn(0, "WW_042", 0).unwrap();
    let before = g.p[0].deck.clone();
    g.end().unwrap();
    assert_eq!(g.p[0].deck, before[..before.len() - 3]);
}

#[test]
fn hero_attack_and_lifesteal() {
    let mut g = fixture(&["LEG_CS3_017", "FIR_922", "DMF_226"]);
    let dancer = g.p[0].hand[2];
    let panther = g.spawn(0, "YOP_002", 0).unwrap();
    g.e[panther].entered = g.turn - 1;
    g.spawn(0, "ETC_398", 1).unwrap();
    g.spawn(0, "MIS_911", 2).unwrap();
    g.damage(g.p[0].hero, 9);
    play(&mut g, 1, 0);
    play(&mut g, 1, 0);
    assert_eq!(g.attack(0, g.p[0].hero), 4);
    assert_eq!(g.cost(0, dancer), 6);
    assert!(!g.legal(0).contains(&[4, 10, 2, 0]));
    g.apply([4, 1, 2, 0]).unwrap();
    assert!(g.legal(0).contains(&[4, 10, 2, 0]));
    assert_eq!(g.e[g.p[0].hero].hp, 25);
    assert_eq!(
        g.p[0]
            .board
            .iter()
            .filter(|&&x| g.e[x].name() == "MIS_911")
            .count(),
        2
    );
    let hound = g.spawn(0, "VAC_930", 6).unwrap();
    g.combat(0, hound, g.p[1].hero).unwrap();
    assert_eq!(g.cost(0, dancer), 1);
    let mut g = fixture(&["TOY_526"]);
    play(&mut g, 1, 0);
    assert_eq!(g.e[g.p[0].hero].hp, 25);
}

#[test]
fn minion_attack_windows() {
    let mut g = fixture(&["BT_487"]);
    for k in 0..2 {
        g.spawn(1, "CS2_065", k).unwrap();
    }
    g.spawn(1, "AT_101", 2).unwrap();
    play(&mut g, 1, 0);
    for _ in 0..3 {
        g.apply([4, 10, 20, 0]).unwrap();
    }
    assert!(!g.legal(0).contains(&[4, 10, 20, 0]));
    let mut g = fixture(&[]);
    let imp = g.spawn(0, "SW_084", 0).unwrap();
    let trainer = g.spawn(0, "SW_459", 1).unwrap();
    let beast = g.spawn(0, "GIL_545", 2).unwrap();
    let pirate = g.spawn(0, "VAC_927", 3).unwrap();
    g.combat(0, imp, g.p[1].hero).unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 28);
    g.combat(0, trainer, g.p[1].hero).unwrap();
    assert_eq!((g.e[beast].atk, g.e[beast].hp), (4, 5));
    g.combat(0, pirate, g.p[1].hero).unwrap();
    assert_eq!(g.attack(0, g.p[0].hero), 1);
}

#[test]
fn health_and_summon_listeners() {
    let mut g = fixture(&["EX1_304"]);
    g.spawn(0, "AT_101", 0).unwrap();
    g.spawn(0, "CS2_065", 1).unwrap();
    g.apply([2, 1, 0, 1]).unwrap();
    assert_eq!(g.p[0].board.len(), 1);
    let x = g.p[0].board[0];
    assert_eq!((g.e[x].atk, g.e[x].hp), (9, 13));
    let mut g = fixture(&[]);
    g.spawn(0, "CFM_900", 0).unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 30);
    g.spawn(0, "CS2_065", 1).unwrap();
    g.deaths().unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 25);
    let mut g = fixture(&[]);
    g.spawn(0, "AT_023", 0).unwrap();
    g.spawn(1, "AT_101", 0).unwrap();
    g.apply([3, 0, 1, 0]).unwrap();
    assert!(g.p.iter().all(|p| p.board.is_empty()));
    let mut g = fixture(&[]);
    g.spawn(0, "GIL_646", 0).unwrap();
    g.damage(g.p[0].hero, 8);
    g.apply([3, 0, 1, 0]).unwrap();
    assert_eq!(g.e[g.p[0].hero].hp, 26);
    assert_eq!(g.spell_factor(0), 1);
}
