//! Historical treasure menus, generated equipment and spare parts.
use super::wave::Ability;
use super::*;

const OLD: [Name; 4] = ["LOOT_998h", "LOOT_998j", "LOOT_998k", "LOOT_998l"];
const MARIN: [Name; 4] = ["VAC_702t", "VAC_702t2", "VAC_702t3", "VAC_702t4"];
const TOXINS: [Name; 5] = ["OG_080b", "OG_080c", "OG_080d", "OG_080e", "OG_080f"];
const GADGETS: [Name; 6] = [
    "TTN_920t5",
    "TTN_920t6",
    "TTN_920t7",
    "TTN_920t8",
    "TTN_920t9",
    "TTN_920t10",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::standard) enum Reward {
    Atiesh(i32),
    Thoridal,
    Chest,
    Toxin,
    Yeti,
    Gadget,
    Scarabs,
    Snake,
    Potion,
    Mount,
}
fn reward(r: Reward) -> Effect {
    Effect::Historical(Ability::Artifact(r))
}
pub(in crate::standard) fn gadget() -> Effect {
    reward(Reward::Gadget)
}
impl Reward {
    pub(super) fn resolve(self, g: &mut Duel, i: Seat, id: Id) -> Checked {
        match self {
            Self::Atiesh(cost) => {
                if g.p[i].weapon == id && g.p[i].board.len() < 7 {
                    g.summon_from_tier(i, cost, 1)?;
                    if g.p[i].weapon == id {
                        g.spend_durability(i, id);
                    }
                }
            }
            Self::Thoridal => {
                let n = g.p[i]
                    .extra()
                    .thoridal
                    .filter(|&(turn, _)| turn == g.turn)
                    .map_or(0, |(_, n)| n);
                g.p[i].extra_mut().thoridal = Some((g.turn, n + 2));
            }
            Self::Yeti => {
                for side in [i, 1 - i] {
                    g.perform(side, id, Effect::GainRandom("spare"), usize::MAX)?;
                }
            }
            Self::Toxin | Self::Gadget | Self::Chest => {
                let pool: &[Name] = match self {
                    Self::Gadget => &GADGETS,
                    Self::Chest => &OLD,
                    _ => &TOXINS,
                };
                let c = pool[g.rng.below(pool.len())];
                g.gain(if self == Self::Chest { 1 - i } else { i }, c)?;
            }
            Self::Scarabs => {
                for _ in g.p[1 - i].board.len()..7 {
                    g.spawn_by_card(i, 1 - i, "WON_079t2", usize::MAX)?;
                }
            }
            Self::Mount => {
                let pool: Vec<_> = book().pools["cycle3"]
                    .iter()
                    .copied()
                    .filter(|c| {
                        book().faces[c]
                            .tribes
                            .split(',')
                            .any(|t| matches!(t, "all" | "beast"))
                    })
                    .collect();
                if !pool.is_empty() && g.p[i].board.len() < 7 {
                    let c = pool[g.rng.below(pool.len())];
                    g.spawn_by_card(i, i, c, usize::MAX)?;
                }
            }
            Self::Snake | Self::Potion => {
                let owner = if self == Self::Snake { i } else { 1 - i };
                let held: Vec<_> = g.p[owner]
                    .hand
                    .iter()
                    .copied()
                    .filter(|&x| g.e[x].f.kind == "minion")
                    .collect();
                if !held.is_empty() {
                    let x = held[g.rng.below(held.len())];
                    if self == Self::Snake {
                        g.e[x]
                            .extra_mut()
                            .granted_rattles
                            .push(Effect::SummonAtSource("VAC_945t"));
                    } else {
                        g.order += 1;
                        g.e[x] = Piece {
                            face_replaced: true,
                            starting_owner: g.e[x].starting_owner,
                            hand_entry_turn: g.e[x].hand_entry_turn,
                            cost_origin: g.order,
                            residence: g.order,
                            ..Piece::new(&book().faces["RLK_831"])
                        };
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(in crate::standard) enum Menu {
    Treasure(bool),
    Crown,
    Invitation,
    Elemental,
    Archive(Vec<Name>),
    Swap(Id, i32),
}

fn swap(g: &mut Duel, a: Id, b: Id) -> Checked {
    if a == 0
        || b == 0
        || a == b
        || !g.living(g.side(a), a)
        || !g.living(g.side(b), b)
        || g.e[a].dormant != 0
        || g.e[b].dormant != 0
    {
        return Ok(());
    }
    let stats = |x| (g.attack(g.side(x), x), g.e[x].hp);
    let (left, right) = (stats(a), stats(b));
    g.mask_stats(a, right.0, right.1);
    g.mask_stats(b, left.0, left.1);
    g.deaths()
}

impl Duel {
    fn artifact_menu(
        &mut self,
        i: Seat,
        id: Id,
        menu: Menu,
        cards: impl IntoIterator<Item = Name>,
    ) {
        self.offer_for(
            i,
            Choice::Artifact(menu),
            id,
            cards.into_iter().map(|c| (c, 0)).collect(),
        );
    }
    fn archive_menu(&mut self, i: Seat, id: Id, picked: Vec<Name>) -> Checked {
        let pool = self.class_pool(i, "ungoro_path")?;
        let cards = self.pick(pool, 3, false)?;
        self.artifact_menu(i, id, Menu::Archive(picked), cards);
        Ok(())
    }
    pub(in crate::standard) fn artifact_choice(
        &mut self,
        i: Seat,
        id: Id,
        menu: Menu,
        c: Name,
        x: Id,
        options: Vec<(Name, Id)>,
    ) -> Checked<Option<Id>> {
        Ok(match menu {
            Menu::Treasure(shuffle) => {
                self.gain(i, c)?;
                if shuffle {
                    self.shuffle_generated(
                        i,
                        i,
                        options
                            .into_iter()
                            .filter(|o| o.0 != c)
                            .map(|o| (o.0, None)),
                    )?;
                }
                None
            }
            Menu::Crown => {
                let chosen = self.gain(i, c)?;
                self.summon_then(i, c, 2, reactions::GroupReward::None);
                Some(chosen)
            }
            Menu::Invitation => {
                let chosen = self.gain(i, c)?;
                self.e[chosen].set_cost(0);
                Some(chosen)
            }
            Menu::Elemental => {
                let mut selected = 0;
                self.spawn_group(i, i, c, usize::MAX, |_, y| {
                    if selected == 0 {
                        selected = y;
                    }
                    Ok(())
                })?;
                for (other, _) in options {
                    if other != c {
                        self.gain(i, other)?;
                    }
                }
                Some(selected)
            }
            Menu::Archive(mut picked) => {
                picked.push(c);
                if picked.len() < 5 {
                    self.archive_menu(i, id, picked)?;
                } else {
                    let old = std::mem::take(&mut self.p[i].deck);
                    self.p[i].grave.extend(old);
                    self.shuffle_generated(
                        i,
                        i,
                        picked.into_iter().flat_map(|name| [(name, None); 2]),
                    )?;
                }
                Some(0)
            }
            Menu::Swap(first, entry) => {
                if self.e[first].residence == entry {
                    swap(self, first, x)?;
                }
                None
            }
        })
    }
}

fn voljin(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t == 0 {
        return Ok(());
    }
    let choices: Vec<_> = g
        .targets(i, false)
        .into_iter()
        .map(|s| g.at(s))
        .filter(|&x| x != id && x != t && g.e[x].hp > 0)
        .collect();
    if !choices.is_empty() {
        if g.auto_source == Some((id, i)) || g.random_targets() {
            let other = g.random_target(choices)?;
            swap(g, t, other)?;
        } else {
            g.offer_for(
                i,
                Choice::Artifact(Menu::Swap(t, g.e[t].residence)),
                id,
                choices.into_iter().map(|x| (g.e[x].name(), x)).collect(),
            );
        }
    }
    Ok(())
}

fn swap_costs(g: &mut Duel, Play { i, .. }: Play) -> Checked {
    let spells = |owner: Seat| {
        g.p[owner]
            .hand
            .iter()
            .copied()
            .filter(|&x| g.e[x].f.kind == "spell")
            .collect::<Vec<_>>()
    };
    let (a, b) = (spells(i), spells(1 - i));
    if !a.is_empty() && !b.is_empty() {
        let (x, y) = (a[g.rng.below(a.len())], b[g.rng.below(b.len())]);
        let (n, m) = (g.local_quote(i, x) as i32, g.local_quote(1 - i, y) as i32);
        g.e[x].set_cost(m);
        g.e[y].set_cost(n);
    }
    Ok(())
}

fn cloak(g: &mut Duel, Play { id, t, .. }: Play) -> Checked {
    if t != 0 {
        if g.e[id].name() == "TTN_920t6" {
            g.buff(t, 3, 0);
        }
        if !g.e[t].has(STEALTH) {
            g.e[t].flags |= STEALTH;
            g.e[t].hide_until_start = true;
        }
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let passive = Card::default();
    Some(match name {
        "BAR_721t2" | "WON_079t2" | "WW_816t" => passive,
        "BAR_721" => Card::play(ShuffleCopies("BAR_721t", 1, false)),
        "BAR_721t" => Card::script(|g, Play { i, .. }| {
            g.spawn_group(i, i, "BAR_721t2", usize::MAX, |g, x| {
                g.reactions
                    .push_back(Reaction::VisageAttack(i, x, g.e[x].order));
                Ok(())
            })
        }),
        "DAL_379" => Card::play(Equip("DAL_379t")),
        "DAL_379t" => passive.on(AfterAttack, reward(Reward::Thoridal)),
        "KAR_097" => Card::play(Equip("KAR_097t")),
        "KAR_097t" => passive, // spell_finish captures the spell's quoted cost
        "BT_309" => Card {
            aura: Aura::DemonDiscount,
            ..passive.on(Death, ShuffleCopies("BT_309t", 1, false))
        },
        "LOE_079" => Card::play(ShuffleCopies("LOE_019t", 1, false)),
        "LOE_019t" => Card::script(|g, Play { i, .. }| {
            g.shuffle_generated(i, i, std::iter::once(("LOE_019t2", Option::None)))?;
            g.draw_sequence(i, 1)
        }),
        "LOE_019t2" | "LOOT_998k" | "VAC_702t4" => Card::script(super::remembrance::replace_cards),
        "LOOT_357" => {
            Card::script(|g, Play { i, .. }| g.spawn_by_card(i, 1 - i, "LOOT_357l", usize::MAX))
        }
        "LOOT_357l" => passive.on(Death, reward(Reward::Chest)),
        "DAL_417" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| book().pools["lackey"].contains(&g.e[x].name()))
            {
                g.artifact_menu(i, id, Menu::Treasure(false), OLD);
            }
            Ok(())
        }),
        "VAC_702" => Card::script(|g, Play { i, id, .. }| {
            g.artifact_menu(i, id, Menu::Treasure(true), MARIN);
            Ok(())
        }),
        "LOOT_998h" | "VAC_702t2" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 1, draws::Reward::FillCopies)
        }),
        "LOOT_998l" | "VAC_702t3" => Card::script(|g, Play { i, id, .. }| {
            draws::Group::start(g, i, id, 3, draws::Reward::SetCost(1))
        }),
        "LOOT_998j" | "VAC_702t" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.pick("legend", 3, false)?;
            g.artifact_menu(i, id, Menu::Crown, cards);
            Ok(())
        }),
        "DEEP_037" => Card::script(|g, Play { i, id, .. }| {
            if g.singleton_opening(i) {
                let key = g.class_pool(i, "ungoro_path")?;
                let pool: Vec<_> = book().pools[key]
                    .iter()
                    .copied()
                    .filter(|c| {
                        let f = book().faces[c];
                        f.kind == "minion"
                            && f.tribes
                                .split(',')
                                .any(|t| matches!(t, "all" | "elemental"))
                    })
                    .collect();
                let cards = g.sample(&pool, 3);
                g.artifact_menu(i, id, Menu::Elemental, cards);
            }
            Ok(())
        }),
        "DAL_736" => Card::script(|g, Play { i, id, .. }| g.archive_menu(i, id, vec![])),
        "REV_951" => Card::script(|g, Play { i, .. }| {
            if g.p[i].deck.iter().all(|&x| !g.e[x].f.neutral) {
                for _ in 0..3 {
                    g.gain(i, "REV_951t")?;
                }
            }
            Ok(())
        }),
        "REV_951t" => Card::script(|g, Play { i, id, .. }| {
            let mask = 1 << g.role(i);
            let pool: Vec<_> = book().pools["legend"]
                .iter()
                .copied()
                .filter(|c| book().card_roles.get(c).is_some_and(|r| r & mask == 0))
                .collect();
            let cards = g.sample(&pool, 3);
            g.artifact_menu(i, id, Menu::Invitation, cards);
            Ok(())
        }),
        "GVG_115" => Card::play(GainRandom("spare")).on(Death, GainRandom("spare")),
        "GVG_034" => passive.on(Damaged, GainRandom("spare")),
        "GVG_078" => passive.on(Death, reward(Reward::Yeti)),
        "GVG_102" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| x != id && g.e[x].tribe("mech"))
            {
                g.buff(id, 1, 1);
                g.perform(i, id, GainRandom("spare"), usize::MAX)?;
            }
            Ok(())
        }),
        "OG_080" => Card::play(reward(Reward::Toxin)).on(Death, reward(Reward::Toxin)),
        "OG_080b" => Card::play(Draw(1)),
        "OG_080c" => Card::script(|g, Play { i, t, .. }| g.return_minion(i, t, i, 2))
            .target(Target::FriendlySpellMinion),
        "OG_080d" => Card::script(|g, Play { t, .. }| {
            g.buff(t, 3, 0);
            Ok(())
        })
        .target(Target::SpellMinion),
        "OG_080e" | "TTN_920t6" => Card::script(cloak).target(Target::FriendlySpellMinion),
        "OG_080f" | "TTN_920t10" => Card::script(|g, Play { i, id, t, .. }| {
            g.ability_damage(
                i,
                id,
                t,
                g.spell(i, if g.e[id].name() == "OG_080f" { 2 } else { 3 }),
            );
            g.deaths()
        })
        .target(Target::SpellCharacter),
        "TTN_920" => passive, // physical Mech play, including Magnetic
        "TTN_920t5" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextCardThisTurn(2));
            Ok(())
        }),
        "TTN_920t7" => Card::script(|g, Play { t, arg, .. }| swap(g, t, arg.max(0) as Id))
            .target(Target::TwoMinions),
        "TTN_920t8" => Card::script(|g, Play { t, .. }| {
            g.e[t].flags |= TAUNT | SHIELD;
            Ok(())
        })
        .target(Target::SpellMinion),
        "TTN_920t9" => Card::script(|g, Play { t, .. }| {
            let side = g.side(t);
            g.return_minion(side, t, side, 0)
        })
        .target(Target::SpellMinion),
        "VAC_957" => Card::script(voljin).target(Target::AnyMinionIfAvailable),
        "WON_079" => Card::script(|g, Play { i, id, .. }| {
            g.spawn_by_card(i, 1 - i, "WON_079t", usize::MAX)?;
            if g.e[id].combo_active {
                g.e[id].flags |= RUSH;
            }
            Ok(())
        }),
        "WON_079t" => passive.on(Damaged, reward(Reward::Scarabs)),
        "VAC_945" => Card::script(|g, Play { i, .. }| {
            if g.p[i].extra().own_turn_damage >= 8 {
                g.spawn_by_card(i, i, "VAC_945t", usize::MAX)?;
            }
            Ok(())
        }),
        "VAC_945t" => passive.on(Death, reward(Reward::Snake)),
        "TTN_039" => Card::play(GainRandom("holy")).hand(HandAction::Forge("TTN_039t")),
        "TTN_039t" => Card::script(|g, Play { i, id, .. }| {
            g.perform(i, id, GainRandom("holy"), usize::MAX)?;
            g.heal(i, g.p[i].hero, 6);
            Ok(())
        }),
        "WW_827" => passive.on(End, Gain("WW_816t")),
        "TRL_901" => passive.on(OtherSummoned, Effect::None),
        "REV_014" => Card {
            aura: Aura::HideOthers,
            ..passive
        },
        "TSC_020" => Card::script(swap_costs),
        "SW_059" => Card::script(|g, Play { i, id, .. }| {
            let cards = g.pick(g.class_pool(i, "discover_mech")?, 3, false)?;
            g.offer_for(
                i,
                Choice::Gain(1, false),
                id,
                cards.into_iter().map(|c| (c, 0)).collect(),
            );
            Ok(())
        }),
        "RLK_831" => passive.on(Death, reward(Reward::Potion)),
        "DAL_774" => passive.on(SpellStart, reward(Reward::Mount)),
        _ => return Option::None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::reaction_tests::{fixture, play};
    fn kill(g: &mut Duel, x: Id) {
        g.e[x].hp = 0;
        g.deaths().unwrap();
        g.flush().unwrap();
    }
    fn top(g: &mut Duel, names: &[Name]) {
        g.p[0].deck = names.iter().map(|&c| g.alloc(c).unwrap()).collect();
    }
    #[test]
    fn artifacts_play_return_and_transform() {
        crate::standard::history_tests::verify_history_plays(definition, [28, 32]);
        let mut n = 0;
        for &c in &book().pools["wave"] {
            if definition(c).is_none() {
                continue;
            }
            let mut g = fixture(&[]);
            let x = g.spawn(0, "CS2_231", 0).unwrap();
            let deck = g.p[0].deck.clone();
            g.transform_into(x, c).unwrap();
            g.flush().unwrap();
            assert_eq!(g.e[x].name(), c);
            assert!(
                g.p[0].board == [x]
                    && g.p[1].board.is_empty()
                    && g.wait.is_none()
                    && g.p[0].hand.is_empty()
                    && g.p[0].weapon == 0
                    && g.p[0].deck == deck,
                "{c}"
            );
            n += 1;
        }
        assert_eq!(n, 17);
    }
    #[test]
    fn artifacts_equipped_weapons_use_final_spell_cost_and_expire_on_time() {
        let mut g = fixture(&["KAR_097", "CORE_CS2_029"]);
        let spell = g.p[0].hand[1];
        g.e[spell].discount = 2;
        play(&mut g, 1, 0);
        let weapon = g.p[0].weapon;
        assert_eq!(g.e[weapon].name(), "KAR_097t");
        play(&mut g, 1, 2);
        assert_eq!(g.e[weapon].dur, 2);
        assert_eq!(g.e[g.p[0].board[1]].f.cost, 2);
        let mut g = fixture(&["KAR_097t", "OG_080f"]);
        play(&mut g, 1, 0);
        for _ in 0..7 {
            g.spawn(0, "CS2_231", 0).unwrap();
        }
        play(&mut g, 1, 2);
        assert_eq!(g.e[g.p[0].weapon].dur, 3);
        let mut g = fixture(&["DAL_379", "OG_080f", "OG_080f"]);
        play(&mut g, 1, 0);
        let w = g.p[0].weapon;
        g.e[w].dur = 1;
        g.apply([4, 1, 2, 0]).unwrap();
        assert_eq!(g.p[0].weapon, 0);
        let h = g.p[1].hero;
        let hp = g.e[h].hp;
        play(&mut g, 1, 2);
        assert_eq!(hp - g.e[h].hp, 4);
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        play(&mut g, 1, 2);
        assert_eq!(hp - g.e[h].hp, 6);
    }
    #[test]
    fn artifacts_mankrik_draws_replacement_and_elise_replaces_only_after_play() {
        let mut g = fixture(&["BAR_721"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        assert_eq!(g.e[g.p[0].deck[0]].name(), "BAR_721t");
        let x = g.alloc("CS2_182").unwrap();
        g.p[0].deck.push(x);
        let hero = g.p[1].hero;
        let hp = g.e[hero].hp;
        g.draw(0);
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].hand, [x]);
        assert_eq!(hp - g.e[hero].hp, 3);
        let mut g = fixture(&["LOE_079", "CS2_182"]);
        g.p[0].deck.clear();
        play(&mut g, 1, 0);
        g.draw(0);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "LOE_019t");
        play(&mut g, 2, 0);
        assert_eq!(g.e[g.p[0].hand[1]].name(), "LOE_019t2");
        top(&mut g, &["CS2_231"]);
        play(&mut g, 2, 0);
        for &x in g.p[0].hand.iter().chain(&g.p[0].deck) {
            assert!(g.e[x].f.legend && g.e[x].f.kind == "minion");
        }
    }
    #[test]
    fn artifacts_four_treasures_keep_selected_and_unselected_separate() {
        for k in 0..4 {
            let mut g = fixture(&["VAC_702"]);
            g.p[0].deck.clear();
            play(&mut g, 1, 0);
            g.apply([5, 0, 0, 1 << k]).unwrap();
            assert_eq!(g.e[g.p[0].hand[0]].name(), MARIN[k]);
            let others: Vec<_> = g.p[0].deck.iter().map(|&x| g.e[x].name()).collect();
            assert_eq!(others.len(), 3);
            assert!(MARIN.iter().all(|c| others.contains(c) == (*c != MARIN[k])));
        }
        let mut g = fixture(&["DAL_417"]);
        let lackey = book().pools["lackey"][0];
        g.spawn(0, lackey, 0).unwrap();
        let deck = g.p[0].deck.clone();
        play(&mut g, 1, 0);
        g.apply([5, 0, 0, 8]).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), OLD[3]);
        assert_eq!(g.p[0].deck, deck);
        let mut g = fixture(&["LOOT_357"]);
        play(&mut g, 1, 0);
        let chest = g.p[1].board[0];
        kill(&mut g, chest);
        assert!(OLD.contains(&g.e[g.p[0].hand[0]].name()));
    }
    #[test]
    fn artifacts_treasure_draws_have_physical_identity_and_correct_prices() {
        for c in ["LOOT_998l", "VAC_702t3"] {
            let mut g = fixture(&[c]);
            top(&mut g, &["CS2_182", "CS2_231", "CS2_120"]);
            let ids = g.p[0].deck.clone();
            play(&mut g, 1, 0);
            assert_eq!(g.p[0].hand, ids);
            assert!(ids.iter().all(|&x| g.cost(0, x) == 1));
        }
        let mut g = fixture(&["VAC_702t2"]);
        top(&mut g, &["CS2_182"]);
        play(&mut g, 1, 0);
        let mut ids = g.p[0].hand.clone();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 10);
        let mut g = fixture(&["LOOT_998j"]);
        play(&mut g, 1, 0);
        let options = g.wait.as_ref().unwrap().options.clone();
        assert_eq!(options[0].0, "CORE_DAL_575");
        // The first Khadgar doubles the second request, not its own.
        for (slot, expected) in [(0, 3), (1, 2)] {
            let mut chosen_game = g.clone();
            let chosen = options[slot].0;
            chosen_game.apply([5, 0, 0, 1 << slot]).unwrap();
            assert_eq!(chosen_game.e[chosen_game.p[0].hand[0]].name(), chosen);
            assert_eq!(
                chosen_game.p[0]
                    .board
                    .iter()
                    .filter(|&&x| chosen_game.e[x].name() == chosen)
                    .count(),
                expected,
                "{chosen}"
            );
        }
        let mut g = fixture(&["VAC_702t4", "CS2_182"]);
        let deck = g.p[0].deck.clone();
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].deck, deck);
        let y = g.p[0].hand[0];
        assert!(g.e[y].f.legend && g.e[y].discount == 1);
    }
    #[test]
    fn artifacts_invitation_archive_and_elemental() {
        let mut g = fixture(&["REV_951"]);
        top(&mut g, &["CORE_CS2_024"]);
        play(&mut g, 1, 0);
        assert_eq!(g.p[0].hand.len(), 3);
        play(&mut g, 1, 0);
        for &(c, _) in &g.wait.as_ref().unwrap().options {
            assert!(book().faces[c].legend && book().card_roles[c] & (1 << g.role(0)) == 0);
        }
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!(g.cost(0, g.p[0].hand[2]), 0);
        let mut g = fixture(&["DAL_736"]);
        let before = g.p[0].deck.clone();
        play(&mut g, 1, 0);
        let mut expected = vec![];
        for _ in 0..5 {
            assert_eq!(g.p[0].deck, before);
            expected.extend([g.wait.as_ref().unwrap().options[0].0; 2]);
            g.apply([5, 0, 0, 1]).unwrap();
        }
        let mut actual: Vec<_> = g.p[0].deck.iter().map(|&x| g.e[x].name()).collect();
        expected.sort_unstable();
        actual.sort_unstable();
        assert_eq!(expected, actual);
        let mut g = fixture(&["DEEP_037"]);
        g.p[0].original_deck = ["CS2_182"].into();
        play(&mut g, 1, 0);
        let picks = g.wait.as_ref().unwrap().options.clone();
        g.apply([5, 0, 0, 1]).unwrap();
        assert!(g.p[0].board.iter().any(|&x| g.e[x].name() == picks[0].0));
        for &(c, _) in &picks[1..] {
            assert!(g.p[0].hand.iter().any(|&x| g.e[x].name() == c));
        }
    }
    #[test]
    fn artifacts_gadgets_distinguish_play_from_summon_and_pin_both_targets() {
        let mut g = fixture(&["TTN_920", "BOT_020"]);
        play(&mut g, 1, 0);
        g.spawn(0, "BOT_603", 1).unwrap();
        assert_eq!(g.p[0].hand.len(), 1);
        g.apply([2, 1, 0, 1]).unwrap();
        assert_eq!(g.p[0].hand.len(), 1);
        assert!(GADGETS.contains(&g.e[g.p[0].hand[0]].name()));
        let mut g = fixture(&["TTN_920t7"]);
        let a = g.spawn(0, "CS2_182", 0).unwrap();
        assert!(!g.legal(0).iter().any(|m| m[0] == 2));
        let b = g.spawn(1, "CS2_120", 0).unwrap();
        assert!(!g.legal(0).contains(&[2, 1, 10, 10]));
        g.apply([2, 1, 10, 20]).unwrap();
        assert_eq!((g.e[a].atk, g.e[a].hp, g.e[b].atk, g.e[b].hp), (2, 3, 4, 5));
        let mut g = fixture(&["VAC_957"]);
        let a = g.spawn(0, "CS2_182", 0).unwrap();
        let b = g.spawn(1, "CS2_120", 0).unwrap();
        g.apply([2, 1, 10, 0]).unwrap();
        assert_eq!(g.wait.as_ref().unwrap().options, [("CS2_120", b)]);
        g.apply([5, 0, 0, 1]).unwrap();
        assert_eq!((g.e[a].atk, g.e[b].atk), (2, 4));
    }
    #[test]
    fn artifacts_sources_and_ongoing_auras() {
        let mut g = fixture(&["GVG_102", "GVG_115"]);
        g.spawn(0, "GVG_034", 0).unwrap();
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        let a = g.p[0].board[0];
        let b = g.p[0].board[2];
        g.damage(a, 1);
        g.deaths().unwrap();
        kill(&mut g, b);
        assert_eq!(g.p[0].hand.len(), 4);
        assert!(g.p[0]
            .hand
            .iter()
            .all(|&x| book().pools["spare"].contains(&g.e[x].name())));
        let mut g = fixture(&["OG_080"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        kill(&mut g, x);
        assert_eq!(g.p[0].hand.len(), 2);
        assert!(g.p[0].hand.iter().all(|&x| TOXINS.contains(&g.e[x].name())));
        let mut g = fixture(&["BT_309", "CORE_EX1_319"]);
        play(&mut g, 1, 0);
        let x = g.p[0].board[0];
        let demon = g.p[0].hand[0];
        assert_eq!(g.cost(0, demon), 0);
        kill(&mut g, x);
        assert_eq!(g.cost(0, demon), 1);
        assert!(g.p[0].deck.iter().any(|&x| g.e[x].name() == "BT_309t"));
    }
    #[test]
    fn artifacts_delayed_summons_and_hand_grants() {
        let mut g = fixture(&["VAC_945", "CS2_182"]);
        g.damage(g.p[0].hero, 8);
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        kill(&mut g, x);
        play(&mut g, 1, 0);
        let x = g.p[0].board[1];
        kill(&mut g, x);
        assert_eq!(g.e[g.p[0].board[1]].name(), "VAC_945t");
        let mut g = fixture(&["CS2_231", "WON_079"]);
        play(&mut g, 1, 0);
        play(&mut g, 1, 0);
        assert!(g.e[g.p[0].board[1]].has(RUSH));
        let gong = g.p[1].board[0];
        g.damage(gong, 1);
        g.deaths().unwrap();
        g.flush().unwrap();
        assert_eq!(g.p[0].board.len(), 7);
        assert!(g.p[0].board[2..]
            .iter()
            .all(|&x| g.e[x].name() == "WON_079t2"));
    }
    #[test]
    fn artifacts_round_six_forge_stealth_cost_and_lifecycle() {
        let mut g = fixture(&["TTN_039"]);
        let h = g.p[0].hero;
        g.e[h].hp -= 8;
        g.apply([6, 1, 0, 2]).unwrap();
        play(&mut g, 1, 0);
        assert_eq!(g.e[h].hp, g.e[h].max - 2);
        assert_eq!(g.e[g.p[0].hand[0]].f.school, "holy");
        let mut g = fixture(&["TSC_020", "CORE_CS2_024"]);
        g.p[1].hand.clear();
        let b = g.gain(1, "CORE_CS2_029").unwrap();
        play(&mut g, 1, 0);
        assert_eq!((g.cost(0, g.p[0].hand[0]), g.cost(1, b)), (4, 2));
        let mut g = fixture(&[]);
        let spirit = g.spawn(0, "TRL_901", 0).unwrap();
        let beast = g.spawn(0, "CS2_120", 1).unwrap();
        g.flush().unwrap();
        assert_eq!((g.e[beast].atk, g.e[beast].hp), (3, 4));
        assert!(g.e[spirit].has(STEALTH));
        for _ in 0..2 {
            g.apply([1, 0, 0, 0]).unwrap();
        }
        assert!(!g.e[spirit].has(STEALTH));
        let fish = g.spawn(0, "REV_014", 2).unwrap();
        assert_eq!(g.targets(1, false), [12]);
        kill(&mut g, fish);
        assert_eq!(g.targets(1, false), [10, 11]);
        let mut g = fixture(&[]);
        g.spawn(0, "WW_827", 0).unwrap();
        g.apply([1, 0, 0, 0]).unwrap();
        assert_eq!(g.e[g.p[0].hand[0]].name(), "WW_816t");
    }
}
