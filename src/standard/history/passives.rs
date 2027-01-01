use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let trigger = |w, e| Card::default().on(w, e);
    let aura = |aura| Card {
        aura,
        ..Card::default()
    };
    Some(match name {
        "AT_028" => Card::play(BuffSelf(4, 0)).when(Condition::Combo),
        "AT_090" => trigger(ManualPower, BuffOthers),
        "AT_119" => trigger(ManualPower, BuffSelf(2, 2)),
        "AT_127" => trigger(ManualPower, GainRandom("any_spell")),
        "CFM_685" => Card::play(BuffRandomHand(5, 5)),
        "DAL_039" | "REV_251" => trigger(Death, RandomDestroy),
        "LOOT_306" => trigger(Death, RecruitDemon),
        "GVG_086" => trigger(ArmorGained, BuffSelf(1, 0)),
        "GIL_655" => trigger(AllyAttack, BuffSelf(1, 0)),
        "GVG_106" => trigger(FriendlyMechDeath, BuffSelf(2, 2)),
        "UNG_079" => trigger(AfterAttack, FreezeSelf),
        "UNG_049" => Card {
            attack_bonus: cards::AttackBonus::EnemyTurn(3),
            ..Card::default()
        },
        "LOE_061" => trigger(Death, SentinelBuff),
        "LOE_003" => Card::play(ClassDiscover("coil")),
        "ONY_035" => Card::script(|g, Play { i, id, .. }| {
            g.reactions
                .push_back(Reaction::Effect(i, id, RandomDestroy));
            g.reactions
                .push_back(Reaction::Effect(i, id, DiscardRandom));
            Ok(())
        }),
        "ICC_450" => Card::script(|g, Play { i, id, .. }| {
            let n = g
                .all()
                .into_iter()
                .filter(|&x| g.e[x].hp < g.e[x].max)
                .count() as i64;
            if g.living(i, id) {
                g.buff(id, n, n);
            }
            Ok(())
        }),
        "UNG_064" => Card::script(|g, Play { id, t, .. }| {
            if t != 0 {
                g.destroy_by(id, t);
            }
            Ok(())
        })
        .target(Target::ComboMinion)
        .when(Condition::Combo),
        "GDB_116" => Card {
            spellburst: ShuffleHeld,
            ..Card::play(ShuffleHeld).when(Condition::Outcast)
        },
        "GDB_469" => aura(Aura::CopyReborn),
        "LOOT_329" => trigger(PlayedBonus, CopyPlayed),
        "GDB_841" => aura(Aura::CopyDiscovery),
        "DS1_178" => aura(Aura::BeastCharge),
        "DMF_708" => aura(Aura::HeroWindAttack),
        "ULD_179" => aura(Aura::TauntAttack),
        "OG_209" | "WON_336" => aura(Aura::SpellDrain),
        "RLK_541" => aura(Aura::RepeatArcane),
        "CFM_333" | "BT_731" => Card::default(), // combat hit, and damage event
        "EX1_564" => Card::script(|g, Play { id, i, t, .. }| {
            if g.living(i, id) && t != 0 {
                g.transform_material(id, g.e[t].name(), Some(t))?;
            }
            Ok(())
        })
        .target(Target::AnyMinionIfAvailable),
        "TOY_820" => trigger(End, DestroyWeaker),
        "DRG_082" => Card::script(|g, Play { i, .. }| {
            let w = std::mem::take(&mut g.p[1 - i].weapon);
            if w != 0 {
                let old = g.install_weapon(i, w);
                g.retire_weapon(i, old);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
