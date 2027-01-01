"""Offline acceptance for the single-turn adapter. Labels are read only here."""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import numpy as np
from .bridge import Batch, card_index_tsv
from .policy import decode_observation, encode_observation
from .turn import FLAGS, HISTORY, catalog, records, snapshots

CURRENT = (5, 0, 0, 0)
END = (1, 0, 0, 0)


def legal(d, slots):
    me = d["me"]
    hand = {r["entity"]: (k, r) for k, r in enumerate(me["hand"], 1)}
    result = set()
    for o in d["legal"]:
        kind, x = o["kind"], o["entity"]
        for dst in o["targets"]:
            t = slots[dst] if dst else 0
            for pos in o["positions"]:
                if kind == "END":
                    a = END
                elif kind == "HERO_POWER":
                    a = (3, 0, t, 0)
                elif kind in ("ATTACK", "LOCATION"):
                    a = (4 if kind == "ATTACK" else 7, slots[x], t, 0)
                elif kind in ("PLAY", "CHECK_MODE"):
                    k, c = hand[x]
                    if kind == "CHECK_MODE" and not pos:
                        result.add((6, k, 0, 0))
                        continue
                    if kind == "CHECK_MODE" and c["cost"] > me["mana"]["available"]:
                        continue
                    arg = pos-1 if c["type"] in ("MINION", "LOCATION") else -1
                    if o.get("branch_card_id"):
                        arg = int(catalog()[o["branch_card_id"]]["code"])
                    a = (2, k, t, arg)
                else:
                    raise ValueError("unmapped:" + kind)
                result.add(a)
    return result


def events(b, seat):
    cursor = [[seat, 0, 0]]
    result = []
    while True:
        page = b.read_events(cursor, 128)
        assert page.status[0] == 1
        result.extend(page.events[0, :page.counts[0]].tolist())
        if not page.more[0]:
            return result, page.cursor.tolist()
        cursor = page.cursor


def path(b, move):
    with b.fork(0) as child:
        point = child.one(CURRENT)
        seat = point.policy[0][2]
        out = {}
        for n in range(32):
            actions = point.policy[1]
            if not n:
                if move not in actions:
                    return {"error": "missing_action"}
                a = move
            else:
                a = END if END in actions else next((a for a in actions if a[0] == 5), None)
                if not a:
                    return dict(out, error="no_continuation")
            try:
                point = child.one(point.step(actions.index(a)))
            except ValueError as exc:
                assert child.one(CURRENT) == point
                return dict(out, error=str(exc))
            if not n:
                out["first"] = point.policy
                out["first_events"] = events(child, seat)[0]
            status = child.turn_status()
            if status != "running":
                assert not point.policy[1] and point.policy[0][2] == seat
                return dict(out, status=status, final=point.policy, events=events(child, seat)[0])
        return dict(out, error="step_limit")


def differences(obs, d):
    decoded = decode_observation(obs)
    diff = {}
    def check(field, actual, expected):
        if actual != expected:
            diff[field] = [actual, expected]
    check("turn", decoded["turn"], d["turn"])
    for side in ("me", "enemy"):
        s = d[side]
        p = decoded["players"][s["player_id"]-1]
        for key in ("hp", "armor", "attack"):
            check(side+"."+key, p[key], s["hero"]["atk" if key == "attack" else key])
        check(side+".deck", p["deck_count"], s["deck"]["count"])
        check(side+".hand", p["hand_count"], len(s["hand"]))
        check(side+".weapon", p["durability"], (s["weapon"] or {}).get("hp", 0))
        check(side+".weapon_id", p["weapon"], code(s["weapon"]) if s["weapon"] else 0)
        if side=="me":
            check("hero_attacks",p["attacks"],s["hero"].get("tags",{}).get("NUM_ATTACKS_THIS_TURN",0))
            check("power_cost",decoded["training"]["power_cost"],s["hero_power"]["cost"])
        if side == "me":
            for key in ("available", "max", "owed", "locked", "temporary"):
                check(key, p[{"available":"mana", "max":"maximum"}.get(key, key)], s["mana"][key])
            check("power_used", bool(p["uses"]), bool((s["hero_power"] or {}).get("tags", {}).get("EXHAUSTED")))
            for k, (x, y) in enumerate(zip(p["hand"], s["hand"])):
                check("hand."+str(k), (x["card"], x["cost"]), (code(y), y["cost"]))
        check(side+".board", len(p["board"]), len(s["board"]))
        for k, (x, y) in enumerate(zip(p["board"], s["board"])):
            prefix = f"{side}.board.{k}."
            check(prefix+"card", x["card"], code(y))
            check(prefix+"hp", x["durability"] if y["type"] == "LOCATION" else x["hp"], y["hp"])
            check(prefix+"attack", x["attack"], y["atk"])
            tags = y.get("tags", {})
            if y["type"] == "LOCATION":
                check(prefix+"cooldown", bool(x["cooldown"]), bool(tags.get("EXHAUSTED")))
            else:
                check(prefix+"frozen", bool(x["frozen"]), bool(tags.get("FROZEN")))
                check(prefix+"silenced",bool(x["silenced"]),bool(tags.get("SILENCED")))
                check(prefix+"flags", x["flags"] & ~(1<<9),
                      sum(1<<j for j,tag in enumerate(FLAGS) if j!=9 and tags.get(tag)))
                if side == "me":
                    check(prefix+"attacks", x["attacks"], tags.get("NUM_ATTACKS_THIS_TURN", 0))
    return diff


def code(c):
    return int(catalog().get(c["card_id"], {}).get("code", 0))


def examine(b, snap, diag, row, label, nxt, mode):
    d = row["input"]
    seat = d["me"]["player_id"]
    out = dict(parsed=True, source_encoded=True, seed=42, seat=seat, quality=diag["quality"],
               history_partial=diag["history_partial"], assumptions=diag["assumptions"],
               printed_deltas=diag["printed_deltas"], omitted=diag["omitted"],
               missing=diag["missing"], issues=diag["issues"], gaps=diag["gaps"], option=diag["option"])
    try:
        point = b.load_turn(0, snap, 42, mode)
    except ValueError as e:
        return dict(out, error=str(e), quality="observe_only" if diag["quality"]!="rejected" else "rejected")
    out["imported"] = True
    out["quality"] = "strict" if mode=="strict" else "assumptions"
    obs, actions = point.policy
    assert tuple(encode_observation(decode_observation(obs))) == obs
    out["encoded"] = True
    out["root_diff"] = differences(obs, d)
    root_events = events(b, seat)
    expected = legal(d, diag["slots"])
    native = {a for a in actions if a[0]}
    out["logged_count"] = len(expected)
    out["native_count"] = len(native)
    out["equal"] = native == expected
    out["extra"] = sorted(native-expected)
    out["absent"] = sorted(expected-native)
    demo = tuple(label["move"])
    assert demo in expected and len(expected)==label["choices"]
    out["move"] = demo
    result = path(b, demo)
    out["demo"] = "first" in result
    out["complete"] = "status" in result
    out["stop"] = result.get("status", result.get("error"))
    for a in sorted(native & expected, key=lambda a:(a == END, a)):
        if a == demo:
            continue
        alt = path(b, a)
        if "first" in alt:
            out["alternate"] = True
            out["alt_non_end"] = a != END
            out["alternative"] = a
            out["alt_complete"] = "status" in alt
            break
        out.setdefault("alt_errors", []).append(alt["error"])
    out["end"] = "status" in (result if demo == END else path(b, END))
    assert b.one(CURRENT) == point and events(b, seat) == root_events
    repeat = b.load_turn(0, snap, 42, mode)
    assert point.policy == repeat.policy and events(b, seat)[0] == root_events[0]
    assert path(b, demo) == result
    out["repeat"] = True
    if not out.get("alternate"):
        out["alternate"] = False
    out["compare"]="no_adjacent" if out["demo"] else "not_executed"
    if out["demo"] and nxt and nxt["turn"] == d["turn"] and not nxt.get("choice") and demo != END:
        if demo[0] == 2:
            card = d["me"]["hand"][demo[1]-1]["card_id"]
        elif demo[0] == 7:
            card = d["me"]["board"][demo[1]%10]["card_id"]
        else:
            card = ""
        increment=result["first_events"][len(root_events[0]):]
        if (card in ("EX1_277","CATA_485","FIR_910","TIME_855","BE_258","CATA_584","FIR_939",
                     "BE_EVENT_101","BE_251","FIR_911","BE_201","JAIL_125","MEND_500")
                or any(e[3]==5 for e in increment)
                or (demo[0]==4 and demo[1]==seat and (d["me"]["weapon"] or {}).get("card_id")=="BE_055t")):
            out["compare"] = "random_or_draw"
        elif result["first"][0][5]:
            out["compare"] = "pending"
        else:
            out["next_diff"] = differences(result["first"][0], nxt)
            out["compare"] = "different" if out["next_diff"] else "match"
    out["joint"] = (all(out.get(key) for key in ("equal","demo","complete","alternate","alt_complete","end"))
                    and not out["root_diff"] and not out.get("next_diff"))
    out["verified_next"] = out["joint"] and out["compare"]=="match"
    out["clean"] = out["verified_next"] and not out["history_partial"] and mode=="strict"
    return out


def audit(root, index, output, modes):
    output.mkdir(parents=True, exist_ok=False)
    kept = {}
    # This file is an offline cross-check only, never a source of engine state.
    with np.load(index.with_name("bc149.npz"), allow_pickle=False) as archive:
        obs, at = archive["obs"], archive["obs_at"]
        legal_rows, offsets, labels = archive["legal"], archive["legal_at"], archive["labels"]
        source_fingerprint = str(archive["fingerprint"])
    for j,x in enumerate(records(index)):
        if x["kind"] == "MULLIGAN" or x["choices"] < 2:
            continue
        assert offsets[j+1]-offsets[j] == x["choices"]
        assert list(legal_rows[offsets[j]+labels[j]]) == x["move"]
        assert tuple(obs[at[j]:at[j+1]]) == tuple(encode_observation(decode_observation(obs[at[j]:at[j+1]])))
        kept[x["game"],x["frame"]] = x
    stats = defaultdict(Counter)
    totals = Counter()
    vocab = {s.split("\t")[0] for s in (Path(__file__).parents[1]/"catalog/cards.tsv").read_text("utf-8-sig").splitlines()}
    with Batch(1, version=6, history=True) as b, (output/"frames.jsonl").open("w", encoding="utf-8") as out:
        for folder in ("codex100", "混合战"):
            for f in sorted((root/folder).glob("*/decisions.jsonl")):
                game = f.parent
                rows = list(records(f))
                totals["games"] += 1
                totals["raw"] += len(rows)
                selected, turns = {}, defaultdict(list)
                for j, row in enumerate(rows):
                    k = row["frame"]
                    if row["status"]=="matched" and (game.name,k) in kept and k not in selected:
                        selected[k] = j
                        turns[row["input"]["turn"]].append(k)
                late = {min(turns[t]) for t in sorted(turns)[-3:] if len(turns[t])>=2}
                for frame, (snap, diag) in snapshots(game):
                    if frame not in selected:
                        continue
                    j = selected[frame]
                    row = rows[j]
                    d = row["input"]
                    for e in d[HISTORY]:
                        if e[0]==d["turn"]-1 and e[1:3]==["enemy","play"]:
                            totals["prev_plays"] += 1
                            if not e[4]:
                                totals["raw_unknown"] += 1
                            elif e[4] not in catalog():
                                totals["catalog_miss"] += 1
                            elif e[4] not in vocab:
                                totals["vocab_only"] += 1
                    totals["selected"] += 1
                    totals["late"] += frame in late
                    for mode in modes:
                        result = examine(b,snap,diag,row,kept[game.name,frame],
                                         rows[j+1]["input"] if j+1<len(rows) else None,mode)
                        result.update(game=game.name,frame=frame,folder=folder,late=frame in late,mode=mode)
                        print(json.dumps(result,ensure_ascii=False),file=out)
                        for subset in ["all"] + (["late"] if frame in late else []):
                            count = stats[f"{mode}/{subset}/{folder}"]
                            count["total"] += 1
                            for key,val in result.items():
                                if val is True:
                                    count[key]+=1
                                elif key in ("error","stop","compare"):
                                    count[key+"."+val]+=1
                                elif key=="root_diff" and val:
                                    count["root_mismatch"]+=1
    totals["vocab_only"] += 0
    summary=dict(totals=totals, stats=stats, seed=42, abi=6, event_version=1, snapshot_version=1,
                 source_fingerprint=source_fingerprint,
                 index_sha256=hashlib.sha256(card_index_tsv()).hexdigest())
    data=json.dumps(summary,ensure_ascii=False,indent=2)
    (output/"summary.json").write_text(data,encoding="utf-8")
    print(data)


if __name__ == "__main__":
    p=argparse.ArgumentParser()
    p.add_argument("root", type=Path)
    p.add_argument("index", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--modes", nargs="+", default=["strict", "sample"])
    args=p.parse_args()
    audit(args.root,args.index,args.output,args.modes)
