#!/usr/bin/env python3
"""Static route finder: no game runs.  Searches over (position, switch state) using
the level's own logic network.

    tools/logicplan.py LEVEL [--out oracle/missions/levelNN.txt] [--max-states N]

Semantics taken from the game's lisp (doors.lsp, gates.lsp, switch.lsp):
  * every object has an 'aistate'; non-zero = signal on
  * SWITCH_ONCE: latches on when used.  SWITCH / SWITCH_DELAY: toggles each use.
  * SWITCH_BALL: shot once, then stays on.  SWITCH_DIMMER only passes its input on.
  * DEATH_SENSOR: on once its enemies are dead.  Assumed they can be killed at any
    time; all those behind one barrier are killed together
  * SENSOR: on only while the player is near it (not latched)
  * GATE_AND / OR / XOR / NOT combine all linked objects (AND of nothing = on)
  * GATE_DELAY: follows its input after a delay.  Modelled optimistically: once its
    input has been on while the player was around, it counts as on from then on
  * SWITCH_DOOR: open while its first linked object is on, closed otherwise
  * TRAP_DOOR*: a floor while off, a hole while on
  * STEP: there while its link is on, gone while off
  * FORCE_FIELD: blocks while its link is on (always, without a link)
  * a lift with a third link only works while that is on
Not modelled (yet): hidden walls and blocks (assumed shot away), enemies, moving platforms other than the
elevator edges the planner already knows, timing.
"""
import argparse, heapq, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, TW, TH, SOLID, FLOOR, snap, step_cell, trap_cells, ROOT

LATCH_ONCE = {"SWITCH_ONCE", "SWITCH_BALL", "RESTART_POSITION"}   # a used save station stays "activated"
TOGGLE = re.compile(r"SWITCH(_DELAY)?$")
SENSOR_DX, SENSOR_DY = 70, 60                # more generous than the 50x30 box: optimistic


def gate_source(o):
    """Index of the object whose signal controls barrier / mover o; None if it is not controlled."""
    n, links = o["name"], o.get("links", [])
    if n == "SWITCH_DOOR" or n.startswith("TRAP_DOOR") or n in ("STEP", "FORCE_FIELD"):
        return links[0] if links else None
    if n.startswith("SMART_PLAT") and len(links) == 3:       # two end sensors and a switch
        return links[2]
    return None

class Net:
    def __init__(self, lv):
        self.lv = lv
        self.by = {o["idx"]: o for o in lv.objs}
        self.doors = [o for o in lv.objs if o["name"] == "SWITCH_DOOR" and o.get("links")]
        self.sensors = [o for o in lv.objs if o["name"] == "SENSOR"]
        self.gated = [o for o in lv.objs if gate_source(o) in self.by]
        # relevant leaves: anything that feeds a door, trap door, step, field or lift
        self.relevant = set()
        self.delays = set()
        for o in self.gated:
            self._collect(gate_source(o), set())
        # an OR gate that feeds itself (through other gates) keeps its value once on: a latch
        for i in list(self.relevant):
            if self.by[i]["name"] == "GATE_OR" and self._in_cycle(i):
                self.delays.add(i)
        self.all_ride = {k: list(v) for k, v in lv.ride.items()}
        self._geo = {}
        lv.arcs = True
        self.kills = sorted({frozenset(k) for k in (self._kills(gate_source(o)) for o in self.gated) if k},
                            key=sorted)
        self.switches = [self.by[i] for i in sorted(self.relevant)
                         if self.by[i]["name"] in LATCH_ONCE or TOGGLE.match(self.by[i]["name"])]
        # using a teleporter makes it signal (aistate 1 during the jump); gates that feed back
        # into themselves keep that on, so treat the use as a latch
        self.telecell = {}
        for o in lv.objs:
            if o["name"] in ("TP_DOOR", "TELE2") and o["idx"] in self.relevant:
                self.telecell.setdefault(lv._ground_below(o["x"], o["y"]), set()).add(o["idx"])
        self._memo = {}

    def _in_cycle(self, i0):
        seen, stack = set(), list(self.by[i0].get("links", []))
        while stack:
            j = stack.pop()
            if j == i0:
                return True
            o = self.by.get(j)
            if j in seen or o is None or not o["name"].startswith("GATE_"):
                continue
            seen.add(j); stack += o.get("links", [])
        return False

    def _kills(self, i, seen=()):
        o = self.by.get(i)
        if o is None or i in seen:
            return set()
        if o["name"] == "DEATH_SENSOR":
            return {i}
        return set().union(set(), *(self._kills(j, seen + (i,)) for j in o.get("links", [])))

    def _collect(self, i, seen):
        if i in seen or i not in self.by:
            return
        seen.add(i)
        self.relevant.add(i)
        if self.by[i]["name"] == "GATE_DELAY":
            self.delays.add(i)
        if self.by[i]["name"] == "DEATH_SENSOR":
            return                              # its links are the enemies, not inputs
        for j in self.by[i].get("links", []):
            self._collect(j, seen)

    def active_sensors(self, cell):
        px, py = cell[0] * TW + TW // 2, cell[1] * TH      # py: the feet line, like the player's y
        # the box is per sensor (fields xvel/yvel in the level file); distance is strictly less
        return frozenset(o["idx"] for o in self.sensors if o["idx"] in self.relevant
                         and abs(o["x"] - px) < o.get("xv", SENSOR_DX) and abs(o["y"] - py) < o.get("yv", SENSOR_DY))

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
            if o is None or depth > 200:
                return False
            on[i] = False                      # cycles: treat as off while evaluating
            n = o["name"]
            ins = o.get("links", [])
            if n == "SENSOR": v = i in act
            elif n == "SWITCH_DIMMER": v = any([sig(j, depth + 1) for j in ins])
            elif n.startswith("GATE_"):
                vals = [sig(j, depth + 1) for j in ins]
                if n == "GATE_AND": v = all(vals)
                elif n == "GATE_OR": v = (i in S and i in self.delays) or any(vals)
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

    def apply(self, on):
        """Put the level's geometry into the state given by the signals in `on`."""
        lv = self.lv
        if on not in self._geo:
            self._geo[on] = self._geometry(on)
        lv.blocked, lv.holes, lv.traps, lv.ride = self._geo[on]

    def _geometry(self, on):
        lv = self.lv
        solid, holes, traps, dead = set(), set(), set(), []
        for o in lv.objs:
            n = o["name"]
            src = gate_source(o)
            live = src in on
            c, r = o["x"] // TW, o["y"] // TH
            if n == "SWITCH_DOOR" and src is not None and not live:
                solid.update((c, rr) for rr in range(r - 2, r + 1))
            elif n.startswith("TRAP_DOOR"):
                if live:
                    holes.update(trap_cells(o)); traps.update(trap_cells(o))
                else:
                    solid.update(trap_cells(o))
            elif n == "STEP" and src is not None and not live:
                holes.add(step_cell(o))
            elif n == "FORCE_FIELD" and (src is None or live):
                for rr in range(r, min(r + 14, lv.H)):
                    if lv.map[rr][c] in SOLID:
                        break
                    solid.add((c, rr))
            elif n.startswith("SMART_PLAT") and src is not None and not live:
                dead.append(o)
        ride = self.all_ride
        if dead:                                    # a lift that is switched off carries nobody
            stopped = {o["x"] // TW * TW + TW // 2 for o in dead}
            ride = {k: [e for e in v if e[2] not in stopped] for k, v in ride.items()}
            ride = {k: v for k, v in ride.items() if v}
            for o in dead:                          # ... and it stays at its own spot: the other stop is air
                for i in o.get("links", [])[:2]:
                    e = lv.by_idx.get(i)
                    if e:
                        c, r = e["x"] // TW, e["y"] // TH
                        if (c, r) != (o["x"] // TW, o["y"] // TH) and lv.map[r][c] not in FLOOR:
                            holes.add((c, r))
        return frozenset(solid), frozenset(holes), frozenset(traps), ride


def path_to(prev, k):
    path = []
    while k in prev:
        p, act = prev[k]
        path.append((k, act)); k = p
    path.reverse()
    return path


BALL_RANGE = 360                    # px: how far the player shoots at a SWITCH_BALL


def can_press(lv, o, spot, cell):
    """Can the player standing in `cell` operate switch o (whose standing spot is `spot`)?
    A SWITCH_BALL is shot (hurtable, lisp/general.lsp): any cell with a free line to it will do."""
    if o["name"] != "SWITCH_BALL":
        return spot == cell
    px, py = cell[0] * TW + TW // 2, cell[1] * TH - 20          # about the gun's height
    bx, by = o["x"], o["y"] - 8
    dx, dy = bx - px, by - py
    dist = max(abs(dx), abs(dy))
    if dist > BALL_RANGE:
        return False
    for k in range(1, dist // 6):
        x, y = px + dx * k * 6 // dist, py + dy * k * 6 // dist
        if lv.solid(x // TW, y // TH):
            return False
    return True


def search(lv, net, start, goal_fn, swcell, max_states=400000, visit=None):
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
        if visit:
            visit(cell, S, on, lambda k=(cell, S): path_to(prev, k))
        if goal_fn(cell):
            return path_to(prev, (cell, S)), n
        net.apply(on)
        nxt = [((v, S), cost, kind) for v, cost, kind in lv.moves(*cell)]
        for o in net.switches:                  # use a switch standing at its cell
            if can_press(lv, o, swcell[o["idx"]], cell):
                i = o["idx"]
                if o["name"] in LATCH_ONCE:
                    if i not in S: nxt.append(((cell, S | {i}), 6, ("press", i)))
                else:
                    nxt.append(((cell, S ^ {i}), 6, ("press", i)))
        for k in net.kills:
            if not k <= S:
                nxt.append(((cell, S | k), 6, ("kill", min(k))))
        if cell in net.telecell:
            nxt = [(((v, S | net.telecell[cell]) if k == "use" else (v, S2)), c, k) for (v, S2), c, k in nxt]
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
