#!/usr/bin/env python3
"""One max-weapons savegame per level: oracle/saves/max-levelNN.spe.

    tools/make-savegames.py [DATA] [OUTDIR]       # default: abuse-200, oracle/saves

Uses ABUSE_HL_MAXSAVE (hl_trace.c): after the level loads, every weapon is set
to 999 ammo and the level is saved with the player.  Start from one with
"-f <absolute path>" (see tools/bot_play.py --save).
"""
import os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from play import Game, ROOT

data = sys.argv[1] if len(sys.argv) > 1 else "abuse-200"
out = os.path.abspath(sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "oracle", "saves"))
os.makedirs(out, exist_ok=True)
os.environ["ABUSE_HL_MAXSAVE"] = out
levels = sorted(int(m.group(1)) for f in os.listdir(os.path.join(ROOT, "data", data, "levels"))
                if (m := re.fullmatch(r"level(\d+)\.spe", f)))
for lv in levels:
    g = Game(level=lv, data=data, max_units=700)
    try:
        g.status()
    finally:
        g.close()
    p = os.path.join(out, "max-level%02d.spe" % lv)
    print(lv, os.path.getsize(p) if os.path.exists(p) else "MISSING")
