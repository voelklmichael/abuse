#!/usr/bin/env python3
"""Reactive bot on top of tools/play.py: head for the level exit, jump when
blocked, shoot what is close, respawn after dying.  Saves the session as an
oracle case (replayable open-loop).

    tools/bot_play.py LEVEL [DATA] [UNITS] [SEED]
"""
import random, sys, os
sys.path.insert(0, os.path.dirname(__file__))
from play import Game, ROOT

level = int(sys.argv[1]); data = sys.argv[2] if len(sys.argv) > 2 else "abuse-full"
units = int(sys.argv[3]) if len(sys.argv) > 3 else 3000
seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
rnd = random.Random(seed)
g = Game(level=level, data=data, max_units=units + 60)

def hold(k, down):
    if (k in g.held) != down:
        g.key(k, down)

st = g.status()
start_lvl = st["lvl"] if st else None
last_x = last_y = None; stuck = 0; mode = 0; mode_left = 0; best = 1e9; log = []
deaths = 0; n = 0
while st is not None and st["unit"] < units:
    n += 1
    if st["lvl"] != start_lvl and st["state"] == 0:
        print("LEVEL CHANGED ->", st["lvl"], "at unit", st["unit"]); break
    px, py, hp = st["px"], st["py"], st["hp"]
    if st["state"] != 0 or "px" not in st:
        g.go(); st = g.status(); continue
    if hp <= 0:                                   # dead: "press space to continue"
        deaths += 1
        for k in list(g.held): g.key(k, False)
        g.key("JK_SPACE", True) if "JK_SPACE" not in g.held else g.key("JK_SPACE", False)
        g.go(); st = g.status(); continue
    hold("JK_SPACE", False)
    goals = st["goals"]
    gx, gy = (goals[0][1], goals[0][2]) if goals else (px + 400, py)
    if goals:
        d = abs(gx - px) + abs(gy - py)
        best = min(best, d)
    # stuck detection
    if (px, py) == (last_x, last_y): stuck += 1
    else: stuck = 0
    last_x, last_y = px, py
    if (stuck > 6 and mode_left <= 0) or (mode_left <= 0 and rnd.random() < 0.02):
        mode = rnd.choice([1, 2, 3, 4, 5, 6]); mode_left = rnd.randint(10, 60); stuck = 0
    want_right = gx > px
    if mode_left > 0:
        mode_left -= 1
        if mode == 1: want_right = not want_right      # back off
        elif mode == 2: pass                           # keep pushing (maybe jump)
    hold("JK_RIGHT", want_right); hold("JK_LEFT", not want_right)
    jump = (stuck > 2) or (mode in (2, 3) and mode_left > 0) or (gy < py - 20 and n % 7 < 3)
    hold("JK_UP", jump)
    hold("JK_DOWN", mode in (4, 6) and mode_left > 0)
    near_use = any(o["name"].startswith(("SWITCH", "LEVER", "TELE", "DOOR", "LIFT", "PLATFORM", "KEY")) and abs(o["x"] - px) < 40 and abs(o["y"] - py) < 40 for o in st["objs"])
    # shoot the nearest hurtable thing within range
    tgt = None; td = 9999
    for o in st["objs"]:
        if o["hurtable"] and o["hp"] > 0 and not o["name"].startswith(("RESTART", "SWITCH", "HIDDEN", "DEATH")):
            dd = abs(o["x"] - px) + abs(o["y"] - py)
            if dd < td: td, tgt = dd, o
    if near_use and n % 10 < 2:
        g.mouse_to(160, 100, 2)                      # "special" button: use / activate
    elif tgt and td < 300:
        g.mouse_to(tgt["x"] - st["vx"], tgt["y"] - st["vy"] - 8, 1)
    else:
        g.mouse_to(160 + (40 if want_right else -40), 100, 0)
    if n % 200 == 0:
        print("unit %d tick lvl=%s pos=(%d,%d) hp=%d goal=%s dist=%s deaths=%d" % (st["unit"], st["lvl"][-12:], px, py, hp, goals[:1], best, deaths))
    g.go(); st = g.status()
print("finished: unit=%s best_dist=%s deaths=%d changed=%s" % (st and st["unit"], best, deaths, st is not None and st["lvl"] != start_lvl))
out = os.environ.get("PLAY_OUT") or os.path.join(ROOT, "oracle/cases", "play-%s-level%02d.script" % ("full" if data != "abuse" else "sw", level))
final_units = units + 50 if st is None or st["lvl"] == start_lvl else (st["unit"] + 60)
g.save(out, final_units)
print("saved", out, "events:", len(g.events))
g.close()
ok, la, lb = g.verify(out, final_units)
print("replay identical to live session:", ok, la, lb)
