use super::combat::strike;
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "CS2_226" | "DMF_121" | "GIL_507" | "WW_342" | "ETC_035" | "GIL_130" | "KAR_037"
        | "SW_071" => Card::script(|g, Play { i, id, .. }| {
            if !g.living(i, id) {
                return Ok(());
            }
            let p = &g.p[i];
            let n = p.hand.len() as i32;
            let (a, h, flags) = match g.rule_name(id) {
                "CS2_226" => {
                    let n = p
                        .board
                        .iter()
                        .filter(|&&x| x != id && g.e[x].f.kind == "minion")
                        .count() as i32;
                    (n, n, 0)
                }
                "DMF_121" => {
                    let n = p.hand.iter().filter(|&&x| g.e[x].f.kind == "spell").count() as i32;
                    (n, n, 0)
                }
                "GIL_507" => (0, n, 0),
                "WW_342" => (n, 0, 0),
                "ETC_035" if g.minions(i).iter().all(|&x| x == id) => (2, 2, RUSH),
                "GIL_130" if p.deck.iter().all(|&x| g.e[x].f.cost % 2 == 1) => (2, 2, 0),
                "KAR_037" if !p.secrets.is_empty() => (1, 1, TAUNT),
                "SW_071" if g.e[p.hero].hp <= 15 => (2, 4, TAUNT),
                _ => return Ok(()),
            };
            g.buff(id, a, h);
            g.e[id].flags |= flags;
            Ok(())
        }),
        "DAL_546" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                let e = &g.e[x];
                if x != id && !e.silent && (e.f.cry || e.extra().held_cry.is_some()) {
                    let y = g.gain(i, e.name())?;
                    g.e[y].copied = true;
                }
            }
            Ok(())
        }),
        "SW_086" => Card::script(|g, Play { i, .. }| {
            for x in g.minions(i) {
                if g.e[x].tribe("demon") {
                    g.buff(x, 2, 2);
                }
            }
            Ok(())
        })
        .hand(HandAction::Trade),
        "GIL_565" => Card::play(Grant(DRAIN)).when(Condition::HeroDamaged),
        "DAL_539" => Card::script(strike::<4>)
            .target(Target::ExpensiveSpellCharacter)
            .when(Condition::HoldingBigSpell),
        "ULD_293" => Card::script(|g, play| {
            if !g.p[play.i].secrets.is_empty() {
                strike::<6>(g, play)?;
            }
            Ok(())
        })
        .target(Target::SecretCharacter),
        "GIL_547" | "ICC_088" => Card::default(), // combat damage and attack rewards
        "GVG_063" | "SCH_618" => Card::default(), // friendly deaths while in hand
        "GDB_235" => Card::default().on(AfterAttack, AdditionalAttackOthers),
        "ICC_858" => Card::default().on(FriendlyShieldLost, BuffSelf(2, 0)),
        "DAL_749" => Card::default().on(Death, ReturnVillain),
        "TSC_827" => Card::default().on(SpellFinish, Slitherspear),
        _ => return Option::None,
    })
}
