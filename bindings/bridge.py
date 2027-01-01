"""Optional training adapter. The Rust library owns all card and deck rules."""
import ctypes as C
import os
import sys
from pathlib import Path
from typing import NamedTuple

STRIDE = 8192
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", Path(__file__).resolve().parents[1] / "target"))
LIB = TARGET / "release" / ("duel_probe.dll" if os.name == "nt" else
                            "libduel_probe.dylib" if sys.platform == "darwin" else "libduel_probe.so")
lib = C.CDLL(str(LIB))
lib.duel_new.argtypes = [C.c_size_t]
lib.duel_new.restype = C.c_void_p
lib.duel_free.argtypes = [C.c_void_p]
lib.duel_free.restype = None
lib.duel_fork.argtypes = [C.c_void_p]
lib.duel_fork.restype = C.c_void_p
lib.duel_fork_lane.argtypes = [C.c_void_p, C.c_size_t]
lib.duel_fork_lane.restype = C.c_void_p
lib.duel_training.argtypes = [C.c_void_p, C.c_bool]
lib.duel_training.restype = None
lib.duel_run64.argtypes = [C.c_void_p, C.c_size_t, C.c_size_t, C.POINTER(C.c_int64), C.POINTER(C.c_int64)]
lib.duel_run64.restype = C.c_int
lib.duel_lineup.argtypes = [C.c_void_p, C.c_char_p, C.c_size_t]
lib.duel_lineup.restype = C.c_int64
ERRORS = {1: "invalid_setup", 2: "stale_observation", 3: "invalid_action", 4: "budget", 5: "unsupported_effect", 6: "output_capacity",
          7: "unknown_deck", 8: "hidden_information", 9: "opponent_decision",
          10: "unresolved_cost", 11: "invalid_snapshot"}


class Deck(NamedTuple):
    """Physical main deck, including Fabled companions. Runes are blood/frost/unholy."""
    hero: str
    cards: tuple[str, ...]
    runes: tuple[int, int, int] | None = None
    beatrix: str = ""
    beasts: tuple[str, ...] = ()

    def encode(self):
        ids = (self.hero, *self.cards, *self.beasts)
        if self.beatrix:
            ids += (self.beatrix,)
        if any(not x or any(ch in x for ch in "\t\r\n,=") for x in ids):
            raise ValueError("invalid card ID")
        fields = [self.hero, self.beatrix, ",".join(self.beasts)]
        if self.runes is not None:
            if len(self.runes) != 3 or not all(type(x) is int for x in self.runes):
                raise ValueError("expected three integer rune counts")
            fields.append("runes=" + ",".join(map(str, self.runes)))
        return "\t".join((*fields, *self.cards))


class Point(NamedTuple):
    token: int
    policy: tuple

    def step(self, index):
        return 2, self.token, self.policy[0][3], index


class ArrayPoint(NamedTuple):
    """Only policy goes to the model. Each row is [obs_len, n_actions, obs..., actions...]."""
    tokens: object
    status: object
    policy: object

    def step(self, indices):
        """Build the next command array. Use -1 for idle or finished lanes."""
        import numpy as np
        indices = np.asarray(indices)
        if indices.shape != self.tokens.shape or indices.dtype.kind != "i":
            raise ValueError("expected one signed action index per lane")
        if ((indices < -1) | (indices >= self.policy[:, 1])).any():
            raise IndexError("action outside current table")
        cmd = np.empty((len(indices), 4), dtype=np.int64)
        cmd[:, 0] = (indices >= 0) * 2
        cmd[:, 1] = self.tokens
        cmd[:, 2] = self.policy[:, 5]
        cmd[:, 3] = indices
        return cmd


class TrainingFeatures(NamedTuple):
    power_cost: int
    applied_imbues: int
    hand: tuple
    offered_gifts: tuple
    attached_gifts: tuple


def training_features(obs):
    """Read the v5 extension without parsing variable-length v4 sections."""
    if obs[0] == 6:
        obs = obs[:-1-int(obs[-1])]
    elif obs[0] != 5:
        raise ValueError("use Batch(training=True) with a standard scene")
    start = len(obs) - 1 - obs[-1]
    cost, imbue, count = obs[start:start+3]
    k = start + 3
    hand = tuple(obs[j:j+5] for j in range(k, k+count*5, 5))
    k += count*5
    n = obs[k]
    offers = obs[k+1:k+n+1]
    k += n+1
    attached = []
    while k < len(obs)-1:
        slot,n = obs[k:k+2]
        attached.append((slot, obs[k+2:k+n+2]))
        k += n+2
    return TrainingFeatures(cost, imbue, hand, offers, tuple(attached))


def reset(seed, first=1, scene=4):
    return 1, scene, seed, first


def decode(buf, offset, cmd):
    n = buf[offset]
    if n < 0:
        return ERRORS[-n]
    if n == 0:
        return None
    row = buf[offset+1:offset+n+1]
    if cmd[0] in (4, 6):
        return tuple(row)
    lo, hi, size, count = row[:4]
    if 4+size+4*count != n:
        raise ValueError("invalid ABI")
    actions = tuple(zip(*[iter(row[4+size:])]*4))
    return Point((hi << 32) | (lo & 0xffffffff), (tuple(row[4:4+size]), actions))


class EventPage(NamedTuple):
    status: object
    cursor: object
    counts: object
    more: object
    events: object


def card_index_tsv():
    """One immutable catalog per loaded engine, never per environment."""
    export = lib.duel_index
    export.argtypes = [C.c_void_p, C.c_size_t]
    export.restype = C.c_int64
    size = export(None, 0)
    if size <= 0:
        raise RuntimeError(f"card index unavailable ({size})")
    buf = C.create_string_buffer(size)
    if export(buf, size) != size:
        raise RuntimeError("card index changed during export")
    return buf.raw


class Batch:
    """Single-owner, no concurrent calls on the same handle."""
    def __init__(self, n=1, threads=1, *, training=True, version=5, history=False, historical_pool=None,
                 _fork=None, _lane=None):
        if not 1 <= n <= 4096 or not 1 <= threads <= 4:
            raise ValueError("batch or thread count")
        self.n, self.threads = n, threads
        self.input = (C.c_int64 * (4*n))()
        self.output = (C.c_int64 * (STRIDE*n))()
        if version not in (5, 6) or (not training and (history or version != 5)):
            raise ValueError("expected training v5 or v6")
        if historical_pool is None:
            historical_pool = "playable" if training else "full"
        if historical_pool not in ("full", "playable"):
            raise ValueError("historical_pool must be 'full' or 'playable'")
        self.historical_pool = historical_pool
        self.training = training
        self.version, self.history = version, history
        if _fork is None:
            self.handle = lib.duel_new(n)
        elif _lane is None:
            self.handle = lib.duel_fork(_fork)
        else:
            self.handle = lib.duel_fork_lane(_fork, _lane)
        if not self.handle:
            raise MemoryError()
        if _fork is None and historical_pool == "playable":
            configure = getattr(lib, "duel_historical_pool", None)
            if configure is None:
                self.close()
                raise RuntimeError("rebuild the Rust library for historical_pool='playable'")
            configure.argtypes = [C.c_void_p, C.c_bool]
            configure.restype = C.c_int
            if configure(self.handle, True):
                self.close()
                raise RuntimeError("cannot configure historical pool")
        if _fork is None and training:
            lib.duel_training(self.handle, True)
            if history or version == 6:
                configure = lib.duel_observation_version
                configure.argtypes = [C.c_void_p, C.c_int, C.c_bool]
                configure.restype = C.c_int
                if configure(self.handle, version, history):
                    self.close()
                    raise RuntimeError("unsupported training configuration")

    def __enter__(self):
        return self

    def __exit__(self, *args):
        self.close()

    def close(self):
        if self.handle:
            lib.duel_free(self.handle)
            self.handle = None

    def load_turn(self, lane, snapshot, seed=42, mode="strict"):
        """Atomically replace one v6+history lane. See bindings.turn."""
        from .turn import encode_snapshot
        if not self.handle or not 0 <= lane < self.n or not 0 <= seed < 2**32:
            raise ValueError("invalid_setup")
        payload = encode_snapshot(snapshot, seed, mode)
        load = lib.duel_load_turn_v1
        load.argtypes = [C.c_void_p, C.c_size_t, C.c_char_p, C.c_size_t, C.c_uint32,
                         C.POINTER(C.c_int64), C.c_size_t]
        load.restype = C.c_int
        buf = (C.c_int64 * STRIDE)()
        err = load(self.handle, lane, payload, len(payload), seed, buf, STRIDE)
        if err:
            raise ValueError(ERRORS[err])
        return decode(buf, 0, (5, 0, 0, 0))

    def turn_status(self, lane=0):
        if not self.handle or not 0 <= lane < self.n:
            raise ValueError("invalid_setup")
        status = lib.duel_turn_status
        status.argtypes = [C.c_void_p, C.c_size_t]
        status.restype = C.c_int
        return {-1: "ordinary", 0: "running", 1: "turn_end", 2: "terminal"}[status(self.handle, lane)]

    def register(self, left: Deck, right: Deck):
        """Let Rust validate two decks once and return a reusable scene number."""
        if not self.handle:
            raise RuntimeError("closed batch")
        data = (left.encode() + "\n" + right.encode()).encode("utf8")
        scene = lib.duel_lineup(self.handle, data, len(data))
        if scene < 0:
            raise ValueError(ERRORS[-scene])
        return scene

    def fork(self, lane=None):
        """Copy the full batch or one lane. Read fresh decision tokens on the child."""
        if not self.handle:
            raise RuntimeError("closed batch")
        if lane is not None and not 0 <= lane < self.n:
            raise IndexError(lane)
        return Batch(self.n if lane is None else 1, self.threads if lane is None else 1,
                     training=self.training, version=self.version, history=self.history,
                     historical_pool=self.historical_pool, _fork=self.handle, _lane=lane)

    def run(self, commands):
        if not self.handle or len(commands) != self.n:
            raise ValueError("closed batch or incorrect lane count")
        for i, cmd in enumerate(commands):
            if cmd is None:
                cmd = (0, 0, 0, 0)
            if len(cmd) != 4 or any(not isinstance(v, int) or not -(1<<63) <= v < 1<<63 for v in cmd):
                raise ValueError("expected four i64 values")
            self.input[4*i:4*i+4] = cmd
        self._run()
        return [decode(self.output, i*STRIDE, cmd) for i, cmd in enumerate(commands)]

    def _run(self):
        if lib.duel_run64(self.handle, self.n, self.threads, self.input, self.output):
            self.close()
            raise RuntimeError("discard native batch")

    def run_arrays(self, commands):
        """NumPy training path. Status is 1 for success, 0 for idle, or -error code."""
        import numpy as np
        cmd = np.asarray(commands)
        if not self.handle or cmd.shape != (self.n, 4) or cmd.dtype.kind != "i":
            raise ValueError("expected an open batch and a signed integer [n,4] array")
        # Copy into the owned buffer before validating. Never accept audit/viewer commands.
        inputs = np.ctypeslib.as_array(self.input).reshape(self.n, 4)
        inputs[:] = cmd
        op = inputs[:, 0]
        if ((op < 0) | ((op > 2) & (op != 5))).any():
            raise ValueError("expected idle, reset, step or current decision")
        self._run()
        rows = np.ctypeslib.as_array(self.output).reshape(self.n, STRIDE)
        size = rows[:, 0]
        status = np.minimum(size, 1)
        tokens = np.where(size > 0, rows[:, 1] | (rows[:, 2] << 32), 0)
        # Exclude token words and erase every unused cell, including old private rows.
        lengths = np.maximum(size - 2, 0)
        width = max(6, int(lengths.max()))
        policy = rows[:, 3:3+width].copy()
        policy[np.arange(width) >= lengths[:, None]] = 0
        return ArrayPoint(tokens, status, policy)

    def read_events(self, cursors, capacity=64):
        """Each input is [seat, epoch, offset]. Start at [seat, 0, 0]. Seat 0 idles."""
        import numpy as np
        requests = np.asarray(cursors)
        if (not self.handle or not self.history or requests.shape != (self.n, 3)
                or requests.dtype.kind != "i" or not 1 <= capacity <= 4096):
            raise ValueError("expected history=True, signed [n,3] cursors and capacity 1..4096")
        req = np.ascontiguousarray(requests, dtype=np.int64)
        rows = np.empty((self.n, 5 + 8*capacity), dtype=np.int64)
        read = lib.duel_events
        read.argtypes = [C.c_void_p, C.c_size_t, C.c_size_t, C.c_void_p, C.c_void_p]
        read.restype = C.c_int
        if read(self.handle, self.n, capacity, req.ctypes.data, rows.ctypes.data):
            raise RuntimeError("invalid event buffer")
        cursor = req.copy()
        ok = rows[:, 0] == 1
        cursor[ok, 1:] = rows[ok, 1:3]
        return EventPage(rows[:, 0], cursor, rows[:, 3], rows[:, 4].astype(bool),
                         rows[:, 5:].reshape(self.n, capacity, 8))

    def one(self, cmd):
        point, = self.run([cmd])
        if isinstance(point, str):
            raise ValueError(point)
        return point

    def replay(self, setup, moves):
        point = self.one(setup)
        for action in moves:
            point = self.one(point.step(point.policy[1].index(tuple(action))))
        return point
