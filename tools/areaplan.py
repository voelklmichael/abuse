#!/usr/bin/env python3
"""Area-level plan of a level, from its data alone (no game runs).

    tools/areaplan.py LEVEL [--out FILE]     # default oracle/plans/levelNN.md

The level is cut into areas: sets of floor cells that can reach each other by walking,
jumping and climbing while every switch is off.  Between areas are connections:
teleporters, lifts, springs, one-way drops and barriers that a switch removes.
The order of switches is a search over (position, switch state), see logicplan.py.

"data" in the plan = read from the level file (links and logic gates).
"model" = follows from the approximate movement model; not checked in game.
"""
import argparse, os, sys
from collections import defaultdict
from itertools import combinations
sys.path.insert(0, os.path.dirname(__file__))
from autoplay import Level, TW, TH, snap, ROOT
import logicplan

BIG = 8             # an area without any feature needs this many cells to be listed
GATE_WORDS = {"GATE_AND": "all of", "GATE_OR": "any of", "GATE_XOR": "an odd number of",
              "GATE_NOT": "none of"}
BARRIER = {"SWITCH_DOOR": "door", "STEP": "step platform", "FORCE_FIELD": "force field"}


def kind_word(name):
    if name.startswith("TRAP_DOOR"): return "trap door"
    if name.startswith("SMART_PLAT"): return "lift"
    return BARRIER.get(name, name.lower())


def condition(by, i, depth=0):
    """The signal of object i in words."""
    o = by.get(i)
    if o is None or depth > 12:
        return "?"
    n, ins = o["name"], o.get("links", [])
    if n.startswith("GATE_") or (n == "SWITCH_DIMMER" and ins):
        parts = [condition(by, j, depth + 1) for j in ins]
        if n == "GATE_DELAY": return "%s (after a delay)" % ", ".join(parts)
        if n == "GATE_NOT": return "not (%s)" % ", ".join(parts)
        if len(parts) == 1: return parts[0]
        return "%s (%s)" % (GATE_WORDS.get(n, "any of"), ", ".join(parts))
    if n == "DEATH_SENSOR": return "enemies of #%d killed" % i
    return "%s #%d" % (n.replace("RESTART_POSITION", "save station").replace("_", " ").lower(), i)


def settings(net, src):
    """For a signal built from several switches only: the one combination that turns it on, if unique."""
    leaves, todo, seen = set(), [src], set()
    while todo:
        o = net.by[todo.pop()]
        if o["idx"] in seen:
            continue
        seen.add(o["idx"])
        if o["name"].startswith("GATE_") and o["name"] != "GATE_DELAY":
            todo.extend(o.get("links", []))
        else:
            leaves.add(o["idx"])
    sw = sorted(leaves)
    if not 1 < len(sw) <= 8 or any(not net.by[i]["name"].startswith("SWITCH") for i in sw):
        return ""
    good = [S for k in range(len(sw) + 1) for S in combinations(sw, k)
            if src in net.eval(frozenset(S), frozenset())]
    if len(good) != 1:
        return ""
    return " — that is, " + ", ".join("#%d %s" % (i, "on" if i in good[0] else "off") for i in sw)


def components(cells, succ):
    """Strongly connected components (Tarjan, without recursion)."""
    index, low, stack, on_stack, out = {}, {}, [], set(), []
    for root in cells:
        if root in index:
            continue
        work = [(root, iter(succ(root)))]
        index[root] = low[root] = len(index); stack.append(root); on_stack.add(root)
        while work:
            u, it = work[-1]
            for v in it:
                if v not in index:
                    index[v] = low[v] = len(index); stack.append(v); on_stack.add(v)
                    work.append((v, iter(succ(v))))
                    break
                if v in on_stack:
                    low[u] = min(low[u], index[v])
            else:
                work.pop()
                if work:
                    low[work[-1][0]] = min(low[work[-1][0]], low[u])
                if low[u] == index[u]:
                    comp = []
                    while True:
                        w = stack.pop(); on_stack.discard(w); comp.append(w)
                        if w == u:
                            break
                    out.append(comp)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--out")
    ap.add_argument("--max-states", type=int, default=400000)
    a = ap.parse_args()
    lv = Level(a.level)
    lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
    net = logicplan.Net(lv)
    by = net.by
    s = next(o for o in lv.objs if o["name"] == "START")
    start = snap(lv, s["x"], s["y"])
    swcell = {o["idx"]: lv.switch_cell(o) for o in net.switches}
    exits = [(o["x"] // TW, o["y"] // TH) for o in lv.objs if o["name"].startswith("NEXT_LEVEL")]
    at_exit = lambda c: any(abs(c[0] - e[0]) <= 1 and abs(c[1] - e[1]) <= 3 for e in exits)

    # ---- the order of switches ----
    first = {}                                   # switch -> path that first gets there
    def visit(cell, S, on, path):
        for i, c in swcell.items():
            if i not in first and logicplan.can_press(lv, by[i], c, cell):
                first[i] = path()
    exit_path, explored = logicplan.search(lv, net, start, at_exit, swcell, a.max_states, visit)
    presses = lambda path: [("#%d" if act[0] == "press" else "kill #%d") % act[1]
                            for _, act in path if isinstance(act, tuple) and act[0] in ("press", "kill")]

    # ---- areas, with every switch off ----
    cells = [(c, r) for r in range(lv.H) for c in range(lv.W) if (c, r) in lv.extra_floor or lv.floor(c, r)]
    def graph(on):
        net.apply(on)
        g = {}
        for u in cells:
            if not lv.ground(*u):
                continue
            out = []
            springs = {v for v, _ in lv.spring.get(u, []) + lv.spring_high.get(u, [])}
            for v, _, k in lv.moves(*u):
                if k == "use": k = "teleport"
                elif k == "ride": k = "lift"
                elif v in springs and k == "jump": k = "spring"
                out.append((v, k))
            g[u] = out
        return g

    off = net.eval(frozenset(), frozenset())
    base = graph(off)
    walking = ("walk", "jump", "fall", "climb")
    comps = components(sorted(base), lambda u: [v for v, k in base[u] if k in walking and v in base])

    def snapped(o):
        c = lv._ground_below(o["x"], o["y"])
        return c if c in base else None

    feature = defaultdict(list)                  # cell -> names of things there
    for i, c in swcell.items():
        feature[c].append("%s #%d" % (by[i]["name"].replace("RESTART_POSITION", "save station").lower(), i))
    for o in lv.objs:
        n, c = o["name"], snapped(o)
        if c is None:
            continue
        if n == "START": feature[c].append("start")
        elif n.startswith("NEXT_LEVEL"): feature[c].append("**exit**")
        elif n in ("TP_DOOR", "TELE2") and o.get("links"): feature[c].append("teleporter #%d" % o["idx"])

    for u in base:
        for o, _, how in lv.air_uses(*u):
            feature[u].append("teleporter #%d (in the air, by %s)" % (o["idx"], how))

    keep = [c for c in comps if len(c) >= BIG or any(u in feature for u in c)]
    keep.sort(key=lambda c: (start not in c, min(u[0] for u in c), min(u[1] for u in c)))
    area = {u: "A%d" % n for n, comp in enumerate(keep, 1) for u in comp}

    def links_of(g):
        """(from area, to area, how) -> True, passing through cells that belong to no listed area."""
        found = set()
        for n, comp in enumerate(keep, 1):
            src = "A%d" % n
            todo = [(u, None) for u in comp if u in g]
            seen = set(todo)
            while todo:
                u, how = todo.pop()
                for v, k in g.get(u, ()):
                    h = how if how and k in walking else (k if k not in walking else None)
                    if v in area:
                        if area[v] != src:
                            found.add((src, area[v], h or "drop"))
                    elif (v, h) not in seen:
                        seen.add((v, h)); todo.append((v, h))
        return found

    open_links = links_of(base)
    barriers = []                                # (object, [(from, to)])
    for o in net.gated:
        src = logicplan.gate_source(o)
        opened = links_of(graph(off ^ {src}))
        new = sorted({(x, y) for x, y, h in opened - open_links})
        if new:
            barriers.append((o, new))

    # ---- report ----
    def box(comp):
        cs, rs = [u[0] for u in comp], [u[1] for u in comp]
        return "columns %d-%d, rows %d-%d" % (min(cs), max(cs), min(rs), max(rs))

    def names(seq):
        return " → ".join(seq) if seq else "nothing"

    out = ["# Level %d: area plan" % a.level, "",
           "Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.",
           "**data** = read from the level's links and gates. **model** = the approximate movement model says so.", "",
           "## Order of switches (model)", ""]
    if exit_path is not None:
        out += ["The exit is reached. Press: %s, then exit." % names(presses(exit_path)), ""]
    else:
        out += ["**The exit is not reached** (%d states searched%s), so this order is incomplete." %
                (explored, ", search limit hit" if explored > a.max_states else ""), ""]
    out += ["| To get to | in | press first |", "|---|---|---|"]
    for i, path in sorted(first.items(), key=lambda kv: (len(presses(kv[1])), kv[0])):
        out.append("| %s #%d | %s | %s |" % (by[i]["name"].lower(), i, area.get(swcell[i], "-"), names(presses(path))))
    missing = sorted(set(swcell) - set(first))
    if missing:
        out += ["", "Never reached: " + ", ".join("#%d (%s)" % (i, area.get(swcell[i], "no floor found")) for i in missing)]

    out += ["", "## Barriers (condition: data; which areas: model)", "",
            "| Barrier | at | opens when | connects |", "|---|---|---|---|"]
    shown = {o["idx"] for o, _ in barriers}
    for o, pairs in barriers:
        out.append("| %s #%d | %d,%d | %s | %s |" % (kind_word(o["name"]), o["idx"], o["x"] // TW, o["y"] // TH,
                   condition(by, logicplan.gate_source(o)) + settings(net, logicplan.gate_source(o)), ", ".join("%s→%s" % p for p in pairs)))
    rest = [o for o in net.gated if o["idx"] not in shown]
    if rest:
        out += ["", "Controlled, but opening it alone joins no areas in the model:", ""]
        out += ["- %s #%d at %d,%d: %s" % (kind_word(o["name"]), o["idx"], o["x"] // TW, o["y"] // TH,
                condition(by, logicplan.gate_source(o))) for o in rest]

    out += ["", "## Areas", "", "| Area | where | contains | leads to, with all switches off |", "|---|---|---|---|"]
    for n, comp in enumerate(keep, 1):
        here = sorted({f for u in comp for f in feature.get(u, ())})
        to = sorted({"%s (%s)" % (y, h) for x, y, h in open_links if x == "A%d" % n},
                    key=lambda t: (int(t[1:].split()[0]), t))
        out.append("| A%d | %s | %s | %s |" % (n, box(comp), ", ".join(here) or "-", ", ".join(to) or "-"))

    path = a.out or os.path.join(ROOT, "oracle", "plans", "level%02d.md" % a.level)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write("\n".join(out) + "\n")
    print("level %d: exit %s, %d/%d switches reached, %d areas, %d barriers -> %s" % (
        a.level, "reached" if exit_path is not None else "NOT reached", len(first), len(swcell),
        len(keep), len(barriers), path))


if __name__ == "__main__":
    main()
