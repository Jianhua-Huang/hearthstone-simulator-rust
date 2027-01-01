use super::*;

impl Duel {
    pub(in crate::standard) fn stat_theft(&mut self, beneficiary: Id, donor: Id) {
        if beneficiary == donor || self.e[donor].hp <= 0 || self.e[beneficiary].hp <= 0 {
            return;
        }
        let a = self.attack(self.side(donor), donor).clamp(0, 1);
        self.buff(donor, -a, -1);
        self.buff(beneficiary, a, 1);
    }
    pub(in crate::standard) fn historical_discovery(
        &mut self,
        i: Seat,
        id: Id,
        body: Effect,
    ) -> Checked {
        let (kind, key) = match body {
            Effect::Reflexes(first) => (
                Choice::Reflexes(first),
                self.class_pool(i, "old_lightning")?,
            ),
            Effect::Cactus => (Choice::Cactus, self.class_pool(i, "old_cactus")?),
            _ => return Err(5),
        };
        let cards = self.pick(key, 3, false)?;
        self.offer_for(i, kind, id, cards.into_iter().map(|c| (c, 0)).collect());
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "RLK_655" => Card::script(|g, Play { i, t, .. }| {
            for x in g.minions(i) {
                if g.e[x].tribe("undead") {
                    g.stat_theft(x, t);
                }
            }
            Ok(())
        })
        .target(Target::SpellMinion),
        "SCH_354" => Card::default().on(Window::End, HoundTheft),
        "TTN_317" => Card::play(Reflexes(true)),
        "WW_818" => Card::play(Cactus),
        "SW_035" => Card::script(|g, Play { i, id, .. }| {
            let tier = 1 + g.p[i].extra().played_overloads.min(9);
            let cards = g.pick(&format!("cycle{tier}"), 3, false)?;
            g.offer_for(
                i,
                Choice::SummonSelection,
                id,
                cards.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "AV_333" => Card::script(|g, Play { i, id, .. }| {
            let mut distinct = Vec::new();
            for f in &g.p[i].deaths {
                if f.tribes.split(',').any(|t| matches!(t, "all" | "beast"))
                    && !distinct.contains(&f.name)
                {
                    distinct.push(f.name);
                }
            }
            let cards = g.sample(&distinct, 3);
            g.offer_for(
                i,
                Choice::SummonSelection,
                id,
                cards.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "DED_002" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.deck_copy_options(i, false);
            g.offer_for(i, Choice::Moonlit, id, cards);
            Ok(())
        }),
        "TOY_851" | "RLK_817" => Card::script(|g, Play { i, id, .. }| {
            let quiver = g.e[id].name() == "RLK_817";
            let cards = g.p[i]
                .deck
                .iter()
                .copied()
                .filter(|&x| !quiver || g.e[x].f.kind == "spell")
                .collect::<Vec<_>>();
            let options = g
                .sample(&cards, 3)
                .into_iter()
                .map(|x| (g.e[x].name(), x))
                .collect();
            g.offer_for(i, Choice::DeckReward { quiver }, id, options);
            Ok(())
        }),
        _ => return Option::None,
    })
}
