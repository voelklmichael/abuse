#!/usr/bin/env python3
"""Turn a human recording (tools/play-record.py) into a mission file for tools/autoplay.py:
the ordered list of switches / teleporters used (Down pressed next to one) and lifts ridden.

    tools/route-to-mission.py 2 oracle/recordings/human-level02 > oracle/missions/level02-human.txt
"""
import os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level
import logic

level, base = int(sys.argv[1]), sys.argv[2]
lv = Level(level); lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_doors()
objs = lv.objs
P = [tuple(map(int, l.split())) for l in open(base + ".pos")]
keys = [(int(t), d, int(k)) for t, _, d, k in (l.split() for l in open(base + ".rec") if " key " in l)]

steps = []                                                  # (tick, kind, idx)
# action key (Down, 257) next to something usable; position samples are 15 ticks apart
last = -999
for t, d, k in keys:
    if k != 257 or d != "down" or t - last < 15:
        last = t if k == 257 else last
        continue
    last = t
    near = [p for p in P if abs(p[0] - t) <= 15]
    cand = [(abs(o["x"] - x) + abs(o["y"] - y), o) for _, x, y in near for o in objs
            if (o["name"].startswith("SWITCH") and o["name"] != "SWITCH_DOOR" or o["name"] in ("TELE2", "TP_DOOR"))
            and abs(o["x"] - x) <= 45 and abs(o["y"] - y) <= 45]
    if cand:
        steps.append((t, "use", min(cand, key=lambda c: c[0])[1]["idx"]))
# lifts: carried straight up or down next to a SMART_PLAT without jump / left / right
held, ki = set(), 0
for (t0, x0, y0), (t1, x1, y1) in zip(P, P[1:]):
    used = set(held)
    while ki < len(keys) and keys[ki][0] <= t1:
        t, d, k = keys[ki]; ki += 1
        (held.add if d == "down" else held.discard)(k)
        if d == "down" and t > t0: used.add(k)
    if used & {256, 258, 259} or abs(y1 - y0) < 30 or abs(x1 - x0) > 30:
        continue
    lifts = [o for o in objs if o["name"].startswith("SMART_PLAT") and abs(o["x"] - x0) < 60 and abs(o["y"] - y0) < 60]
    if lifts:
        steps.append((t0, "ride", "%d %d" % (lifts[0]["idx"], x0)))       # x0: where the human stood

# drops: the human fell a long way down (no teleport): the planner may not know the hole
i = 0
while i < len(P) - 1:
    j = i
    while (j < len(P) - 1 and P[j+1][2] - P[j][2] >= 30 and abs(P[j+1][1] - P[j][1]) <= 80
           and abs(P[j+1][1] - P[j][1]) + abs(P[j+1][2] - P[j][2]) <= 250
           and not any(k == 256 and d == "down" and P[j][0] <= t <= P[j+1][0] for t, d, k in keys)):
        j += 1
    if P[j][2] - P[i][2] >= 150:
        steps.append((P[i][0], "drop", "%d %d" % (P[j][1], P[j][2])))
    i = max(j, i + 1)

def unloop(pts):
    """Cut out loops (failed tries, circling): from each point jump to the last time we were there."""
    out, i = [], 0
    while i < len(pts):
        x, y = pts[i]
        i = max(j for j in range(i, len(pts)) if abs(pts[j][0] - x) <= 40 and abs(pts[j][1] - y) <= 20)
        out.append(pts[i]); i += 1
    return out

# a drop that the human first had to climb for is not a plain drop: follow the recorded positions instead
for n, (t, kind, arg) in enumerate(steps):
    if kind != "drop":
        continue
    prev = max([s[0] for s in steps if s[1] != "drop" and s[0] < t], default=0)
    end = tuple(map(int, arg.split()))
    path = [(x, y) for u, x, y in P if u >= prev]
    path = path[:next(i for i, p in enumerate(path) if p == end) + 1]
    if any(path[a][1] - min(p[1] for p in path[a:]) >= 100 for a in range(len(path))):     # rises 100 px somewhere
        steps[n] = (t, "follow", ";".join("%d,%d" % p for p in unloop(path)))

by = {o["idx"]: o for o in objs}

# a trap door the human fell through needs its switch first (two switches side by side look like one press)
for t, kind, arg in list(steps):
    if kind not in ("follow", "drop"):
        continue
    pts = [tuple(map(int, p.replace(",", " ").split())) for p in arg.split(";")]
    for door in objs:
        if not door["name"].startswith("TRAP_DOOR"):
            continue
        under = any(abs(a[0] - door["x"]) <= 40 and abs(b[0] - door["x"]) <= 40 and a[1] < door["y"] + 75 and b[1] > door["y"] + 100
                    for a, b in zip(pts, pts[1:]))
        for sw in door.get("links", []):
            if under and by[sw]["name"].startswith("SWITCH") and not any(k == "use" and i == sw and u <= t for u, k, i in steps):
                steps.append((max(u for u, k, _ in steps if k == "use" and u < t) + 1, "use", sw))

# a STEP only exists while its switch is on: press it before following a path that goes over the step
for t, kind, arg in list(steps):
    if kind != "follow":
        continue
    pts = [tuple(map(int, p.split(","))) for p in arg.split(";")]
    for st_ in objs:
        if st_["name"] == "STEP" and any(abs(x - st_["x"]) <= 60 and abs(y - st_["y"]) <= 60 for x, y in pts):
            for sw in st_.get("links", []):
                if by[sw]["name"].startswith("SWITCH") and not any(k == "use" and i == sw and u <= t for u, k, i in steps):
                    steps.append((max(u for u, k, _ in steps if u < t and k != "follow"), "use", sw))

# a door behind several switches: don't copy the human's presses (trial and error), solve the gates
for door in objs:
    if not door["name"].startswith(("TRAP_DOOR", "SWITCH_DOOR")) or not door.get("links"):
        continue
    sw = logic.switches_of(by, door["links"][0])
    if len(sw) < 2:
        continue
    s = sorted(steps)
    for a in range(len(s)):
        b = a
        while b < len(s) and s[b][1] == "use" and s[b][2] in sw:
            b += 1
        if b - a >= 3:                                      # a fiddling session at those switches
            steps = s[:a] + [(s[a][0], "open", door["idx"])] + s[b:]
            break

def delayed(i, seen=()):
    """Does switch i feed a GATE_DELAY (through other gates)?  A gate lists its inputs in links."""
    return any(o["name"].startswith("GATE_") and i in o.get("links", []) and o["idx"] not in seen
               and (o["name"] == "GATE_DELAY" or delayed(o["idx"], seen + (i,))) for o in objs)

print("# generated by tools/route-to-mission.py from %s" % os.path.basename(base))
print("stand")
prev = None
for t, kind, i in sorted(steps):
    if (kind, i) != prev:
        if kind == "follow":
            print("follow %s    # up to t%d: the human's own path" % (i, t))
            prev = (kind, i); continue
        if kind == "drop":
            print("drop %s    # t%d the human fell down here" % (i, t))
            prev = (kind, i); continue
        o = by[int(str(i).split()[0])]
        if kind == "use":                       # stand on the floor the human stood on, if the planner would guess another
            stood = [y for u, x, y in P if abs(u - t) <= 30 and abs(x - o["x"]) <= 45 and abs(y - o["y"]) <= 45]
            row = max(set(stood), key=stood.count) // 15 if stood else None
            if o["name"].startswith("SWITCH") and row is not None and row != lv.switch_cell(o)[1] and row * 15 > o["y"]:
                i = "%d at %d %d" % (o["idx"], o["x"] // 30, row)
        print("%s %s    # t%d %s (%d,%d)" % (kind, i, t, o["name"], o["x"], o["y"]))
        if kind == "use" and delayed(o["idx"]):
            print("hold NONE 60    # prepared wait: doors open through a delay gate")
    prev = (kind, i)
print("exit")
