"""CPU-only ABI comparison. Run with python -m bindings.bench_policy."""
import gzip
import json
from pathlib import Path
from statistics import median
from time import perf_counter

import numpy as np

from .bridge import Batch, reset


def trace():
    games = {}
    with gzip.open(Path(__file__).parents[1] / "fixtures/presets.jsonl.gz") as f:
        for seed, row in map(json.loads, f):
            if "move" in row:
                games.setdefault(seed, []).append(tuple(row["move"]))
    setup = [reset(k, scene=4 + (k in (19, 1101))) for k in games]
    indices = []
    with Batch(4) as b:
        points = b.run(setup)
        for k in range(max(map(len, games.values()))):
            ix = [p.policy[1].index(moves[k]) if k < len(moves) else -1
                  for p, moves in zip(points, games.values())]
            indices.append(ix)
            points = b.run([p.step(i) if i != -1 else None for p, i in zip(points, ix)])
    return setup, np.asarray(indices, dtype=np.int64)


def measure(n, version, history, setup, indices):
    commands = np.tile(setup, (n//4, 1))
    picks = np.tile(indices, (1, n//4))
    rows = np.arange(n)
    samples = []
    with Batch(n, threads=4, version=version, history=history) as b:
        for _ in range(4):
            cursors = np.zeros((n, 2, 3), dtype=np.int64)
            cursors[:, :, 0] = [1, 2]
            start = perf_counter()
            p = b.run_arrays(commands)
            count = 0
            for k, ix in enumerate(picks):
                if np.any(p.status < 0):
                    lane = np.flatnonzero(p.status < 0)[0]
                    raise RuntimeError((commands[lane], k, p.status[lane]))
                if history:
                    seat = np.maximum(p.policy[:, 5]-1, 0)
                    request = cursors[rows, seat].copy()
                    request[ix < 0, 0] = 0
                    while True:
                        page = b.read_events(request, 16)
                        if np.any(page.status < 0):
                            raise RuntimeError("event read failed")
                        ok = page.status == 1
                        cursors[rows[ok], seat[ok]] = page.cursor[ok]
                        count += int(page.counts.sum())
                        if not page.more.any():
                            break
                        request = page.cursor.copy()
                        request[~page.more, 0] = 0
                p = b.run_arrays(p.step(ix))
            samples.append(perf_counter()-start)
            if (p.status < 0).any():
                raise RuntimeError("terminal step failed")
    steps = int((picks >= 0).sum())
    return round(steps/median(samples[1:])), round(64*count/steps, 1)


if __name__ == "__main__":
    fixture = trace()
    print("lanes version history actions/s visible_event_bytes/action")
    for lanes in (64, 128, 256):
        for version, history in ((5, False), (6, False), (6, True)):
            print(lanes, version, history, *measure(lanes, version, history, *fixture), flush=True)
