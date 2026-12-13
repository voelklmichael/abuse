#!/usr/bin/env python3
"""Try each steered fall on a level's model route in the game.

    tools/steercheck.py LEVEL...

Each fall starts in a fresh game (warped to the take-off cell, all switches off), so a
fall through a trap door that the route opens first reports a miss.
"""
import os, sys
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, TW, TH, snap
import logicplan
from play import Game

def route_falls(n):
    lv = Level(n)
    lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
    net = logicplan.Net(lv)
    s = s0 = next(o for o in lv.objs if o["name"] == "START")
    ec = [(o["x"]//TW, o["y"]//TH) for o in lv.objs if o["name"].startswith("NEXT_LEVEL")]
    goal = lambda c: any(abs(c[0]-e[0]) <= 1 and abs(c[1]-e[1]) <= 3 for e in ec)
    sw = {o["idx"]: lv.switch_cell(o) for o in net.switches}
    path, _ = logicplan.search(lv, net, snap(lv, s["x"], s["y"]), goal, sw)
    out = []
    prev = (snap(lv, s0["x"], s0["y"]), frozenset())
    for k, act in path or []:
        cell, S = prev; dst = k[0]; prev = k
        if act != "fall": continue
        net.apply(net.eval(S, net.active_sensors(cell)))
        keep, lv.steered_falls = lv.steered_falls, lambda *a: []
        plain = {v for v, _, kk in lv.moves(*cell)}
        lv.steered_falls = keep
        if dst not in plain: out.append((cell, dst))
    return path is not None, out

def attempt(n, a, b, style):
    px, py = a[0]*TW+15, a[1]*TH
    tx = b[0]*TW+15
    d = 1 if b[0] >= a[0] else -1
    os.environ["ABUSE_HL_WARP"] = "%d,%d" % (px, py)
    g = Game(level=n, data="abuse-200", max_units=2000, invincible=True)
    st = g.status()
    def step(keys):
        nonlocal st
        for k in ("JK_LEFT", "JK_RIGHT"):
            if (k in g.held) != (k in keys): g.key(k, k in keys)
        g.go(); st = g.status()
    for _ in range(12): step(())
    p0 = (st["px"], st["py"])
    edge = d if style[0] == "toward" else -d
    off = False
    for t in range(60):
        if not off and st["py"] > p0[1] + 8: off = True; fall = 0
        if not off:
            step(("JK_RIGHT",) if edge > 0 else ("JK_LEFT",))
        else:
            dx = tx - st["px"]; fall += 1
            step(() if abs(dx) < 8 or fall <= style[1] else (("JK_RIGHT",) if dx > 0 else ("JK_LEFT",)))
            if st["py"] >= b[1]*TH - 3: break
    for _ in range(15): step(())
    res = (p0, (st["px"], st["py"]))
    g.close()
    return res

if __name__ == "__main__":
    for n in map(int, sys.argv[1:]):
        ok, falls = route_falls(n)
        print("level", n, "exit in model:", ok, "steered falls on route:", falls)
        for a, b in falls:
            for style in [("toward", 0), ("toward", 3), ("toward", 6), ("away", 0), ("away", 4)]:
                p0, end = attempt(n, a, b, style)
                hit = abs(end[0]//TW - b[0]) <= 1 and abs(end[1]//TH - b[1]) <= 1
                print("  %s->%s %s start=%s end=%s cell=%s %s" % (a, b, style, p0, end, (end[0]//TW, end[1]//TH), "OK" if hit else "miss"), flush=True)
                if hit: break
