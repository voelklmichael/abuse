#!/usr/bin/env python3
"""Draw an outline of a level: solid tiles, switches/sensors/doors/lifts/teleports (with link lines)
and enemies (start/spawn spots).  Reads oracle/levels/raw/levelNN.spe.{map,txt}.

  tools/level-outline.py 2 [--crop C0 R0 C1 R1] [--out file.png]
"""
import argparse, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle
from autoplay import Level, TW, TH, ROOT

ENEMY = ("ANT_ROOF", "HIDDEN_ANT", "JUGGER", "ROB1", "TRACK_GUN", "SPRAY_GUN", "BOLDER", "LAVA", "DEATH_SENSOR")
SPAWNERS = ("HIDDEN_ANT",)       # dormant until the player comes near, then becomes ANT_ROOF
SWITCHES = ("SWITCH", "SWITCH_ONCE", "SWITCH_DIMMER", "SWITCH_DELAY", "SWITCH_BALL", "SWITCH_MOVER", "RESTART_POSITION")
DOORS = ("SWITCH_DOOR", "TRAP_DOOR2", "TRAP_DOOR")
MOVERS = ("SMART_PLAT_SMALL", "SMART_PLAT", "PUSHER", "SPRING", "BLOCK", "STEP")
TELES = ("TP_DOOR", "TELE2", "TELE_BEAM")
GATES = ("GATE_AND", "GATE_OR", "GATE_XOR", "GATE_NOT", "GATE_DELAY")
STYLE = {  # kind: (color, marker, size)
    "switch": ("#1f77b4", "s", 40), "sensor": ("#17becf", ".", 18), "door": ("#8c564b", "|", 90),
    "mover": ("#2ca02c", "^", 50), "tele": ("#9467bd", "*", 90), "gate": ("#bcbd22", "D", 18),
    "enemy": ("#d62728", "X", 45), "spawner": ("#ff7f0e", "x", 30), "ladder": ("#7f7f7f", "|", 60),
    "health": ("#e377c2", "+", 25), "exit": ("#000000", "P", 120), "start": ("#00aa00", "o", 90),
}


def kind(n):
    if n in SWITCHES: return "switch"
    if n == "SENSOR": return "sensor"
    if n in DOORS: return "door"
    if n in MOVERS: return "mover"
    if n in TELES: return "tele"
    if n in GATES: return "gate"
    if n in SPAWNERS: return "spawner"
    if n in ENEMY: return "enemy"
    if n == "LADDER": return "ladder"
    if n == "HEALTH": return "health"
    if n.startswith("NEXT_LEVEL"): return "exit"
    if n == "START": return "start"
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--crop", nargs=4, type=int, metavar=("C0", "R0", "C1", "R1"))
    ap.add_argument("--out")
    ap.add_argument("--route", help="track file (unit px py hp per line, from AP_TRACK=... autoplay.py): draw the walked route")
    ap.add_argument("--scale", type=float, default=1.0)
    a = ap.parse_args()
    lv = Level(a.level)
    objs = lv.objs
    by = {o["idx"]: o for o in objs}
    # bounding box of the level content
    cells = [(c, r) for r in range(lv.H) for c in range(lv.W) if lv.map[r][c] != "."]
    c0, r0 = min(c for c, r in cells) - 1, min(r for c, r in cells) - 1
    c1, r1 = max(c for c, r in cells) + 2, max(r for c, r in cells) + 2
    if a.crop: c0, r0, c1, r1 = a.crop
    w, h = c1 - c0, r1 - r0
    px = 0.14 * a.scale
    fig, ax = plt.subplots(figsize=(w * px + 1, h * px + 1), dpi=100)
    col = {"S": "#4a4a4a", "=": "#8a8a8a", "/": "#6a6a6a", "!": "#ff5555"}
    for r in range(max(r0, 0), min(r1, lv.H)):
        for c in range(max(c0, 0), min(c1, lv.W)):
            ch = lv.map[r][c]
            if ch in col:
                ax.add_patch(Rectangle((c, r), 1, 1, color=col[ch], lw=0))
    fs = 5.5 * a.scale
    # link lines
    for o in objs:
        k = kind(o["name"])
        if k in ("switch", "sensor", "gate", "mover", "tele", "door", "enemy") and o.get("links"):
            for j in o["links"]:
                d = by.get(j)
                if not d or d["name"] == "LADDER" or d["name"] == "MARKER" and k != "tele": continue
                ax.plot([o["x"] / TW, d["x"] / TW], [o["y"] / TH, d["y"] / TH], lw=0.4, color="#ffd54f", alpha=0.6, zorder=2)
    for o in objs:
        if o["name"] == "LADDER" and o.get("links") and o["links"][0] in by:
            e = by[o["links"][0]]
            ax.add_patch(Rectangle((min(o["x"], e["x"]) / TW, min(o["y"], e["y"]) / TH), abs(o["x"] - e["x"]) / TW + .5,
                                   abs(o["y"] - e["y"]) / TH, fill=False, ec="#c0c0c0", lw=0.8, zorder=3))
    for o in objs:
        k = kind(o["name"])
        if k is None or k in ("ladder", "health"): continue
        x, y = o["x"] / TW, o["y"] / TH
        if not (c0 <= x <= c1 and r0 <= y <= r1): continue
        colr, mk, sz = STYLE[k]
        ax.scatter([x], [y], c=colr, marker=mk, s=sz * a.scale, zorder=5, linewidths=0.8)
        if k in ("sensor", "gate"):
            ax.text(x + .3, y - .3, str(o["idx"]), fontsize=fs * .7, color="#ddd", zorder=6)
        else:
            nm = o["name"].replace("SWITCH_", "SW_").replace("SMART_PLAT_SMALL", "LIFT").replace("RESTART_POSITION", "SAVE")
            ax.text(x + .4, y - .4, "%s#%d" % (nm, o["idx"]), fontsize=fs, color=colr if k != "enemy" else "#ff8080", zorder=6)
    for o in objs:
        if kind(o["name"]) == "health":
            x, y = o["x"] / TW, o["y"] / TH
            if c0 <= x <= c1 and r0 <= y <= r1: ax.scatter([x], [y], c="#e377c2", marker="+", s=14 * a.scale, zorder=4)
    if a.route:
        import numpy as np
        pts = [tuple(map(int, l.split())) for l in open(a.route) if l.strip()]
        pts = [p if len(p) == 4 else p + (100,) for p in pts]      # .pos files have no hp column
        cmap = plt.get_cmap("plasma")
        n = len(pts)
        for i in range(1, n):
            (u0, x0, y0, h0), (u1, x1, y1, h1) = pts[i - 1], pts[i]
            jump = abs(x1 - x0) + abs(y1 - y0) > 150          # teleport / death
            if (x0, y0) == (x1, y1): continue
            ax.plot([x0 / TW, x1 / TW], [(y0 - 8) / TH, (y1 - 8) / TH], color=cmap(i / n), lw=1.6 if not jump else 0.8,
                    ls="--" if jump else "-", alpha=0.95, zorder=7)
        last = None
        for i, (u, x, y, h) in enumerate(pts):
            if u % 250 < 1 and (last is None or u - last >= 200):
                ax.text(x / TW + .3, (y - 8) / TH + .9, "t%d" % u, fontsize=5 * a.scale, color="#fff", zorder=8,
                        bbox=dict(fc="#000", ec="none", alpha=.5, pad=.5)); last = u
        u, x, y, h = pts[-1]
        ax.scatter([x / TW], [(y - 8) / TH], c="#ffffff", marker="o", s=60 * a.scale, zorder=9, edgecolors="#000")
        ax.annotate("route ends here (t%d)" % u, (x / TW, (y - 8) / TH), (x / TW - 14, (y - 8) / TH - 6), color="#fff",
                    fontsize=7 * a.scale, arrowprops=dict(color="#fff", arrowstyle="->"), zorder=9)
    # wait spots: stand still there and the level moves you (lifts) or opens something later (delay gates)
    def wait_box(o, label):
        x, y = o["x"] / TW, o["y"] / TH
        ax.add_patch(Rectangle((x - 2, y - 4), 4, 5, fill=False, ec="#00ffff", lw=1.8, ls=":", zorder=10))
        ax.text(x + 2.2, y + 1, label, fontsize=6 * a.scale, color="#00ffff", zorder=10, clip_on=True)
    for o in objs:
        if o["name"].startswith("SMART_PLAT"):
            ends = [o] + [by[j] for j in o.get("links", []) if j in by and by[j]["name"] == "SENSOR"]
            for e in ends[:2]:
                wait_box(e, "WAIT lift#%d" % o["idx"])
            if len(ends) > 1:
                ax.plot([ends[0]["x"] / TW, ends[1]["x"] / TW], [ends[0]["y"] / TH, ends[1]["y"] / TH], color="#00ffff", ls=":", lw=1.4, zorder=10)
    for o in objs:
        if o["name"] == "GATE_DELAY":
            for j in o.get("links", []):
                if j in by and by[j]["name"].startswith("SWITCH"):
                    wait_box(by[j], "WAIT after #%d (delay)" % j)
    ax.set_xlim(c0, c1); ax.set_ylim(r1, r0); ax.set_aspect("equal")
    ax.set_facecolor("#101018"); fig.patch.set_facecolor("#101018")
    ax.tick_params(colors="#999", labelsize=6 * a.scale)
    ax.set_xticks(range(c0 - c0 % 10 + 10, c1, 10)); ax.set_yticks(range(r0 - r0 % 10 + 10, r1, 10))
    ax.grid(color="#333", lw=0.3)
    handles = [plt.Line2D([], [], color=STYLE[k][0], marker=STYLE[k][1], ls="", label=l) for k, l in
               (("switch", "switch / save"), ("sensor", "sensor"), ("door", "door / trap door"), ("mover", "lift/spring/pusher/block"),
                ("tele", "teleporter"), ("gate", "logic gate"), ("enemy", "enemy/turret"), ("spawner", "dormant ant (spawns)"),
                ("exit", "exit"), ("start", "start"))]
    if not a.crop:                                  # a close-up has no room for it
        ax.legend(handles=handles, loc="upper right", fontsize=6 * a.scale, facecolor="#202030", labelcolor="#ddd")
    ax.set_title("level %d outline (tile coordinates, yellow = logic links)" % a.level, color="#ddd", fontsize=9 * a.scale)
    out = a.out or os.path.join(ROOT, "oracle", "levels", "level%02d-outline.png" % a.level)
    fig.savefig(out, bbox_inches="tight", facecolor=fig.get_facecolor())
    print("wrote", out, "bbox", (c0, r0, c1, r1))


if __name__ == "__main__":
    main()
