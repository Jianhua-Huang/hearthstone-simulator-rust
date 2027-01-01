"""Targeted ABI checks. The two private archive checks are opt-in."""
import copy
import json
import os
from pathlib import Path
import tempfile
import unittest

from .audit_turn import CURRENT, END, code, events, legal
from .bridge import Batch, reset
from .policy import decode_observation
from .turn import TurnSnapshotV1, merge_history, snapshot_from_archive


def fixture(seat=1):
    def side(i):
        return dict(player_id=i, hero={"class":"MAGE", "hp":27, "atk":0, "max_hp":30, "armor":0},
                    hero_power=dict(used=0, cost=2), weapon=None, board=[], hand=[], turn=3,
                    deck=dict(count=3, initial=["CS2_182"]*3,
                              **{"remaining[id,initial,min,max]":[["CS2_182",3,3,3]]}, copies=[]),
                    mana=dict(available=3, used=0, max=3, temporary=0, owed=0, locked=0),
                    played=0, secrets=[])
    state = dict(version=1, phase="options", active="me", step="MAIN_ACTION", turn=6,
                 me=side(seat), enemy=side(3-seat), hits=[], events=[])
    state["enemy"]["hand"] = [dict(pos=1), dict(pos=2)]
    return TurnSnapshotV1(state, (), ())


def body(name, k, attack, hp, mx, **flags):
    return dict(pos=k, card_id=name, handle=10+k, atk=attack, hp=hp, max_hp=mx, **flags)


class Imported(unittest.TestCase):
    def test_atomic_lane_privacy_and_epoch(self):
        with Batch(2, version=6, history=True) as b:
            _, other = b.run([reset(1), reset(2)])
            snap = fixture(2)
            root = b.load_turn(0, snap)
            cursor = b.read_events([[2,0,0],[0,0,0]]).cursor
            snap.state["me"]["mana"]["available"] = 4
            with self.assertRaisesRegex(ValueError, "invalid_snapshot"):
                b.load_turn(0, snap)
            self.assertEqual(b.run([CURRENT,CURRENT]), [root,other])
            self.assertEqual(b.read_events(cursor).counts[0], 0)
            self.assertEqual(b.read_events([[1,0,0],[0,0,0]]).status[0], -8)
            for op in (3,4,6):
                self.assertEqual(b.run([(op,1,0,0),CURRENT])[0], "hidden_information")
            b.load_turn(0, fixture(2))
            self.assertEqual(b.read_events(cursor).status[0], -2)
            self.assertEqual(b.run([root.step(1),CURRENT]), ["stale_observation",other])
            b.run([reset(4),CURRENT])
            self.assertEqual(b.turn_status(), "ordinary")

    def test_unknown_draw_and_tutor_are_atomic(self):
        for card in ("FIR_911", "BE_EVENT_101"):
            snap = fixture()
            me = snap.state["me"]
            me["mana"].update(max=6, available=6)
            me["hand"] = [dict(card_id=card, pos=1, cost=2 if card=="FIR_911" else 6)]
            with Batch(1, version=6, history=True) as b:
                p = b.load_turn(0, snap)
                before = events(b,1)
                with self.assertRaisesRegex(ValueError, "unknown_deck"):
                    b.one(p.step(p.policy[1].index((2,1,0,-1))))
                self.assertEqual((b.one(CURRENT),events(b,1)), (p,before))
                p = b.load_turn(0, snap, mode="sample")
                b.one(p.step(p.policy[1].index((2,1,0,-1))))
                self.assertEqual(b.turn_status(), "running")

    def test_aura_hit_mask_attack_and_removal(self):
        snap = fixture()
        snap.state["me"]["board"] = [body("CORE_CS2_222",1,7,1,7),
                                     body("CS2_182",2,5,6,6,attacks=1)]
        snap.state["hits"] = [11, 99]
        with Batch(1,version=6,history=True) as b:
            p = b.load_turn(0,snap)
            d = decode_observation(p.policy[0])
            self.assertEqual((d["rich"]["damaged"],d["rich"]["hit_mask"]), (2,2))
            self.assertFalse(any(a[:2]==(4,11) for a in p.policy[1]))
            self.assertEqual(d["players"][0]["board"][1]["attack"],5)
            p = b.one(p.step(p.policy[1].index((3,0,10,0))))
            board = decode_observation(p.policy[0])["players"][0]["board"]
            self.assertEqual([(x["attack"],x["hp"],x["maximum"]) for x in board],[(4,5,5)])

    def test_end_trigger_terminal_and_fork(self):
        for hp in (1, 25):
            snap = fixture(2)
            snap.state["enemy"]["hero"]["hp"] = hp
            snap.state["me"]["board"] = [body("CAP_107t",1,1,1,1)]
            with Batch(1,version=6,history=True) as b:
                root = b.load_turn(0,snap)
                with b.fork(0) as branch:
                    self.assertNotEqual(events(b,2)[1],events(branch,2)[1])
                    p = branch.one(CURRENT)
                    final = branch.one(p.step(p.policy[1].index(END)))
                    state = decode_observation(final.policy[0])
                    self.assertEqual(state["players"][0]["hp"],hp-1)
                    self.assertEqual(state["players"][0]["deck_count"],3)
                    self.assertEqual(state["rich"]["viewer"],2)
                    self.assertEqual(state["turn"],6)
                    self.assertEqual(state["winner"],2 if hp==1 else 0)
                    self.assertEqual(branch.turn_status(),"terminal" if hp==1 else "turn_end")
                    self.assertFalse(final.policy[1])
                self.assertEqual(b.one(CURRENT),root)

    def test_forced_end_and_hand_occupancy(self):
        snap=fixture()
        me=snap.state["me"]
        me["hand"]=[dict(card_id="JAIL_500",cost=5,pos=1)]
        me["mana"].update(max=5,available=5)
        with Batch(1,version=6,history=True) as b:
            root=b.load_turn(0,snap)
            p=b.one(root.step(root.policy[1].index((2,1,0,-1))))
            other=decode_observation(p.policy[0])["players"][1]
            self.assertEqual(b.turn_status(),"turn_end")
            self.assertEqual([c["card"] for c in other["hand"]],[0,0])
            self.assertEqual(other["deck_count"],3)

    def test_new_discover_and_cursor(self):
        snap=fixture()
        snap.state["me"]["hand"]=[dict(card_id="CORE_BAR_541",cost=2,pos=1)]
        with Batch(1,version=6,history=True) as b:
            root=b.load_turn(0,snap)
            prior,cursor=events(b,1)
            p=b.one(root.step(root.policy[1].index((2,1,2,-1))))
            self.assertEqual(p.policy[0][5],1)
            p=b.one(p.step(next(j for j,a in enumerate(p.policy[1]) if a[0]==5)))
            b.one(p.step(p.policy[1].index(END)))
            delta=b.read_events(cursor)
            self.assertEqual(prior+delta.events[0,:delta.counts[0]].tolist(),events(b,1)[0])
            self.assertEqual(b.turn_status(),"turn_end")

    def test_duplicate_events_preserve_multiplicity(self):
        e=[2,"enemy","draw",None,None,None,None]
        t={2:[]}
        merge_history(t,[e,e])
        merge_history(t,[e,e,e])
        self.assertEqual(t[2],[e]*3)


@unittest.skipUnless(os.environ.get("HS_ARCHIVE"), "set HS_ARCHIVE to run archive checks")
class Archive(unittest.TestCase):
    def setUp(self):
        self.game=Path(os.environ["HS_ARCHIVE"])/"codex100"/"0069717ce36a5ed1"

    def test_reference_frames(self):
        with Batch(1,version=6,history=True) as b:
            snap,d=snapshot_from_archive(self.game,24)
            p=b.load_turn(0,snap)
            row=next(json.loads(x) for x in (self.game/"decisions.jsonl").read_text("utf-8-sig").splitlines() if json.loads(x)["frame"]==24)
            self.assertEqual(legal(row["input"],d["slots"]),set(p.policy[1][1:]))
            self.assertEqual(len(p.policy[1]),26)
            v=decode_observation(p.policy[0])
            self.assertEqual((v["turn"],v["active"],v["rich"]["mana"]),(8,2,4))
            enemy=v["players"][0]
            self.assertEqual((enemy["hand_count"],enemy["deck_count"]),(3,25))
            self.assertEqual([(c["attack"],c["hp"],c["durability"]) for c in enemy["board"]],
                             [(2,3,0),(0,0,2),(3,3,0),(3,3,0)])
            self.assertNotEqual(d["handles"][13],d["handles"][69])
            for eid in (13,69):
                with b.fork(0) as f:
                    q=f.one(CURRENT)
                    f.one(q.step(q.policy[1].index((3,0,d["slots"][eid],0))))
                    self.assertTrue(any(e[3]==10 and e[5]==d["handles"][eid] for e in events(f,2)[0]))
            snap,d=snapshot_from_archive(self.game,53)
            b.load_turn(0,snap)
            hist=events(b,2)[0]
            plays=[e for e in hist if e[1:3]==[13,1] and e[3] in (3,19)]
            self.assertEqual([e[3] for e in plays],[3,3,3,19])
            self.assertEqual([e[6] for e in plays],[code(dict(card_id=c)) for c in ("FIR_939","CATA_585","BE_EVENT_107","CATA_584")])
            self.assertEqual([e[5] for e in plays[:2]],[d["handles"][61]]*2)
            self.assertTrue(any(e[3]==9 and e[5]==d["handles"][61] for e in hist))
            self.assertEqual(hist[-2][1:7],[14,2,5,0,0,code(dict(card_id="CATA_485"))])
            self.assertTrue(all(not any(e[4:7]) for e in hist if e[2]==1 and e[3] in (5,6)))

    def test_waygate_between_fragments(self):
        snap,_=snapshot_from_archive(self.game.parent/"004fe2165ea56d0f",11)
        with Batch(1,version=6,history=True) as b:
            root=b.load_turn(0,snap)
            p=b.one(root.step(root.policy[1].index((2,2,0,-1))))
            hand=decode_observation(p.policy[0])["players"][1]["hand"]
            self.assertEqual((hand[0]["card"],hand[0]["cost"]),(code(dict(card_id="CATA_489")),2))

    def test_three_departed_hits_then_tusks(self):
        game = self.game.parents[1]/"混合战"/"f3d6b80cb040c6f9"
        snap,d=snapshot_from_archive(game,18)
        with Batch(1,version=6,history=True) as b:
            root=b.load_turn(0,snap)
            info=decode_observation(root.policy[0])
            self.assertEqual((info["rich"]["damaged"],info["rich"]["hit_mask"]),(3,0))
            action=(4,d["slots"][99],d["slots"][45],0)
            p=b.one(root.step(root.policy[1].index(action)))
            side=decode_observation(p.policy[0])["players"][0]
            self.assertEqual(side["deck_count"],24)
            self.assertEqual([c["card"] for c in side["board"][-2:]], [code(dict(card_id="JAIL_421"))]*2)

    def test_future_isolation(self):
        with tempfile.TemporaryDirectory() as temp, Batch(1,version=6,history=True) as b:
            dst=Path(temp)/self.game.name
            dst.mkdir()
            for file in ("decisions.jsonl","events.jsonl"):
                lines=[]
                for line in (self.game/file).read_text("utf-8-sig").splitlines():
                    r=json.loads(line)
                    if file=="decisions.jsonl":
                        r.update(action={}, actual={}, status="changed")
                        r["input"]["legal"]=[]
                    lines.append(json.dumps(r))
                    if r.get("frame")==24 or ":24:" in r.get("revision",""):
                        break
                (dst/file).write_text("\n".join(lines+["INVALID FUTURE"]),encoding="utf8")
            (dst/"result.json").write_text("{}",encoding="utf8")
            log=next(self.game.rglob("Power.log"))
            with log.open(encoding="utf-8-sig") as src,(dst/"Power.log").open("w",encoding="utf8") as out:
                for line in src:
                    if line[2:14] > "15:49:42.241":
                        break
                    out.write(line)
                out.write("D 15:49:43.0000000 GameState.DebugPrintPower() - TAG_CHANGE Entity=GameEntity tag=TURN value=99\n")
            def root(folder):
                snap,_=snapshot_from_archive(folder,24)
                p=b.load_turn(0,snap)
                return snap,p.policy,events(b,2)[0]
            self.assertEqual(root(self.game),root(dst))
