//! Titans drawn by the Azerite Hawk. Skill bodies shared with Osk do not
//! grant the source Titan's passive when used as a borrowed Battlecry.
use super::*;
pub(super) fn skills(c: Name) -> Option<&'static [Name]> {
    Some(match c {
        "TTN_415" => &["TTN_415t", "TTN_415t2", "TTN_415t3"],
        "TTN_858" => &["TTN_858t1", "TTN_858t2", "TTN_858t3"],
        "TTN_800" => &["TTN_800t", "TTN_800t2", "TTN_800t3"],
        "TTN_862" => &["TTN_862t1", "TTN_862t2", "TTN_862t3"],
        "TTN_075" => &["TTN_075t", "TTN_075t2", "TTN_075t3"],
        "TTN_903" => &["TTN_903t", "TTN_903t2", "TTN_903t3"],
        "TTN_721" => &["TTN_721t", "TTN_721t1", "TTN_721t2"],
        "TTN_737" => &["TTN_737t", "TTN_737t1", "TTN_737t3"],
        "TTN_429" => &["TTN_429t", "TTN_429t2", "TTN_429t3"],
        "TTN_092" => &["TTN_092t1", "TTN_092t2", "TTN_092t3"],
        "TTN_960" => &["TTN_960t2", "TTN_960t3", "TTN_960t4"],
        "YOG_516" => &["YOG_516t", "YOG_516t2", "YOG_516t3"],
        _ => return None,
    })
}
pub(super) fn definition(c: Name) -> Option<Card> {
    Some(match c {
        "TTN_092" => Card::play(Effect::Equip("TTN_092t")),
        "TTN_092t" | "TTN_092e2t" | "TTN_903t4" | "TTN_960t6" => Card::default(),
        "TTN_960" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].board.len() < 7 {
                let x = g.alloc("TTN_960t")?;
                g.order += 1;
                g.e[x].order = g.order;
                g.e[x].residence = g.order;
                g.e[x].dormant = INDEFINITE_DORMANCY;
                g.p[i].board.push(x);
                g.e[id].extra_mut().portal_id = Some(x);
                g.check_area_quests(i);
                g.wake_on_full_board(i);
            }
            Ok(())
        }),
        "TTN_960t" => Card {
            dormant_turns: INDEFINITE_DORMANCY,
            ..Card::play(Effect::BoardOnly)
        }
        .on(Window::End, Effect::PortalWave("TTN_960t6")),
        _ if skills(c).is_some() => Card::default(),
        _ => return None,
    })
}
impl Piece {
    pub(super) fn titan(&self) -> bool {
        !self.silent && skills(self.name()).is_some()
    }
}
impl Duel {
    pub(super) fn activate_titan(&mut self, i: Seat, id: Id, c: Name, t: Id) -> Checked {
        let j = 1 - i;
        let form = match c {
            "TTN_737t" => "TLC_452t1",
            "TTN_737t3" => "TLC_452t2",
            "TTN_737t1" => "TLC_452t3",
            "TTN_862t2" => "TLC_452t5",
            "TTN_862t3" => "TLC_452t6",
            "TTN_903t" => "TLC_452t7",
            "TTN_903t2" => "TLC_452t8",
            "TTN_903t3" => "TLC_452t9",
            "TTN_858t1" => "TLC_452t18",
            "TTN_858t2" => "TLC_452t17",
            "TTN_858t3" => "TLC_452t16",
            "TTN_429t" => "TLC_452t19",
            "TTN_429t2" => "TLC_452t21",
            "TTN_429t3" => "TLC_452t20",
            "TTN_721t" => "TLC_452t22",
            "TTN_721t1" => "TLC_452t23",
            "TTN_721t2" => "TLC_452t24",
            "TTN_800t" => "TLC_452t27",
            "TTN_800t2" => "TLC_452t26",
            "TTN_415t" => "TLC_452t32",
            "TTN_415t2" => "TLC_452t31",
            "TTN_415t3" => "TLC_452t30",
            "YOG_516t" => "TLC_452t35",

            "YOG_516t3" => "TLC_452t33",
            _ => "",
        };
        if !form.is_empty() {
            osk::skill_body(self, i, id, t, form)?;
            self.deaths()?;
            if self.e[id].name() == "TTN_721" {
                self.reactions.push_back(Reaction::EchoTitan(i, id, form));
            }
        } else {
            match c {
                "YOG_516t2" => {
                    let remaining = self
                        .minions(j)
                        .into_iter()
                        .map(|x| (x, self.e[x].order))
                        .collect();
                    self.reactions
                        .push_back(Reaction::TitanInfight(j, remaining));
                }
                "TTN_075t" | "TTN_075t2" | "TTN_075t3" => {
                    let factor = 1 << (self.e[id].used.count_ones() - 1);
                    match c {
                        "TTN_075t" => {
                            self.ability_damage(i, id, t, 5 * factor);
                            self.deaths()?;
                        }
                        "TTN_075t2" => self.p[j].next_play_tax[0] += factor,
                        _ => self.cast_pool_sequence(i, "osk_secret", factor as u8)?,
                    }
                }
                "TTN_800t3" => draws::Group::start(self, i, id, 3, draws::Reward::Overload)?,
                "TTN_862t1" => {
                    let options = self.class_picks(i, "amalgam", |f| f.printed_death)?;
                    self.names(Choice::Gain(3, false), id, options);
                }
                "TTN_092t1" | "TTN_092t2" | "TTN_092t3" => {
                    let w = self.p[i].weapon;
                    if w != 0 {
                        match c {
                            "TTN_092t1" => {
                                self.e[w].extra_mut().weapon_rewards.push(Effect::Draw(1))
                            }
                            "TTN_092t2" => self.e[w]
                                .extra_mut()
                                .weapon_rewards
                                .push(Effect::Summon("TTN_092e2t")),
                            _ => {
                                self.e[w].atk += 2;
                                self.e[w].immune_weapon = true;
                            }
                        }
                    }
                }
                "TTN_960t2" | "TTN_960t3" | "TTN_960t4" => {
                    let portal = self.e[id].extra().portal_id.or_else(|| {
                        self.p[i]
                            .board
                            .iter()
                            .copied()
                            .find(|&x| self.e[x].name() == "TTN_960t")
                    });
                    if let Some(x) = portal.filter(|x| self.p[i].board.contains(x)) {
                        match c {
                            "TTN_960t2" => {
                                let others: Vec<_> =
                                    self.all().into_iter().filter(|&x| x != id).collect();
                                self.exile_group(&others);
                            }
                            "TTN_960t3" => self.portal_wave(i, x, "TTN_960t5")?,
                            _ => self.e[x].progress += 1,
                        }
                    }
                }
                _ => return Err(5),
            }
        }
        self.reactions
            .push_back(Reaction::AfterTitan(i, id, self.e[id].order, c));
        self.flush()
    }
    pub(super) fn after_titan(&mut self, i: Seat, id: Id, entry: i32, c: Name) -> Checked {
        self.finish_skill(i);
        if !self.living(i, id) || self.e[id].order != entry || self.e[id].silent {
            return Ok(());
        }
        match self.e[id].name() {
            "TTN_415" => {
                self.e[id].immune_turn = self.turn;
                if let Some(target) = self.random_minion(1 - i, 0) {
                    self.combat(i, id, target)?;
                }
            }
            "TTN_903" => self.spawn_by_card(i, i, "TTN_903t4", usize::MAX)?,
            "YOG_516" => self.cast_pool_sequence(i, "any_spell", 2)?,
            "TTN_429" => self.discover(i, id, "aman_legend")?,
            "TTN_737" => self.discover(
                i,
                id,
                match c {
                    "TTN_737t" => "primus_blood",
                    "TTN_737t1" => "primus_unholy",
                    _ => "primus_frost",
                },
            )?,
            _ => {}
        }
        Ok(())
    }
    pub(super) fn portal_wave(&mut self, i: Seat, id: Id, c: Name) -> Checked {
        let upgrades = self.e[id].progress;
        for _ in 0..2 {
            if self.p[i].board.len() >= 7 {
                break;
            }
            let x = self.alloc(c)?;
            if upgrades > 0 {
                self.e[x].flags |= TAUNT;
                self.e[x].gain_stats(0, 2 * i64::from(upgrades));
            }
            self.recruit(i, i, x, usize::MAX)?;
        }
        Ok(())
    }
}
