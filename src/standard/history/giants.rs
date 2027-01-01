//! Cost changes quote live game counters unless the text requires being held.
use super::*;

pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "GDB_142" => Card::script(|g, Play { id, .. }| {
            for x in g.all() {
                if x != id {
                    g.destroy_by(id, x);
                }
            }
            Ok(())
        }),
        "BRM_009" => Card {
            costs_less_per_death: true,
            ..Card::default()
        },
        "AT_041" | "WON_003" | "AV_134" | "AV_298" | "BOT_523" | "BT_138" | "DMF_060"
        | "DRG_109" | "EX1_105" | "EX1_586" | "EX1_620" | "ICC_090" | "REV_838" | "RLK_651"
        | "TOY_530" | "TRL_408" | "TRL_515" | "ULD_169" | "WW_025" | "WW_366" | "KAR_711"
        | "MAW_020" | "NEW1_022" | "OG_028" | "WW_387" | "GDB_341" | "LOOT_149" | "OG_138"
        | "ONY_002" | "SCH_139" | "TTN_462" => Card::default(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn giants_reenter_and_pay_real_quotes() {
        let mut count = 0;
        for &c in &book().pools["past_minion"] {
            if definition(c).is_none() {
                continue;
            }
            count += 1;
            let mut g = fixture(&[]);
            let x = g.spawn(0, c, 0).unwrap();
            g.flush().unwrap();
            g.return_minion(0, x, 0, 0).unwrap();
            g.spawn(1, "CS2_182", 0).unwrap();
            let cost = g.cost(0, x);
            g.p[0].mana = cost;
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].mana, 0, "{c}");
            assert!(g.p[0].board.contains(&x), "{c}");
            assert_eq!(g.p[1].board.is_empty(), c == "GDB_142", "{c}");
        }
        assert_eq!(count, 33);
    }
    #[test]
    fn giants_ceaseless_counts_both_sides_without_double_counting() {
        let mut g = fixture(&["GDB_142", "TOY_530", "CS2_182", "TOY_400t3"]);
        let x = g.p[0].hand[0];
        let toy = g.p[0].hand[1];
        let start = g.cost(0, x);
        let before = g.cost(0, toy);
        let discard = g.p[0].hand[2];
        g.discard_hand_card(0, discard);
        assert_eq!(g.cost(0, x), start);
        play(&mut g, 3, 0);
        assert_eq!(g.cost(0, x), start - 1);
        g.draw(0).unwrap();
        assert_eq!(g.cost(0, toy), before - 1);
        g.mill(1, 2, false);
        assert_eq!(g.cost(0, x), start - 4);
        while g.p[0].hand_space() > 0 {
            g.gain(0, "CS2_182").unwrap();
        }
        g.draw(0);
        assert_eq!(g.cost(0, x), start - 5);
        assert_eq!(g.cost(0, toy), before - 1);
        let y = g.p[0].hand[9];
        g.destroy_stored_matching(0, true, |id, _| id == y);
        assert_eq!(g.cost(0, x), start - 6);
        let other = g.spawn(1, "CS2_182", 0).unwrap();
        g.e[other].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.cost(0, x), start - 7);
    }
    #[test]
    fn giants_held_progress_and_live_prices() {
        let mut g = fixture(&[
            "GDB_341",
            "TOY_400t3",
            "GDB_341",
            "GDB_341",
            "LOOT_149",
            "BRM_009",
            "OG_138",
            "ONY_002",
        ]);
        let old = g.p[0].hand.clone();
        play(&mut g, 2, 0);
        assert_eq!([0, 2, 3].map(|k| g.cost(0, old[k])), [7, 7, 8]);
        for i in 0..2 {
            let x = g.spawn(i, "CS2_182", 0).unwrap();
            g.e[x].hp = 0;
        }
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!([4, 5].map(|k| g.cost(0, old[k])), [5, 7]);
        let late = g.gain(0, "LOOT_149").unwrap();
        assert_eq!(g.cost(0, late), 7);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!([4, 5, 6, 7].map(|k| g.cost(0, old[k])), [5, 9, 6, 3]);
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.cost(0, old[6]), 5);
    }
    #[test]
    fn giants_friendly_spell_and_play_counts() {
        let mut g = fixture(&["CORE_CS2_004", "SCH_139", "KAR_711", "WW_387", "AV_134"]);
        let hand = g.p[0].hand.clone();
        g.spawn(0, "CS2_182", 0).unwrap();
        play(&mut g, 1, 10);
        assert_eq!([1, 2, 3, 4].map(|k| g.cost(0, hand[k])), [5, 11, 5, 3]);
    }
}
