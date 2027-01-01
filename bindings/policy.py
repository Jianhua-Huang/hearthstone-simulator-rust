"""Lossless reference decoder for standard policy rows. No audit or game handle."""
import csv
from functools import lru_cache

HEADER = "version turn active actor winner pending option_count"
PLAYER = ("hero hp armor attack attacks power uses mana maximum temporary owed locked "
          "herald imbue weapon durability deck_count hand_count")
HAND = "card cost prepared temporary progress"
BOARD = "card attack hp maximum flags silenced entered attacks durability cooldown frozen used"
RICH = "viewer mana schools damaged hit_mask attack_mask location_mask choice required"
FLAGS = "taunt rush windfury divine_shield reborn charge lifesteal poisonous stealth old_god elusive".split()
SCHOOLS = "arcane fel fire frost holy nature shadow".split()
OPS = "concede end play power attack choose hand location skill rift launch".split()
EVENTS = ("unused begin end play attack draw gain return summon death damage heal secret_set "
          "opportunity reveal remove offer choose power location skill boundary").split()
SECTIONS = {-1: "clock", -2: "lives", -3: "powers", -4: "reserve", -5: "watfin",
            -6: "caps", -7: "auras", -8: "quests", -9: "bonuses", -10: "carved",
            -11: "held_cry", -12: "ships"}


@lru_cache(maxsize=1)
def card_index():
    from .bridge import card_index_tsv
    result = {}
    rows = csv.DictReader(card_index_tsv().decode("utf8").splitlines(),
                          delimiter="\t", quoting=csv.QUOTE_NONE)
    for row in rows:
        for key in ("code", "cost", "attack", "health", "durability", "flags",
                    "spell_damage", "battlecry", "deathrattle", "legendary"):
            row[key] = int(row[key])
        row["branches"] = tuple(map(int, filter(None, row["branches"].split(","))))
        row["features"] = tuple(tuple(s.split("/")) for s in row["features"].split("|"))
        if not row["code"] or row["code"] in result:
            raise ValueError("ambiguous card code")
        result[row["code"]] = row
    return result


def decode_observation(values):
    v = tuple(map(int, values))
    pos = 0

    def take(n):
        nonlocal pos
        if n < 0 or pos+n > len(v):
            raise ValueError("truncated observation")
        pos += n
        return v[pos-n:pos]

    def one():
        return take(1)[0]

    def fields(names):
        keys = names.split()
        return dict(zip(keys, take(len(keys))))

    def block(n):
        return [take(n) for _ in range(one())]

    d = fields(HEADER)
    if d["version"] not in (5, 6):
        raise ValueError("expected standard v5/v6")
    end = len(v)
    if d["version"] == 6:
        if v[-1] != len(RICH.split()):
            raise ValueError("invalid v6 length")
        end -= 1 + v[-1]
    base = end - 1 - v[end-1]
    d["options"] = [fields("card slot") for _ in range(d["option_count"])]
    players = d["players"] = []
    for _ in range(2):
        p = fields(PLAYER)
        p["hand"] = [fields(HAND) for _ in range(p["hand_count"])]
        p["board"] = [fields(BOARD) for _ in range(one())]
        players.append(p)
    d["corpses"] = take(2)
    if pos < base and v[pos] >= 0:
        d["secrets"] = [block(2), block(2)]
    sections = d["sections"] = {}
    while pos < base:
        tag = one()
        if tag in (-1, -2, -6):
            data = take(3 if tag == -1 else 2)
        elif tag == -3:
            data = []
            for _ in range(2):
                used, extra = take(2)
                data.append((used, extra) + take(3*extra))
        elif tag == -5:
            data = [take(5) for _ in d["options"]]
        elif tag in (-7, -8):
            data = [block(2 if tag == -7 else 5) for _ in range(2)]
        elif tag in (-4, -9, -10, -11):
            data = block(3 if tag == -9 else 2)
        elif tag == -12:
            data = [(one(), one(), take(one())) for _ in range(one())]
        else:
            raise ValueError(f"unknown section {tag}")
        sections[SECTIONS[tag]] = data
    if pos != base:
        raise ValueError("invalid base length")
    extra = d["training"] = fields("power_cost applied_imbues")
    extra["hand"] = [fields("attack hp maximum flags durability") for _ in range(one())]
    extra["offers"] = take(one())
    gifts = extra["gifts"] = []
    while pos < end-1:
        gifts.append((one(), take(one())))
    if pos != end-1 or one() != end-1-base:
        raise ValueError("invalid v5 length")
    if end < len(v):
        d["rich"] = fields(RICH)
        one()
    return d


def encode_observation(d):
    def values(obj, names):
        return [obj[k] for k in names.split()]

    def counted(rows):
        v.append(len(rows))
        for r in rows:
            v.extend(r)

    v = values(d, HEADER)
    for opt in d["options"]:
        v.extend(values(opt, "card slot"))
    for p in d["players"]:
        v.extend(values(p, PLAYER))
        for c in p["hand"]:
            v.extend(values(c, HAND))
        counted([values(c, BOARD) for c in p["board"]])
    v.extend(d["corpses"])
    for side in d.get("secrets", ()):
        counted(side)
    tags = {name: k for k, name in SECTIONS.items()}
    for name, data in d["sections"].items():
        tag = tags[name]
        v.append(tag)
        if tag in (-1, -2, -6):
            v.extend(data)
        elif tag in (-3, -5):
            for r in data:
                v.extend(r)
        elif tag in (-7, -8):
            for side in data:
                counted(side)
        elif tag == -12:
            counted([(slot, fee, len(parts), *parts) for slot, fee, parts in data])
        else:
            counted(data)
    start = len(v)
    ext = d["training"]
    v.extend(values(ext, "power_cost applied_imbues"))
    counted([values(c, "attack hp maximum flags durability") for c in ext["hand"]])
    v.extend((len(ext["offers"]), *ext["offers"]))
    for slot, gifts in ext["gifts"]:
        v.extend((slot, len(gifts), *gifts))
    v.append(len(v)-start)
    if d["version"] == 6:
        v.extend(values(d["rich"], RICH))
        v.append(len(RICH.split()))
    return tuple(v)


def entity(d, slot):
    if not slot:
        return 0
    if slot in (1, 2):
        return d["players"][slot-1]["hero"]
    if 50 <= slot <= 53:
        seat, k = divmod(slot-50, 2)
        return d["players"][seat]["hand"][10+k]["card"]
    zone, k = divmod(slot, 10)
    if zone in (1, 2):
        return d["players"][zone-1]["board"][k]["card"]
    if zone in (3, 4):
        return d["players"][zone-3]["hand"][k]["card"]
    raise ValueError("unknown slot")


def decode_action(d, action, index, cards):
    op, source, target, arg = map(int, action)
    actor = d["actor"]
    slot = source
    if op in (2, 6):
        slot = (30 + (actor-1)*10 + source-1 if source <= 10
                else 50 + (actor-1)*2 + source-11)
    if op == 3:
        slot = 0
        card = (d["sections"]["powers"][actor-1][2] if source
                else d["players"][actor-1]["power"])
    else:
        card = entity(d, slot)
    a = dict(index=index, kind=OPS[op], source=slot, card=card, target=target,
             target_card=entity(d, target))
    if op == 2:
        info = cards[card]
        place = info["placement"]
        side = actor
        pos = None
        if arg <= -10:
            offset = (-10-arg) % 8
            a["branch"] = arg + offset
            opts = info["branches"]
            a["branch_index"] = opts.index(a["branch"]) if a["branch"] in opts else None
            if place in ("board", "either"):
                pos = offset
        elif place == "two_targets":
            a.update(second=arg, second_card=entity(d, arg))
        elif arg >= 0:
            pos = arg
            if place == "either" and pos >= 8:
                side, pos = 3-actor, pos-8
        if pos is not None:
            board = d["players"][side-1]["board"]
            if pos > len(board):
                raise ValueError("invalid board position")
            left = side*10+pos-1 if pos else 0
            right = side*10+pos if pos < len(board) else 0
            a.update(side=side, position=pos, left=left, right=right,
                     left_card=entity(d, left), right_card=entity(d, right))
    elif op == 3:
        a.update(power_slot=source, branch=arg)
    elif op == 5:
        selected = tuple(k for k in range(len(d["options"])) if arg & 1 << k)
        a.update(selected=selected, options=[d["options"][k] for k in selected])
    elif op == 6:
        a["operation"] = ("prepare", "trade", "forge")[arg]
    elif op == 8:
        a["skill"] = arg
    return a


def encode_action(d, a):
    op = OPS.index(a["kind"])
    source, arg = a["source"], 0
    if op in (2, 6):
        source = source % 10 + 1 if source < 50 else 11 + (source-50) % 2
    if op == 2:
        if "branch" in a:
            arg = a["branch"] - a.get("position", 0)
        elif "second" in a:
            arg = a["second"]
        else:
            arg = a.get("position", -1) + 8*(a.get("side", d["actor"]) != d["actor"])
    elif op == 3:
        source, arg = a["power_slot"], a["branch"]
    elif op == 5:
        arg = sum(1 << k for k in a["selected"])
    elif op == 6:
        arg = ("prepare", "trade", "forge").index(a["operation"])
    elif op == 8:
        arg = a["skill"]
    return op, source, a["target"], arg


def decode_row(row, cards=None):
    """One successful ArrayPoint.policy row. Padding is ignored."""
    n, count = map(int, row[:2])
    if n <= 0 or count < 0 or len(row) < 2+n+4*count:
        raise ValueError("expected a successful policy row")
    d = decode_observation(row[2:2+n])
    if cards is None:
        cards = card_index()
    moves = [decode_action(d, row[k:k+4], i, cards)
             for i, k in enumerate(range(2+n, 2+n+4*count, 4))]
    return d, moves
