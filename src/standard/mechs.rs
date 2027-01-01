//! Original Mech offers. Magnetic material is attached to the host, while
//! construction consumes only the printed component of a dead Starship Piece.
use super::*;
pub(super) const TYPES: [Name; 12] = [
    "draenei",
    "undead",
    "murloc",
    "demon",
    "mech",
    "elemental",
    "beast",
    "totem",
    "pirate",
    "dragon",
    "quilboar",
    "naga",
];
pub(super) fn definition(c: Name) -> Option<Card> {
    use Effect::*;
    use Window::*;
    Some(match c {
        "BOT_537" => Card::default().on(Death, SummonAtSource("BOT_537t")),
        "BOT_548" | "BOT_020" | "BOT_563" | "BOT_906" | "BOT_911" | "DEEP_015" | "MIS_918"
        | "MIS_918t" => Card::default(),
        "TTN_852" => Card::default().on(AfterAttack, BuffRandomHand(1, 1)),
        "TTN_906" => Card::default().on(Death, ReturnMagnets),
        "ETC_321" => Card::default().on(Death, AnnoyTrio),
        "GVG_062" => Card::default().on(MechSummoned, Grant(SHIELD)),
        "DRG_225" => Card {
            aura: Aura::TribalAttack("mech"),
            ..Card::play(SummonMany("DRG_225t", 2))
        },
        "SC_412" => Card {
            friendly_attack: 1,
            ..Card::default()
        },
        "SC_412t" => Card {
            friendly_attack: 2,
            ..Card::default()
        },
        "SC_401" => Card::script(|g, Play { i, .. }| {
            g.p[i].launch_discount += 2;
            Ok(())
        }),
        "GDB_466" => Card::default(), // attached on death, resolved at launch
        "SC_405" => Card::script(|g, Play { i, id, .. }| {
            g.capacitor(i, id);
            Ok(())
        }),
        "JAM_010" => Card::default().on(End, Summon("CS2_101t")),
        "ULD_217" => Card::default().on(End, MummyAttack),
        "NX2_022" => Card::script(|g, Play { i, id, .. }| {
            if g.living(i, id) && g.p[i].hand.iter().any(|&x| g.e[x].tribe("mech")) {
                g.e[id].flags |= WIND;
            }
            Ok(())
        }),
        "NX2_023" => Card::script(|g, Play { i, id, .. }| {
            if g.p[i].deck.iter().all(|&x| !g.e[x].f.neutral) {
                draws::Group::start(g, i, id, TYPES.len() as u8, draws::Reward::Typed)?;
            }
            Ok(())
        }),
        "YOG_510" => Card::default().on(Death, Security),
        "TSC_083" => Card::play(Dredge),
        "TSC_059" => Card::script(|g, Play { i, id, .. }| {
            for x in g.minions(i) {
                if x != id && g.e[x].tribe("mech") {
                    g.e[x].flags |= SHIELD | TAUNT;
                }
            }
            Ok(())
        }),
        "WORK_002" => Card::script(|g, Play { i, .. }| {
            let targets = g
                .minions(i)
                .into_iter()
                .filter(|&x| g.attack(i, x) == 1)
                .collect::<Vec<_>>();
            for x in targets {
                g.buff(x, 1, 1);
            }
            Ok(())
        }),
        _ => return Option::None,
    })
}

impl Duel {
    pub(super) fn magnetic_host(&self, i: Seat, id: Id, pos: usize) -> Option<Id> {
        let name = self.e[id].name();
        if !self.e[id].f.magnetic || self.e[id].silent {
            return None;
        }
        let &x = self.p[i].board.get(pos)?;
        let e = &self.e[x];
        (e.f.kind == "minion"
            && e.hp > 0
            && e.dormant == 0
            && (e.tribe("mech")
                || name == "DEEP_015" && e.tribe("undead")
                || name == "TTN_087" && e.tribe("beast")))
        .then_some(x)
    }
    pub(super) fn attach_magnet(&mut self, i: Seat, id: Id, host: Id) {
        let e = &self.e[id];
        let (a, h, flags, c) = (e.atk, e.hp, e.flags, e.name());
        self.p[i].grave.push(id);
        self.e[host].extra_mut().magnets.push(c);
        if let Some((Window::Death, body)) = self.e[id].f.card.trigger {
            self.e[host].extra_mut().granted_rattles.push(body);
        }
        if c == "TTN_923" && !self.e[host].has(STEALTH) {
            self.e[host].hide_until_start = true;
        }
        self.e[host].flags |= flags;
        self.buff(host, a, h);
        let n = self.p[i]
            .board
            .iter()
            .filter(|&&x| {
                self.e[x].name() == "TTN_732"
                    && !self.e[x].silent
                    && self.living(i, x)
                    && self.e[x].dormant == 0
            })
            .count() as i64;
        if n > 0 {
            self.buff(host, n, n);
        }
        self.refresh_team(i);
    }
    fn capacitor(&mut self, i: Seat, id: Id) {
        let n = self.minions(i).into_iter().filter(|&x| x != id).count() as i64;
        self.buff(id, n, n);
    }
    pub(super) fn contribute(&mut self, i: Seat, id: Id, k: usize) -> Checked {
        if self.e[id].silent || !book().subtypes["STARSHIP_PIECE"].contains(self.e[id].name()) {
            return Ok(());
        }
        let x = if let Some(x) = self.construction(i) {
            x
        } else {
            let c = book()
                .ship_bodies
                .get(self.class_name(i))
                .copied()
                .unwrap_or(book().ship_bodies["neutral"]);
            let x = self.alloc(c)?;
            self.e[x].entered = self.turn;
            // Inactive construction occupies a slot but cannot be chosen,
            // attacked, awakened, or counted as a living minion.
            self.e[x].dormant = INDEFINITE_DORMANCY;
            let pos = k.min(self.p[i].board.len());
            self.p[i].board.insert(pos, x);
            x
        };
        let part = self.e[id].f;
        let (a, h) = (part.atk, part.hp);
        let e = &mut self.e[x];
        e.extra_mut().ship_parts.push(part.name);
        e.atk += a;
        e.hp += h;
        e.max += h;
        Ok(())
    }
    pub(super) fn construction(&self, i: Seat) -> Option<Id> {
        self.p[i]
            .board
            .iter()
            .copied()
            .find(|&x| self.e[x].building())
    }
    pub(super) fn launch(&mut self, i: Seat, id: Id) -> Checked {
        let fee = self.p[i].launch_fee();
        if !self.e[id].building() || self.p[i].mana < fee {
            return Err(5);
        }
        self.pay(i, fee);
        self.deploy_ship(i, id)
    }
    pub(super) fn deploy_ship(&mut self, i: Seat, id: Id) -> Checked {
        let k = self.p[i].board.iter().position(|&x| x == id).ok_or(5)?;
        self.p[i].launch_discount = 0;
        self.p[i].launches += 1;
        for &x in self.p[i].hand.iter().chain(&self.p[i].deck) {
            self.e[x].upgrade_after_launch();
        }
        let abilities = self.e[id].extra().ship_parts.clone();
        self.p[i]
            .extra_mut()
            .launched_ships
            .push((self.e[id].name(), abilities.clone()));
        self.p[i].board.remove(k);
        self.launch_material(i, id, k, abilities)
    }
    pub(super) fn launch_material(
        &mut self,
        i: Seat,
        id: Id,
        k: usize,
        mut abilities: Vec<Name>,
    ) -> Checked {
        self.e[id].assemble_ship(&abilities);
        abilities.retain(|c| matches!(*c, "SC_405" | "SC_406" | "SC_409" | "GDB_466"));
        self.summon(i, id, k)?;
        self.rng.shuffle(&mut abilities);
        for part in abilities {
            match part {
                "SC_405" => self.capacitor(i, id),
                "SC_406" | "SC_409" => {
                    self.perform(i, id, book().faces[part].card.play, usize::MAX)?
                }
                "GDB_466" => {
                    self.copy_current(i, id, usize::MAX)?;
                }
                _ => return Err(5),
            }
        }
        self.deaths()
    }
}
impl Side {
    pub(super) fn launch_fee(&self) -> i32 {
        (5 - self.launch_discount).max(0)
    }
}
impl Piece {
    // Rebuild only the printed material. Launch-only effects never run on a bounce.
    pub(super) fn assemble_ship(&mut self, parts: &[Name]) {
        if parts.is_empty() {
            return;
        }
        let mut stats = (0, 0);
        for &c in parts {
            let part = book().faces[c];
            stats.0 += part.atk;
            stats.1 += part.hp;
            self.flags |= part.flags;
            if let Some((Window::Death, body)) = part.card.trigger {
                self.extra_mut().granted_rattles.push(body);
            }
        }
        self.imprint_growth(Some(stats));
        if self.extra().ship_parts.is_empty() {
            self.extra_mut().ship_parts.extend_from_slice(parts);
        }
    }
    pub(super) fn component_count(&self, c: Name) -> usize {
        if self.silent || self.dormant > 0 || self.hp <= 0 {
            return 0;
        }
        usize::from(self.name() == c)
            + self
                .extra()
                .ship_parts
                .iter()
                .filter(|&&part| part == c)
                .count()
    }
    pub(super) fn building(&self) -> bool {
        self.dormant == INDEFINITE_DORMANCY && !self.extra().ship_parts.is_empty()
    }
    pub(super) fn upgrade_after_launch(&mut self) {
        if self.silent {
            return;
        }
        match self.name() {
            "SC_412" => self.upgrade_hand("SC_412t", 0),
            "SC_413" => self.upgrade_hand("SC_413t", 0),
            "SC_414" => self.upgrade_hand("SC_414t", 0),
            _ => {}
        }
    }
}
