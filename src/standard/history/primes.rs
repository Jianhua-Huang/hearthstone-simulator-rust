use super::*;

pub(in crate::standard) const PRIMES: [Name; 9] = [
    "BT_019t", "BT_028t", "BT_109t", "BT_123t", "BT_136t", "BT_197t", "BT_210t", "BT_309t",
    "BT_713t",
];

impl Duel {
    pub(in crate::standard) fn prime_mage(&mut self, i: Seat, n: u8) -> Checked {
        let c = self.pick("toki_generate", 1, true)?[0];
        let x = self.alloc(c)?;
        self.cast_random_target(i, x, casting::Preference::Enemy)?;
        if n > 1 {
            self.reactions.push_back(Reaction::PrimeMage(i, n - 1));
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "YOP_004" => Card::default().on(Window::Death, ShufflePrimes),
        "BT_019t" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..4 {
                g.reactions.push_back(Reaction::Effect(i, id, PrimeMurloc));
            }
            Ok(())
        }),
        "BT_028t" => Card::script(|g, Play { i, .. }| g.prime_mage(i, 5)),
        "BT_109t" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                g.reactions.push_back(Reaction::Effect(i, id, PrimeDraw));
            }
            Ok(())
        }),
        "BT_123t" | "BT_713t" => Card::default(), // kill reward and permanent stealth
        "BT_136t" => Card::script(|g, Play { i, both, first, .. }| {
            let c = if both {
                "BT_136tt3"
            } else if first {
                "BT_136tt"
            } else {
                "BT_136tt2"
            };
            g.spawn_by_card(i, i, c, usize::MAX)
        })
        .target(Target::Choose),
        "BT_136tt" | "BT_136tt2" | "BT_136tt3" => Card::default(),
        "BT_210t" => Card::script(|g, Play { i, id, .. }| {
            for _ in 0..3 {
                if g.living(i, id) {
                    g.copy_current(i, id, usize::MAX)?;
                }
            }
            Ok(())
        }),
        "BT_309t" | "ICC_831" => Card::script(|g, Play { i, id, .. }| {
            let mut rows = g.p[i]
                .deaths
                .iter()
                .filter(|f| f.tribes.split(',').any(|t| matches!(t, "demon" | "all")))
                .map(|f| f.name)
                .collect::<Vec<_>>();
            let count = if g.rule_name(id) == "ICC_831" { 7 } else { 3 };
            for _ in 0..count {
                if rows.is_empty() || g.p[i].board.len() == 7 {
                    break;
                }
                let c = rows.remove(g.rng.below(rows.len()));
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
