#[cfg(feature = "web")]
pub use standard::web;
mod batch;
mod random;
mod resolve;
mod standard;
pub use standard::{Duel, HistoricalPool, Lineup};
pub use state::Action;
mod state;
mod view;

#[cfg(test)]
mod tests {
    use super::state::*;
    // Diagnostic only. Keep clocks out of the library and never gate on noisy timings.
    #[test]
    #[ignore]
    fn segments() {
        use std::{hint::black_box, time::Instant};
        let mut g = Game::new(0, 1010, 1).unwrap();
        for a in [[5, 0, 0, 0], [5, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]] {
            g.apply(a, 64).unwrap();
        }
        let a = [2, 3, 0, 0];
        assert!(g.legal(0).contains(&a));
        let mut total = [0u128; 4];
        let n = 50_000;
        for _ in 0..n {
            let t = Instant::now();
            let mut fork = black_box(g.clone());
            let u = Instant::now();
            fork.apply(black_box(a), 64).unwrap();
            let v = Instant::now();
            black_box(fork.legal(0));
            let w = Instant::now();
            black_box(fork.view(0));
            let x = Instant::now();
            for (acc, d) in total.iter_mut().zip([u - t, v - u, w - v, x - w]) {
                *acc += d.as_nanos();
            }
        }
        println!(
            "Scarab ns/step (fork, transaction, next legal, view) {:?}",
            total.map(|x| x / n)
        );
    }
    #[test]
    fn rollback_after_payment_and_random_draw() {
        let mut g = Game::new(0, 1010, 1).unwrap();
        for a in [[5, 0, 0, 0], [5, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]] {
            g.apply(a, 64).unwrap()
        }
        let before = g.clone();
        let a = [2, 3, 0, 0];
        assert!(g.legal(0).contains(&a));
        assert_eq!(g.apply(a, 2), Err(4));
        assert_eq!(g, before);
        g.apply(a, 64).unwrap();
        assert_eq!(g.rng.index, 38);
        assert_ne!(g, before);
        let mut fork = g.clone();
        fork.apply([5, 0, 0, 1], 64).unwrap();
        assert_ne!(g.entities.len(), fork.entities.len());
        assert_eq!(g.view(1)[6], 0);
    }
    #[test]
    fn hidden_cards_do_not_change_policy() {
        let mut g = Game::new(0, 1010, 1).unwrap();
        for _ in 0..2 {
            g.apply([5, 0, 0, 0], 64).unwrap()
        }
        let a = g.clone();
        g.p[1].hand.swap(0, 2);
        g.p[0].deck.reverse();
        assert_eq!((a.view(0), a.legal(0)), (g.view(0), g.legal(0)));
        assert_ne!(a.view(1), g.view(1));
        assert_ne!(a.audit(), g.audit())
    }
}
