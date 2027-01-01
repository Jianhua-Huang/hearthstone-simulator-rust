use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    Some(match name {
        "VAC_531" => Card::default().on(Window::OpponentSummoned, SilenceAndDestroy),
        "GVG_016" => Card::default().on(Window::OpponentPlayed, DiscardTop(3)),
        "BOT_280" => Card::default().on(Window::OpponentPlayed, TinyOpponent),
        "ULD_702" => Card::default().on(Window::OpponentPlayed, RebornOpponent),
        "UNG_919" => Card::default().on(Window::OpponentPlayed, AttackPlayed(0)),
        "LOE_086" => Card::default().on(Window::SpellStart, StoneSummon),
        "TRL_060" => Card::default().on(Window::SpellStart, FrogTutor),
        "VAC_507" => Card {
            aura: Aura::RepeatCheap,
            ..Card::default()
        },
        "WW_420" => Card::default().on(Window::Declared, OgreGrant),
        "LOOT_130" | "ULD_138" | "VAC_418" => Card::default(), // intrinsic prices
        "JAM_020" => Card::script(|g, Play { t, .. }| {
            if t != 0 {
                let side = g.side(t);
                let owner = g.e[t]
                    .original_controller
                    .or(g.e[t].played_by)
                    .or(g.e[t].starting_owner)
                    .unwrap_or(side);
                g.return_minion(side, t, owner, 0)?;
            }
            Ok(())
        })
        .target(Target::OutcastMinion)
        .when(Condition::Outcast),
        "TSC_933" => Card::script(|g, Play { i, t, .. }| {
            if t != 0 {
                let j = 1 - i;
                if g.p[j].deck.len() >= 99 {
                    g.e[t].hp = 0;
                } else {
                    g.p[j].board.retain(|&x| x != t);
                    g.refresh_team(j);
                    g.reset_deck_minion(t);
                    g.p[j].deck.push(t);
                }
            }
            Ok(())
        })
        .target(Target::ComboEnemyMinion)
        .when(Condition::Combo),
        _ => return Option::None,
    })
}

impl Duel {
    pub(in crate::standard) fn opponent_played(
        &self,
        i: Seat,
        source: Id,
        face: &'static Face,
        listeners: &mut Vec<(i32, Reaction)>,
    ) {
        let j = 1 - i;
        for (order, x, body) in self.listeners(j, |w, _| w == Window::OpponentPlayed) {
            let task = match body {
                Effect::Summon("BAR_076t") if face.kind != "minion" => continue,
                Effect::AttackPlayed(_)
                | Effect::TinyOpponent
                | Effect::RebornOpponent
                | Effect::Historical(super::wave::Ability::Celestia) => {
                    let entry = self.e[source].order;
                    if face.kind != "minion" || !self.p[i].played_entries.contains(&(source, entry))
                    {
                        continue;
                    }
                    let body = if matches!(body, Effect::AttackPlayed(_)) {
                        Effect::AttackPlayed(self.e[x].residence)
                    } else {
                        body
                    };
                    Reaction::EnemyEntry(i, source, self.e[source].residence, x, body)
                }
                _ => Reaction::Effect(j, x, body),
            };
            listeners.push((order, task));
        }
    }
    pub(in crate::standard) fn resolve_enemy_entry(
        &mut self,
        i: Seat,
        target: Id,
        entry: i32,
        source: Id,
        body: Effect,
    ) -> Checked {
        if self.living(i, target)
            && self.e[target].residence == entry
            && self.e[target].dormant == 0
        {
            match body {
                Effect::TinyOpponent => self.tiny_summon(1 - i, target, usize::MAX)?,
                Effect::RebornOpponent => self.e[target].flags |= REBORN,
                Effect::Historical(super::wave::Ability::Celestia) => {
                    if self.living(1 - i, source)
                        && !self.e[source].silent
                        && matches!(self.e[source].name(), "BOT_555" | "TOY_878")
                    {
                        let costume = self.e[source].name() == "TOY_878";
                        self.transform_material(source, self.e[target].name(), Some(target))?;
                        if costume {
                            self.mask_stats(source, 3, 4);
                        }
                    }
                }
                Effect::AttackPlayed(entry) => {
                    if self.living(1 - i, source)
                        && self.e[source].residence == entry
                        && !self.e[source].silent
                        && self.e[source].dormant == 0
                        && self.attack(1 - i, source) > 0
                    {
                        self.combat(1 - i, source, target)?;
                    }
                }
                Effect::SilenceAndDestroy => {
                    self.silence_minion(target);
                    if self.living(i, target) {
                        self.destroy_by(source, target);
                    }
                    self.deaths()?;
                }
                _ => return Err(5),
            }
        }
        Ok(())
    }
}
