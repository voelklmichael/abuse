"""The level's switch logic: which switches must be on to open a door (gates.lsp semantics)."""
from itertools import combinations


def switches_of(by, i, seen=()):
    """All switches feeding object i through any number of gates."""
    o = by.get(i)
    if o is None or i in seen:
        return set()
    if o["name"].startswith("SWITCH") and o["name"] != "SWITCH_DOOR":
        return {i}
    return set().union(set(), *(switches_of(by, j, seen + (i,)) for j in o.get("links", [])))


def value(by, i, on, depth=0):
    """Signal of object i when exactly the switches in `on` are on.  A gate lists its inputs in links."""
    o = by[i]
    n = o["name"]
    if not n.startswith("GATE_") or depth > 12:
        return i in on
    v = [value(by, j, on, depth + 1) for j in o.get("links", [])]
    if n == "GATE_AND": return all(v)
    if n == "GATE_OR": return any(v)
    if n == "GATE_XOR": return sum(v) % 2 == 1
    if n == "GATE_NOT": return not any(v)
    return any(v)                                  # delay / pulse: pass the input on


def solve(by, door, on=frozenset()):
    """Fewest switches to press, starting from `on`, so that the door's first link is on.  None if impossible."""
    src = by[door]["links"][0]
    sw = sorted(switches_of(by, src))
    for k in range(len(sw) + 1):
        for flip in combinations(sw, k):
            if value(by, src, set(on) ^ set(flip)):
                return list(flip)
    return None
