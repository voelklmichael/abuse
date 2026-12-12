#!/usr/bin/env python3
"""Generate a seeded random-input script for the headless backend.

usage: gen-bot-script.py SEED UNITS [LEVEL [DATADIR]] > out.script
Skips the intro, clicks "start game", then holds/releases movement keys and
fires at random until UNITS (1 unit = 1/15 s virtual time).
"""
import random, sys
seed, units = int(sys.argv[1]), int(sys.argv[2])
level = int(sys.argv[3]) if len(sys.argv) > 3 else 1
data = sys.argv[4] if len(sys.argv) > 4 else None
r = random.Random(seed)
out = ["# bot script seed=%d units=%d level=%d" % (seed, units, level),
       "# args: -f levels/level%02d.spe%s" % (level, " -nonet" if data else ""), "# units: %d" % (units + 50)] + (["# data: " + data] if data else []) + [
       "60 key down JK_ENTER", "62 key up JK_ENTER",
       "300 mouse 300 12", "302 mouse 300 12 buttons=1", "305 mouse 300 12 buttons=0"]
held = set()
t = 450
move_keys = ["JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN"]
button = 0
while t < units:
    t += r.randint(1, 12)
    x = r.random()
    if r.random() < 0.04:             # "press space to continue" after dying
        out.append("%d key down JK_SPACE" % t); out.append("%d key up JK_SPACE" % (t + 1))
    if x < 0.40:                      # walk / jump / crouch
        k = r.choice(move_keys)
        if k in held:
            held.discard(k); out.append("%d key up %s" % (t, k))
        else:
            held.add(k); out.append("%d key down %s" % (t, k))
    elif x < 0.80:                    # aim with the mouse, fire/special with its buttons
        nb = r.choice([0, 1, 1, 1, 2, 3])
        out.append("%d mouse %d %d buttons=%d" % (t, r.randint(0, 319), r.randint(0, 199), nb))
        button = nb
    elif x < 0.90:                    # weapon select / toggle
        k = r.choice(["1", "2", "3", "4", "5", "6", "7", "JK_CTRL_R", "JK_INSERT"])
        out.append("%d key down %s" % (t, k)); out.append("%d key up %s" % (t + 1, k))
    elif x < 0.95:                    # pause, then resume
        out.append("%d key down p" % t); out.append("%d key up p" % (t + 1))
        t += 5
        out.append("%d key down JK_SPACE" % t); out.append("%d key up JK_SPACE" % (t + 1))
    else:                             # map toggle
        out.append("%d key down m" % t); out.append("%d key up m" % (t + 1))
print("\n".join(out))
