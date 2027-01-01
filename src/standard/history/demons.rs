//! Creatures available from the historical demon pool. Pulls preserve the original entity.
use super::*;

pub(super) fn definition(name: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match name {
        "AT_021" | "WON_099" => Card::default().on(Discarded, BuffSelf(2, 1)),
        "KAR_089" => Card::default().on(Discarded, Draw(1)),
        "AT_023" => Card::default().on(ManualPower, DestroyOneEach),
        "BT_486" => Card::default().on(End, RecruitDemon),
        "CFM_900" => Card::default().on(OtherSummoned, OwnHeroDamage(5)),
        "FP1_022" => Card::default().on(Death, RecruitHandDemon),
        "ICC_218" => Card::default().on(Damaged, DiscardRandom),
        "LEG_CS3_017" => Card::play(HeroAttack(3)).when(Condition::Outcast),
        "MIS_911" => Card::default().on(HeroAttacked, Summon("MIS_911")),
        "SW_084" => Card::default().on(Declared, OwnHeroDamage(2)),
        "SW_459" => Card::default().on(AfterAttack, BuffBeasts),
        "VAC_927" => Card::default().on(PirateAttack, HeroAttack(1)),
        "VAC_930" => Card::default().on(Declared, HeroAttack(5)),
        "WW_042" => Card::default().on(End, DestroyBottom(3)),
        "ETC_398" => Card {
            aura: Aura::HeroLifesteal,
            ..Card::default()
        },
        "BT_487" | "YOP_002" | "RLK_212" => Card::default(), // attack and damage windows
        "DAL_185" | "DAL_561" => Card::default(),            // draw and in-hand death watchers
        "DMF_226" | "SW_037" | "SW_092" | "YOD_032" => Card::default(), // intrinsic prices
        "SW_043" => Card::script(|g, Play { i, .. }| {
            if let Some(x) =
                g.tutor_matching(i, false, |e| e.f.kind == "spell" && e.f.school == "fel")
            {
                g.e[x].discount += 2;
            }
            Ok(())
        }),
        "TOY_526" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) {
                g.combat(i, id, g.p[i].hero)?;
            }
            Ok(())
        }),
        "EX1_304" => Card::script(|g, Play { i, id, .. }| {
            if let Some(pos) = g.p[i].board.iter().position(|&x| x == id) {
                let (mut attack, mut health) = (0, 0);
                for x in g.neighbors(i, pos) {
                    if x != 0 && g.living(i, x) && g.e[x].f.kind == "minion" && g.e[x].dormant == 0
                    {
                        attack += g.attack(i, x);
                        health += g.e[x].hp;
                        g.destroy_by(id, x);
                    }
                }
                g.buff(id, attack, health);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}
