use super::*;

impl Duel {
    pub(in crate::standard) fn combine_mechs(&mut self, i: Seat, id: Id) -> Checked {
        let Some(pos) = self.p[i].board.iter().position(|&x| x == id) else {
            return Ok(());
        };
        if self.e[id].silent || self.e[id].hp <= 0 {
            return Ok(());
        }
        let mechs: Vec<_> = self
            .minions(i)
            .into_iter()
            .filter(|&x| self.e[x].tribe("mech") && self.e[x].hp > 0)
            .collect();
        if mechs.len() >= 3 {
            for x in mechs {
                self.destroy_by(id, x);
            }
            self.deaths()?;
            self.reactions.push_back(Reaction::CombineMechs(i, pos));
        }
        Ok(())
    }
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "GVG_119" => Card::script(weapons::announce),
        "GVG_111" => Card::default().on(Start, CombineMechs),
        "GVG_111t" => Card::default(), // charge and four attacks, including heroes
        "AT_010" => Card::script(|g, Play { i, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| g.e[x].tribe("beast") && g.e[x].hp > 0)
                && g.p[i].board.len() < 7
            {
                let c = g.pick("old_beasts", 1, true)?[0];
                g.spawn_by_card(i, i, c, usize::MAX)?;
            }
            Ok(())
        }),
        "SCH_244" => Card::default().on(Death, FromPool("small_beast")),
        "WW_814" => Card::play(BeastByAttack).on(Death, BeastByAttack),
        "BOT_243" => Card::script(|g, Play { i, id, .. }| {
            let rows = g.pick("composed_rattles", 3, false)?;
            g.offer_for(
                i,
                Choice::InheritDeath(g.e[id].residence),
                id,
                rows.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "DRG_270" => Card::script(|g, Play { i, id, .. }| g.discover(i, id, "malygos_spells"))
            .when(Condition::Dragon),
        "DRG_270t1" => Card::play(Draw(4)),
        "DRG_270t4" | "DRG_270t7" => Card::script(|g, Play { i, id, .. }| {
            let n = g.spell(i, if g.e[id].name() == "DRG_270t4" { 2 } else { 8 });
            g.perform(i, id, EnemyDamage(n, false), usize::MAX)
        }),
        "DRG_270t5" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(1 - i) {
                g.freeze_target(x);
            }
            Ok(())
        }),
        "DRG_270t6" => Card::script(|g, Play { t, .. }| g.transform_into(t, "DRG_270t6t"))
            .target(Target::SpellMinion),
        "DRG_270t6t" => Card::default(),
        "DRG_270t8" | "DRG_270t9" => Card::script(|g, Play { i, id, t, .. }| {
            let freeze = g.e[id].name() == "DRG_270t8";
            let (side, order) = (g.side(t), g.e[t].order);
            g.ability_damage(i, id, t, g.spell(i, if freeze { 3 } else { 8 }));
            if freeze {
                if g.e[t].f.kind == "minion" {
                    g.deaths()?;
                    g.reactions
                        .push_back(Reaction::FreezeCaptured(side, t, order));
                } else {
                    g.freeze_target(t);
                }
            }
            Ok(())
        })
        .target(Target::SpellCharacter),
        "DRG_270t11" => Card::script(|g, Play { i, id, .. }| g.split_hits(i, id, g.spell(i, 6))),
        _ => return Option::None,
    })
}
