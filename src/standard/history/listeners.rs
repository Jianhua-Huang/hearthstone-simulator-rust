use super::wave::Ability;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Combo,
    Mech,
    Legend,
    Mage,
    Totem,
    Discount,
    Holy,
    Mill,
    Carpet,
    Rally,
    Tiger(i32),
}
fn listen(r: Reward) -> Effect {
    Effect::Historical(Ability::Listener(r))
}
pub(in crate::standard) fn tiger(n: i32) -> Effect {
    listen(Reward::Tiger(n))
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id, k: usize) -> Checked {
        use Reward::*;
        match self {
            Combo | Mech | Legend | Mage => {
                let pool = if self == Mage {
                    &book().pools["opponent_class9"]
                } else {
                    &book().roots
                };
                let options = pool
                    .iter()
                    .copied()
                    .filter(|c| {
                        let f = book().faces[c];
                        match self {
                            Combo => f.combo,
                            Mech => {
                                f.kind == "minion"
                                    && f.tribes.split(',').any(|t| matches!(t, "mech" | "all"))
                            }
                            Legend => f.kind == "minion" && f.legend,
                            _ => f.kind == "minion",
                        }
                    })
                    .collect();
                if let Some(c) = g.pick_from(options, 1).pop() {
                    g.gain(i, c)?;
                }
            }
            Totem => {
                if g.p[i].board.len() < 7 {
                    let c = TOTEMS[g.rng.below(4)];
                    g.spawn_by_card(i, i, c, k)?;
                }
            }
            Discount => {
                let cards = g.p[i]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.cost(i, x) > 0)
                    .collect();
                if let Some(x) = g.pick_from(cards, 1).pop() {
                    g.e[x].discount += 1;
                }
            }
            Holy => {
                if let Some(x) = g.pick_from(g.minions(i), 1).pop() {
                    g.buff(x, 0, 2);
                }
            }
            Mill => g.mill(i, 3, false),
            Carpet => {
                if g.living(i, id) {
                    g.buff(id, 1, 0);
                    g.e[id].flags |= RUSH;
                }
            }
            Rally => {
                for x in g.minions(i) {
                    g.buff(x, 1, 0);
                }
            }
            Tiger(n) => {
                if n > 0 {
                    g.summon_sized(i, "TRL_309t", n.into(), n.into())?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let p = Card::default();
    Some(match c {
        "GIL_624" => Card::script(|g, Play { i, id, .. }| {
            if g.all() == [id] && g.living(i, id) {
                g.buff(id, 3, 3);
            }
            Ok(())
        }),
        "ULD_309" => Card::script(|g, Play { i, id, .. }| {
            let opts = g.class_picks(i, "ungoro_path", |f| f.name != "ULD_309")?;
            g.names(Choice::Gain(1, false), id, opts);
            Ok(())
        }),
        "GVG_067" => p.on(OpponentSpellStart, BuffSelf(1, 0)),
        "BT_133" => p.on(AfterAttack, GainRandom("cycle8")),
        "BT_254" => p.on(SpellOnMinion, GainRandom("sands1")),
        "BAR_035" => p.on(SpellFinish, Summon("BAR_035t")),
        "BAR_744" => p.on(HolyFinished, listen(Reward::Holy)),
        "BRM_002" => p.on(SpellFinish, SplitEnemy(2)),
        "DAL_049" => p.on(MurlocPlay, GainRandom("megafin")),
        "DMF_120" => p.on(SpellFinish, listen(Reward::Discount)),
        "DMF_222" => p.on(OutcastPlayed, BuffSelf(1, 1)),
        "DMF_707" => p.on(FriendlyMurlocDeath, listen(Reward::Legend)),
        "ETC_077" => Card::play(listen(Reward::Combo)).when(Condition::Combo),
        "ETC_540" => p.on(SpellFinish, GainRandom("lesson_fire")),
        "GIL_819" => p.on(FriendlyDeath, GainRandom("sands2")),
        "KAR_021" | "WON_083" => p.on(SpellStart, listen(Reward::Totem)),
        "RLK_210" => p.on(OutcastPlayed, GainRandom("outcast")),
        "SCH_234" => Card {
            spellburst: listen(Reward::Combo),
            ..p
        },
        "SCH_236" => Card {
            spellburst: CopySpell(0),
            ..p
        },
        "SW_445" => p.on(ShadowFinished, BothHeroesDamage(2)),
        "TOY_340" | "TRL_131t" | "WC_036t1" | "TRL_309t" | "CFM_064" => p,
        "TRL_131" => p.on(SpellStart, Summon("TRL_131t")),
        "TRL_309" => p.on(SpellFinish, tiger(0)),
        "ULD_231" => p.on(ComboCardPlayed, listen(Reward::Combo)),
        "ULD_329" => p.on(SpellFinish, listen(Reward::Mage)),
        "WC_036" => p.on(NatureFinished, Summon("WC_036t1")),
        "YOD_004" => p.on(FriendlyMechDeath, listen(Reward::Mech)),
        "tt_004" => p.on(AnyMinionDeath, BuffSelf(1, 0)),
        "AT_121" => p.on(BattlecryCardPlayed, BuffSelf(1, 1)),
        "DAL_372" => p.on(PlayedOneCost, DrawSpell),
        "DAL_773" => p.on(PlayedOneCost, listen(Reward::Carpet)),
        "GIL_607" => p.on(PlayedOneCost, Grant(POISON)),
        "GVG_104" => p.on(OneAttackPlayed, BuffSelf(2, 2)),
        "ICC_911" => p.on(OtherPlayed, listen(Reward::Mill)),
        "LOE_016" => p.on(BattlecryCardPlayed, RandomEnemy(2)),
        "SW_419" => p.on(PlayedMinion, CopyPlayed),
        "DMF_237" => p.on(OtherSummoned, BuffSelf(1, 2)),
        "DMF_520" => p.on(OtherSummoned, BuffSelf(2, 0)),
        "OG_310" | "WON_310" => p.on(OtherSummoned, Grant(SHIELD)),
        "TSC_922" => p.on(OtherSummoned, BuffSelf(2, 1)),
        "TTN_078" => p.on(OtherSummoned, listen(Reward::Rally)),
        "TTN_479" => p.on(OtherSummoned, BuffSelf(1, 1)),
        "YOG_512" => p.on(OtherSummoned, Grant(POISON)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    #[test]
    fn listeners_paths() {
        crate::standard::history_tests::verify_history_plays(definition, [46, 3]);
    }
    #[test]
    fn listeners_summon_and_play() {
        let mut g = fixture(&["CS2_065", "CFM_064"]);
        g.spawn(0, "DAL_773", 0).unwrap();
        g.spawn(0, "GIL_607", 1).unwrap();
        g.spawn(0, "TSC_922", 2).unwrap();
        let direct = g.spawn(0, "CS2_065", 3).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[direct].atk, 3);
        assert!(!g.e[direct].has(RUSH | POISON));
        let x = g.p[0].hand[0];
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].atk, 4);
        assert!(g.e[x].has(RUSH) && g.e[x].has(POISON));
        g.spawn(0, "GIL_624", 5).unwrap();
        g.flush().unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].atk, 2);
    }
    #[test]
    fn listeners_spell_triggers() {
        let mut g = fixture(&["CORE_CS2_004", "GAME_005"]);
        let x = g.spawn(0, "TOY_340", 0).unwrap();
        g.spawn(0, "BRM_002", 1).unwrap();
        g.spawn(0, "SCH_236", 2).unwrap();
        g.spawn(0, "BAR_035", 3).unwrap();
        let t = g.spawn(1, "GVG_067", 0).unwrap();
        let h = g.p[1].hero;
        let before = g.e[h].hp + g.e[t].hp;
        play(&mut g, 1, 10);
        assert_eq!(g.e[x].atk, 4);
        assert_eq!(g.e[t].atk, 3);
        assert_eq!(before - g.e[h].hp - g.e[t].hp, 2);
        assert!(g.p[0].hand.iter().any(|&a| g.e[a].name() == "CORE_CS2_004"));
        play(&mut g, 1, 0);
        assert_eq!(g.e[x].atk, 4);
        assert_eq!(g.p[0].board.len(), 6);
        assert_eq!(g.p[0].hand.len(), 2);
    }
    #[test]
    fn listeners_death_rewards_and_oracle() {
        let mut g = fixture(&["CS2_168"]);
        g.spawn(0, "SW_419", 0).unwrap();
        g.spawn(0, "DMF_707", 1).unwrap();
        let x = g.spawn(0, "tt_004", 2).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].board.len(), 5);
        let m = g.p[0].board[3];
        g.e[m].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
        assert!(g.e[g.p[0].hand[0]].f.legend);
        assert_eq!(g.e[x].atk, 4);
    }
}
