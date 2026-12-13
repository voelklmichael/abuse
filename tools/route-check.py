#!/usr/bin/env python3
"""Test the movement model against a human run: for every leg of the mission (one used
object to the next), with all doors open, can the planner get there?  For a failing leg,
show the first place the human went that the planner cannot reach, and what is near it.

    tools/route-check.py 2 oracle/missions/level02-human.txt oracle/recordings/human-level02.pos [-v]
"""
import os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, snap

level = int(sys.argv[1]); verbose = "-v" in sys.argv
lv = Level(level)
lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
lv.blocked = frozenset()                                    # every door open: movement only
by = {o["idx"]: o for o in lv.objs}
P = [tuple(map(int, l.split())) for l in open(sys.argv[3])]
start = next(o for o in lv.objs if o["name"] == "START")
prev, pt, pn, ok, bad = snap(lv, start["x"], start["y"]), 0, "start", 0, 0
for line in open(sys.argv[2]):
    m = re.match(r"(use|ride) (\d+)(?: at (\d+) (\d+))?.*?# t(\d+)", line)
    if not m:
        continue
    o, t = by[int(m[2])], int(m[5])
    cell = (int(m[3]), int(m[4])) if m[3] else lv.switch_cell(o)
    name = "%s#%d" % (o["name"], o["idx"])
    if lv.plan(prev, lambda u: u == cell) is None:
        bad += 1
        reach = lv.reach(prev, 100000)
        leg = [(u, x, y) for u, x, y in P if pt <= u <= t]
        def near(x, y):                                     # reachable within a cell or two (jumps, ladders)
            return any((x // 30 + dc, y // 15 + dr) in reach for dc in (-1, 0, 1) for dr in range(-1, 4))
        i = next((i for i, (u, x, y) in enumerate(leg) if not near(x, y)), None)
        print("NO PATH %-24s -> %-24s from cell %s to %s" % (pn, name, prev, cell))
        if i is not None:
            u, x, y = leg[i]
            x0, y0 = leg[max(i - 1, 0)][1:]
            objs = sorted({"%s#%d(%d,%d)" % (q["name"], q["idx"], q["x"], q["y"]) for q in lv.objs
                           if min(abs(q["x"] - x0) + abs(q["y"] - y0), abs(q["x"] - x) + abs(q["y"] - y)) < 90
                           and q["name"].startswith(("SPRING", "TRAP", "SMART", "TP_", "TELE", "PUSHER", "STEP", "BLOCK", "LADDER", "SWITCH_DOOR", "BOLDER"))})
            print("    human: t%d (%d,%d) -> (%d,%d)   near: %s" % (u, x0, y0, x, y, " ".join(objs) or "-"))
    else:
        ok += 1
    pn = name
    if m[1] == "ride" and lv.ride.get(cell):
        prev = lv.ride[cell][0][0]
    elif o["name"] in ("TP_DOOR", "TELE2") and cell in lv.tele:
        prev = lv.tele[cell][0]
    else:
        prev = cell
    pt = t
print("%d legs connected, %d not" % (ok, bad))
