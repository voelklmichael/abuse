#!/usr/bin/env python3
"""Static route finder: no game runs.  Searches over (position, switch state) using
the level's own logic network.

    tools/logicplan.py LEVEL [--out oracle/missions/levelNN.txt] [--max-states N]

Semantics taken from the game's lisp (doors.lsp, gates.lsp, switch.lsp):
  * every object has an 'aistate'; non-zero = signal on
  * SWITCH_ONCE: latches on when used.  SWITCH / SWITCH_*: toggles each use.
  * SENSOR: on only while the player is near it (not latched)
  * GATE_AND / OR / XOR / NOT combine all linked objects (AND of nothing = on)
  * GATE_DELAY: follows its input after a delay.  Modelled optimistically: once its
    input has been on while the player was around, it counts as on from then on
  * SWITCH_DOOR: open while its first linked object is on, closed otherwise
Not modelled (yet): hidden walls, trap doors, enemies, moving platforms other than the
elevator edges the planner already knows, timing.
"""
import argparse, heapq, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, TW, TH, snap, ROOT

LATCH_ONCE = {"SWITCH_ONCE", "RESTART_POSITION"}   # a used save station stays "activated"
TOGGLE = re.compile(r"SWITCH(_DELAY|_BALL|_MOVER|_DIMMER)?$")
SENSOR_DX, SENSOR_DY = 70, 60                # more generous than the 50x30 box: optimistic


FLOOR_DOORS = {}      # doors lying in the floor (open = hole); found by inspection
FLOORS=set('S=/'); SOLIDS=set('S=')

class Net:
    def __init__(self, lv):
        self.lv = lv
        self.by = {o["idx"]: o for o in lv.objs}
        self.doors = [o for o in lv.objs if o["name"] == "SWITCH_DOOR" and o.get("links")]
        self.sensors = [o for o in lv.objs if o["name"] == "SENSOR"]
        # relevant leaves: anything reachable from a door's first link
        self.relevant = set()
        self.delays = set()
        for d in self.doors:
            self._collect(d["links"][0], set())
        self.switches = [self.by[i] for i in sorted(self.relevant)
                         if self.by[i]["name"] in LATCH_ONCE or TOGGLE.match(self.by[i]["name"])]
        self._memo = {}

    def _collect(self, i, seen):
        if i in seen or i not in self.by:
            return
        seen.add(i)
        self.relevant.add(i)
        if self.by[i]["name"] == "GATE_DELAY":
            self.delays.add(i)
        for j in self.by[i].get("links", []):
            self._collect(j, seen)

    def active_sensors(self, cell):
        px, py = cell[0] * TW + TW // 2, cell[1] * TH + TH // 2
        return frozenset(o["idx"] for o in self.sensors if o["idx"] in self.relevant
                         and abs(o["x"] - px) < SENSOR_DX and abs(o["y"] - py) < SENSOR_DY)

    def eval(self, S, act):
        """signals (set of idx that are on) for latched/delay set S and active sensors act."""
        key = (S, act)
        r = self._memo.get(key)
        if r is not None:
            return r
        on = {}

        def sig(i, depth=0):
            if i in on:
                return on[i]
            o = self.by.get(i)
            if o is None or depth > 12:
                return False
            on[i] = False                      # cycles: treat as off while evaluating
            n = o["name"]
            ins = o.get("links", [])
            if n == "SENSOR": v = i in act
            elif n.startswith("GATE_"):
                vals = [sig(j, depth + 1) for j in ins]
                if n == "GATE_AND": v = all(vals)
                elif n == "GATE_OR": v = any(vals)
                elif n == "GATE_XOR": v = sum(vals) % 2 == 1
                elif n == "GATE_NOT": v = not any(vals)
                elif n == "GATE_DELAY": v = (i in S) or any(vals)
                else: v = any(vals)
            else: v = i in S                    # switches
            on[i] = v
            return v
        for i in self.relevant:
            sig(i)
        r = frozenset(i for i, v in on.items() if v)
        self._memo[key] = r
        return r

    def is_floor_door(self, d):
        lv = self.lv
        c, r = d["x"] // TW, d["y"] // TH
        return d["idx"] in FLOOR_DOORS.get(lv.n, ())

    def closed_cells(self, on):
        cells = set(); holes = set()
        for d in self.doors:
            c, r = d["x"] // TW, d["y"] // TH
            if self.is_floor_door(d):
                if d["links"][0] in on:
                    for rr in range(r, min(r + 4, self.lv.H)):
                        holes.add((c, rr))
                continue
            if d["links"][0] not in on:
                for rr in range(r - 2, r + 1):
                    cells.add((c, rr))
        self.lv.holes = frozenset(holes)
        return frozenset(cells)


def search(lv, net, start, goal_fn, swcell, max_states=400000):
    S0 = frozenset()
    pq = [(0, 0, start, S0)]
    best = {(start, S0): 0}
    prev = {}
    tick = 0
    n = 0
    while pq:
        d, _, cell, S = heapq.heappop(pq)
        if d > best.get((cell, S), 1e18):
            continue
        n += 1
        if n > max_states:
            return None, n
        act = net.active_sensors(cell)
        on = net.eval(S, act)
        # delay gates latch when their input is on around the player
        newS = S
        for di in net.delays:
            if di not in newS and di in on:
                newS = newS | {di}
        if newS != S:
            on = net.eval(newS, act)
            key = (cell, newS)
            if d < best.get(key, 1e18):
                best[key] = d; prev[key] = ((cell, S), ("latch", di)); tick += 1
                heapq.heappush(pq, (d, tick, cell, newS))
            continue
        if goal_fn(cell):
            path = []
            k = (cell, S)
            while k in prev:
                p, act_ = prev[k]
                path.append((k, act_)); k = p
            path.reverse()
            return path, n
        lv.blocked = net.closed_cells(on)
        nxt = [((v, S), cost, kind) for v, cost, kind in lv.moves(*cell)]
        for o in net.switches:                  # use a switch standing at its cell
            if swcell[o["idx"]] == cell:
                i = o["idx"]
                if o["name"] in LATCH_ONCE:
                    if i not in S: nxt.append(((cell, S | {i}), 6, ("press", i)))
                else:
                    nxt.append(((cell, S ^ {i}), 6, ("press", i)))
        for (v, S2), cost, kind in nxt:
            key = (v, S2)
            nd = d + cost
            if nd < best.get(key, 1e18):
                best[key] = nd; prev[key] = ((cell, S), kind); tick += 1
                heapq.heappush(pq, (nd, tick, v, S2))
    if os.environ.get("LP_DBG"):
        from collections import Counter
        cnt = Counter(S for (c, S) in best)
        for S, k in cnt.most_common(12):
            print("  S=%s cells=%d" % (sorted(S), k))
    return None, n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--out")
    ap.add_argument("--max-states", type=int, default=400000)
    ap.add_argument("--start", help="px,py of the start (default: the level's START object)")
    a = ap.parse_args()
    lv = Level(a.level)
    lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
    net = Net(lv)
    if a.start:
        px, py = map(int, a.start.split(","))
    else:
        s = next(o for o in lv.objs if o["name"] == "START")
        px, py = s["x"], s["y"]
    start = snap(lv, px, py)
    exits = [o for o in lv.objs if o["name"].startswith("NEXT_LEVEL")]
    ec = {(o["x"] // TW, o["y"] // TH) for o in exits}
    goal = lambda c: any(abs(c[0] - e[0]) <= 1 and abs(c[1] - e[1]) <= 3 for e in ec)
    swcell = {o["idx"]: lv.switch_cell(o) for o in net.switches}
    print("level %d: start %s, exits %s, %d relevant switches %s, %d doors, %d delays"
          % (a.level, start, sorted(ec), len(net.switches), [o["idx"] for o in net.switches], len(net.doors), len(net.delays)))
    path, n = search(lv, net, start, goal, swcell, a.max_states)
    print("explored %d states" % n)
    if path is None:
        print("NO ROUTE in the model")
        return 1
    steps = []
    for (cell, S), act in path:
        if isinstance(act, tuple):
            steps.append((act[0], act[1], cell))
    print("route: %d edges, high-level events:" % len(path))
    for ev in steps:
        print("  ", ev)
    if a.out:
        with open(a.out, "w") as f:
            f.write("# generated by tools/logicplan.py (static search, not yet verified in game)\n")
            for kind, i, cell in steps:
                if kind == "press":
                    f.write("use %d\n" % i)
                elif kind == "latch":
                    f.write("goto %d %d      # delay gate %d latches here (be near its sensor)\n" % (cell[0], cell[1], i))
            f.write("exit\n")
        print("wrote", a.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
