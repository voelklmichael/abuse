#!/usr/bin/env python3
"""Generate a seeded random-input script for the headless backend.

usage: gen-bot-script.py SEED UNITS > out.script
Skips the intro, clicks "start game", then holds/releases movement keys and
fires at random until UNITS (1 unit = 1/15 s virtual time).
"""
import random, sys
seed, units = int(sys.argv[1]), int(sys.argv[2])
r = random.Random(seed)
out = ["# bot script seed=%d units=%d" % (seed, units),
       "60 key down JK_ENTER", "62 key up JK_ENTER",
       "300 mouse 300 12", "302 mouse 300 12 buttons=1", "305 mouse 300 12 buttons=0"]
held = set()
t = 450
keys = ["JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN", "JK_SPACE", "JK_CTRL_L"]
while t < units:
    t += r.randint(1, 25)
    k = r.choice(keys)
    if k in held:
        held.discard(k); out.append("%d key up %s" % (t, k))
    else:
        held.add(k); out.append("%d key down %s" % (t, k))
    if r.random() < 0.3:
        out.append("%d mouse %d %d buttons=%d" % (t, r.randint(0, 319), r.randint(0, 199), r.choice([0, 1, 2])))
print("\n".join(out))
