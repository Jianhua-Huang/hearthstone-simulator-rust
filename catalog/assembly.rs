//! Menus and orientations derive from the same fragments used for battle.
use super::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};

struct Part<'a> {
    card: &'a Card,
    prefix: &'a [Id],
    suffix: &'a [Id],
    timings: Vec<Id>,
    accepts: Vec<Id>,
    passive: bool,
}
impl Part<'_> {
    fn accepts(&self, prefix: &Part) -> bool {
        prefix.timings.iter().all(|t| self.accepts.contains(t))
    }
    fn same_prefix(&self, other: &Part, power: bool) -> bool {
        // Static extensions (limbs, fixed battlecries and auras) are donor-specific.
        if self.prefix[7] == "1"
            || other.prefix[7] == "1"
            || self.prefix[1].contains("colossal")
            || other.prefix[1].contains("colossal")
        {
            return self.card.id == other.card.id;
        }
        // Passive powers discard printed keywords.
        self.prefix[0] == other.prefix[0]
            && (power || self.prefix[1] == other.prefix[1])
            && self.prefix[2..] == other.prefix[2..]
    }
}

fn identity(a: Id, b: Id, half: &str, power: bool) -> String {
    let json = format!(
        r#"{{"half":"{half}","primary_card_id":"{a}","secondary_card_id":"{b}","version":"assemble-face-v1"}}"#
    );
    let id = format!("assemble:{}", B64.encode(json));
    if !power {
        return id;
    }
    let json = format!(
        r#"{{"minion_card_id":"{id}","template_card_id":"BE_004p","version":"assembled-passive-power-v1"}}"#
    );
    format!("assemble-power:{}", B64.encode(json))
}

pub(super) fn compile(
    cards: &BTreeMap<Id, Card>,
    roles: &[Id],
    pools: &mut Menus,
    out: &mut String,
) {
    let rows: Vec<_> = rows(include_str!("fragments.tsv")).collect();
    let mut donors = BTreeMap::new();
    for v in &rows {
        assert_eq!(v.len(), 15, "fragment {}", v[0]);
        let card = &cards[v[0]];
        assert!(card
            .id
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'_'));
        let timings = match v[1] {
            "battlecry_deathrattle" => vec!["battlecry", "deathrattle"],
            "battlecry_combo_deathrattle" => vec!["battlecry", "combo", "deathrattle"],
            "on_play_deathrattle" => vec!["on_play", "deathrattle"],
            "on_play_prefix_deathrattle" => vec!["on_play"],
            timing => vec![timing],
        };
        let fragment = Part {
            card,
            prefix: &v[1..10],
            suffix: &v[10..13],
            timings,
            accepts: v[13].split(',').collect(),
            passive: v[14] == "1",
        };
        assert!(donors.insert(card.id, fragment).is_none());
        writeln!(out, "fragment\t{}", v[..13].join("\t")).unwrap();
    }
    let mut emitted = BTreeSet::new();
    let mut pairs = |key: &str, primary: &[Id], eligible: &[Id], menus: &mut Menus| {
        let power = key == "rajh";
        let label = if power { "power_recipe" } else { "recipe" };
        for &a in primary {
            let first = &donors[a];
            let cost = first.card.cost;
            let mut seconds = Vec::new();
            for &b in eligible {
                let second = &donors[b];
                let other = second.card.cost;
                if key.starts_with("heavy") {
                    if other < 5 {
                        continue;
                    }
                } else if !(if matches!(cost, 9 | 10) { 8 } else { cost }..=cost + 2)
                    .contains(&other)
                {
                    continue;
                }
                let top = !first.same_prefix(second, power) && first.accepts(second);
                let bottom = first.suffix != second.suffix && second.accepts(first);
                if !top && !bottom {
                    continue;
                }
                seconds.push(b);
                if !emitted.insert((power, a, b)) {
                    continue;
                }
                write!(out, "{label}\t{a}\t{b}").unwrap();
                for (half, ok) in [("top", top), ("bottom", bottom)] {
                    if ok {
                        write!(out, "\t{half}\t{}", identity(a, b, half, power)).unwrap();
                    }
                }
                out.push('\n');
            }
            menu(menus, format!("{key}.{a}"), seconds);
        }
    };
    let mut menus = Menus::new();
    let mage = roles.iter().position(|&r| r == "mage").unwrap();
    for (i, _) in roles.iter().enumerate() {
        let n = i + 1;
        let own = |c: &Card| c.roles == 0 || c.for_class(i);
        let all = donors.values().map(|d| d.card);
        let primary = all.clone().filter(|c| c.kind == "minion");
        let regular = primary.clone().filter(|c| own(c));
        let eligible: Vec<_> = all.filter(|c| own(c)).map(|c| c.id).collect();
        for (name, group) in [
            ("assemble", "a"),
            ("mismatch", "heavy"),
            ("mage", "thaw"),
            ("BE_702.", "other"),
        ] {
            let ids: Vec<_> = primary
                .clone()
                .filter(|c| match group {
                    "heavy" => own(c) && c.cost <= 3,
                    "thaw" => c.for_class(mage),
                    "other" => !own(c),
                    _ => own(c),
                })
                .map(|c| c.id)
                .collect();
            pairs(&format!("{group}{n}"), &ids, &eligible, &mut menus);
            menu(&mut menus, format!("{name}{n}"), ids);
        }
        for name in [
            "mech", "chisel", "BE_044.", "BE_262.", "BE_851.", "BE_229.", "BE_571.",
        ] {
            let ids = regular
                .clone()
                .filter(|c| match name {
                    "mech" => c.tribe("mech"),
                    "chisel" => c.keyword("taunt"),
                    "BE_044." => c.cost == 4,
                    "BE_262." => c.cost == 1,
                    "BE_851." => c.tribe("beast"),
                    "BE_229." => donors[c.id].timings.contains(&"end_turn"),
                    "BE_571." => donors[c.id].timings.contains(&"deathrattle"),
                    _ => unreachable!(),
                })
                .map(|c| c.id);
            menu(&mut menus, format!("{name}{n}"), ids);
        }
    }
    let possible: Vec<_> = donors
        .values()
        .filter(|p| p.passive)
        .map(|p| p.card.id)
        .collect();
    let primary: Vec<_> = possible
        .iter()
        .copied()
        .filter(|c| cards[c].kind == "minion")
        .collect();
    pairs("rajh", &primary, &possible, &mut menus);
    menu(&mut menus, "rajh", primary);
    // 37.0.2 removed these components from offers. Retain compiled identities
    // so existing cards, old replays and saved models can still resolve them.
    for ids in menus.values_mut() {
        ids.retain(|&id| {
            !matches!(
                id,
                "TIME_720" | "TLC_220" | "MEND_801" | "CORE_RLK_121" | "CORE_SW_047"
            )
        });
    }
    for (k, v) in menus {
        menu(pools, k, v);
    }
}
