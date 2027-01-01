//! The recipe identifies a location. Its two components resolve separately,
//! so a selection can pause the first while retaining the original target.
use super::*;

#[derive(Default)]
pub(super) struct Locations {
    pub tiers: Vec<Name>,
    pub options: HashMap<Name, Vec<Name>>,
    pub recipes: HashMap<(Name, Name, Name), Name>,
    pub faces: HashMap<Name, Face>,
    pub programs: HashMap<Name, [u8; 2]>,
}

fn values(cost: i32) -> Checked<[i32; 7]> {
    match cost {
        1 => Ok([1, 1, 1, 1, 1, 3, 1]),
        5 => Ok([3, 2, 4, 2, 2, 6, 3]),
        10 => Ok([5, 4, 7, 4, 4, 12, 5]),
        _ => Err(5),
    }
}

impl Locations {
    pub fn add(
        &mut self,
        tier: Name,
        a: Name,
        b: Name,
        name: Name,
        cost: i32,
        dur: i32,
    ) -> Checked {
        let pool = self.options.get(tier).ok_or(1)?;
        let component = |c| {
            pool.iter()
                .position(|&x| x == c)
                .map(|k| k as u8 + 1)
                .ok_or(1)
        };
        let mut parts = [component(a)?, component(b)?];
        if a == b || self.recipes.insert((tier, a, b), name).is_some() {
            return Err(1);
        }
        if parts[0] == 4 && matches!(parts[1], 5 | 7) {
            parts.swap(0, 1);
        }
        self.programs.insert(name, parts);
        let mut card = Card::script(activate);
        let death = parts.contains(&1);
        if death {
            card = card.on(Window::Death, Effect::EnemyEffect(values(cost)?[0], true));
        }
        self.faces.insert(
            name,
            Face {
                name,
                cost,
                dur,
                kind: "location",
                card,
                printed_death: death,
                parts: None,
                school: "-",
                tribes: "-",
                neutral: true,
                atk: 0,
                hp: 0,
                flags: 0,
                spell: 0,
                legend: false,
                cry: false,
                cleave: false,
                grants_corpse: false,
                echo: false,
                combo: false,
                outcast: false,
                magnetic: false,
                casts_when_drawn: false,
                quest: false,
            },
        );
        Ok(())
    }
}

pub(super) fn craft(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    if g.p[i].diverse_costs.ok_or(5)? {
        g.names(Choice::Elise(None, None), id, book().elise.tiers.clone());
    }
    Ok(())
}

impl Duel {
    pub(super) fn elise_menu(&mut self, source: Id, tier: Name, first: Option<Name>) {
        let mut pool = book().elise.options[tier].clone();
        pool.retain(|&x| Some(x) != first);
        let offer = self.sample(&pool, 3);
        self.names(Choice::Elise(Some(tier), first), source, offer);
    }
    pub(super) fn location_component(&mut self, play: Play, entry: i32, part: u8) -> Checked {
        let Play { i, id, t, .. } = play;
        let n = values(self.e[id].f.cost)?[part as usize - 1];
        match part {
            2 => self.p[i].moonlight += n,
            3 => {
                let options = self.pick(&format!("elise{}", self.role(i) + 1), 3, false)?;
                self.names(Choice::Gain(n, false), id, options);
            }
            4 => {
                for x in self.characters(i) {
                    self.e[x].turn_bonus += i64::from(n);
                }
            }
            5 => self.summon_then(i, "TLC_101t", n as u8, reactions::GroupReward::None),
            6 => self.gain_armor(i, n),
            7 => {
                if self.living(i, t) && self.e[t].residence == entry {
                    self.copy_group(i, t, usize::MAX, |g, x| {
                        let copy = &mut g.e[x];
                        copy.atk = n.into();
                        copy.hp = n.into();
                        copy.max = n.into();
                        copy.fixed_body = true;
                    })?;
                }
            }
            _ => return Err(5),
        }
        Ok(())
    }
}

fn activate(g: &mut Duel, play: Play) -> Checked {
    let entry = g.e[play.t].residence;
    for part in book().elise.programs[g.e[play.id].name()] {
        if part != 1 {
            g.reactions
                .push_back(Reaction::LocationPart(play, entry, part));
        }
    }
    Ok(())
}
