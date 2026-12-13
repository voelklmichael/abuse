#!/usr/bin/env python3
"""Find the key presses for a tricky climb by trying them in the game (breadth first).
Each node is a sequence of short moves from the start; a move is replayed in a fresh
game and leads to the place the player comes to rest.

    tools/jumpsearch.py LEVEL START_X,Y GOAL_X,Y [--press-first X ...]
"""
import argparse, os, sys, multiprocessing
sys.path.insert(0, os.path.dirname(__file__))
from play import Game

K = ("JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN")
# (keys held during the jump, ticks UP is held, ticks the direction is held)
MOVES = [(d, up, n) for d in ("JK_LEFT", "JK_RIGHT") for up, n in ((3, 3), (3, 7), (3, 12), (0, 2), (0, 5), (40, 3))] + [(None, 3, 3), (None, 40, 0), ("JK_DOWN", 0, 4), ("HOP", 4, 4)]           # HOP: jump, then the action key in mid-air (boards lifts)


def run(args):
    level, start, presses, seq = args
    os.environ["ABUSE_HL_WARP"] = "%d,%d" % start
    g = Game(level=level, data="abuse-200", max_units=305 + 2000, invincible=True)
    st = g.status()

    def step(keys=()):
        nonlocal st
        for k in K:
            if (k in g.held) != (k in keys):
                g.key(k, k in keys)
        g.go(); st = g.status()

    def rest():
        still, last = 0, None
        for _ in range(50):
            step()
            still = still + 1 if (st["px"], st["py"]) == last else 0
            last = (st["px"], st["py"])
            if still >= 3:
                return

    def walk(x):
        for _ in range(80):
            if abs(st["px"] - x) < 7:
                break
            step(("JK_RIGHT",) if st["px"] < x else ("JK_LEFT",))
        rest()

    rest()
    for x in presses:                       # switches to press first, left to right
        walk(x)
        for _ in range(2):                  # the first press does not always register
            for _ in range(4): step(("JK_DOWN",))
            rest()
    walk(start[0])
    for d, up, n in seq:
        if d == "HOP":
            for i in range(up): step(("JK_UP",))
            for i in range(n): step(("JK_DOWN",))
            rest(); continue
        for i in range(max(up, n)):
            step(([d] if d and i < n else []) + (["JK_UP"] if i < up else []))
        rest()
    pos = (st["px"], st["py"])
    world = tuple(sorted((o["x"] // 20, o["y"] // 8) for o in st["objs"] if o["name"].startswith("SMART")))   # lifts move
    events = list(g.events)
    g.close()
    return seq, pos, events, world


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("start"); ap.add_argument("goal")
    ap.add_argument("--press", type=int, nargs="*", default=[])
    ap.add_argument("--depth", type=int, default=12)
    ap.add_argument("--runs", type=int, default=2500)
    a = ap.parse_args()
    start = tuple(map(int, a.start.split(",")))
    gx, gy = map(int, a.goal.split(","))
    key = lambda p: (p[0] // 20, p[1] // 8)
    seen, frontier, runs, best = set(), [()], 0, None
    with multiprocessing.Pool(8) as pool:
        for depth in range(a.depth):
            jobs = [(a.level, start, a.press, seq + (m,)) for seq in frontier for m in MOVES]
            jobs = jobs[:max(0, a.runs - runs)]
            runs += len(jobs)
            nxt = []
            for seq, pos, _, world in pool.map(run, jobs):
                if (key(pos), world) in seen:
                    continue
                seen.add((key(pos), world)); nxt.append((pos, seq))
                d = abs(pos[0] - gx) + abs(pos[1] - gy)
                if best is None or d < best[0]:
                    best = (d, pos, seq)
            print("depth %d: %d runs, %d new places, best %s (%d px off)" % (depth + 1, runs, len(nxt), best[1], best[0]), flush=True)
            if abs(best[1][0] - gx) <= 30 and abs(best[1][1] - gy) <= 12 or not nxt:
                break
            nxt.sort(key=lambda t: t[0][1] * 2 + abs(t[0][0] - gx))      # high and near first
            frontier = [s for _, s in nxt[:40]]
    print("RESULT", best[1], list(best[2]))


if __name__ == "__main__":
    main()
