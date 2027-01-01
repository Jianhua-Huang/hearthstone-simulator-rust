//! Equipment-specific play effects. Attack rewards live in attacks.rs.
use super::*;

// Both rolls precede the first replacement. The opponent's equip and
// the original weapon's bonus must wait for earlier deathrattles.
pub(super) fn announce(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    let rolls = g.pick("announcer", 2, true)?;
    let [own, other] = rolls[..] else {
        return Err(5);
    };
    g.perform(i, id, Effect::Equip(own), usize::MAX)?;
    let weapon = g.p[i].weapon;
    g.reactions
        .push_back(Reaction::Effect(1 - i, id, Effect::Equip(other)));
    if g.rule_name(id) != "GVG_119" {
        g.reactions.push_back(Reaction::AnnouncerBonus(i, weapon));
    }
    Ok(())
}

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let death = |body| Card::default().on(Death, body);
    Some(match name {
        "AT_029" | "CS2_221" | "JAM_016" => Card::default(), // equip, continuous attack, intrinsic cost
        "GDB_333" => death(NextWeapon),
        "NEW1_024" => Card::play(ImproveWeapon),
        "SCH_425" => Card::default().on(Declared, ImproveWeapon),
        "BAR_318" | "BAR_321" | "ICC_221" | "UNG_823" => Card::script(|g, Play { i, id, .. }| {
            let w = g.p[i].weapon;
            if w == 0 {
                return Ok(());
            }
            match g.e[id].name() {
                "BAR_318" => g.e[w].extra_mut().weapon_rewards.push(Draw(1)),
                "BAR_321" => {
                    g.e[w].atk += 1;
                    g.e[w].immune_weapon = true;
                }
                "ICC_221" => g.e[w].extra_mut().drain_turn = Some(g.turn),
                "UNG_823" => g.e[w].flags |= POISON,
                _ => return Err(5),
            }
            Ok(())
        }),
        "BE_055" => Card::script(|g, Play { i, id, .. }| {
            let options = g.pick(&format!("hammer{}", g.role(i) + 1), 3, false)?;
            g.names(Choice::Hammer, id, options);
            Ok(())
        }),
        "BE_055t" => Card::default(),
        "TLC_516" => Card::script(
            |g,
             Play {
                 i,
                 id,
                 repeat_cry,
                 hand_neighbors,
                 ..
             }| {
                let name = g.pick(&format!("weaponsmith{}", g.role(i) + 1), 1, true)?[0];
                let weapon = g.gain(i, name)?;
                let last =
                    repeat_cry || !(g.e[id].double_cry || g.repeats(i, Aura::RepeatBattlecry));
                if hand_neighbors.is_some() && g.e[id].combo_active && last {
                    // A second Battlecry does not confer a second Combo.
                    let n = 2;
                    g.reactions.push_back(Reaction::ComboWeapon(
                        i,
                        weapon,
                        g.e[weapon].residence,
                        n,
                    ));
                }
                Ok(())
            },
        ),
        "EDR_812" => Card::script(|g, Play { id, .. }| {
            if let Some(c) = g.e[id].extra_mut().stored.take() {
                g.e[id].atk += i64::from(book().unholy.contains(c));
                g.e[id].dur += i32::from(book().blood.contains(c));
            }
            Ok(())
        }),
        "CORE_TRL_111" => Card::script(|g, Play { i, id, .. }| {
            if g.minions(i)
                .iter()
                .any(|&x| g.e[x].hp > 0 && g.e[x].tribe("beast"))
            {
                g.e[id].dur += 1;
            }
            Ok(())
        }),
        "END_012" => Card::script(|g, Play { id, .. }| {
            g.e[id].entered = g.turn;
            Ok(())
        }),
        "CORE_GVG_059" => Card::play(Coghammer),
        "FIR_922" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i]
                .hand
                .iter()
                .any(|&x| g.e[x].f.kind == "minion" && g.e[x].has_gift())
            {
                g.e[id].atk += 3;
            }
            Ok(())
        }),
        "DINO_408" => Card::script(|g, Play { i, .. }| {
            if let Some(&x) = g.p[i].hand.first() {
                g.shuffle_hand_card(i, i, x, false);
            }
            Ok(())
        })
        .on(Death, Draw(2)),
        "CATA_580" => Card::script(|g, Play { i, id, .. }| g.herald(i, id)),
        "JAIL_503" => death(Draw(1)),
        "TLC_EVENT_402" => death(DestroyAll),
        "CATA_472" => death(RandomEnd),
        "MEND_803" => Card::play(RecruitBonus(1, 1)),
        "CORE_DAL_720" => death(ReturnDiscounted),
        "JAIL_380" => death(DrawAddedSpell),
        "TIME_444" => death(GainRandom("past_demon")),
        "BE_000" => Card::default(),
        "EDR_525" => Card::script(
            |g,
             Play {
                 both, id, first, ..
             }| {
                let e = &mut g.e[id];
                if first || both {
                    e.flags |= POISON;
                }
                if !first || both {
                    e.extra_mut().granted_rattles.push(EnemyDamage(2, true));
                }
                Ok(())
            },
        )
        .target(Target::ChooseUpper),
        "BE_227" => Card::default().on(End, ShadowFatigue),
        _ => return Option::None,
    })
}
