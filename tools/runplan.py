#!/usr/bin/env python3
"""Play the planner's route in the game, move by move, to check the planner.

    tools/runplan.py LEVEL [--out FILE]      # default oracle/plans/levelNN.check.txt

For every move of the route (logicplan.search) short input policies are tried in the
real game until one does what the move says.  The game is deterministic, so a try is
run in a copy of the game as it stands after the accepted moves (play.Game.fork).  A move no policy can do is
reported as FAILED; the player is then warped to the move's target (switches
and doors keep their state) and the run goes on.  Only a route without any FAILED
move is one continuous playthrough (then its script is saved to oracle/cases/).
Player is invincible and starts with the max-weapons savegame if there is one.
"""
import argparse, itertools, os, pickle, shutil, subprocess, sys, tempfile, threading
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, TW, TH, snap, ROOT
import logicplan
from play import Game, BIN

KEYS = ("JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN")
MAX_UNITS = 60000
FORKING = threading.Lock()              # one fork command at a time on a game's pipe
LIFT_STOPS = set()                      # cells where a lift stops


def route(n):
    """[(kind, source cell, target cell, object or None)] and whether the exit is reached."""
    lv = Level(n)
    lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
    net = logicplan.Net(lv)
    s = next(o for o in lv.objs if o["name"] == "START")
    start = snap(lv, s["x"], s["y"])
    exits = [o for o in lv.objs if o["name"].startswith("NEXT_LEVEL")]
    ec = [(o["x"] // TW, o["y"] // TH) for o in exits]
    goal = lambda c: any(abs(c[0] - e[0]) <= 1 and abs(c[1] - e[1]) <= 3 for e in ec)
    sw = {o["idx"]: lv.switch_cell(o) for o in net.switches}
    path, _ = logicplan.search(lv, net, start, goal, sw)
    LIFT_STOPS.update(net.all_ride)
    if path is None:
        return None
    legs, prev = [], start
    for (cell, _), act in path:
        if isinstance(act, tuple):
            if act[0] in ("press", "kill"):
                o = net.by[act[1]]
                legs.append((act[0], prev, cell, dict(name=o["name"], x=o["x"], y=o["y"], idx=o["idx"],
                                                      targets=[(net.by[i]["x"], net.by[i]["y"])
                                                               for i in o.get("links", []) if i in net.by])))
        elif legs and act == "walk" and legs[-1][0] == "walk" and (cell[0] - prev[0]) * (prev[0] - legs[-1][1][0]) > 0:
            legs[-1] = ("walk", legs[-1][1], cell, None)          # one long walk in one direction
        elif legs and act == "climb" and legs[-1][0] == "climb" and (cell[1] - prev[1]) * (prev[1] - legs[-1][1][1]) > 0:
            legs[-1] = ("climb", legs[-1][1], cell, legs[-1][3])  # one climb: the ladder's top carries you on
        else:
            lift_x = next((cx for b, _, cx in net.all_ride.get(prev, ()) if b == cell), None)
            if act == "climb" and (prev, cell) in lv.lad_rect:
                lift_x = sum(lv.lad_rect[(prev, cell)]) // 2       # the middle of the ladder
            legs.append((act, prev, cell, lift_x))
        prev = cell
    e = min(exits, key=lambda o: abs(o["x"] // TW - prev[0]) + abs(o["y"] // TH - prev[1]))
    legs.append(("exit", prev, prev, dict(name=e["name"], x=e["x"], y=e["y"], idx=e["idx"])))
    return legs


# ---- policies ----
def policies(kind, src, dst, obj):
    """Parameter sets to try, the simplest first; then the same after shooting the hidden walls away
    (the planner assumes they are)."""
    plain = list(_policies(kind, src, dst, obj))
    yield from plain[:80]
    if kind not in ("kill", "press", "exit"):
        for p in plain[:80]:
            yield dict(p, blast=True)
    yield from plain[80:]


def _policies(kind, src, dst, obj):
    d = 1 if dst[0] > src[0] else -1
    if kind in ("walk", "exit"):
        yield dict(type="walk")
        for w in (30, 120):
            yield dict(type="walk", wait=w)
    if kind == "press":
        yield dict(type="press")
    if kind == "kill":
        yield dict(type="kill")
        return
    if kind == "climb":
        for off, extra in itertools.product((None, 0, -12, 12), (0, 8, 20, 40)):  # None: climb from where we stand
            yield dict(type="climb", off=off, extra=extra)      # extra: ticks Up stays held at the top
    if kind in ("ride", "jump and lift"):
        for wait in (0, 40, 100, 200):
            yield dict(type="ride", wait=wait, jump=kind != "ride")
    if kind == "use":
        for wait in (0, 30, 90):
            yield dict(type="use", wait=wait)
    # jumps and falls, steering in the air
    down = kind in ("press", "jump and teleport", "air", "jump and lift", "exit", "use")
    jumps = (0, 3, 40) if kind != "fall" else (0, 3)
    for jump, start, hold, x0, sign in itertools.product(jumps, (0, 3, 6), ("seek", 3, 8, 99), (0, -10, 10), (1, -1)):
        yield dict(type="air", jump=jump, start=start, hold=hold, x0=x0, d=d * sign, down=down)


class Play:
    """A running game at some point of the route."""
    def __init__(self, g, st, lvl):
        self.g, self.st, self.lvl = g, st, lvl
        self.target = None
        self.stop, self.rode = None, False      # a lift stop to watch for, and: were we on the lift there?

    def on_lift(self):
        px, py = self.pos()
        return any(o["name"].startswith("SMART_PLAT") and abs(o["x"] - (self.stop[0] * TW + TW // 2)) < TW
                   and abs(o["x"] - px) < 40 and abs(o["y"] - py) < 25 for o in self.st["objs"])

    @classmethod
    def start(cls, level):
        save = os.path.join(ROOT, "oracle", "saves", "max-level%02d.spe" % level)
        g = Game(level=level, data="abuse-200", max_units=MAX_UNITS, invincible=True,
                 save=save if os.path.exists(save) else None)
        st = g.status()
        return cls(g, st, st["lvl"])

    def replay(self, events, warps, unit):
        """Bring a fresh game to a state saved with --keep."""
        todo = sorted([(u, 0, e) for u, e in events] + [(u, 1, (x, y)) for u, x, y in warps], key=lambda t: t[:2])
        sent = set()
        for i, (u, warp, what) in enumerate(todo + [(unit, 2, None)]):
            if i in sent:
                continue
            while self.st["unit"] < u:
                self.g.go(); self.st = self.g.status()
            if warp == 1:
                self.g.warp(*what)
                self.g.go(); self.st = self.g.status()
            elif warp == 0:
                # a save dialog stops the status lines: queue everything up to its Esc at once
                esc = next((j for j in range(i, len(todo)) if todo[j][0] - u < 40 and todo[j][2] == "key up JK_ESC"), None)
                if what == "key down JK_DOWN" and esc is not None:
                    for j in range(i, esc + 1):
                        if todo[j][1] == 0 and todo[j][2].startswith("key"):
                            w = todo[j][2].split()
                            self.g.key_later(w[2], w[1] == "down", todo[j][0] - u)
                            sent.add(j)
                    continue
                w = what.split()
                if w[0] == "key":
                    self.g.key(w[2], w[1] == "down")
                else:
                    self.g.mouse_to(int(w[1]), int(w[2]), int(w[3].split("=")[1]))

    def fork(self):
        with FORKING:
            return Play(self.g.fork(), self.st, self.lvl)

    def close(self):
        self.g.close()

    def foes(self):
        px, py = self.pos()
        return sorted((o for o in self.st["objs"] if o["hurtable"] and o["hp"] > 0
                       and not o["name"].startswith(("RESTART", "SWITCH", "HIDDEN", "DEATH", "TRAP"))),
                      key=lambda o: abs(o["x"] - px) + abs(o["y"] - py))

    def shoot(self, x, y):
        self.g.mouse_to(x - self.st["vx"], y - self.st["vy"] - 8, 1)

    def blast(self, src, dst):
        """Shoot the hidden walls between cells src and dst until none is left there."""
        x0, x1 = sorted((src[0] * TW, dst[0] * TW))
        seen = False
        for _ in range(120):
            walls = [o for o in self.st["objs"] if o["name"].startswith("HIDDEN_WALL") and x0 - 60 <= o["x"] <= x1 + 90
                     and -45 <= o["y"] - src[1] * TH <= 90]
            if not walls:
                return seen
            seen = True
            px, py = self.pos()
            self.target = min(((o["x"], o["y"]) for o in walls), key=lambda t: abs(t[0] - px) + abs(t[1] - py))
            self.step()
            self.target = None
        return seen

    def aim(self):
        """Shoot the nearest enemy while doing anything else."""
        if self.target:
            self.shoot(*self.target)
            return
        f = self.foes()
        px, py = self.pos()
        if f and abs(f[0]["x"] - px) + abs(f[0]["y"] - py) < 250:
            self.g.mouse_to(f[0]["x"] - self.st["vx"], f[0]["y"] - self.st["vy"] - 8, 1)
        else:
            self.g.mouse_to(160, 100, 0)

    def save_station(self):
        """Down on a save station opens a dialog, which stops the status lines: close it with Esc."""
        self.g.key("JK_DOWN", True)
        self.g.key_later("JK_DOWN", False, 3)
        self.g.held.discard("JK_DOWN")             # or step() releases it a second time, at once
        self.g.key_later("JK_ESC", True, 20)
        self.g.key_later("JK_ESC", False, 22)
        for _ in range(40):
            self.step()

    def wedged(self):
        """Does no key move the player?  (seen after some moves; nothing can follow)"""
        for key in ("JK_LEFT", "JK_RIGHT", "JK_UP"):
            f = self.fork()
            try:
                p = f.pos()
                for _ in range(8):
                    f.step([key])
                    if f.pos() != p:
                        return False
            except StopIteration:
                return False
            finally:
                f.close()
        return True

    def step(self, keys=()):
        for k in KEYS:
            if (k in self.g.held) != (k in keys):
                self.g.key(k, k in keys)
        self.aim()
        self.g.go()
        self.st = self.g.status()
        if self.st is None or self.st["lvl"] != self.lvl:
            raise StopIteration
        if self.stop and not self.rode:
            c, r = self.cell()
            self.rode = abs(c - self.stop[0]) <= 1 and abs(r - self.stop[1]) <= 1 and self.on_lift()

    def pos(self):
        return self.st["px"], self.st["py"]

    def cell(self):
        return self.st["px"] // TW, self.st["py"] // TH

    def rest(self, limit=60):
        still, last = 0, None
        for _ in range(limit):
            self.step()
            still = still + 1 if self.pos() == last else 0
            last = self.pos()
            if still >= 3:
                return

    def walk(self, x, limit=120):
        stuck = 0
        for _ in range(limit):
            px, py = self.pos()
            if abs(px - x) < 6:
                break
            keys = ["JK_RIGHT" if x > px else "JK_LEFT"]
            if stuck > 2:
                keys.append("JK_UP")
            self.step(keys)
            stuck = stuck + 1 if self.pos()[0] == px else 0
        self.step()

    def obj(self, o):
        for q in self.st["objs"]:
            if q["name"] == o["name"] and abs(q["x"] - o["x"]) < 20 and abs(q["y"] - o["y"]) < 20:
                return q["ai"], q["state"]
        return None


def attempt(base, leg, p):
    """Try policy p in a copy of the game.  (the copy if it did the move else None, where it ended)"""
    kind, src, dst, obj = leg
    r = base.fork()
    before = None
    if dst in LIFT_STOPS:
        r.stop = dst
    def arrived():
        if abs(r.cell()[0] - dst[0]) > 1:
            return False
        # ... or the target is a lift stop, we stood on the lift there and it has taken us on
        return abs(r.cell()[1] - dst[1]) <= 1 or (r.rode and r.on_lift())
    tx = dst[0] * TW + TW // 2
    changed = lambda: before is not None and r.obj(obj) is not None and r.obj(obj) != before
    ok = False
    try:
        r.rest()
        if kind == "press":
            before = r.obj(obj)
        for _ in range(p.get("wait", 0)):
            r.step()
        if p.get("blast") and not r.blast(src, dst):
            raise StopIteration                     # no hidden wall here: nothing new to try
        t = p["type"]
        if t == "walk":
            goal_x = obj["x"] if kind == "exit" else tx
            r.walk(goal_x, 40 + abs(goal_x - r.pos()[0]) // 4)
            if kind == "exit":
                for i in range(40):
                    r.step(["JK_DOWN"] if i % 8 < 4 else [])
            r.rest()
        elif t == "press" and obj["name"] == "SWITCH_BALL":     # shot, not pressed
            r.walk(src[0] * TW + TW // 2)
            r.rest()
            before = r.obj(obj)
            r.target = (obj["x"], obj["y"])
            for _ in range(90):
                r.step()
                if changed():
                    break
            r.target = None
            r.step()
        elif t == "press" and obj["name"] == "RESTART_POSITION":
            r.walk(obj["x"])
            r.rest()
            before = r.obj(obj)
            r.save_station()
        elif t == "press":
            r.walk(obj["x"])
            r.rest()
            before = before or r.obj(obj)
            for i in range(16):
                r.step(["JK_DOWN"] if i % 8 < 4 else [])
                if changed():
                    break
            r.step()
        elif t == "kill":
            for i in range(300):
                seen = r.obj(obj)
                if (seen and seen[0]) or (not seen and not r.foes()):
                    break
                if obj["targets"]:
                    r.target = obj["targets"][(i // 40) % len(obj["targets"])]
                r.step()
            r.target = None
            r.rest()
            seen = r.obj(obj)
            ok = not seen or seen[0] != 0      # out of view: the barrier's move tells
        elif t == "climb":
            if p["off"] is not None:
                r.walk((tx if obj is None else obj) + p["off"])
            key = "JK_UP" if dst[1] < src[1] else "JK_DOWN"
            for _ in range(150):
                if (r.pos()[1] <= dst[1] * TH) if key == "JK_UP" else (r.pos()[1] >= dst[1] * TH):
                    break
                r.step([key])
            for _ in range(p["extra"]):
                r.step([key])
            for _ in range(10):
                px = r.pos()[0]
                r.step(["JK_RIGHT" if tx > px + 6 else "JK_LEFT"] if abs(tx - px) > 6 else [])
            r.rest()
        elif t == "use":
            r.walk(src[0] * TW + TW // 2 if obj is None else obj)
            for i in range(60):
                r.step(["JK_DOWN"] if i % 8 < 4 else [])
                if arrived():
                    break
            r.rest()
        elif t == "ride":
            x = obj if obj is not None else tx
            r.walk(x)
            if p["jump"]:
                for _ in range(4):
                    r.step(["JK_UP"])
            for i in range(160):
                r.step(["JK_DOWN"] if i < 4 or (i % 24 < 3 and abs(r.pos()[1] - dst[1] * TH) > 30) else [])
                if abs(r.pos()[1] - dst[1] * TH) < 16 and i > 8:
                    break
            r.walk(tx, 40)
            r.rest()
        else:
            r.walk(src[0] * TW + TW // 2 + p["x0"], 40)
            start_y = r.pos()[1]
            air = 0
            for i in range(110):
                px, py = r.pos()
                if p["jump"] or air or abs(py - start_y) > 8:
                    air += 1
                keys = []
                if i < p["jump"]:
                    keys.append("JK_UP")
                go = "JK_RIGHT" if p["d"] > 0 else "JK_LEFT"
                if p["hold"] == "seek":
                    if not air and not p["jump"]:
                        keys.append(go)                      # walk off the edge
                    elif air > p["start"] and abs(tx - px) >= 8:
                        keys.append("JK_RIGHT" if tx > px else "JK_LEFT")
                elif p["start"] <= i < p["start"] + p["hold"]:
                    keys.append(go)
                if p["down"] and i % 3 == 1 and i > 2:
                    keys.append("JK_DOWN")
                r.step(keys)
                if kind == "press" and changed():
                    break
                if i > 12 and r.pos() == (px, py) and not keys:
                    break
            r.rest()
            # landed on the right floor a little off: walk the rest
            if kind != "press" and abs(r.cell()[1] - dst[1]) <= 1 and 1 < abs(r.cell()[0] - dst[0]) <= 3:
                r.walk(tx, 30)
                r.rest()
        if kind not in ("exit", "kill"):          # accept only what still holds with every key released
            for _ in range(20):
                r.step()
        if kind == "press":
            ok = changed()
        elif kind == "exit":
            ok = False
        elif kind != "kill":
            ok = arrived()
    except StopIteration:
        ok = kind == "exit" and r.st is not None
    end = r.pos() if r.st else None
    if ok and r.st and kind != "exit" and r.wedged():
        ok = False
    if ok:
        return r, end
    r.close()
    return None, end


def replays(level, path, units):
    """Does the saved script, replayed open-loop, leave the level?"""
    with tempfile.TemporaryDirectory() as t:
        r = Play.start(level)                      # a fresh game only for its working directory and arguments
        args = [BIN, "-script", path, "-trace", t + "/trace", "-frames", str(units)] + r.g.args[r.g.args.index("-f"):]
        env = dict(os.environ, ABUSE_SAVE_PATH=t + "/", ABUSE_TMP_PATH=t + "/", ABUSE_SEED="0",
                   ABUSE_HL_KEEPSAVE="1", ABUSE_NO_DAMAGE="1")
        subprocess.run(args, cwd=r.g.cwd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        r.close()
        shutil.rmtree(r.g.tmp, ignore_errors=True)
        return any(b"lvl=levels/level%02d" % (level + 1) in l for l in open(t + "/trace", "rb"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--out")
    ap.add_argument("--tries", type=int, default=240, help="policies tried per move at most")
    ap.add_argument("--jobs", type=int, default=8)
    ap.add_argument("--keep", help="file to save the start state of every failed move to")
    a = ap.parse_args()
    kept = {}
    legs = route(a.level)
    out = a.out or os.path.join(ROOT, "oracle", "plans", "level%02d.check.txt" % a.level)
    if legs is None:
        print("level %d: the planner has no route" % a.level)
        return 1
    log = ["# tools/runplan.py %d: the planner's route tried in the game, move by move" % a.level]
    failed, warps = 0, []
    base = Play.start(a.level)
    tmp = base.g.tmp
    base.rest()
    with ThreadPoolExecutor(a.jobs) as pool:
        for n, leg in enumerate(legs):
            kind, src, dst, obj = leg
            todo = itertools.islice(policies(*leg), a.tries)
            win, tried, ends = None, 0, []
            while win is None:
                batch = list(itertools.islice(todo, a.jobs))
                if not batch:
                    break
                for r, end in pool.map(lambda p: attempt(base, leg, p), batch):
                    tried += 1
                    ends.append(end)
                    if r and win is None:
                        win = r
                    elif r:
                        r.close()
            what = "%s %s->%s%s" % (kind, src, dst, " #%d" % obj["idx"] if isinstance(obj, dict) else "")
            if win:
                base.close()                       # the copy that did it carries on: nothing is replayed
                base = win
                line = "%3d ok      %s  (try %d)" % (n, what, tried)
            else:
                failed += 1
                if a.keep:                        # the state a failed move started from, to look into it
                    kept[n] = (leg, list(base.g.events), list(warps), base.st["unit"], base.pos())
                    pickle.dump(kept, open(a.keep, "wb"))
                near = [e for e in ends if e]
                best = min(near, key=lambda e: abs(e[0] // TW - dst[0]) + abs(e[1] // TH - dst[1])) if near else None
                line = "%3d FAILED  %s  (%d tries, nearest end %s)" % (
                    n, what, tried, best and (best[0] // TW, best[1] // TH))
                spare = base.fork()
                warps.append((base.st["unit"], dst[0] * TW + TW // 2, dst[1] * TH))
                try:                               # put the player at the target, keep everything else
                    base.g.warp(dst[0] * TW + TW // 2, dst[1] * TH)
                    base.step(); base.rest()
                    spare.close()
                except StopIteration:
                    line += "; the warp past it ended the game"
                    base.close()
                    base = spare
            log.append(line)
            print(line, flush=True)
            open(out, "w").write("\n".join(log) + "\n")
    log.append("%d moves, %d failed" % (len(legs), failed))
    print(log[-1])
    open(out, "w").write("\n".join(log) + "\n")
    if not failed:
        path = os.path.join(ROOT, "oracle", "cases", "plan-level%02d.script" % a.level)
        units = base.st["unit"] + 60
        base.g.save(path, units)
        print("saved", path, "- replay leaves the level:", replays(a.level, path, units))
    base.close()
    shutil.rmtree(tmp, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
