#!/usr/bin/env python3
"""Play the real (X11) game yourself and record it as an oracle case.

  tools/play-record.py record  [--xephyr] [--level N] [--data abuse-200] [--name NAME] [--seed S]
  tools/play-record.py convert RECORD_FILE --level N [--data ...] --name NAME [--offset K]
  tools/play-record.py verify  NAME RECORD_FILE.pos          # replay in the headless build, compare positions

`record` starts build/out/abuse.x11 (needs a display) on levels/levelNN.spe with ABUSE_RECORD set: every key /
mouse event is logged with the number of game steps run so far.  Start the game with Enter at the title screen
as usual, play, and quit (Esc, then quit) or just close the window.  The log is then converted to
oracle/cases/NAME.script (headless replay; the menu is skipped by the usual prefix, so only play *inside* the
level) and a position checkpoint file NAME.pos (tick x y every 15 steps) is kept to verify the replay.
"""
import argparse, os, shutil, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(__file__))
from play import Game, PREFIX, ROOT

X11 = os.path.join(ROOT, "build", "out", "abuse.x11")


def run_x11(level, data, seed, rec, xephyr=False):
    tmp = tempfile.mkdtemp(prefix="rec-")
    cwd = os.path.join(tmp, "cwd"); os.mkdir(cwd)
    for e in os.listdir(os.path.join(ROOT, "data", data)):
        if e not in ("fastload.dat", "out_of_mem", "sd_cache.tmp"):
            os.symlink(os.path.join(ROOT, "data", data, e), os.path.join(cwd, e))
    os.mkdir(os.path.join(tmp, "save")); os.mkdir(os.path.join(tmp, "tmp"))
    env = dict(os.environ, ABUSE_RECORD=rec, ABUSE_SEED=str(seed),
               ABUSE_SAVE_PATH=os.path.join(tmp, "save") + "/", ABUSE_TMP_PATH=os.path.join(tmp, "tmp") + "/")
    args = [X11, "-f", "levels/level%02d.spe" % level] + (["-nonet"] if data != "abuse" else []) + (["-pixel_scale", "2"] if xephyr else [])
    xeph = None
    if xephyr:            # the game needs an 8-bit PseudoColor display; modern desktops are 24-bit
        xeph = subprocess.Popen(["Xephyr", ":42", "-screen", "640x400x8", "-title", "Abuse (recording)", "-ac"])
        import time; time.sleep(1.5)
        env["DISPLAY"] = ":42"
    print("running", " ".join(args), "(cwd %s)" % cwd)
    subprocess.call(args, cwd=cwd, env=env)
    if xeph: xeph.terminate()
    shutil.rmtree(tmp, ignore_errors=True)


def first_level_unit(level, data, seed):
    g = Game(level, data, max_units=800, seed=seed)
    st = g.status()
    while st is not None and ("px" not in st or st["state"] != 0):
        g.go(); st = g.status()
    u = st["unit"]; g.close()
    return u


def convert(rec, level, data, seed, name, offset):
    u0 = first_level_unit(level, data, seed)
    ev = []
    for line in open(rec):
        t, rest = line.split(None, 1)
        ev.append((max(u0 + int(t) + offset, 0), rest.strip()))
    ev.sort(key=lambda e: e[0])
    last_unit = (ev[-1][0] if ev else u0) + 60
    out = ["# recorded from a human X11 session by tools/play-record.py (level %d, first in-level unit %d)" % (level, u0),
           "# args: -f levels/level%02d.spe%s" % (level, " -nonet" if data != "abuse" else ""),
           "# units: %d" % last_unit]
    if data != "abuse": out.append("# data: " + data)
    if seed: out.append("# env: ABUSE_SEED=%d" % seed)
    out += PREFIX
    # menu-phase events (tick 0, before the level started) are dropped: the prefix starts the level
    out += ["%d %s" % (u, r) for u, r in ev if u > u0]
    path = os.path.join(ROOT, "oracle", "cases", name + ".script")
    open(path, "w").write("\n".join(out) + "\n")
    print("wrote", path, "(%d events, level starts at unit %d)" % (len(ev), u0))
    return path, last_unit


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["record", "convert", "verify"])
    ap.add_argument("file", nargs="?")
    ap.add_argument("--level", type=int, default=2)
    ap.add_argument("--data", default="abuse-200")
    ap.add_argument("--name", default="human-level02")
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--xephyr", action="store_true", help="open an 8-bit Xephyr window for the game (needed on a normal 24-bit desktop)")
    ap.add_argument("--offset", type=int, default=0, help="shift event units (calibration)")
    a = ap.parse_args()
    d = os.path.join(ROOT, "oracle", "recordings"); os.makedirs(d, exist_ok=True)
    if a.cmd == "record":
        rec = os.path.join(d, a.name + ".rec")
        run_x11(a.level, a.data, a.seed, rec, a.xephyr)
        shutil.copy(rec + ".pos", os.path.join(d, a.name + ".pos")) if os.path.exists(rec + ".pos") else None
        convert(rec, a.level, a.data, a.seed, a.name, a.offset)
    elif a.cmd == "convert":
        convert(a.file, a.level, a.data, a.seed, a.name, a.offset)
    else:
        verify(a.file, a.name, a.level, a.data, a.seed)


def verify(posfile, name, level, data, seed):
    """Replay NAME.script live-style (open loop) and compare player positions with the X11 checkpoints."""
    script = os.path.join(ROOT, "oracle", "cases", name + ".script")
    u0 = first_level_unit(level, data, seed)
    want = {}
    for l in open(posfile):
        t, x, y = map(int, l.split()); want[t] = (x, y)
    g = Game(level, data, max_units=int([l for l in open(script) if l.startswith("# units:")][0].split()[2]), seed=seed)
    # drive the game with the recorded events (everything after the prefix)
    evs = [l.split(None, 1) for l in open(script) if l[0].isdigit()]
    evs = [(int(u), r.strip()) for u, r in evs][len(PREFIX):]
    st = g.status(); i = 0; bad = 0; n = 0
    while st is not None:
        while i < len(evs) and evs[i][0] <= st["unit"]:
            g._send(evs[i][1] if evs[i][1].startswith(("key", "mouse")) else evs[i][1]); i += 1
        t = st["unit"] - u0 + 1
        if t in want and "px" in st:
            n += 1
            dx, dy = abs(st["px"] - want[t][0]), abs(st["py"] - want[t][1])
            if dx > 2 or dy > 2:
                bad += 1
                if bad <= 5: print("tick %d: replay (%d,%d) vs human (%d,%d)" % (t, st["px"], st["py"], *want[t]))
        g.go(); st = g.status()
    print("checked %d checkpoints, %d differ" % (n, bad))
    g.close()


if __name__ == "__main__":
    main()
