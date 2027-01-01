"""Visible-prefix archive reader. Never consume a label, legal list or result here."""
from collections import Counter, defaultdict
import contextlib
from copy import deepcopy
from dataclasses import dataclass
from functools import lru_cache
import csv
import json
from pathlib import Path
import random
import re

from .bridge import card_index_tsv

HISTORY = "history[turn,side,event,entity,card_id,target,origin,extra?]"
CARDS = "cards[name,type,race,cost,atk,hp,text]"
RANGES = "remaining[id,initial,min,max]"
KINDS = dict(play=3, attack=4, draw=5, gain=6, return_=7, summon=8, death=9,
             secret=14, choice=17, power=18, location=19)
FLAGS = ("TAUNT", "RUSH", "WINDFURY", "DIVINE_SHIELD", "REBORN", "CHARGE",
         "LIFESTEAL", "POISONOUS", "STEALTH", "OLD_GOD", "CANT_BE_TARGETED_BY_SPELLS")
BASIC = dict(WARRIOR="全副武装！", MAGE="火焰冲击", WARLOCK="生命分流", PRIEST="次级治疗术",
             PALADIN="援军", ROGUE="匕首精通", HUNTER="稳固射击", SHAMAN="图腾召唤",
             DRUID="变形", DEATHKNIGHT="食尸鬼冲锋", DEMONHUNTER="恶魔之爪")


@lru_cache(None)
def catalog():
    return {r["id"]: r for r in csv.DictReader(card_index_tsv().decode().splitlines(), delimiter="\t")}


@dataclass(frozen=True)
class TurnSnapshotV1:
    state: dict
    issues: tuple
    assumptions: tuple


def encode_snapshot(snapshot, seed, mode):
    if mode not in ("strict", "approximate", "sample"):
        raise ValueError("unknown_mode")
    if snapshot.issues:
        raise ValueError(snapshot.issues[0])
    if mode == "strict" and snapshot.assumptions:
        raise ValueError(snapshot.assumptions[0])
    state = dict(snapshot.state, approximate=mode != "strict")
    deck = state["me"]["deck"]
    if "sample" in deck or "sample" in state["enemy"]["deck"]:
        raise ValueError("external_order")
    if mode == "sample":
        state["me"] = deepcopy(state["me"])
        deck = state["me"]["deck"]
        rows = deck[RANGES]
        sample = [(c, True) for c, _, lo, hi in rows for _ in range(lo)]
        sample.extend((c, False) for c in deck["copies"])
        if (len(sample) != deck["count"] or len(deck.get("added", [])) != len(deck["copies"]) or deck.get("unidentified_outside")
                or any(lo != hi or not 0 <= lo <= n for c, n, lo, hi in rows)):
            raise ValueError("ambiguous_deck")
        random.Random(seed).shuffle(sample)
        deck["sample"] = sample
    return json.dumps(state, separators=(",", ":")).encode()


def records(path):
    with path.open(encoding="utf-8-sig") as f:
        for line in f:
            if line.strip():
                yield json.loads(line)


def merge_history(turns, rows):
    """Compacted turns are cumulative, sometimes with a sliding left edge."""
    windows = defaultdict(list)
    for row in rows:
        windows[row[0]].append(row)
    for turn, window in windows.items():
        old = turns[turn]
        for n in range(min(len(old), len(window)), -1, -1):
            if not n or old[-n:] == window[:n]:
                old.extend(window[n:])
                break


# Only public numeric tags. Never look up card identities in Power.log.
TAG = re.compile(r" id=(\d+) zone=PLAY .*?player=(\d+)\] tag=(DAMAGE|ARMOR|NUM_TURNS_IN_PLAY|HEALTH|ZONE|NUM_ATTACKS_THIS_TURN) value=(\w+)")
TURN = re.compile(r"TAG_CHANGE Entity=(?:1|GameEntity) tag=TURN value=(\d+)")
OPTION = " GameState.DebugPrintOptions() - id="


CREATED = re.compile(r"FULL_ENTITY - Creating ID=(\d+)")


def power_frames(f):
    """Consume an option only at or before ready, never read into the next block."""
    clock = yield None
    latest = None
    turn, tags, hits = 0, defaultdict(dict), defaultdict(dict)
    plays = defaultdict(list)
    armor = defaultdict(set)
    for line in f:
        while line[2:14] > clock:
            clock = yield latest
            latest = None
        if OPTION in line:
            # Freeze before reading any command following the options header.
            latest = (line[2:14], turn, line.split(OPTION)[1].strip(), deepcopy(tags),
                      deepcopy(hits), deepcopy(plays), deepcopy(armor))
        elif " GameState.DebugPrintPower()" in line and "BLOCK_START BlockType=PLAY " in line:
            source = re.search(r"Entity=\[.*? id=(\d+) zone=(HAND|PLAY) ", line)
            if source:
                plays[turn, int(source[1])].append(source[2])
        elif " GameState.DebugPrintPower()" in line and "FULL_ENTITY" in line:
            created = CREATED.search(line)
            if created:
                tags[int(created[1])]["created"] = turn
        elif " GameState.DebugPrintPower()" in line and "TAG_CHANGE Entity=" in line:
            change = TURN.search(line)
            if change:
                turn = int(change[1])
                hits.clear()
                armor.clear()
                continue
            match = TAG.search(line)
            if not match:
                continue
            entity, seat, key, val = match.groups()
            entity, seat = int(entity), int(seat)
            if key == "ZONE":
                tags.pop(entity, None)
                continue
            if not val.isdigit():
                continue
            value = int(val)
            prior = tags[entity].get(key, 0)
            if key == "ARMOR" and value != prior:
                armor[entity].add("gain" if value > prior else "loss")
            if (key == "DAMAGE" and value > prior) or (key == "ARMOR" and value < prior):
                hits[seat][entity] = True
            tags[entity][key] = value
    yield latest


def snapshots(game_dir):
    """One forward pass per game. Pair each ready frame with the last prior option."""
    game = Path(game_dir)
    ready = records(game / "events.jsonl") if (game / "events.jsonl").exists() else iter(())
    paths = list(game.rglob("Power.log"))
    with contextlib.ExitStack() as stack:
        options = None
        if len(paths) == 1:
            options = power_frames(stack.enter_context(paths[0].open(encoding="utf-8-sig", errors="replace")))
            next(options, None)
        upcoming = None
        turns = defaultdict(list)
        for row in records(game / "decisions.jsonl"):
            d, frame = row["input"], row["frame"]
            merge_history(turns, d[HISTORY])
            while not upcoming:
                event = next(ready, None)
                if event is None:
                    break
                if event.get("type") == "ready":
                    rev = event["revision"].split(":")
                    if len(rev) >= 2 and rev[0] == game.name and int(rev[1]) >= frame:
                        upcoming = (int(rev[1]), event)
            aligned = None
            if upcoming and upcoming[0] == frame:
                event = upcoming[1]
                upcoming = None
                clock = event["at"][11:23]
                visible = event["state"]
                if (options and visible["turn"] == d["turn"]
                        and visible["mana"] == d["me"]["mana"]["available"]
                        and [c[0] for c in visible["hand"]] == [c["entity"] for c in d["me"]["hand"]]
                        and all([c[0] for c in visible[side][2]] == [c["entity"] for c in d[side]["board"]]
                                for side in ("me", "enemy"))):
                    try:
                        point = options.send(clock)
                    except StopIteration:
                        point = None
                    if point and point[1] == d["turn"]:
                        aligned = point
            yield frame, build(d, turns, aligned)


def snapshot_from_archive(game_dir, frame):
    for k, result in snapshots(game_dir):
        if k == frame:
            return result
        if k > frame:
            break
    raise ValueError("frame_not_found")


def deck_memory(me, turns, cards):
    deck = me["deck"]
    initial = deck["initial"]
    copies = Counter()
    if "JAIL_384" in initial:
        copies.update(c for c in initial if c != "JAIL_384" and catalog().get(c, {}).get("legendary") == "1")
    seen, carved, opening = {}, {}, {}
    # A copied legendary may leave the deck by draw or by a direct summon.
    for rows in turns.values():
        for row in rows:
            n, side, kind, eid, cid, _, origin = row[:7]
            if side != "me":
                continue
            if origin == "copy" and cid in copies:
                seen[eid] = cid
            if kind == "transform" and cid == "BE_055t" and len(row) > 7:
                carved[eid] = row[7].get("previous")
            if n == 1 and kind == "draw" and origin == "original":
                opening[eid] = cid
            if n == 1 and kind == "shuffle_in":
                opening.pop(eid, None)
    size = 4 if any(r[1:3] == ["me", "gain"] and r[4] == "GAME_005" for r in turns[1]) else 3
    for obj in (*me["hand"], *me["board"], me["weapon"]):
        if not obj:
            continue
        if obj["origin"] == "copy" and obj["card_id"] in copies:
            seen[obj["entity"]] = obj["card_id"]
        if obj["card_id"] == "BE_055t":
            obj["carved"] = carved.get(obj["entity"])
    if len(opening) >= size:
        me["opening"] = list(opening.values())[:size]
    copies.subtract(seen.values())
    added = deck.get("added", [])
    exact = (all(x["origin"] == "copy" for x in added) and len(added) == copies.total()
             and all(x >= 0 for x in copies.values()))
    deck["copies"] = sorted(copies.elements()) if exact else []
    low, high = next(((lo, hi) for c, _, lo, hi in deck.get(RANGES, []) if c == "JAIL_421"), (0, 0))
    deck["uncertain_tusk"] = low != high or (not exact and "JAIL_384" in initial)
    deck["original_tusks"] = low
    deck["tusks"] = low + deck["copies"].count("JAIL_421")
    # The archive may have different printed stats. Apply only the witnessed
    # base delta, independently of persistent/turn-only hand enchantments.
    patch = deck["patch"] = {}
    for cid in set(initial):
        face = catalog().get(cid)
        if face and face["kind"] == "minion" and cid in cards:
            cost, atk, hp = cards[cid][3:6]
            if None not in (cost, atk, hp) and (cost, atk, hp) != tuple(int(face[k]) for k in ("cost","attack","health")):
                patch[cid] = [int(face["cost"])-cost, atk, hp]


def build(d, turns, aligned):
    state = {k: deepcopy(d[k]) for k in ("turn", "phase", "step", "active", "me", "enemy")}
    state.update(version=1, choice=bool(d.get("choice")))
    me, enemy = state["me"], state["enemy"]
    seat, turn = me["player_id"], d["turn"]
    issues, assumptions = [], []
    if state["choice"] or state["phase"] != "options" or state["step"] != "MAIN_ACTION":
        issues.append("pending_choice")
    if state["active"] != "me" or {seat, enemy["player_id"]} != {1, 2}:
        issues.append("not_own_decision")
    if enemy["secrets"]:
        issues.append("hidden_secret")
    tags, hits, plays, armor = aligned[3:] if aligned else ({}, {}, {}, {})
    if not aligned:
        assumptions.append("missing_power_boundary")
    handles = {s["hero"]["entity"]: s["player_id"] for s in (me, enemy)}
    slots = handles.copy()
    def handle(entity):
        if entity and entity not in handles:
            handles[entity] = max(handles.values())+1
        return handles.get(entity, 0)

    events, current = [], []
    occurrences = Counter()
    departed = set()
    omitted = Counter()
    for t in sorted(turns):
        if t > turn:
            raise ValueError("future_history")
        for row in turns[t]:
            n, side, kind, src, c, dst = row[:6]
            if kind == "play" and catalog().get(c, {}).get("kind") == "location":
                key = (n, src)
                zones = plays.get(key, [])
                if occurrences[key] < len(zones) and zones[occurrences[key]] == "PLAY":
                    kind = "location"
                occurrences[key] += 1
            if t == turn:
                current.append([n, side, kind, src, c, dst])
            op = KINDS.get(kind if kind != "return" else "return_")
            if not op or side not in ("me", "enemy") or (side == "enemy" and kind == "choice"):
                omitted[kind] += 1
                continue
            if kind in ("draw", "gain"):
                src = dst = 0
                if side == "enemy":
                    c = None
            if side == "enemy" and kind == "play" and not c:
                op, src, dst = 12, 0, 0
            if op == 3 and src in departed:
                # Explicit new residence, without relabelling a dead target.
                departed.discard(src)
                handles[src] = max(handles.values())+1
            if op in (7, 9):
                departed.add(src)
            if op in (7, 8, 9):
                src, dst = 0, src
            events.append([n, seat if side == "me" else 3-seat, op, handle(src), c, handle(dst), 0])
    state["events"] = events
    state["hits"] = [handle(x) for x in hits.get(seat, {})]
    attacks = Counter(e[3] for e in current if e[2] == "attack")
    entered = {e[3] for e in current if e[2] in ("play", "summon")}
    deck = me["deck"]
    deck["initial"] = [c for c, count, *_ in deck.get(RANGES, []) for _ in range(count)]
    if len(deck["initial"]) != 30:
        assumptions.append("starting_list")
    deck["spell_bonus"] = sum(e[2] == 3 and e[1] == seat and e[4] == "CATA_458" for e in events)
    deck_memory(me, turns, d[CARDS])
    me["played"] = me["counters"].get("NUM_CARDS_PLAYED_THIS_TURN", 0)
    me["spells_only"] = any(e["card_id"] == "BE_EVENT_101e" for e in me["effects"])
    if me["played"] != sum(e[1:3] == ["me", "play"] for e in current):
        assumptions.append("incomplete_plays")
    missing = set()
    for s in (me, enemy):
        i = s["player_id"]
        s["fatigue"] = s["counters"].get("FATIGUE", 0)
        hero, power = s["hero"], s["hero_power"]
        s["hero_hit"] = hero["entity"] in hits.get(i, {})
        s["armor_gained"] = "gain" in armor.get(hero["entity"], ())
        s["armor_lost"] = "loss" in armor.get(hero["entity"], ())
        cls = hero["class"].replace("_", "")
        hero["class"] = {"DEATHKNIGHT": "DEATH_KNIGHT", "DEMONHUNTER": "DEMON_HUNTER"}.get(cls, cls)
        if not power:
            issues.append("missing_hero_power")
        else:
            power["used"] = max(int(bool(power.get("tags", {}).get("EXHAUSTED"))),
                                sum(e[2] == "power" and e[1] == "me" for e in current) if i == seat else 0)
            power["custom"] = power["name"] != BASIC.get(cls)
            if power["custom"] and power["card_id"] not in catalog():
                missing.add(power["card_id"])
        bonuses, discounts = Counter(), Counter()
        for effect in s["effects"]:
            cid = effect["card_id"]
            if cid == "CATA_458e":
                bonuses[effect["tags"]["ATTACHED"]] += 1
            elif cid == "BE_557e2":
                s["armor_due"] = effect["tags"].get("TAG_SCRIPT_DATA_NUM_1", 2)
            elif cid == "GBL_003e":
                discounts[effect["tags"]["ATTACHED"]] += 1
            elif cid not in ("JAIL_907e", "JAIL_907e02", "BE_EVENT_101e", "END_022e",
                              "CATA_582e", "BE_561e", "CAP_106e"):
                assumptions.append("enchantment:" + str(cid))
        for k, c in enumerate([hero] + s["board"]):
            eid, t = c["entity"], c.get("tags", {})
            raw = tags.get(eid, {})
            c["handle"] = handle(eid)
            if k:
                slots[eid] = 10*i+k-1
                if c["card_id"] not in catalog():
                    missing.add(c["card_id"])
            c["flags"] = sum(1 << j for j, tag in enumerate(FLAGS) if t.get(tag))
            c["attacks"] = max(t.get("NUM_ATTACKS_THIS_TURN", 0), attacks[eid])
            c["entered"] = turn if eid in entered or raw.get("created") == turn else max(0, turn-raw.get("NUM_TURNS_IN_PLAY", turn))
            if c.get("type") != "LOCATION":
                base = d[CARDS].get(c["card_id"], [None]*6)[5] or c["hp"]
                if c["origin"] == "copy" and c["hp"] < base and not raw.get("DAMAGE"):
                    base = c["hp"]
                c["max_hp"] = max(c["hp"], raw.get("HEALTH", c["hp"]+raw["DAMAGE"] if "DAMAGE" in raw else base))
        if s["weapon"]:
            w = s["weapon"]
            w["durability"] = w.get("durability", w.get("hp"))
            if w["card_id"] == "BE_055t" and not w.get("carved"):
                issues.append("unknown_weapon_spell")
            if w["card_id"] not in catalog():
                missing.add(w["card_id"])
        for k, c in enumerate(s["hand"]):
            slots[c["entity"]] = 30+(i-1)*10+k
            if i != seat and not c.get("card_id"):
                continue
            if c.get("card_id") not in catalog():
                missing.add(c.get("card_id"))
            c["spell_bonus"] = bonuses[c["entity"]]
            c["discount"] = discounts[c["entity"]]
            c["patch_discount"] = deck["patch"].get(c.get("card_id"), [0])[0] if i == seat else 0
            c["age"] = (turn-c.get("held_since", turn))//2
            if c.get("type") in ("LOCATION", "WEAPON"):
                c["durability"] = c.get("hp")
            if i == seat and c.get("card_id") == "CATA_452":
                s["spell_damage"] = max(0, 10-c["cost"]-c["discount"])
    if missing:
        issues.append("missing_card")
    if "opening" not in me:
        assumptions.append("missing_opening")
    # Projection omissions (e.g. shuffle) differ from gaps in the actual prefix.
    summary = d.get("history_summary", {})
    counts = Counter(e[1]+"_"+e[2] for t, rows in turns.items() if t < summary.get("before_turn", 0) for e in rows)
    gaps = {k: n-counts[k] for k, n in summary.get("counts", {}).items() if n != counts[k]}
    if gaps or "reconnect" in omitted:
        assumptions.append("history_partial")
    quality = "rejected" if "not_own_decision" in issues else "observe_only" if issues else "assumptions" if assumptions else "strict_candidate"
    diag = dict(quality=quality, issues=issues, assumptions=sorted(set(assumptions)), missing=sorted(map(str, missing)),
                handles=handles, slots=slots, summary=summary, gaps=gaps, omitted=dict(omitted),
                history_partial=bool(gaps or not aligned or "reconnect" in omitted or "incomplete_plays" in assumptions),
                option=aligned[:3] if aligned else None,
                printed_deltas=deck["patch"], deck_copies=deck["copies"], uncertain_tusk=deck["uncertain_tusk"],
                build=d.get("build"), card_build=d.get("card_build"))
    return TurnSnapshotV1(state, tuple(issues), tuple(diag["assumptions"])), diag
