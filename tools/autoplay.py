#!/usr/bin/env python3
"""Planner-driven bot: plans over the level's tile map (oracle/levels/raw/*.map,
from tools/level-overview.py) towards the level exit, shoots enemies in range,
presses switches it walks past.  Starts from the max-weapons savegame.

    tools/autoplay.py LEVEL [--units N] [--data abuse-200] [--seed S] [--nosave] [--out FILE]

Physics measured on the oracle (px): tiles are 30 wide x 15 high, walking is 9/tick
(also in the air), a jump rises 55 px (measured), so ledges 3 tiles up are fine.  Player y is the feet line: the ground cell is (px//30, py//15).
"""
import argparse, heapq, os, re, sys, random
sys.path.insert(0, os.path.dirname(__file__))
from play import Game, ROOT
import logic

TW, TH = 30, 15
BODY = 2                       # body height in cells (a 2-cell corridor is passable)
SOLID = set("S=")              # blocks the body
FLOOR = set("S=/")             # can be stood on (slopes included)


# height above the takeoff point, per tick of a jump (measured; it then falls the same way)
ARC = (15, 29, 41, 50, 55, 55, 50, 41, 29, 15, 0, -15, -30, -45, -60)
ARC_DX = 10                    # px sideways per tick while a direction is held
LIFT_TOP = 14                  # a lift is stood on this far above its position (measured)
SPRING_ROWS = 15               # reach of a spring as the bot sees it
# free fall, px per tick after walking off an edge (measured; then 16), and steering sideways per tick
FALL_DY = (2, 4, 7, 11, 12, 12, 13, 13, 12, 13, 13, 14, 14, 14, 15, 15, 15, 15)
FALL_DX = 9
# SPRING (lisp/general.lsp adds its own yvel, the object's "yv" field, to the player's).  Jumping into
# one launches at about yv + 14 px per tick; the climb then slows by these amounts (measured, springs
# of 15 to 50).  It is touched from the floor only if it hangs at most SPRING_TOUCH px above it.
SPRING_KICK, SPRING_TOUCH = 14, 75
SPRING_SLOW = (2, 3, 4, 5, 6, 7, 7, 7, 8, 9, 10, 11)
# PUSHER (lisp/general.lsp): moves whoever touches it 10 px per tick (measured), inside this box around it
PUSH, PUSH_X, PUSH_UP, PUSH_DOWN = 10, 55, 10, 30
STEP_TOP = 19                  # a STEP platform is stood on this far above its position (measured)


def step_cell(o):
    return (o["x"] // TW, (o["y"] - STEP_TOP) // TH)


def trap_cells(o):
    """A trap door is 60 px wide around its x (measured): two cells."""
    return [(c, o["y"] // TH) for c in range((o["x"] - 30) // TW, (o["x"] + 29) // TW + 1)]


class Level:
    def __init__(self, n):
        self.n = n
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
                    if k in ("x", "y", "dir", "xv", "yv"):
                        d[k] = int(v)
                    elif k == "links":
                        d["links"] = [int(x) for x in v.split(",") if x and x != "-1"]
                self.objs.append(d)

    def switch_cell(self, o):
        """Cell to stand in to use object o: the ladder top if it hangs just above one."""
        for x1, x2, y1, top in getattr(self, "ladder_tops", []):
            if x1 - 15 <= o["x"] <= x2 + 15 and 0 <= y1 - o["y"] <= 70 and top in self.extra_floor:
                return top
        return self._ground_below(o["x"], o["y"])

    def _ground_below(self, x, y):
        c, r = x // TW, y // TH
        for rr in range(r, r + 8):
            if self.floor(c, rr):
                return (c, rr)
        return (c, r)

    extra_floor = frozenset()
    ride = {}

    def build_teleports(self):
        """TP_DOOR/TELE2 objects linked to another one: stepping in and 'use' moves you there."""
        self.tele = {}
        byi = {o["idx"]: o for o in self.objs}
        for o in self.objs:
            if o["name"] in ("TP_DOOR", "TELE2"):
                for i in o.get("links", []):
                    d = byi.get(i)
                    if d:                                  # any linked object: often a plain MARKER
                        c, r = d["x"] // TW, d["y"] // TH
                        r = next((rr for rr in range(r, self.H) if self.floor(c, rr)), r)
                        self.tele[self._ground_below(o["x"], o["y"])] = ((c, r), o["x"])

    def build_platforms(self):
        """SMART_PLAT_*: shuttles between its own spot and the linked sensor's spot (Down while on it)."""
        self.extra_floor = set()
        for o in self.objs:                # solid objects that are not tiles
            if o["name"].startswith("TRAP_DOOR"):
                self.extra_floor.update(trap_cells(o))
            elif o["name"] == "STEP":
                self.extra_floor.add(step_cell(o))
        self.ride = {}                     # cell -> [(dest cell, cost, plat x)]
        self.lift_ends = set()
        byi = {o["idx"]: o for o in self.objs}
        for o in self.objs:
            if not o["name"].startswith("SMART_PLAT"):
                continue
            ends = [(o["x"] // TW, o["y"] // TH)]
            for i in o.get("links", []):
                e = byi.get(i)
                if e and e["name"] == "SENSOR":
                    cell = (e["x"] // TW, e["y"] // TH)
                    if cell not in ends:
                        ends.append(cell)
            if len(ends) < 2:
                continue
            a, b = ends[0], ends[1]
            self.extra_floor.update((a, b))
            self.lift_ends.update((a, b))   # it waits at a, and its sensor at b calls it (platform_ai)
            cx = a[0] * TW + TW // 2                 # centre of the shaft cell (the body must fit through it)
            self.ride.setdefault(a, []).append((b, 3 + abs(a[1] - b[1]) * 0.2, cx))
            self.ride.setdefault(b, []).append((a, 3 + abs(a[1] - b[1]) * 0.2, cx))

    blocked = frozenset()

    traps = frozenset()

    def build_springs(self):
        """A spring throws whoever touches it upwards (yvel -15): roughly 15 rows up, 6 columns sideways."""
        self.spring = {}                   # ground cell under the spring -> [(dest cell, cost)]  (bot)
        self.spring_src = {}               # ground cell -> springs touched from there (planner)
        self.pushed = {}                   # ground cell -> [(dest cell, cost)] by a pusher
        for o in self.objs:
            if o["name"] != "SPRING":
                continue
            c, r = o["x"] // TW, o["y"] // TH                 # springs sit a few rows above the floor
            r = next((rr for rr in range(r, r + 8) if self.floor(c, rr)), r)
            src = (c, r)
            for cc in range(c - 2, c + 3):
                floor = next((rr for rr in range(o["y"] // TH, o["y"] // TH + 7) if self.floor(cc, rr)), None)
                if floor is not None and floor * TH - o["y"] <= SPRING_TOUCH:
                    self.spring_src.setdefault((cc, floor), []).append(o)
            top = r - 1
            while r - top < SPRING_ROWS and not self.solid(c, top - 2):
                top -= 1
            dests = [((cc, rr), 4 + (r - rr) * 0.2) for rr in range(top, r - 2) for cc in range(c - 6, c + 7)
                     if self.ground(cc, rr)]
            self.spring.setdefault(src, []).extend(dests)
            for cc in (c - 1, c + 1):      # touched from the next column, or by jumping into it from below
                for rr in range(o["y"] // TH, o["y"] // TH + 7):
                    if self.ground(cc, rr):
                        self.spring.setdefault((cc, rr), []).extend(dests)
                        break
        for o in self.objs:                # a pusher carries you sideways over a gap
            if o["name"] != "PUSHER":
                continue
            pc, pr, d = o["x"] // TW, o["y"] // TH, o.get("dir", 1)
            rows = range(pr - 1, pr + 7)
            to = [((pc + d * k, rr), 5 + k) for k in range(1, 7) for rr in rows if self.ground(pc + d * k, rr)]
            for k in range(0, 5):
                for rr in rows:
                    if self.ground(pc - d * k, rr):
                        self.spring.setdefault((pc - d * k, rr), []).extend(to)
                        self.pushed.setdefault((pc - d * k, rr), []).extend(to)
        self.air = {}                      # ground cell under a spring -> [(object cell, door)] usable in flight
        self.air_doors = []                # teleporters with no floor to stand on
        for o in self.objs:
            if o["name"] not in ("TP_DOOR", "TELE2"):
                continue
            oc, orow = o["x"] // TW, o["y"] // TH
            if any(self.floor(oc, rr) for rr in range(orow, orow + 4)):
                continue                                   # stands on a floor: used the normal way
            if o.get("links"):
                self.air_doors.append(o)
            for s_ in self.objs:
                if s_["name"] == "SPRING" and abs(s_["x"] - o["x"]) <= 6 * TW and 0 < s_["y"] - o["y"] <= 15 * TH:
                    c, r = s_["x"] // TW, s_["y"] // TH
                    r = next((rr for rr in range(r, r + 8) if self.floor(c, rr)), r)
                    self.air.setdefault((c, r), []).append(((oc, orow), o, s_))
        self.traps = frozenset(cell for o in self.objs if o["name"].startswith("TRAP_DOOR") for cell in trap_cells(o))

    def build_doors(self):
        self.door_objs = [o for o in self.objs if o["name"] == "SWITCH_DOOR"]
        self.by_idx = {o["idx"]: o for o in self.objs}
        self.update_doors(set())

    def _reach(self, start, depth=4):
        seen, frontier = set(), [start]
        for _ in range(depth):
            nxt = []
            for i in frontier:
                for j in self.by_idx.get(i, {}).get("links", []):
                    if j not in seen:
                        seen.add(j); nxt.append(j)
            frontier = nxt
        return seen

    def is_on(self, idx, used, depth=6):
        """Is the signal of object idx active, given the set of switches/sensors we've triggered?"""
        o = self.by_idx.get(idx)
        if o is None or depth == 0:
            return False
        ins = o.get("links", [])
        n = o["name"]
        if n.startswith("GATE_"):
            vals = [self.is_on(j, used, depth - 1) for j in ins]
            if n == "GATE_AND": return bool(vals) and all(vals)
            if n == "GATE_OR": return any(vals)
            if n == "GATE_XOR": return sum(vals) % 2 == 1
            if n == "GATE_NOT": return not any(vals)
            return any(vals)                       # GATE_DELAY / PULSE: passes its input on
        return idx in used

    def update_doors(self, used):
        """A SWITCH_DOOR blocks its cells until the signal it listens to is on."""
        blocked, targets = set(), set()
        for o in self.door_objs:
            if any(self.is_on(j, used) for j in o.get("links", [])):
                continue
            c, r = o["x"] // TW, o["y"] // TH
            for rr in range(r - 2, r + 1):
                blocked.add((c, rr))
            targets |= self._reach(o["idx"])
        self.blocked, self.door_targets = frozenset(blocked), targets

    def reach(self, start, limit=20000):
        seen = {start}; stack = [start]
        while stack and len(seen) < limit:
            u = stack.pop()
            for v, _, _ in self.moves(*u):
                if v not in seen:
                    seen.add(v); stack.append(v)
        return seen

    def build_ladders(self):
        """LADDER area = its position .. linked object's position; inside it Up/Down climbs."""
        self.lad = {}                      # cell -> [(dest cell, cost)]
        self.ladder_tops = []
        self.lad_rect = {}                 # (src, dst) -> (x1, x2)
        byi = {o["idx"]: o for o in self.objs}
        for o in self.objs:
            if o["name"] != "LADDER" or not o.get("links") or o["links"][0] not in byi:
                continue
            e = byi[o["links"][0]]
            x1, x2 = sorted((o["x"], e["x"])); y1, y2 = sorted((o["y"], e["y"]))
            cells = []
            for c in range(x1 // TW, x2 // TW + 1):
                for r in range(y1 // TH - 3, y2 // TH + 5):
                    if self.ground(c, r):
                        cells.append((c, r))
            top = (((x1 + x2) // 2) // TW, y1 // TH)         # hanging at the top of the ladder
            if top not in cells and not self.solid(*top):
                self.extra_floor = set(self.extra_floor) | {top}
                cells.append(top)
            self.ladder_tops.append((x1, x2, y1, top))
            for a in cells:
                for b in cells:
                    if a != b and abs(a[1] - b[1]) >= 2:
                        self.lad.setdefault(a, []).append((b, 2 + abs(a[1] - b[1]) * 0.5))
                        self.lad_rect[(a, b)] = (x1, x2)

        # inside a ladder's rectangle you can hang anywhere, climb cell by cell and step off
        climb = set()
        for o in self.objs:
            if o["name"] != "LADDER" or not o.get("links") or o["links"][0] not in byi:
                continue
            e = byi[o["links"][0]]
            x1, x2 = sorted((o["x"], e["x"])); y1, y2 = sorted((o["y"], e["y"]))
            for c in range(x1 // TW, x2 // TW + 1):
                for r in range(y1 // TH, y2 // TH + 2):
                    climb.add((c, r))
        self.climb = climb
        self.extra_floor = set(self.extra_floor) | climb
        for c, r in climb:
            for rr in (r - 1, r + 1):
                if (c, rr) in climb and not self.solid(c, min(r, rr) - 1):
                    self.lad.setdefault((c, r), []).append(((c, rr), 1.5))
                    self.lad_rect[((c, r), (c, rr))] = (c * TW, c * TW + TW - 1)

    def solid(self, c, r):
        if c < 0 or c >= self.W or r < 0:
            return True
        if (c, r) in self.blocked:
            return True
        if r >= self.H or (c, r) in self.holes:
            return False          # below the map: open air (pit)
        return self.map[r][c] in SOLID

    holes = frozenset()

    def floor(self, c, r):
        if (c, r) in self.holes:
            return False
        if (c, r) in self.extra_floor:
            return True
        if c < 0 or c >= self.W or r < 0:
            return True
        return r < self.H and self.map[r][c] in FLOOR

    def hurt(self, c, r):
        return 0 <= r < self.H and 0 <= c < self.W and self.map[r][c] == "!"

    def free_body(self, c, r):    # standing on ground row r: rows r-BODY..r-1 must be empty
        return all(not self.solid(c, k) and not self.hurt(c, k) for k in range(r - BODY, r))

    def ground(self, c, r):
        return self.floor(c, r) and not self.hurt(c, r) and self.free_body(c, r)

    # ---- moves: (dest cell, cost, kind) ----
    arcs = False                       # also offer jumps computed from the arc (planner only)

    def jump_arcs(self, c, r):
        """(cells where a jump from (c, r) can land, hanging doors and lift stops it touches).
        A direction is held for the first n ticks."""
        near = lambda cells: frozenset((a, b) for a, b in cells if -6 <= a - c <= 6 and -8 <= b - r <= 8)
        key = (c, r, near(self.blocked), near(self.holes))       # only barriers within reach matter
        if not hasattr(self, "_arcs"):
            self._arcs = {}
        if key in self._arcs:
            return self._arcs[key]
        found, passed = set(), set()
        for x0 in (c * TW + 5, c * TW + 15, c * TW + 25):
            for d in (-1, 1):
                for n in range(0, len(ARC) + 1):
                    cell = self._fly(x0, r * TH, d, n, passed)
                    if cell and cell != (c, r):
                        found.add(cell)
        self._arcs[key] = found, passed
        return found, passed

    def _fly(self, x0, y0, d, n, passed):
        x, y = x0, y0
        carried = 0                            # px the pushers have moved us so far
        for t, up in enumerate(ARC):
            nx, ny = x0 + d * ARC_DX * min(t + 1, n), y0 - up
            if t:
                nx += carried
            carried += self.push(x, y)
            nx += self.push(x, y)
            for k in (1, 2, 3):                # in thirds, so that no cell is skipped
                px, py = x + (nx - x) * k // 3, y + (ny - y) * k // 3
                col = px // TW
                if ny > y:                     # coming down: did the feet cross a floor?
                    prev = y + (ny - y) * (k - 1) // 3
                    for row in range(prev // TH, py // TH + 1):
                        if prev <= row * TH <= py and self.ground(col, row):
                            return (col, row)
                if any(self.solid(col, row) or self.hurt(col, row)
                       for row in range((py - BODY * TH) // TH, (py - 1) // TH + 1)):
                    return None                # hit a wall or a ceiling
                for o in self.air_doors:       # close enough to press the action key
                    if abs(px - o["x"]) < 20 and abs(py - o["y"]) < 30:
                        passed.add(o["idx"])
                for a in self.lift_ends:       # body overlaps a lift waiting at a stop
                    top = a[1] * TH
                    if abs(px - (a[0] * TW + TW // 2)) < 25 and py - BODY * TH <= top + LIFT_TOP and py >= top:
                        passed.add(a)
            x, y = nx, ny
        return None

    def push(self, px, py):
        """px the pushers move a player at (px, py) in one tick.  Switchable pushers are ignored."""
        if not hasattr(self, "_pushers"):
            self._pushers = [(o["x"], o["y"], PUSH if o.get("dir", 1) > 0 else -PUSH)
                             for o in self.objs if o["name"] == "PUSHER" and not o.get("links")]
        return sum(d for x, y, d in self._pushers if abs(px - x) < PUSH_X and -PUSH_UP <= py - y < PUSH_DOWN)

    def _steer(self, xs, y, dys, first_row, last_row):
        """Follow a flight tick by tick from positions xs at height y, trying left / none / right in
        every tick; dys = px down per tick.  Returns the set of landing cells."""
        found = set()
        bumped = {}                                     # y -> positions whose rise ended at a ceiling
        for dy in dys:
            ny = y + dy
            nxt = {}
            for x in xs:
                for dx in (-FALL_DX, 0, FALL_DX):
                    px, py, shift = x, y, dx + self.push(x, y)
                    for k in (1, 2, 3):                 # in thirds, so that no cell is skipped
                        prev, px, py = py, x + shift * k // 3, y + dy * k // 3
                        col = px // TW
                        floor = None if dy < 0 else next((row for row in range(prev // TH, py // TH + 1)
                                                          if prev <= row * TH <= py and row >= first_row
                                                          and self.ground(col, row)), None)
                        if floor is not None:
                            found.add((col, floor))
                            break
                        if any(self.solid(col, row) or self.hurt(col, row)
                               for row in range((py - BODY * TH) // TH, (py - 1) // TH + 1)):
                            if dy < 0 and dx == 0:
                                bumped.setdefault(y, set()).add(x)
                            break
                    else:
                        nxt[px // 3] = px               # one position per 3 px is enough
            xs, y = list(nxt.values()), ny
            if not xs or y > last_row * TH:
                break
        for y0, x0s in bumped.items():                  # from a ceiling it is an ordinary fall
            found |= self._steer(x0s, y0, [FALL_DY[t] if t < len(FALL_DY) else 16 for t in range(80)],
                                 first_row, last_row)
        return found

    def spring_flights(self, c, r):
        """Landing cells, with cost, of the springs touched from ground cell (c, r)."""
        near = lambda cells: frozenset((a, b) for a, b in cells if -14 <= a - c <= 14 and -36 <= b - r <= 20)
        key = (c, r, near(self.blocked), near(self.holes))
        if not hasattr(self, "_flights"):
            self._flights = {}
        if key in self._flights:
            return self._flights[key]
        out = {}
        for o in self.spring_src.get((c, r), ()):
            v, dys = abs(o.get("yv", -15)) + SPRING_KICK, []
            for t in range(80):
                dys.append(-v)
                v = max(v - (SPRING_SLOW[t] if t < len(SPRING_SLOW) else 11), -16)
            for cell in self._steer({o["x"] - 8, o["x"], o["x"] + 8}, o["y"], dys, 0, r + 20):
                if cell != (c, r):
                    out[cell] = 4 + abs(r - cell[1]) * 0.2 + abs(c - cell[0]) * 0.2
        self._flights[key] = list(out.items())
        return self._flights[key]

    def steered_falls(self, c, r, nc):
        """Where walking off ground cell (c, r) into column nc can end, steering freely in the air:
        the fall is followed tick by tick over every left / none / right choice. [(cell, cost, "fall")]."""
        near = lambda cells: frozenset((a, b) for a, b in cells if -10 <= a - c <= 10 and -3 <= b - r <= 50)
        key = (c, r, nc, near(self.blocked), near(self.holes))
        if not hasattr(self, "_falls"):
            self._falls = {}
        if key in self._falls:
            return self._falls[key]
        xs = {(c + 1) * TW + k if nc > c else c * TW - 1 - k for k in (1, 7, 13, 19)}
        dys = (FALL_DY[t] if t < len(FALL_DY) else 16 for t in range(80))
        found = self._steer(xs, r * TH, dys, r + 1, min(r + 50, self.H))
        out = [(cell, 3 + (cell[1] - r) * 0.2 + abs(cell[0] - nc), "fall")
               for cell in found if cell[1] >= r + 2]
        self._falls[key] = out
        return out

    def air_uses(self, c, r):
        """Hanging doors usable after taking off from (c, r): [(door, destination cell, how)]."""
        ways = {o["idx"]: (o, "spring") for _, o, _ in self.air.get((c, r), ())}
        if self.ground(c, r):
            passed = self.jump_arcs(c, r)[1]
            for o in self.air_doors:
                if o["idx"] in passed:
                    ways.setdefault(o["idx"], (o, "jump"))
        out = []
        for o, how in ways.values():
            key = self._ground_below(o["x"], o["y"])
            if key in self.tele:
                out.append((o, self.tele[key][0], how))
        return out

    def against_push(self, c, r, v):
        """Does going from ground cell (c, r) to v on foot or by a short jump run into a pusher?"""
        d = (v[0] > c) - (v[0] < c)
        x0, x1 = sorted((c * TW + TW // 2, v[0] * TW + TW // 2))
        return d != 0 and any(self.push(px, r * TH - k) * d < 0 for px in range(x0, x1 + 1, 10) for k in (0, 15))

    def moves(self, c, r):
        out = []
        if self.arcs:
            out += [(v, 4 + abs(v[0] - c) + abs(v[1] - r), "jump") for v in self.jump_arcs(c, r)[0]]
            out += [(v, 8, "%s and teleport" % how) for _, v, how in self.air_uses(c, r)]
            out += [(v, cost, "spring") for v, cost in self.spring_flights(c, r)]
            if self.ground(c, r):          # jump at a lift that hangs above, press the action key
                for a in self.jump_arcs(c, r)[1]:
                    if isinstance(a, tuple) and r >= a[1] + 2 and a in self.ride:
                        out += [(v, 8, "jump and lift") for v in [a] + [b for b, _, _ in self.ride[a]]]
        for b, o, _ in () if self.arcs else getattr(self, "air", {}).get((c, r), ()):
            out.append((b, 8, "air"))                      # bounce, then press Down next to the door
        for lk in [self.tele[(c, r)]] if (c, r) in self.tele else []:
            out.append((lk[0], 3, "use"))                  # also leave a door that hangs in the air
        for b, cost in getattr(self, "pushed" if self.arcs else "spring", {}).get((c, r), ()):
            out.append((b, cost, "jump"))
        for tc in (c - 1, c, c + 1):       # drop through an opened trap door
            if (tc, r) in self.traps:
                for rr in range(r + 2, min(r + 40, self.H)):
                    if self.ground(tc, rr):
                        out.append(((tc, rr), 4 + (rr - r) * 0.2, "fall"))
                        break
        for b, cost, _ in self.ride.get((c, r), ()):
            out.append((b, cost, "ride"))
        for b, cost in self.lad.get((c, r), ()):
            out.append((b, cost, "climb"))
        for d in (-1, 1):
            nc = c + d
            # walk / step up / step down along the ground
            for dr, cost in ((0, 1), (-1, 1), (1, 1)):
                if self.ground(nc, r + dr) and (dr >= 0 or self.free_body(c, r + dr)):
                    out.append(((nc, r + dr), cost, "walk" if dr == 0 else "jump"))
                    break
            # fall off the edge: land in nc..nc+2d column below
            if not self.floor(nc, r) and self.free_body(nc, r):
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
            # steer in the air while falling past the edge: land up to a few columns to either side
            # (not past a step down: there you walk down the stairs instead of falling)
            if self.arcs and not self.floor(nc, r) and not self.floor(nc, r + 1) and self.free_body(nc, r):
                out += self.steered_falls(c, r, nc)
            # jumps: gap crossing / climbing up to 2 cells
            for dc in (1, 2, 3):
                cc = c + d * dc
                for dr in (0, -1, -2, -3):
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
        if self.arcs:
            out = [m for m in out if m[2] not in ("walk", "jump") or abs(m[0][0] - c) > 3
                   or not self.against_push(c, r, m[0])]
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
    for rr in range(r, r + 8):
        if lv.floor(c, rr):
            return (c, rr)
    for d in range(1, 45):                       # hanging on a ladder: nearest ladder end cell
        for rr in (r - d, r + d):
            if (c, rr) in lv.lad:
                return (c, rr)
    return (c, r)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("level", type=int)
    ap.add_argument("--units", type=int, default=4000)
    ap.add_argument("--data", default="abuse-200")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--nosave", action="store_true")
    ap.add_argument("--mission", help="mission file (default oracle/missions/levelNN.txt if it exists): steps 'use IDX [at COL ROW]', 'exit'")
    ap.add_argument("--out")
    a = ap.parse_args()
    lv = Level(a.level)
    lv.build_platforms(); lv.build_teleports(); lv.build_ladders(); lv.build_springs(); lv.build_doors()
    save = None if a.nosave else os.path.join(ROOT, "oracle", "saves", "max-level%02d.spe" % a.level)
    g = Game(level=a.level, data=a.data, max_units=a.units + 400, seed=a.seed, save=save, invincible=True)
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

    last_info = None
    def choose_detour(cur, tried):
        """Pick the switch/sensor whose use opens the most new area (or the exit)."""
        base = lv.reach(cur)
        best = None
        for o in SWITCHES:
            if o["idx"] in tried: continue
            pp = lv.plan(cur, lambda u, t=swcell[o["idx"]]: u == t)
            if pp is None: continue
            lv.update_doors(tried | {o["idx"]})
            r2 = lv.reach(cur)
            gain = len(r2 - base)
            exit_ok = any(near_exit(c) for c in r2)
            lv.update_doors(tried)
            key = (0 if exit_ok else 1, -gain, 0 if o["idx"] in lv.door_targets else 1, len(pp))
            if best is None or key < best[0]:
                best = (key, o)
        return best[1] if best else None

    TRACK = open(os.environ["AP_TRACK"], "w") if os.environ.get("AP_TRACK") else None
    mission = []
    STAND = False
    mpath = a.mission or os.path.join(ROOT, "oracle", "missions", "level%02d.txt" % a.level)
    if os.path.exists(mpath) and a.mission != "none":
        for ln in open(mpath):
            ln = ln.split("#")[0].strip()
            if not ln: continue
            t = ln.split()
            if t[0] == "save":                         # use save station IDX (some doors want it) and close its dialog
                o_ = next(o for o in lv.objs if o["idx"] == int(t[1]))
                mission.append((-1 - len(mission), lv.switch_cell(o_)))
                mission.append(("save", int(t[1])))
            elif t[0] == "moves":                        # moves X D:UP:N;...  key sequence found by tools/jumpsearch.py
                mission.append(("moves", (int(t[1]), [(m.split(":")[0], int(m.split(":")[1]), int(m.split(":")[2])) for m in t[2].split(";")], tuple(map(int, t[3].split(","))) if len(t) > 3 else None)))
            elif t[0] == "open":                         # press whatever it takes to open door IDX
                mission.append(("open", int(t[1])))
            elif t[0] == "follow":                       # prepared move: steer along recorded positions x,y;x,y;...
                mission.append(("follow", [tuple(map(int, p.split(","))) for p in t[1].split(";")]))
            elif t[0] == "drop":                         # prepared move: steer to X ignoring the planner until down at Y
                mission.append(("drop", (int(t[1]), int(t[2]))))
            elif t[0] == "ride":                         # prepared move: stand on lift IDX and wait to be carried
                mission.append(("ride", (int(t[1]), int(t[2]) if len(t) > 2 else None)))
            elif t[0] in ("use", "touch"):
                idx = int(t[1]); cell = None
                if "at" in t: cell = (int(t[t.index("at") + 1]), int(t[t.index("at") + 2]))
                mission.append((idx, cell))
            elif t[0] == "hold":                       # hold KEY[,KEY] TICKS
                mission.append(("act", {"keys": t[1].split(","), "ticks": int(t[2]), "mouse": None}))
            elif t[0] == "fire" and t[1] == "auto":    # fire auto TICKS [KEY,KEY]: aim at the nearest enemy
                mission.append(("act", {"keys": t[3].split(",") if len(t) > 3 else [], "ticks": int(t[2]), "mouse": "auto"}))
            elif t[0] == "fire":                       # fire SX SY TICKS [KEY,KEY]  (screen coords 0..319,0..199)
                mission.append(("act", {"keys": t[4].split(",") if len(t) > 4 else [], "ticks": int(t[3]), "mouse": (int(t[1]), int(t[2]))}))
            elif t[0] == "goto":                       # walk to a ground cell: goto COL ROW
                mission.append((-1 - len(mission), (int(t[1]), int(t[2]))))
            elif t[0] == "stand":                      # option: stop and shoot enemies in the same row instead of walking into them
                STAND = True
            elif t[0] == "exit":
                break
        print("mission %s: %d steps" % (mpath, len(mission)))
    by_idx = {o["idx"]: o for o in lv.objs}

    scripted = bool(mission)
    act = None
    saves = [(o["x"], o["y"]) for o in lv.objs if o["name"] == "RESTART_POSITION"]

    def hdown(want, wide=True):           # Down = action key; near a save station it opens the save dialog
        rx, ry = (60, 50) if wide else (30, 40)
        if want and any(abs(sx - st["px"]) < rx and abs(sy - st["py"]) < ry for sx, sy in saves):
            want = False
        hold("JK_DOWN", want)

    path, pi, last_plan, stuck, last_pos, deaths, n = None, 0, -999, 0, None, 0, 0
    blocked = set()                       # edges that failed
    detour, press_left, tried, last_press, fail_streak, last_py = None, 0, set(), -999, 0, None
    climb = None                              # (goal cell, rect, start unit) while on a ladder
    ridex = None                              # (goal cell, plat x, start unit) while riding a platform
    saving = None                             # [station, ticks]
    movesq = None                             # prepared "moves"
    flying = None                             # (spring, door, start unit, px, py): door used in mid-air
    following = None                          # prepared "follow": {pts, k, t0, tk}
    dropping = None                           # prepared "drop": (x, y, start unit)
    waiting = None                            # prepared "ride": walk onto the lift, keep still until carried
    post = None                               # (until unit, target x): step off a ladder after climbing
    SWITCHES = [o for o in lv.objs if re.fullmatch(r"SWITCH(_ONCE|_DELAY|_BALL|_MOVER|_DIMMER)?|SENSOR", o["name"])]
    swcell = {o["idx"]: lv.switch_cell(o) for o in SWITCHES}
    while st is not None and st["unit"] < a.units:
        n += 1
        if st["lvl"] != start_lvl and st["state"] == 0:
            print("LEVEL CHANGED ->", st["lvl"], "at unit", st["unit"]); break
        if st["state"] != 0 or "px" not in st:
            g.go(); st = g.status(); continue
        px, py, hp = st["px"], st["py"], st["hp"]
        if TRACK: TRACK.write("%d %d %d %d\n" % (st["unit"], px, py, hp))
        last_info = (st["unit"], px, py, hp, st["lvl"], [(o["name"], o["x"], o["y"]) for o in st["objs"][:8]])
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
        if stuck > 40 and detour is not None and press_left == 0 and not waiting:      # detour itself is blocked: give up on it
            print("unit %d detour %s#%d blocked at %s, giving up" % (st["unit"], detour["name"], detour["idx"], cur))
            tried.add(detour["idx"]); detour = None; path = None; stuck = 0
        if os.environ.get("AP_DBG2") and 770 <= st["unit"] < 790:
            print("DBG2", st["unit"], px, py, cur, "climb", climb, "ridex", ridex, "detour", detour and detour["idx"], "press", press_left, "path", path and path[pi:pi+2], sorted(g.held), st["state"])
        if flying:
            sp, door, t0, lx, ly = flying
            warped = abs(px - lx) + abs(py - ly) > 150
            if warped or st["unit"] - t0 > 250:
                print("unit %d air door #%d %s at (%d,%d)" % (st["unit"], door["idx"], "used" if warped else "TIMEOUT", px, py))
                if warped and detour is not None and detour["idx"] == door["idx"]:
                    tried.add(door["idx"]); detour = None
                flying = None; path = None; stuck = 0; hdown(False)
            else:
                flying = (sp, door, t0, px, py)
                tx_ = door["x"] if py < sp["y"] - 30 else sp["x"]          # aim for the spring, then for the door
                dx = tx_ - px
                hold("JK_RIGHT", dx > 6); hold("JK_LEFT", dx < -6)
                hold("JK_UP", st["unit"] % 10 < 5 and py >= sp["y"] - 30)
                close = abs(px - door["x"]) < 40 and abs(py - door["y"]) < 40
                hdown(close and st["unit"] % 4 < 2)
                g.mouse_to(160, 100, 0); g.go(); st = g.status(); continue
        if post and st["unit"] < post[0]:
            dx = post[1] - px
            hold("JK_RIGHT", dx > 4); hold("JK_LEFT", dx < -4); hold("JK_UP", False); hdown(False)
            g.go(); st = g.status(); continue
        if climb:
            goal, rect, t0, nxt, up0 = climb
            if os.environ.get("AP_DBG3") and st["unit"] % 6 == 0: print("DBG3 climb", st["unit"], px, py, goal, rect, sorted(g.held))
            going_up = up0
            if (((py // TH <= goal[1]) if going_up else (py // TH >= goal[1])) and abs(px // TW - goal[0]) <= 1) or st["unit"] - t0 > 200:
                if os.environ.get("AP_DBG3"): print("DBG3 climb END", st["unit"], px, py, goal)
                climb = None
                for k in ("JK_UP", "JK_DOWN"): hold(k, False)
                path = None; stuck = 0
                if nxt is not None:
                    post = (st["unit"] + 10, nxt[0] * TW + TW // 2)
            else:
                tx = (rect[0] + rect[1]) // 2; dx = tx - px
                inside = rect[0] <= px <= rect[1]
                if abs(dx) > 6 and not inside or abs(dx) > 14:
                    hold("JK_RIGHT", dx > 0); hold("JK_LEFT", dx < 0); hold("JK_UP", False); hdown(False)
                else:
                    hold("JK_RIGHT", False); hold("JK_LEFT", False)
                    hold("JK_UP", up0); hdown(not up0, wide=False)
                g.go(); st = g.status(); continue
        if ridex:
            goal, platx, t0 = ridex
            if os.environ.get("AP_DBG"): print("DBG ride", st["unit"], px, py, cur, goal, platx, sorted(g.held), [(o["name"], o["x"], o["y"]) for o in st["objs"] if o["name"].startswith("SMART")])
            if (py // TH == goal[1] and abs(px // TW - goal[0]) <= 1) or st["unit"] - t0 > 260:
                ridex = None; hdown(False); path = None; stuck = 0
            else:
                dx = platx - px
                moving = abs(py - last_py) > 1 if last_py is not None else False
                last_py = py
                if abs(dx) > 10 and not moving:
                    hold("JK_RIGHT", dx > 0); hold("JK_LEFT", dx < 0)
                else:
                    hold("JK_RIGHT", False); hold("JK_LEFT", False)
                hdown(abs(dx) <= 10 and not moving and (st["unit"] - t0) % 12 < 4)
                g.go(); st = g.status(); continue
        standing = (py == last_py); last_py = py
        if os.environ.get('AP_HP') and 410<=st['unit']<=640 and st['unit']%30==0: print('HP',st['unit'],px,py,hp,[(o['name'],o['x'],o['y'],o['hp']) for o in st['objs'] if o['hurtable'] and abs(o['x']-px)<250 and abs(o['y']-py)<150][:6])
        if saving is None and mission and mission[0][0] == "save" and detour is None and press_left == 0:
            saving = [by_idx[mission.pop(0)[1]], 0]
        if saving:
            o_, k_ = saving
            for q in ("JK_LEFT", "JK_RIGHT", "JK_UP"): hold(q, False)
            if k_ == 0 and abs(px - o_["x"]) > 12:
                hold("JK_RIGHT", px < o_["x"]); hold("JK_LEFT", px > o_["x"])
            else:
                if k_ == 0:
                    print("unit %d save at station#%d from (%d,%d)" % (st["unit"], o_["idx"], px, py))
                    g.key("JK_DOWN", True)
                    g.key_later("JK_DOWN", False, 3)
                    g.key_later("JK_ESC", True, 20); g.key_later("JK_ESC", False, 22)
                saving[1] = k_ + 1
                if saving[1] > 40:
                    tried.add(o_["idx"]); lv.update_doors(tried); saving = None; path = None; stuck = 0
                    print("unit %d saved, at (%d,%d)" % (st["unit"], px, py))
            g.go(); st = g.status(); continue
        if movesq is None and mission and mission[0][0] == "moves" and detour is None and press_left == 0 and act is None and following is None and waiting is None:
            x_, seq_, end_ = mission.pop(0)[1]
            movesq = {"end": end_, "x0": x_, "try": 0, "x": x_, "seq": list(seq_), "i": -1, "still": 0, "last": None, "t": 0, "walk": True}
            print("unit %d moves: %d from x=%d" % (st["unit"], len(seq_), x_))
        if movesq:                                  # same timing as jumpsearch.run: walk, rest, then each move and rest
            m = movesq
            keys_ = ()
            if m["walk"] and abs(px - m["x"]) >= 7 and m["t"] < 80:
                keys_ = ("JK_RIGHT",) if px < m["x"] else ("JK_LEFT",); m["t"] += 1
            else:
                m["walk"] = False
                d_, up_, n_ = m["seq"][m["i"]] if m["i"] >= 0 else (None, 0, 0)
                if m["i"] >= 0 and m["t"] < (up_ + n_ if d_ == "HOP" else max(up_, n_)):
                    if d_ == "HOP": keys_ = ["JK_UP"] if m["t"] < up_ else ["JK_DOWN"]
                    else: keys_ = ([d_] if d_ != "None" and m["t"] < n_ else []) + (["JK_UP"] if m["t"] < up_ else [])
                    m["t"] += 1
                else:
                    m["still"] = m["still"] + 1 if (px, py) == m["last"] else 0
                    m["last"] = (px, py); m["t"] += 1
                    if m["still"] >= 3 or m["t"] > 50 + (up_ + n_ if d_ == "HOP" else max(up_, n_)):
                        m["i"] += 1; m["t"] = 0; m["still"] = 0; m["last"] = None
                        if m["i"] >= len(m["seq"]) and m["end"] and abs(px - m["end"][0]) + abs(py - m["end"][1]) > 30 and m["try"] < 8:
                            m["try"] += 1
                            nudge = (0, -4, 4, -8, 8, -12, 12, 2, -2)[m["try"]]
                            print("unit %d moves missed at (%d,%d), try %d from x=%d" % (st["unit"], px, py, m["try"], m["x0"] + nudge))
                            m.update(x=m["x0"] + nudge, i=-1, walk=True)
                        elif m["i"] >= len(m["seq"]):
                            print("unit %d moves done at (%d,%d)" % (st["unit"], px, py)); movesq = None; path = None; stuck = 0
            for k_ in ("JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN"):
                hold(k_, k_ in keys_)
            if movesq:
                g.mouse_to(160, 100, 0); g.go(); st = g.status(); continue
        if mission and mission[0][0] == "open" and detour is None and press_left == 0 and act is None:
            door = mission.pop(0)[1]
            on = {o["idx"] for o in SWITCHES if any(q["name"] == o["name"] and abs(q["x"] - o["x"]) < 3 and abs(q["y"] - o["y"]) < 3
                                                    and q.get("ai") in (1, 2) for q in st["objs"])}
            need = logic.solve(by_idx, door, on)
            print("unit %d open door#%d: on now %s, press %s" % (st["unit"], door, sorted(on), need))
            mission[0:0] = [(i, None) for i in need or []]
        if mission and following is None and dropping is None and waiting is None and act is None and detour is None and press_left == 0 and mission[0][0] == "follow":
            pts_ = mission.pop(0)[1]
            following = {"pts": pts_, "k": 0, "best": 0, "t0": st["unit"], "tk": st["unit"]}
            print("unit %d prepared move: follow %d points from (%d,%d)" % (st["unit"], len(pts_), px, py))
        if following:
            f = following; pts_ = f["pts"]
            for j in range(f["k"], min(f["k"] + 4, len(pts_))):            # reached this or a later point
                if abs(px - pts_[j][0]) <= 30 and abs(py - pts_[j][1]) <= 22:
                    f["k"] = j + 1
                    if f["k"] > f["best"]: f["best"] = f["k"]; f["tk"] = st["unit"]
            if f["k"] >= len(pts_) or st["unit"] - f["t0"] > 1200:
                print("unit %d follow %s at (%d,%d), point %d of %d" % (st["unit"], "done" if f["k"] >= len(pts_) else "TIMEOUT", px, py, f["best"], len(pts_)))
                following = None; path = None; stuck = 0
                for k_ in ("JK_LEFT", "JK_RIGHT", "JK_UP"): hold(k_, False)
            else:
                if st["unit"] - f["tk"] > 90:                              # no progress: back up one point and retry
                    f["k"] = max(f["k"] - 1, 0); f["tk"] = st["unit"]
                    if os.environ.get("AP_DBG"): print("DBG follow back to", f["k"], pts_[f["k"]], "at", px, py)
                tx_, ty_ = pts_[f["k"]]
                dx = tx_ - px
                hold("JK_RIGHT", dx > 6); hold("JK_LEFT", dx < -6)
                hold("JK_UP", (ty_ < py - 20 or stuck > 8) and st["unit"] % 10 < 6)
                down = False
                if ty_ > py + 40:                                          # next point is below: a lift here takes us down
                    lift = next((o for o in st["objs"] if o["name"].startswith("SMART_PLAT") and abs(o["x"] - px) < 60 and abs(o["y"] - py) < 40), None)
                    if lift:
                        dx = lift["x"] - px
                        hold("JK_RIGHT", dx > 10); hold("JK_LEFT", dx < -10); hold("JK_UP", False)
                        down = abs(dx) <= 10 and st["unit"] % 16 < 4
                        f["tk"] = st["unit"]
                hdown(down); last_py = py
            g.mouse_to(160, 100, 0); g.go(); st = g.status(); continue
        if mission and dropping is None and waiting is None and act is None and detour is None and press_left == 0 and mission[0][0] == "drop":
            tx_, ty_ = mission.pop(0)[1]
            if py > ty_ - 40 or abs(px - tx_) > 700:
                print("unit %d drop to (%d,%d) skipped at (%d,%d)" % (st["unit"], tx_, ty_, px, py))
                g.go(); st = g.status(); continue
            dropping = (tx_, ty_, st["unit"])
            print("unit %d prepared move: drop to (%d,%d) from (%d,%d)" % (st["unit"], tx_, ty_, px, py))
        if dropping:
            tx_, ty_, t0 = dropping
            landed = py >= ty_ - 20 and py == last_py
            if landed or st["unit"] - t0 > 300:
                print("unit %d drop %s at (%d,%d)" % (st["unit"], "done" if landed else "TIMEOUT", px, py))
                dropping = None; path = None; stuck = 0
            dx = tx_ - px
            hold("JK_RIGHT", dx > 4); hold("JK_LEFT", dx < -4)
            hold("JK_UP", stuck > 20 and stuck % 20 < 6)       # a lip in the way: hop it
            hdown(False); last_py = py
            g.mouse_to(160, 100, 0); g.go(); st = g.status(); continue
        if mission and waiting is None and act is None and detour is None and press_left == 0 and mission[0][0] == "ride":
            idx, sx = mission.pop(0)[1]
            lift = by_idx[idx]
            sx = lift["x"] if sx is None else sx
            cell = lv.switch_cell(lift)
            detour = {"idx": -1000 - n, "name": "LIFT", "x": sx, "y": lift["y"]}
            swcell[detour["idx"]] = cell; path = None
            waiting = {"idx": lift["idx"], "x": sx, "y0": None, "t0": st["unit"], "still": 0, "prev": None}
            print("unit %d prepared move: ride lift#%d @(%d,%d)" % (st["unit"], lift["idx"], lift["x"], lift["y"]))
        if waiting:
            w = waiting
            if w["y0"] is None and abs(px - w["x"]) <= 8 and abs(py - by_idx[w["idx"]]["y"]) <= 45:
                w["y0"] = py; w["t0"] = st["unit"]; detour = None; path = None
            if w["y0"] is not None:                              # on the lift: hands off
                for k in ("JK_LEFT", "JK_RIGHT", "JK_UP"): hold(k, False)
                w["still"] = w["still"] + 1 if py == w["prev"] else 0
                w["prev"] = py
                carried = abs(py - w["y0"]) > 40
                waited = st["unit"] - w["t0"]
                hdown(not carried and waited > 45 and waited % 30 < 4)     # nothing happens: call it
                if carried and w["still"] >= 8 or waited > 300:
                    print("unit %d ride lift#%d %s at (%d,%d)" % (st["unit"], w["idx"], "done" if carried else "TIMEOUT", px, py))
                    hdown(False); waiting = None; path = None; stuck = 0
                g.mouse_to(160, 100, 0); g.go(); st = g.status(); continue
            if st["unit"] - w["t0"] > 600:
                print("unit %d ride lift#%d: cannot reach it from (%d,%d)" % (st["unit"], w["idx"], px, py))
                waiting = None; detour = None; path = None
        if act:
            if os.environ.get("AP_DBG5"):
                print("DBG5", st["unit"], px, py, sorted(act["keys"]), [(o["name"], o["x"], o["y"], o["ai"], o["state"]) for o in st["objs"] if (o["name"].startswith(("SWITCH", "SENSOR", "TRAP", "SWITCH_DOOR")) or os.environ.get("AP_DBG5") == "2") and abs(o["x"] - px) < 200 and abs(o["y"] - py) < 150], st.get("hp"))
            for k in ("JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN"):
                hold(k, k in act["keys"])
            for k in act["keys"]:
                if k not in ("JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN", "NONE"): hold(k, True)       # any other key, e.g. a weapon number
            if act["mouse"] == "auto":
                best, bd = None, 9999
                for o in st["objs"]:
                    if o["hurtable"] and o["hp"] > 0 and not o["name"].startswith(("RESTART", "SWITCH", "HIDDEN", "DEATH")):
                        dd = abs(o["x"] - px) + abs(o["y"] - py)
                        if dd < bd: bd, best = dd, o
                if best: g.mouse_to(best["x"] - st["vx"], best["y"] - st["vy"] - 8, 1)
                else: g.mouse_to(160, 100, 0)
            elif act["mouse"]: g.mouse_to(act["mouse"][0], act["mouse"][1], 1)
            else: g.mouse_to(160, 100, 0)
            act["ticks"] -= 1
            if act["ticks"] <= 0:
                for k in ["JK_LEFT", "JK_RIGHT", "JK_UP", "JK_DOWN"] + [x for x in act["keys"] if x != "NONE"]: hold(k, False)
                g.mouse_to(160, 100, 0); act = None; stuck = 0
            g.go(); st = g.status(); continue
        if mission and detour is None and press_left == 0 and mission[0][0] == "act":
            act = mission.pop(0)[1]
            print("unit %d mission action %s" % (st["unit"], act))
            g.go(); st = g.status(); continue
        if mission and detour is None and press_left == 0 and not isinstance(mission[0][0], str):   # named steps have their own blocks
            midx, mcell = mission.pop(0)
            detour = by_idx.get(midx) or {"idx": midx, "name": "GOTO", "x": mcell[0] * TW + TW // 2, "y": mcell[1] * TH}
            path = None
            if mcell: swcell[midx] = mcell
            elif midx not in swcell: swcell[midx] = lv.switch_cell(detour)
            print("unit %d hp=%d mission step -> %s#%d @(%d,%d) cell %s" % (st["unit"], hp, detour["name"], midx, detour["x"], detour["y"], swcell[midx]))
        at_goal = detour is not None and cur == swcell.get(detour["idx"])
        if path == [] and not at_goal and press_left == 0 and standing and n - last_plan >= 5:
            fail_streak += 1; path = None                      # retry the plan every few ticks
        if fail_streak >= 8 and detour is None and press_left == 0 and not (scripted and mission):
            fail_streak = 0
            d = choose_detour(cur, tried)
            if d:
                detour = d; path = None
                print("unit %d no route from %s -> detour to %s#%d @(%d,%d)" % (st["unit"], cur, d["name"], d["idx"], d["x"], d["y"]))
        if stuck > 25 and detour is None and press_left == 0 and st["unit"] - last_press > 150 and not (scripted and mission):   # no progress: try a switch
            stuck = 0
            d = choose_detour(cur, tried)
            if d:
                detour = d; path = None
                print("unit %d stuck at %s -> detour to %s#%d @(%d,%d)" % (st["unit"], cur, d["name"], d["idx"], d["x"], d["y"]))
        if detour is not None and not waiting and press_left == 0 and abs(px - detour["x"]) < 10 and cur == swcell[detour["idx"]]:
            press_left = 8
        if press_left:
            press_left -= 1
            for k in ("JK_LEFT", "JK_RIGHT", "JK_UP"): hold(k, False)
            hdown(press_left in (6, 5, 4))        # action key = Down; release before it ends
            if press_left == 0:
                print("unit %d pressed/touched %s#%d at %s" % (st["unit"], detour["name"], detour["idx"], cur))
                tried.add(detour["idx"]); lv.update_doors(tried); detour = None; path = None; stuck = 0; last_press = st["unit"]
            g.go(); st = g.status(); continue
        goal_fn = (lambda u, t=swcell[detour["idx"]]: u == t) if detour else near_exit
        if path is None or n - last_plan > 150:
            path = lv.plan(cur, goal_fn)
            last_plan, pi = n, 0
            if path is None:
                if os.environ.get("AP_DBG4"): print("DBG4 plan failed", st["unit"], cur, "detour", detour and (detour["idx"], swcell.get(detour["idx"])), "tried", sorted(tried), "blocked", len(lv.blocked))
                path = []
        use_now = False
        # follow the path
        if detour is not None and not path:            # standing on the switch's cell: line up
            dx = detour["x"] - px
            hold("JK_RIGHT", dx > 6); hold("JK_LEFT", dx < -6); hold("JK_UP", False)
        elif path:
            while pi < len(path) and path[pi][0] == cur: pi += 1
            if pi < len(path):
                (tc, tr), kind = path[pi]
                tx = tc * TW + TW // 2
                dx = tx - px
                want_r, want_l = dx > 6, dx < -6
                jump = False
                if kind == "climb":
                    rect = lv.lad_rect.get((cur, (tc, tr)))
                    if rect is None:
                        path = None; g.go(); st = g.status(); continue
                    nxt = path[pi + 1][0] if pi + 1 < len(path) else None
                    climb = ((tc, tr), rect, st["unit"], nxt, tr < py // TH)
                    g.go(); st = g.status(); continue
                if kind == "air":
                    door, sp = next(((o_, s_) for b, o_, s_ in lv.air.get(cur, ()) if b == (tc, tr)), (None, None))
                    if door is None:
                        path = None; g.go(); st = g.status(); continue
                    print("unit %d spring to door #%d" % (st["unit"], door["idx"]))
                    flying = (sp, door, st["unit"], px, py)
                    g.go(); st = g.status(); continue
                if kind == "ride":
                    px_ = next((pxx for b, c_, pxx in lv.ride.get(cur, ()) if b == (tc, tr)), None)
                    if px_ is None:
                        path = None; g.go(); st = g.status(); continue
                    ridex = ((tc, tr), px_, st["unit"])
                    g.go(); st = g.status(); continue
                if kind == "use" and cur not in lv.tele:      # knocked off the path: replan
                    path = None; continue_ = True
                    g.go(); st = g.status(); continue
                if kind == "use":
                    tx = lv.tele[cur][1]; dx = tx - px
                    want_r, want_l = dx > 8, dx < -8
                    if not (want_r or want_l) and n % 4 < 2:
                        use_now = True
                elif kind == "jump":
                    jump = True
                elif tr < cur[1] and abs(dx) < 80:
                    jump = True
                hold("JK_RIGHT", want_r); hold("JK_LEFT", want_l); hold("JK_UP", jump)
            else:
                dx = (detour["x"] - px) if detour else 0
                hold("JK_RIGHT", dx > 6); hold("JK_LEFT", dx < -6); hold("JK_UP", False)
        else:
            for k in ("JK_RIGHT", "JK_LEFT", "JK_UP"): hold(k, False)       # no route yet: wait for a detour
        # combat / use
        tgt, td = None, 9999
        for o in st["objs"]:
            if o["hurtable"] and o["hp"] > 0 and not o["name"].startswith(("RESTART", "SWITCH", "HIDDEN", "DEATH")):
                dd = abs(o["x"] - px) + abs(o["y"] - py)
                if dd < td: td, tgt = dd, o
        usable = ("LEVER", "TELE", "TP_DOOR", "LIFT", "SMART_PLAT") + (() if scripted else ("SWITCH",))   # a mission names its switches: don't flip others in passing
        near_use = any(o["name"].startswith(usable) and abs(o["x"] - px) < 40 and abs(o["y"] - py) < 40 for o in st["objs"])
        hdown(bool(use_now or (near_use and n % 10 < 3)))
        if tgt and td < 300:
            stand_cnt = globals().get("_sc", 0) + 1; globals()["_sc"] = stand_cnt % 220
            if STAND and td < 260 and abs(tgt["y"] - py) < 40 and stand_cnt < 110:
                for k in ("JK_RIGHT", "JK_LEFT", "JK_UP"): hold(k, False)       # stand and shoot
                stuck = 0
            g.mouse_to(tgt["x"] - st["vx"], tgt["y"] - st["vy"] - 8, 1)
        else:
            g.mouse_to(160 + (40 if "JK_RIGHT" in g.held else -40), 100, 0)
        if n % 100 == 0:
            print("unit %d pos=(%d,%d) cell=%s hp=%d plan=%s deaths=%d" % (st["unit"], px, py, cur, hp, (len(path) - pi) if path else None, deaths))
        g.go(); st = g.status()
    if st is None:
        try:
            tail = open(os.path.join(g.tmp, "out")).read().replace("\r", "\n").splitlines()[-6:]
            print("STDOUT", open(os.path.join(g.tmp, "stdout")).read().replace("\r", "\n").splitlines()[-8:]); print("game ended; exit code %s; last status %s; last output:\n  %s" % (g.p.poll(), last_info, "\n  ".join(tail)))
        except Exception as ex:
            print("game ended:", ex)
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
