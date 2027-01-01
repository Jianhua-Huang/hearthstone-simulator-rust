//! Compile editable card facts and menu rules into one read-only catalogue.
//! Only Cargo's OUT_DIR receives expanded menus and recipe identities.
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::PathBuf,
};
#[path = "catalog/assembly.rs"]
mod assembly;
type Id = &'static str;
type Menus = BTreeMap<String, Vec<Id>>;

fn rows(input: Id) -> impl Iterator<Item = Vec<Id>> {
    input
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .map(|s| s.split('\t').collect())
}
struct Card {
    id: Id,
    scope: Id,
    roles: u16,
    kind: Id,
    cost: i32,
    keywords: Id,
    tribes: Id,
}
impl Card {
    fn tribe(&self, tribe: &str) -> bool {
        self.tribes.split(',').any(|t| t == tribe || t == "all")
    }
    fn for_class(&self, slot: usize) -> bool {
        self.roles & (1 << slot) != 0
    }
    fn keyword(&self, k: &str) -> bool {
        self.keywords.split(',').any(|s| s == k)
    }
}
fn menu(m: &mut Menus, key: impl Into<String>, ids: impl IntoIterator<Item = Id>) {
    let key = key.into();
    let items: Vec<_> = ids.into_iter().collect();
    assert!(
        m.insert(key.clone(), items).is_none(),
        "duplicate pool {key}"
    );
}

fn main() {
    println!("cargo:rerun-if-changed=catalog");
    println!("cargo:rerun-if-changed=build.rs");
    let mut out = String::from("version\t1\n");
    let classes = include_str!("catalog/classes.tsv");
    let roles: Vec<_> = rows(classes)
        .filter(|r| r[0] == "class")
        .map(|r| r[1])
        .collect();
    for input in [
        classes,
        include_str!("catalog/properties.tsv"),
        include_str!("catalog/special.tsv"),
    ] {
        for line in input
            .lines()
            .filter(|s| !s.starts_with('#') && !s.is_empty())
        {
            writeln!(out, "{line}").unwrap();
            if line.starts_with("kazakus\t") {
                use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
                let v: Vec<_> = line.split('\t').collect();
                let template = v[2];
                for (k, &a) in v.iter().enumerate().skip(3) {
                    for &b in &v[k + 1..] {
                        let json = format!(r#"["potion-recipe-v1","{template}","{a}","{b}"]"#);
                        writeln!(
                            out,
                            "potion\t{a}\t{b}\tpotion:{}\t{template}",
                            B64.encode(json)
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    let mut cards = BTreeMap::new();
    for v in rows(include_str!("catalog/cards.tsv")) {
        assert_eq!(v.len(), 16, "{}", v[0]);
        let id = v[0];
        assert!(matches!(v[1], "standard" | "deck" | "extra"), "scope {id}");
        let mut mask = 0;
        if !matches!(v[2], "neutral" | "-") {
            for role in v[2].split(',') {
                let slot = roles
                    .iter()
                    .position(|&s| s == role)
                    .unwrap_or_else(|| panic!("class {id}: {role}"));
                mask |= 1 << slot;
            }
            writeln!(out, "card_roles\t{id}\t{mask}").unwrap();
        }
        if v[2].split(',').any(|class| class == "paladin") {
            writeln!(out, "paladin\t{id}").unwrap();
        }
        let card = Card {
            id,
            scope: v[1],
            roles: mask,
            kind: v[3],
            cost: v[4].parse().unwrap(),
            keywords: v[8],
            tribes: v[12],
        };
        writeln!(out, "rarity\t{}\t{id}", v[10]).unwrap();
        writeln!(
            out,
            "card\t{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            v[3],
            v[4],
            v[5],
            v[6],
            v[7],
            v[8],
            v[9],
            v[15],
            v[11],
            v[12],
            v[13],
            v[14],
            u8::from(v[2] == "neutral")
        )
        .unwrap();
        assert!(cards.insert(id, card).is_none(), "duplicate {id}");
    }
    for (tier, suffix) in [(1, ""), (2, "b"), (3, "c")] {
        for keyword in 4..=9 {
            for body in 10..=15 {
                let effect = match (body, tier) {
                    (10, 3) => "bar_079t10c".to_string(),
                    (11, _) => "BAR_079t11".to_string(),
                    _ => format!("BAR_079t{body}{suffix}"),
                };
                writeln!(out,"golem\tBAR_079_m{tier}\tBAR_079t{keyword}\t{effect}\tgolem:{tier}:{keyword}:{body}").unwrap();
            }
        }
    }
    for (base, suffix) in [("TTN_060t", ""), ("TTN_060t1", "t"), ("TTN_060t2", "t1")] {
        for key in [3, 4, 5, 6, 9] {
            for effect in [7, 8, 10, 12, 13] {
                writeln!(out,"runed\t{base}\tTTN_060t{key}\tTTN_060t{effect}{suffix}\truned:{base}:{key}:{effect}").unwrap();
            }
        }
    }
    let ids = cards
        .values()
        .filter(|c| c.scope != "extra")
        .map(|c| c.id)
        .collect::<Vec<_>>();
    writeln!(out, "roots\t{}", ids.join("\t")).unwrap();
    for r in rows(include_str!("catalog/construction.tsv")) {
        assert_eq!(r.len(), 4);
        assert!(ids.contains(&r[0]), "invalid rune card {}", r[0]);
        writeln!(out, "requires\t{}", r.join("\t")).unwrap();
    }

    let mut pools = Menus::new();
    for input in [
        include_str!("catalog/pools.tsv"),
        include_str!("catalog/historical.tsv"),
    ] {
        for v in rows(input) {
            if !matches!(v[0], "past_minion" | "wave") {
                for &id in &v[1..] {
                    assert!(cards.contains_key(id), "{}: unknown {id}", v[0]);
                }
            }
            menu(&mut pools, v[0], v[1..].iter().copied());
        }
    }
    let standard = cards.values().filter(|c| c.scope == "standard");
    let minions = standard.clone().filter(|c| c.kind == "minion");
    let spells = standard.clone().filter(|c| c.kind == "spell");
    macro_rules! pool {
        ($key:expr, $iter:expr) => {
            menu(&mut pools, $key, $iter.map(|c| c.id))
        };
    }
    pool!("toki_minions", minions.clone());
    pool!("any_spell", spells.clone());
    pool!("announcer", standard.clone().filter(|c| c.kind == "weapon"));
    let dh = roles.iter().position(|&r| r == "demon_hunter").unwrap();
    pool!(
        "instruments",
        standard
            .clone()
            .filter(|c| c.kind == "weapon" && c.for_class(dh))
    );
    pool!("sands", spells.clone().filter(|c| c.roles != 0));
    for key in ["old_beasts", "webspinner", "assembled_CORE_UNG_912"] {
        pool!(key, minions.clone().filter(|c| c.tribe("beast")));
    }
    for key in ["megafin", "prime_murlocs"] {
        pool!(key, minions.clone().filter(|c| c.tribe("murloc")));
    }
    let tiers: BTreeSet<_> = cards
        .values()
        .filter(|c| c.kind == "minion" && c.scope != "extra")
        .map(|c| c.cost)
        .collect();
    for cost in tiers {
        for key in ["cycle", "evolve", "wind"] {
            pool!(
                format!("{key}{cost}"),
                minions
                    .clone()
                    .filter(|c| c.cost == cost && (key != "wind" || c.id != "CATA_153"))
            );
        }
    }
    for (i, &role) in roles.iter().enumerate() {
        let n = i + 1;
        let own = standard.clone().filter(|c| c.for_class(i));
        let available = standard.clone().filter(|c| c.roles == 0 || c.for_class(i));
        let class_spells = own.clone().filter(|c| c.kind == "spell");
        let all_spells = available.clone().filter(|c| c.kind == "spell");
        pool!(format!("ungoro_path{n}"), available.clone());
        pool!(
            format!("amalgam{n}"),
            available.filter(|c| c.kind == "minion")
        );
        pool!(format!("opponent_class{n}"), own.clone());
        pool!(format!("elise{n}"), all_spells.clone());
        pool!(
            format!("key_spells{n}"),
            all_spells.clone().filter(|c| c.id != "JAIL_319")
        );
        pool!(format!("sands{n}"), class_spells.clone());
        if role == "mage" {
            pool!("toki_discover", all_spells);
            pool!("toki_generate", class_spells.clone());
            pool!("mage_spells", class_spells);
        } else if role == "priest" {
            pool!("moon_spell", class_spells);
            pool!("moon_minion", own.filter(|c| c.kind == "minion"));
        }
    }
    assembly::compile(&cards, &roles, &mut pools, &mut out);
    for (key, items) in pools {
        write!(out, "pool\t{key}").unwrap();
        let mut unique = BTreeSet::new();
        for id in items {
            assert!(unique.insert(id), "duplicate {id} in {key}");
            write!(out, "\t{id}:1").unwrap();
        }
        out.push('\n');
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.tsv");
    fs::write(path, out).unwrap();
}
