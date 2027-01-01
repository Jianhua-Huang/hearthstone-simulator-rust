use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let death = |body| Card::default().on(Death, body);
    let aura = |aura| Card {
        aura,
        ..Card::default()
    };
    use super::wave::Ability;
    Some(match name {
        "BRM_014" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].hand.is_empty() && g.living(i, id) {
                g.buff(id, 3, 3);
            }
            Ok(())
        }),
        "GDB_840" => death(Historical(Ability::AlienEgg)),
        "GDB_840t" => Card::default(),
        "ETC_833" => Card::default().on(SpellFinish, Historical(Ability::LowestDamage(1))),
        "TOY_642" => Card::play(Historical(Ability::LowestDamage(3)))
            .on(Death, Historical(Ability::LowestDamage(3))),
        "NX2_024" => death(OwnHeroDamage(4)),
        "OG_221" => death(ShieldAlly),
        "UNG_032" => death(CopyEnemyDeckCard),
        "TRL_505" => death(DiscountHeldBeast),
        "ETC_104" => death(Pass(Passing::Crowd, 1)),
        "DMF_734" | "RLK_653" => death(PassSummon(name)),
        "CFM_667" => Card::script(strike::<5>)
            .target(Target::EnemyIfAny)
            .on(Death, OwnHeroDamage(5)),
        "AV_131" => Card::script(strike::<3>)
            .target(Target::Character)
            .on(HonorableKill, BuffSelf(3, 3)),
        "AV_121" => Card::default().on(HonorableKill, BuffSelf(2, 0)),
        "AV_215" => Card::default().on(HonorableKill, Grant(WIND)),
        "AV_313" => Card::play(EnemyDamage(1, false)), // capture attack before each lethal hit
        "TRL_506" => Card::default().on(Overkill, BuffSelf(5, 0)),
        "TRL_521" => Card::default().on(Overkill, Summon("TRL_521")),
        "TRL_327" => aura(Aura::RushImmunity),
        "TRL_502" => Card::default().on(FriendlyDeath, ShuffleDeadForOne),
        "ETC_355" => Card::default().on(ArmorGained, ExtraArmor),
        "UNG_085" => aura(Aura::MinionTax(2)),
        "CS2_227" => aura(Aura::MinionTax(3)),
        "REV_837" => aura(Aura::GlobalMinionTax),
        "RLK_207" => Card::script(|g, Play { i, .. }| {
            g.add_price(i, Price::NextOutcast);
            Ok(())
        })
        .when(Condition::Outcast),
        "DMF_519" | "ICC_910" => Card::script(|g, Play { i, id, t, .. }| {
            if t != 0 {
                g.ability_damage(
                    i,
                    id,
                    t,
                    (g.p[i].played - 1) * if g.e[id].name() == "ICC_910" { 2 } else { 1 },
                );
            }
            Ok(())
        })
        .when(Condition::Combo)
        .target(Target::ComboMinion),
        _ => return Option::None,
    })
}

pub(super) fn strike<const N: i32>(g: &mut Duel, Play { i, id, t, .. }: Play) -> Checked {
    if t != 0 {
        g.ability_damage(i, id, t, N);
    }
    Ok(())
}
