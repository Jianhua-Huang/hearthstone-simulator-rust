//! Godfather Kazakus. Only canonical identities cross the Python boundary.
//! Each trial runs the same two ordered components, immediately or on expiry.
use super::*;

#[derive(Default)]
pub(super) struct Trials {
    pub order: Vec<Name>,
    tiers: Vec<Name>,
    recipes: HashMap<(Name, Name, Name), Name>,
    pub faces: HashMap<Name, Face>,
}

impl Trials {
    pub fn add(&mut self, tier: Name, turns: i32, cost: i32, parts: [Name; 2], name: Name) {
        if !self.tiers.contains(&tier) {
            self.tiers.push(tier);
        }
        let [a, b] = parts;
        let program = Effect::Trial(parts);
        let card = if turns == 0 {
            Card::play(program)
        } else {
            Card::play(Effect::Countdown(turns)).on(Window::Start, program)
        };
        self.recipes.insert((tier, a, b), name);
        self.recipes.insert((tier, b, a), name);
        self.faces.insert(
            name,
            Face {
                name,
                card,
                cost,
                kind: "spell",
                school: "-",
                tribes: "-",
                parts: None,
                atk: 0,
                hp: 0,
                dur: 0,
                flags: 0,
                spell: 0,
                legend: false,
                cry: false,
                cleave: false,
                neutral: false,
                grants_corpse: false,
                echo: false,
                combo: false,
                outcast: false,
                magnetic: false,
                casts_when_drawn: false,
                printed_death: false,
                quest: false,
            },
        );
    }
}

pub(super) fn craft(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    g.offer_component(i, id, None);
    Ok(())
}

impl Duel {
    pub(super) fn offer_component(&mut self, i: Seat, id: Id, first: Option<Name>) {
        let mut components = book().trials.order.clone();
        components.retain(|&c| Some(c) != first);
        let options = self.sample(&components, 3);
        self.offer_for(
            i,
            Choice::TrialPart(first),
            id,
            options.into_iter().map(|c| (c, 0)).collect(),
        );
    }
    pub(super) fn offer_tiers(&mut self, i: Seat, id: Id, a: Name, b: Name) {
        let opts = book().trials.tiers.iter().map(|&c| (c, 0)).collect();
        self.offer_for(i, Choice::TrialLength(a, b), id, opts);
    }
    pub(super) fn give_trial(&mut self, i: Seat, tier: Name, a: Name, b: Name) -> Checked {
        let name = *book().trials.recipes.get(&(tier, a, b)).ok_or(5)?;
        self.gain(i, name)?;
        Ok(())
    }
    pub(super) fn trial_component(&mut self, i: Seat, id: Id, part: Name) -> Checked {
        let j = 1 - i;
        match part {
            "CAP_405t1" => {
                let participants = self
                    .all()
                    .into_iter()
                    .filter(|&x| self.e[x].hp > 0)
                    .map(|x| (x, self.e[x].order))
                    .collect();
                self.trial_combat(participants)?;
            }
            "CAP_405t2" => {
                let mut candidates = self.minions(j);
                candidates.retain(|&x| self.e[x].hp > 0);
                if let Some(&x) = self.sample(&candidates, 1).first() {
                    self.take_control(i, x);
                }
            }
            "CAP_405t3" => {
                let hand = self.p[j].hand.clone();
                for x in self.sample(&hand, 1) {
                    self.reactions
                        .push_back(Reaction::TakeFromHand(i, x, self.e[x].residence));
                }
            }
            "CAP_405t4" => self.draw_sequence(i, 3)?,
            "CAP_405t5" => {
                self.perform(i, id, Effect::BuffHand(2, 2), usize::MAX)?;
                for x in self.minions(i) {
                    self.buff(x, 2, 2);
                }
            }
            "CAP_405t6" => {
                for token in self.pick("cycle2", 3, true)? {
                    self.summon_then(i, token, 1, reactions::GroupReward::None);
                }
            }
            "CAP_405t7" => {
                for &x in &self.p[i].hand {
                    if self.e[x].f.kind == "minion" {
                        self.e[x].discount += 2;
                    }
                }
            }
            "CAP_405t8" => self.heal_spell(i, self.p[i].hero, 12),
            "CAP_405t9" => self.summon_then(i, "CORE_LOOT_368", 1, reactions::GroupReward::None),
            _ => return Err(5),
        }
        self.deaths()
    }
    // Only original survivors may attack. New arrivals can still defend.
    pub(super) fn trial_combat(&mut self, mut remaining: Vec<(Id, i32)>) -> Checked {
        let mut live = self.all();
        live.retain(|&x| self.e[x].hp > 0);
        remaining.retain(|&(x, order)| live.contains(&x) && self.e[x].order == order);
        if remaining.is_empty() || live.len() < 2 {
            return Ok(());
        }
        let (attacker, _) = remaining.remove(self.rng.below(remaining.len()));
        live.retain(|&x| x != attacker);
        let defender = live[self.rng.below(live.len())];
        self.combat(self.side(attacker), attacker, defender)?;
        if !remaining.is_empty() {
            self.reactions.push_back(Reaction::TrialCombat(remaining));
        }
        Ok(())
    }
}
