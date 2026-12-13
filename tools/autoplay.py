#!/usr/bin/env python3
"""Planner-driven bot: plans over the level's tile map (oracle/levels/raw/*.map,
from tools/level-overview.py) towards the level exit, shoots enemies in range,
presses switches it walks past.  Starts from the max-weapons savegame.

    tools/autoplay.py LEVEL [--units N] [--data abuse-200] [--seed S] [--nosave] [--out FILE]

Physics measured on the oracle (px): tiles are 30 wide x 15 high, walking is 9/tick
(also in the air), a jump rises ~37 px (2.5 tiles) in 4 ticks and lands 8 ticks
later.  Player y is the feet line: the ground cell is (px//30, py//15).
"""
import argparse, heapq, os, re, sys, random
sys.path.insert(0, os.path.dirname(__file__))
from play import Game, ROOT

TW, TH = 30, 15
BODY = 3                       # body height in cells
SOLID = set("S=/")


class Level:
    def __init__(self, n):
        raw = os.path.join(ROOT, "oracle", "levels", "raw")
        rows = open(os.path.join(raw, "level%02d.spe.map" % n)).read().split("\n")
        m = re.match(r"tile (\d+)x(\d+) size (\d+)x(\d+)", rows[0])
        self.W, self.H = int(m.group(3)), int(m.group(4))
        self.map = rows[1:1 + self.H]
        self.objs = []
        for line in open(os.path.join(raw, "level%02d.spe.txt" % n)):
            if line.startswith("obj "):
                t = line.split()
                d = dict(idx=int(t[1]), name=t[2])
                for kv in t[3:]:
                    k, _, v = kv.partition("=")
                    if k in ("x", "y"):
                        d[k] = int(v)
                    elif k == "links":
                        d["links"] = [int(x) for x in v.split(",") if x and x != "-1"]
                self.objs.append(d)

    def solid(self, c, r):
        if c < 0 or c >= self.W or r < 0:
            return True
        if r >= self.H:
            return False          # below the map: open air (pit)
        return self.map[r][c] in SOLID

    def hurt(self, c, r):
        return 0 <= r < self.H and 0 <= c < self.W and self.map[r][c] == "!"

    def free_body(self, c, r):    # standing on ground row r: rows r-BODY..r-1 must be empty
        return all(not self.solid(c, k) and not self.hurt(c, k) for k in range(r - BODY, r))

    def ground(self, c, r):
        return self.solid(c, r) and not self.hurt(c, r) and self.free_body(c, r)

    # ---- moves: (dest cell, cost, kind) ----
    def moves(self, c, r):
        out = []
        for d in (-1, 1):
            nc = c + d
            # walk / step up / step down along the ground
            for dr, cost in ((0, 1), (-1, 2)):
                if self.ground(nc, r + dr) and (dr == 0 or self.free_body(c, r + dr)):
                    out.append(((nc, r + dr), cost, "walk" if dr == 0 else "jump"))
                    break
            # fall off the edge: land in nc..nc+2d column below
            if not self.solid(nc, r) and self.free_body(nc, r):
                for k in (1, 2):
                    cc = c + d * k
                    if k == 2 and (self.solid(nc, r - 1) or self.solid(cc, r - 1)):
                        break
                    for rr in range(r, min(r + 60, self.H + 2)):
                        if rr > r and not self.free_body(cc, rr):
                            break
                        if self.ground(cc, rr) and rr > r - 1:
                            out.append(((cc, rr), 2 + (rr - r) * 0.2 + k, "fall"))
                            break
                    else:
                        continue
            # jumps: gap crossing / climbing up to 2 cells
            for dc in (1, 2, 3):
                cc = c + d * dc
                for dr in (0, -1, -2):
                    if dr == 0 and dc == 1:
                        continue                       # plain walk
                    if dr != 0 and dc > 2:
                        continue
                    if not self.ground(cc, r + dr):
                        continue
                    top = min(r, r + dr) - BODY - 1    # headroom for the arc
                    ok = True
                    for k in range(1, dc + 1):
                        x = c + d * k
                        for y in range(top, r - 0):
                            if y >= r + dr and k == dc:
                                continue
                            if self.solid(x, y) and y < r + (dr if k == dc else 0) + 0:
                                ok = False
                    # vertical clearance at the takeoff column
                    for y in range(top, r - BODY):
                        if self.solid(c, y):
                            ok = False
                    if ok:
                        out.append(((cc, r + dr), 3 + dc + abs(dr), "jump"))
        return out

    def plan(self, start, goals_ok):
        """Dijkstra from start cell; goals_ok(cell)->bool.  Returns [(cell, kind)...] or None."""
        pq = [(0, start)]
        best = {start: 0}
        prev = {}
        while pq:
            d, u = heapq.heappop(pq)
            if d > best.get(u, 1e18):
                continue
            if goals_ok(u):
                path = []
                while u in prev:
                    path.append((u, prev[u][1]))
                    u = prev[u][0]
                path.reverse()
                return path
            for v, cost, kind in self.moves(*u):
                nd = d + cost
                if nd < best.get(v, 1e18):
                    best[v] = nd; prev[v] = (u, kind); heapq.heappush(pq, (nd, v))
        return None


def snap(lv, px, py):
    """Ground cell under the player (search a few rows down)."""
    c, r = px // TW, py // TH
    for rr in range(r, r + 4):
        if lv.solid(c, rr):
            return (c, rr)
    return (c, r)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--units", type=int, default=4000)
    ap.add_argument("--data", default="abuse-200")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--nosave", action="store_true")
    ap.add_argument("--out")
    a = ap.parse_args()
    lv = Level(a.level)
    save = None if a.nosave else os.path.join(ROOT, "oracle", "saves", "max-level%02d.spe" % a.level)
    g = Game(level=a.level, data=a.data, max_units=a.units + 400, seed=a.seed, save=save)
    st = g.status()
    start_lvl = st["lvl"]
    exits = [o for o in lv.objs if o["name"].startswith("NEXT_LEVEL")]
    print("level %d: map %dx%d, %d exit(s): %s" % (a.level, lv.W, lv.H, len(exits), [(o["x"], o["y"]) for o in exits]))
    exit_cells = {(o["x"] // TW, o["y"] // TH) for o in exits}

    def near_exit(cell):
        return any(abs(cell[0] - ec[0]) <= 1 and abs(cell[1] - ec[1]) <= 3 for ec in exit_cells)

    def hold(k, down):
        if (k in g.held) != down:
            g.key(k, down)

    path, pi, last_plan, stuck, last_pos, deaths, n = None, 0, -999, 0, None, 0, 0
    blocked = set()                       # edges that failed
    while st is not None and st["unit"] < a.units:
        n += 1
        if st["lvl"] != start_lvl and st["state"] == 0:
            print("LEVEL CHANGED ->", st["lvl"], "at unit", st["unit"]); break
        if st["state"] != 0 or "px" not in st:
            g.go(); st = g.status(); continue
        px, py, hp = st["px"], st["py"], st["hp"]
        if hp <= 0:
            deaths += 1; path = None
            for k in list(g.held): g.key(k, False)
            g.key("JK_SPACE", "JK_SPACE" not in g.held)
            g.go(); st = g.status(); continue
        hold("JK_SPACE", False)
        cur = snap(lv, px, py)
        if (px, py) == last_pos: stuck += 1
        else: stuck = 0
        last_pos = (px, py)
        if stuck > 25 and path:                       # failed edge: forbid it, replan
            blocked.add((path[min(pi, len(path) - 1)][0], cur)); path = None; stuck = 0
        if path is None or n - last_plan > 150:
            path = lv.plan(cur, near_exit)
            last_plan, pi = n, 0
            if path is None:
                path = []
        # follow the path
        if path:
            while pi < len(path) and path[pi][0] == cur: pi += 1
            if pi < len(path):
                (tc, tr), kind = path[pi]
                tx = tc * TW + TW // 2
                dx = tx - px
                want_r, want_l = dx > 6, dx < -6
                jump = False
                if kind == "jump":
                    jump = True
                elif tr < cur[1] and abs(dx) < 80:
                    jump = True
                hold("JK_RIGHT", want_r); hold("JK_LEFT", want_l); hold("JK_UP", jump)
            else:
                hold("JK_RIGHT", False); hold("JK_LEFT", False); hold("JK_UP", False)
        else:
            ex = exits[0]["x"] if exits else px + 300
            hold("JK_RIGHT", ex > px); hold("JK_LEFT", ex <= px); hold("JK_UP", n % 8 < 3)
        # combat / use
        tgt, td = None, 9999
        for o in st["objs"]:
            if o["hurtable"] and o["hp"] > 0 and not o["name"].startswith(("RESTART", "SWITCH", "HIDDEN", "DEATH")):
                dd = abs(o["x"] - px) + abs(o["y"] - py)
                if dd < td: td, tgt = dd, o
        near_use = any(o["name"].startswith(("SWITCH", "LEVER", "TELE", "TP_DOOR", "LIFT")) and abs(o["x"] - px) < 40 and abs(o["y"] - py) < 40 for o in st["objs"])
        if near_use and n % 10 < 2:
            g.mouse_to(160, 100, 2)
        elif tgt and td < 300:
            g.mouse_to(tgt["x"] - st["vx"], tgt["y"] - st["vy"] - 8, 1)
        else:
            g.mouse_to(160 + (40 if "JK_RIGHT" in g.held else -40), 100, 0)
        if n % 100 == 0:
            print("unit %d pos=(%d,%d) cell=%s hp=%d plan=%s deaths=%d" % (st["unit"], px, py, cur, hp, (len(path) - pi) if path else None, deaths))
        g.go(); st = g.status()
    done = st is not None and st["lvl"] != start_lvl
    print("finished: unit=%s level_changed=%s deaths=%d" % (st and st["unit"], done, deaths))
    out = a.out or os.path.join(ROOT, "oracle/cases", "autoplay-level%02d.script" % a.level)
    final_units = (st["unit"] + 60) if st is not None else a.units + 50
    g.save(out, final_units)
    print("saved", out, "events:", len(g.events))
    g.close()
    ok, la, lb = g.verify(out, final_units)
    print("replay identical to live session:", ok, la, lb)


if __name__ == "__main__":
    main()
