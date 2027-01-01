"""Optional training adapter checks. Run after building the release library."""
import gzip
import json
import unittest
from pathlib import Path

import numpy as np

from bindings.bridge import Batch, reset


class ArrayTests(unittest.TestCase):
    def test_parallel_replay(self):
        records = {}
        with gzip.open(Path(__file__).parents[1] / 'fixtures/presets.jsonl.gz') as src:
            for seed, row in map(json.loads, src):
                records.setdefault(seed, []).append(row)
        starts = [reset(seed, scene=4 + (seed in (1101, 19))) for seed in records]
        with Batch(4, 2) as regular, Batch(4, 2) as arrays:
            points = regular.run(starts)
            packed = arrays.run_arrays(starts)
            for k in range(max(map(len, records.values()))):
                indices = []
                for i, (point, trace) in enumerate(zip(points, records.values())):
                    row = packed.policy[i]
                    self.assertEqual(packed.status[i], int(point is not None))
                    if point is None:
                        self.assertFalse(row.any())
                        indices.append(-1)
                        continue
                    obs, actions = point.policy
                    n, m = row[:2]
                    self.assertEqual((n, m), (len(obs), len(actions)))
                    self.assertEqual(tuple(row[2:2+n]), obs)
                    self.assertEqual(tuple(map(tuple, row[2+n:2+n+4*m].reshape(-1, 4))), actions)
                    self.assertFalse(row[2+n+4*m:].any())
                    indices.append(actions.index(tuple(trace[k]['move'])) if actions else -1)
                cmd = packed.step(indices)
                points = regular.run([pt.step(x) if x >= 0 else None for pt, x in zip(points, indices)])
                packed = arrays.run_arrays(cmd)
            self.assertFalse(packed.policy.any())

    def test_reuse_errors_and_forks(self):
        current = (5, 0, 0, 0)
        with Batch(2) as b:
            old = b.run_arrays([reset(1010), reset(1101, scene=5)])
            saved = old.policy.copy()
            with self.assertRaises(IndexError):
                old.step([-1, old.policy[1, 1]])
            for op in (3, 4, 6):
                with self.assertRaises(ValueError):
                    b.run_arrays([current, (op, 1, 0, 0)])
            with self.assertRaises(ValueError):
                b.run_arrays(np.zeros((2, 4), dtype=float))
            with b.fork(0) as child:
                fresh = child.run_arrays([current])
                self.assertNotEqual(fresh.tokens[0], old.tokens[0])
                self.assertEqual(child.run_arrays(old.step([1, 1])[:1]).status[0], -2)
                self.assertEqual(child.run_arrays(fresh.step([1])).status[0], 1)
            cmd = old.step([1, -1])
            cmd[1] = reset(19, scene=5)
            new = b.run_arrays(cmd)
            self.assertTrue((new.status == 1).all())
            np.testing.assert_array_equal(old.policy, saved)
            b.run([(4, 0, 0, 0)] * 2)
            result = b.run_arrays(old.step([1, -1]))
            self.assertEqual(result.status.tolist(), [-2, 0])
            self.assertFalse(result.policy.any())
            self.assertFalse(result.tokens.any())
            np.testing.assert_array_equal(b.run_arrays([current] * 2).policy, new.policy)
        with self.assertRaises(ValueError):
            b.run_arrays(cmd)
