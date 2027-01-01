use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    let trigger = |window, body| Card::default().on(window, body);
    let burst = |body| Card {
        spellburst: body,
        ..Card::default()
    };
    Some(match name {
        "BRM_028" | "WON_133" => trigger(End, DiscountAllHand),
        "DAL_548" => trigger(Start, AddSpellPower(2)),
        "DRG_057" => trigger(Start, BuffSelf(0, 1)),
        "DRG_078" => trigger(Start, AllDamage(5)),
        "OG_271" => trigger(Start, DoubleAttack),
        "OG_200" => trigger(Start, SetAttackSeven),
        "JAM_001" => trigger(End, DrawSecret),
        "VAC_446" => trigger(End, BuffIdle),
        "SW_319" => trigger(Start, Draw(1)),
        "TRL_516" => trigger(Start, SacrificeArmor),
        "EX1_572" => trigger(End, TwoDreams),
        "ICC_029" => trigger(End, RandomAttackThree),
        "RLK_607" => trigger(End, DiscardOpponentSpell),
        "ULD_270" => trigger(End, HealWounded(5)),
        "CFM_060" => trigger(SpellFinish, BuffSelf(2, 0)),
        "SCH_400" => trigger(SpellFinish, AddSpellPower(1)),
        "GDB_860" => burst(DoubleAttack),
        "GDB_454" => burst(SilenceSelf).on(Death, HealOpponent(6)),
        "YOP_020" => burst(HitFrozen),
        "CFM_759" => trigger(Death, DrawIfTwoAttack),
        "GIL_640" => trigger(OwnDraw, BuffSelf(1, 1)),
        "GIL_645" => Card::script(|g, Play { i, .. }| {
            if g.p[i].previous_elementals > 0 {
                g.draw(i);
            }
            Ok(())
        }),
        "GIL_905" => Card::script(|g, Play { id, .. }| {
            if g.turn_deaths > 0 {
                g.e[id].flags |= POISON;
            }
            Ok(())
        }),
        "BRM_031" => Card::default(), // needs the original draw material
        "LOOT_231" => trigger(HandCast, ArmorFromSpellCost),
        "CFM_669" => trigger(OpponentSpellStart, Gain("GAME_005")),
        "BAR_020" | "BAR_021" | "BAR_073" | "BAR_843" | "BAR_896" => Card::default(),
        "UNG_060" | "BOT_093" | "GDB_852" | "CFM_811" | "BT_128" | "DRG_318" => {
            Card::script(draw_reward)
        }
        _ => return Option::None,
    })
}

fn draw_reward(g: &mut Duel, Play { i, id, .. }: Play) -> Checked {
    use draws::Reward;
    let (count, reward) = match g.rule_name(id) {
        "UNG_060" => (1, Reward::CopyOwn),
        "BOT_093" if g.p[i].previous_elementals > 0 => (1, Reward::CopyOwn),
        "BOT_093" => return g.draw_sequence(i, 1),
        "GDB_852" => (1, Reward::DiscountKind("spell", 1)),
        "CFM_811" => (2, Reward::DiscountKind("minion", 2)),
        "BT_128" => (3, Reward::DiscardMinions),
        "DRG_318" => (1, Reward::DragonCrystal),
        _ => return Err(5),
    };
    draws::Group::start(g, i, id, count, reward)
}
