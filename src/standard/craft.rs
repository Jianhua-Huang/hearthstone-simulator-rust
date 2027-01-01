//! Private two-stage crafting. Only the final selection creates a physical card.
//! The template is part of the identity, even if two menus share ingredients.
use super::*;

pub(super) const DRAGON: Name = "CATA_470t1";
pub(super) const BEAST: Name = "ICC_828t";
pub(super) struct Recipe {
    pub template: Name,
    pub first: Name,
    pub second: Name,
    pub name: Name,
    pub tribes: Name,
    pub neutral: bool,
    pub dormant_turns: i32,
}

pub(super) fn begin(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let discount = if g.p[i].hand.iter().any(|&x| {
        let e = &g.e[x];
        e.f.kind == "minion" && e.tribe("dragon")
    }) {
        3
    } else {
        0
    };
    let dragons = g.pick("nef_dragon", 3, false)?;
    g.names(Choice::CraftFirst(DRAGON, discount), id, dragons);
    Ok(())
}

impl Duel {
    pub(super) fn craft_finish(
        &mut self,
        source: Id,
        template: Name,
        first: Name,
        discount: i32,
    ) -> Checked {
        let menu = match template {
            DRAGON => format!("nef_{first}"),
            BEAST => "zombie_second".to_owned(),
            _ => return Err(5),
        };
        let options = self
            .pick(&menu, 3, false)?
            .into_iter()
            .map(|second| {
                book()
                    .creations
                    .get(&(template, first, second))
                    .copied()
                    .ok_or(5)
            })
            .collect::<Checked<Vec<_>>>()?;
        self.names(Choice::CraftFinish(discount), source, options);
        Ok(())
    }

    // On-play precedes Battlecry, then Combo. Keep donor order within each
    // phase and use the same entity/target for both, even across a choice.
    pub(super) fn queue_parts(&mut self, play: Play, repeat_cry: bool, face: &Face) -> Checked {
        let Play { i, id, .. } = play;
        if self.e[id].dormant > 0 {
            return Ok(());
        }
        let parts = face.parts.ok_or(5)?.map(|name| &book().faces[name]);
        for part in parts {
            if repeat_cry || part.cry || part.combo {
                continue;
            }
            let twice = part.card.condition == Condition::Kindred
                && std::mem::take(&mut self.p[i].next_kindred);
            if part.card.condition == Condition::Kindred && !self.qualifies_kindred(i, id) {
                continue;
            }
            if part.card.play != Effect::None || part.card.script.is_some() {
                self.reactions.push_back(Reaction::Ingredient(play, part));
                if twice {
                    self.reactions.push_back(Reaction::Ingredient(play, part));
                }
            }
        }
        for part in parts {
            if part.cry && self.qualifies_condition(i, id, play.t, part.card.condition)? {
                self.reactions.push_back(Reaction::Ingredient(play, part));
            }
        }
        if !repeat_cry && self.e[id].combo_active {
            for part in parts {
                if part.combo {
                    self.reactions.push_back(Reaction::Ingredient(play, part));
                }
            }
        }
        Ok(())
    }
}

impl Face {
    pub(super) fn has_rule(&self, name: Name) -> bool {
        self.name == name || self.parts.is_some_and(|parts| parts.contains(&name))
    }
    pub(super) fn second_aura(&self) -> Option<Aura> {
        let [_, b] = self.parts?;
        Some(book().faces[b].card.aura)
    }
    // When both donors supply triggers the second is printed, never granted.
    pub(super) fn second_trigger(&self) -> Option<(Window, Effect)> {
        if self.name == "WW_431" {
            return Some((
                Window::Death,
                Effect::Historical(history::wave::Ability::Drink(history::drinks::Reward::Fire)),
            ));
        }
        if self.name == "SW_069" {
            return Some((
                Window::Death,
                Effect::Historical(history::wave::Ability::Keepsake(
                    history::keepsakes::Reward::Collect,
                )),
            ));
        }
        if self.name == "VAC_413" {
            return Some((Window::Death, Effect::BuffHand(2, 3)));
        }
        let [a, b] = self.parts?;
        book().faces[a].card.trigger?;
        book().faces[b].card.trigger
    }
}

impl Book {
    pub(super) fn install_creations(&mut self, recipes: Vec<Recipe>) -> Checked {
        for Recipe {
            template,
            first,
            second,
            name,
            tribes,
            neutral,
            dormant_turns,
        } in recipes
        {
            let a = self.faces.get(first).ok_or(1)?;
            let b = self.faces.get(second).ok_or(1)?;
            let (x, y) = (a.card, b.card);
            if !x.playable() || !y.playable() || a.cost + b.cost > 10 {
                return Err(1);
            }
            let target = match (x.target, y.target) {
                _ if dormant_turns > 0 => Target::None,
                (Target::None, t) | (t, Target::None) => t,
                _ => return Err(1),
            };
            self.creations.insert((template, first, second), name);
            let card = Card {
                target,
                dormant_turns,
                cannot_attack: x.cannot_attack || y.cannot_attack,
                attack_bonus: y.attack_bonus,
                inherits_deaths: y.inherits_deaths,
                enemy_taunt: x.enemy_taunt,
                aura: x.aura,
                trigger: x.trigger.or(y.trigger),
                condition: if x.condition == Condition::FullHealth {
                    x.condition
                } else {
                    Condition::Always
                },
                ..Card::default()
            };
            let f = Face {
                name,
                card,
                parts: Some([first, second]),
                cost: a.cost + b.cost,
                atk: a.atk + b.atk,
                hp: a.hp + b.hp,
                flags: a.flags | b.flags,
                spell: a.spell + b.spell,
                tribes,
                cry: a.cry || b.cry,
                combo: a.combo || b.combo,
                outcast: a.outcast || b.outcast,
                magnetic: a.magnetic || b.magnetic,
                cleave: a.cleave || b.cleave,
                printed_death: a.printed_death || b.printed_death,
                legend: false,
                neutral,
                grants_corpse: true,
                ..*a
            };
            if self.native_kindred.contains(first) || self.native_kindred.contains(second) {
                self.native_kindred.insert(name);
            }
            self.crafted.insert(name, f);
        }
        Ok(())
    }
}
