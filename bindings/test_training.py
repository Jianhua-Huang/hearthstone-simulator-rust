"""Focused ABI, privacy, decoding and deterministic cross-platform checks."""
import gzip
import json
import random
import unittest
from pathlib import Path

import numpy as np

from .bridge import Batch, Deck, card_index_tsv, reset, training_features
from .policy import card_index, decode_action, decode_row, encode_action, encode_observation

FIX = Path(__file__).parents[1] / "fixtures"
CURRENT = (5, 0, 0, 0)


def lineups():
    data = json.loads((FIX / "training_decks.json").read_text())
    return Deck(**data["burn_mage"]), Deck(**data["hybrid_warrior"])


def update(digest, elements):
    for b in np.asarray(elements, dtype="<i8").tobytes():
        digest = ((digest ^ b) * 1099511628211) & 0xffffffffffffffff
    return digest


def history(batch, seat, cap=7):
    cursor = [[seat, 0, 0]]
    result = []
    while True:
        page = batch.read_events(cursor, cap)
        if page.status[0] != 1:
            raise ValueError(page.status)
        result.extend(page.events[0, :page.counts[0]])
        if not page.more[0]:
            return np.array(result, dtype=np.int64), page.cursor
        cursor = page.cursor


class TrainingTests(unittest.TestCase):
    def test_extended_hand_slots(self):
        players = [{"hand": [{"card": 100 * seat + n} for n in range(1, 13)]}
                   for seat in (1, 2)]
        for actor, slots in [(1, (39, 50, 51)), (2, (49, 52, 53))]:
            d = {"actor": actor, "players": players}
            for n, slot in enumerate(slots, 10):
                raw = (6, n, 0, 1)
                decoded = decode_action(d, raw, 0, {})
                self.assertEqual((decoded["source"], decoded["card"]), (slot, 100*actor+n))
                self.assertEqual(tuple(encode_action(d, decoded)), raw)

    def test_historical_pool_selection(self):
        with self.assertRaises(ValueError):
            Batch(historical_pool="unknown")
        for kwargs, mode in [({}, "playable"), ({"version": 6}, "playable"),
                             ({"training": False}, "full"), ({"historical_pool": "full"}, "full")]:
            with Batch(**kwargs) as b:
                self.assertEqual(b.historical_pool, mode)
                p = b.one(reset(1010))
                with b.fork(0) as child:
                    self.assertEqual(child.historical_pool, mode)
                    self.assertEqual(p.policy, child.one(CURRENT).policy)
                    self.assertEqual(p.policy, child.one(reset(1010)).policy)

    def test_cross_platform_traces(self):
        expected = json.loads((FIX / "training_digests.json").read_text())
        seen = {}
        steps = 0
        with Batch(version=6, history=True) as b, Batch() as v5, gzip.open(FIX / "presets.jsonl.gz") as f:
            cmd = None
            for seed, record in map(json.loads, f):
                if cmd is None:
                    cmd = old = [reset(seed, scene=4 + (seed in (1101, 19)))]
                    digest = 14695981039346656037
                point, prior = b.run_arrays(cmd), v5.run_arrays(old)
                self.assertEqual((point.status[0], prior.status[0]), (1, 1))
                row = point.policy[0]
                n, m = row[:2]
                digest = update(digest, row)
                obs = tuple(row[2:2+n])
                self.assertEqual((5, *obs[1:-10]), tuple(prior.policy[0, 2:2+n-10]))
                v5_view, v5_moves = decode_row(prior.policy[0])
                self.assertEqual(encode_observation(v5_view), (5, *obs[1:-10]))
                self.assertEqual(len(v5_moves), m)
                self.assertEqual(training_features(obs), training_features((5, *obs[1:-10])))
                table = row[2+n:].reshape(m, 4)
                np.testing.assert_array_equal(table, prior.policy[0, 2+n-10:].reshape(m, 4))
                if "move" in record:
                    k = list(map(tuple, table)).index(tuple(record["move"]))
                    cmd, old = point.step([k]), prior.step([k])
                    steps += 1
                else:
                    self.assertNotEqual(obs[4], 0)
                    self.assertEqual(m, 0)
                    for seat in (1, 2):
                        events, _ = history(b, seat)
                        np.testing.assert_array_equal(events[:, 0], np.arange(len(events)))
                        digest = update(update(digest, [len(events)]), events)
                    seen[str(seed)] = f"{digest:016x}"
                    cmd = None
        self.assertEqual(steps, 546)
        self.assertEqual(seen, expected)

    def test_cursors_and_failures(self):
        with Batch(version=6, history=True) as b:
            p = b.run_arrays([reset(1010)])
            full, end = history(b, 1, 1)
            np.testing.assert_array_equal(full, history(b, 1, 64)[0])
            self.assertEqual(b.read_events([[2, *end[0, 1:]]]).status[0], -2)
            self.assertEqual(b.read_events([[1, end[0, 1], 100000]]).status[0], -2)
            self.assertEqual(b.read_events([[0, 0, 0]]).status[0], 0)
            self.assertEqual(b.run_arrays([[2, p.tokens[0], 1, 9999]]).status[0], -3)
            for op in (3, 4, 6):
                with self.assertRaises(ValueError):
                    b.run_arrays([[op, 1, 0, 0]])
            self.assertEqual(b.run_arrays([CURRENT]).tokens[0], p.tokens[0])
            self.assertEqual(b.read_events(end).counts[0], 0)
            with b.fork(0) as child:
                self.assertEqual(child.read_events(end).status[0], -2)
                np.testing.assert_array_equal(history(child, 1)[0], full)
            b.run_arrays(p.step([1]))
            later = b.read_events(end)
            self.assertGreater(later.counts[0], 0)
            self.assertEqual(b.run_arrays(p.step([1])).status[0], -2)
            self.assertEqual(b.read_events(later.cursor).counts[0], 0)
            b.run_arrays([reset(1010)])
            self.assertEqual(b.read_events(end).status[0], -2)
            np.testing.assert_array_equal(history(b, 1)[0], full)

    def test_original_decks_and_index(self):
        self.assertEqual(card_index_tsv(), card_index_tsv())
        cards = card_index()
        by_id = {r["id"]: r for r in cards.values()}
        self.assertEqual(len(by_id), len(cards))
        mage, warrior = lineups()
        self.assertEqual(by_id["BE_EVENT_107"]["class"], "warrior")
        self.assertEqual(by_id["CORE_SW_108"]["origin"], "collectible")
        self.assertEqual(by_id["SW_108t"]["origin"], "token")
        self.assertEqual(by_id["ants"]["origin"], "label")
        for c in set(mage.cards + warrior.cards):
            for effect in by_id[c]["features"]:
                self.assertEqual(len(effect), 5)
        with Batch(version=6) as b:
            scene = b.register(mage, mage)
            self.assertEqual(b.run_arrays([reset(123, scene=scene)]).status[0], 1)
            for left, right in ((warrior, mage), (mage, warrior), (warrior, warrior)):
                scene = b.register(left, right)
                self.assertEqual(b.run_arrays([reset(123, scene=scene)]).status[0], 1)
            with self.assertRaisesRegex(ValueError, "invalid_setup"):
                b.register(mage._replace(cards=["BE_EVENT_107", *mage.cards[1:]]), warrior)
            with self.assertRaisesRegex(ValueError, "invalid_setup"):
                b.register(warrior._replace(cards=["BE_EVENT_107", *warrior.cards[1:]]), mage)

    def test_random_sample(self):
        rng = random.Random(237)
        mage, _ = lineups()
        points = []
        with Batch(24, 2, version=6) as b:
            scenes = (4, 5, b.register(mage, mage))
            cmd = [reset(200+i, 1+i%2, scenes[i%3]) for i in range(b.n)]
            for _ in range(70):
                p = b.run_arrays(cmd)
                self.assertTrue((p.status == 1).all(), p.status)
                choices = []
                for row in p.policy:
                    n, m = row[:2]
                    if not m:
                        choices.append(-1)
                        continue
                    points.append(row[:2+n+4*m].copy())
                    moves = row[2+n:2+n+4*m].reshape(m, 4)
                    playable = np.flatnonzero(moves[:, 0] > 1)
                    choices.append(int(rng.choice(playable)) if len(playable) else 1)
                cmd = p.step(choices)
                for i, k in enumerate(choices):
                    if k < 0:
                        cmd[i] = reset(rng.randrange(100000), scene=scenes[i%3])
        for row in rng.sample(points, 1000):
            d, moves = decode_row(row)
            n, m = row[:2]
            self.assertEqual(encode_observation(d), tuple(row[2:2+n]))
            self.assertEqual(d["rich"]["mana"], d["players"][d["actor"]-1]["mana"])
            self.assertEqual(d["rich"]["viewer"], d["actor"])
            for op, key in ((4, "attack_mask"), (7, "location_mask")):
                slots = {r[1] for r in row[2+n:].reshape(m, 4) if r[0] == op}
                self.assertEqual(d["rich"][key], sum(1 if x <= 2 else 2 << (x % 10) for x in slots))
            for i, a in enumerate(moves):
                self.assertEqual(a["index"], i)
                self.assertEqual(encode_action(d, a), tuple(row[2+n+4*i:6+n+4*i]))

    def test_sections_and_multiple_pages(self):
        with Batch(version=6, history=True) as b:
            p = b.run_arrays([reset(1010)])
            d, _ = decode_row(p.policy[0])
            d["secrets"] = [[(42, 8)], [(0, 8)]]
            d["sections"] = {
                "lives": (0, 1), "powers": [(0, 1, 5, 0, 2), (0, 0)],
                "reserve": [(10, 2)], "watfin": [(1, 2, 3, 4, 5)]*len(d["options"]),
                "caps": (10, 11), "auras": [[], [(41, 2)]],
                "quests": [[(18, 1, 2, 4, 0)], []], "bonuses": [(30, 3, 4)],
                "carved": [(5, 7)], "held_cry": [(30, 1)], "ships": [(21, -1, (1, 2))],
                "clock": (1, 15000, 0),
            }
            d["training"].update(offers=(1, 2, 3), gifts=[(10, (1, 2))])
            encoded = encode_observation(d)
            self.assertEqual(decode_row((len(encoded), 0, *encoded))[0], d)
            _, cursor = history(b, 1)
            for _ in range(4):
                p = b.run_arrays(p.step([1]))
                self.assertEqual(p.status[0], 1)
            page = b.read_events(cursor, 1)
            self.assertTrue(page.more[0])
            all_rows = history(b, 1)[0]
            end = b.read_events(cursor)
            np.testing.assert_array_equal(end.events[0, :end.counts[0]], all_rows[cursor[0, 2]:])

    def test_special_actions(self):
        board = [{"card": 11}, {"card": 12}]
        side = dict(hand=[{"card": 13}, {"card": 14}], board=board, hero=15, power=16)
        d = dict(actor=1, players=[side, side], options=[{}, {}, {}],
                 sections={"powers": [(0, 1, 17, 0, 2)]})
        cards = {13: dict(placement="board", branches=(-42,)), 14: dict(placement="two_targets")}
        rows = [(2, 1, t, k) for t in (20, 21) for k in range(3)]
        rows.extend([(0, 0, 0, 0), (1, 0, 0, 0), (2, 1, 20, -43), (2, 2, 20, 21),
                     (3, 1, 20, 0), (3, 0, 0, 91), (4, 10, 2, 0), (5, 0, 0, 0),
                     (5, 0, 0, 5), (7, 10, 20, 0), (8, 10, 20, 81), (9, 10, 30, 0),
                     (10, 10, 0, 0), *((6, 1, 0, k) for k in range(3))])
        moves = [decode_action(d, row, i, cards) for i, row in enumerate(rows)]
        self.assertEqual([encode_action(d, a) for a in moves], rows)
        self.assertEqual([(a["left"], a["right"]) for a in moves[:6]], [(0, 10), (10, 11), (11, 0)]*2)
        self.assertEqual(moves[8]["branch_index"], 0)
        self.assertEqual(moves[9]["second_card"], 12)
        self.assertEqual(moves[14]["selected"], (0, 2))
        cards[13]["placement"] = "either"
        other = decode_action(d, (2, 1, 0, 9), 0, cards)
        self.assertEqual((other["side"], other["left"], other["right"]), (2, 20, 21))
        self.assertEqual(encode_action(d, other), (2, 1, 0, 9))
