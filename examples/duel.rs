//! Deterministic headless demonstration. No external catalogue or Python process.
use duel_probe::Duel;

fn main() {
    let seed = std::env::args()
        .nth(1)
        .map_or(1010, |s| s.parse().expect("expected a u32 seed"));
    let mut game = Duel::new(4, seed, 1).expect("standard preset");
    for step in 1..=400 {
        let seat = game.actor();
        // Prefer a play, attack or pending decision over passing. Never choose
        // concede as a fallback for an unsupported outcome.
        let mut action = None;
        let result = game.apply_with(|actions| {
            let index = actions
                .iter()
                .position(|a| a[0] >= 2)
                .or_else(|| actions.iter().position(|a| a[0] == 1))?;
            action = Some(actions[index]);
            Some(index)
        });
        if let Err(code) = result {
            eprintln!(
                "seed={seed} step={step} seat={} action={action:?} error={code}",
                seat + 1
            );
            std::process::exit(1);
        }
        if game.winner != 0 {
            println!("seed={seed} steps={step} result={}", game.winner);
            return;
        }
    }
    eprintln!("seed={seed} reached the 400-step limit");
    std::process::exit(2);
}
