#!/usr/bin/env python3
"""Closed-loop player for the headless backend (-live mode).

The game sends one status line per game step on fd 4 and waits for commands on
fd 3 ("key down K", "key up K", "mouse X Y buttons=B", then "go").  Every
command is recorded as a normal script line, so the session replays open-loop:
the result is an ordinary oracle case.

    from play import Game
    g = Game(level=1, data="abuse-full")
    st = g.status()          # dict, first status after "start game"
    g.key("JK_RIGHT", True); g.go(); ...
    g.save("oracle/cases/play-level01.script")
"""
import os, subprocess, sys, tempfile, shutil

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
BIN = os.environ.get("BIN", os.path.join(ROOT, "build/out.headless-O2/abuse.headless"))

PREFIX = ["60 key down JK_ENTER", "62 key up JK_ENTER",
          "300 mouse 300 12", "302 mouse 300 12 buttons=1", "305 mouse 300 12 buttons=0"]


def parse(line):
    import re
    m = re.search(r" unit=(\d+)\s*$", line)
    unit = int(m.group(1)); line = line[:m.start()]
    parts = line.strip().split(" |")
    head = dict(kv.split("=", 1) for kv in parts[0].split()[1:] if "=" in kv)
    st = {k: v for k, v in head.items()}
    st["goals"] = []
    for tok in parts[0].split():
        if tok.startswith("!"):
            n, x, y = tok[1:].split(",")
            st["goals"].append((n, int(x), int(y)))
    if "w" in st: st["w"] = [int(x) for x in st["w"].split(",")]
    for k in ("tick", "state", "px", "py", "hp", "dir", "vx", "vy", "unit"):
        if k in st:
            st[k] = int(st[k])
    st = Status(st)
    st.raw = parts[1:]
    st["unit"] = unit
    return st


class Status(dict):
    """A status line.  The nearby objects are only parsed when somebody asks for st["objs"]."""
    def __missing__(self, key):
        if key != "objs":
            raise KeyError(key)
        objs = []
        for o in self.raw:
            f = o.split(",")
            if len(f) >= 5:
                objs.append(dict(name=f[0], x=int(f[1]), y=int(f[2]), hp=int(f[3]), hurtable=int(f[4]),
                                 ai=int(f[5]) if len(f) > 6 else 0, state=int(f[6]) if len(f) > 6 else 0))
        self["objs"] = objs
        return objs


class Game:
    def __init__(self, level=1, data="abuse", extra_args=(), max_units=20000, seed=0, save=None, invincible=False):
        self.invincible = invincible
        self.level, self.data, self.max_units, self.start_save, self.seed = level, data, max_units, save, seed
        self.extra = list(extra_args)
        self.tmp = tempfile.mkdtemp(prefix="play-")
        self.cwd = os.path.join(self.tmp, "cwd"); os.mkdir(self.cwd)
        for e in os.listdir(os.path.join(ROOT, "data", data)):
            if e in ("fastload.dat", "out_of_mem", "sd_cache.tmp"):
                continue
            os.symlink(os.path.join(ROOT, "data", data, e), os.path.join(self.cwd, e))
        sd = os.path.join(ROOT, "data", data, "sd_cache.tmp")
        if os.path.exists(sd):
            shutil.copy(sd, self.cwd)
        os.mkdir(os.path.join(self.tmp, "save")); os.mkdir(os.path.join(self.tmp, "tmp"))
        with open(os.path.join(self.tmp, "prefix.script"), "w") as f:
            f.write("\n".join(PREFIX) + "\n")
        self.trace = os.path.join(self.tmp, "live.trace")
        import fcntl
        hi = lambda fd: fcntl.fcntl(fd, fcntl.F_DUPFD_CLOEXEC, 10)   # keep clear of fds 3/4
        r, w = os.pipe(); a_r, self.cmd_w = hi(r), hi(w); os.close(r); os.close(w)   # driver -> game (fd 3)
        r, w = os.pipe(); self.st_r, a_w = hi(r), hi(w); os.close(r); os.close(w)    # game -> driver (fd 4)
        args = [BIN, "-script", os.path.join(self.tmp, "prefix.script"), "-trace", self.trace,
                "-frames", str(max_units), "-live", "-f", (os.path.abspath(save) if save else "levels/level%02d.spe" % level)] + self.extra
        if data != "abuse":
            args.append("-nonet")
        env = dict(os.environ, ABUSE_SAVE_PATH=os.path.join(self.tmp, "save") + "/",
                   ABUSE_TMP_PATH=os.path.join(self.tmp, "tmp") + "/", ABUSE_SEED=str(seed), **({"ABUSE_HL_KEEPSAVE": "1"} if save else {}),
                   **({"ABUSE_NO_DAMAGE": "1"} if invincible else {}))

        def pre():
            os.dup2(a_r, 3); os.dup2(a_w, 4)
        self.args = args
        self.p = subprocess.Popen(args, cwd=self.cwd, env=env, stdout=open(os.path.join(self.tmp, "stdout"), "w"),
                                  stderr=open(os.path.join(self.tmp, "out"), "w"),
                                  preexec_fn=pre, close_fds=False)
        os.close(a_r); os.close(a_w)
        self.rf = os.fdopen(self.st_r, "r")
        self.wf = os.fdopen(self.cmd_w, "w")
        self.events = []
        self.cur = None
        self.held = set()
        self.mouse = (0, 0, 0)

    def fork(self):
        """A second game in exactly this state (headless "fork" command).  It records its own events
        on top of these; its trace is not written, so verify() is for the original only."""
        import copy
        d = tempfile.mkdtemp(prefix="fork-", dir=self.tmp)
        cmd, st = os.path.join(d, "cmd"), os.path.join(d, "status")
        os.mkfifo(cmd); os.mkfifo(st)
        self._send("fork %s %s" % (cmd, st)); self.wf.flush()
        g = copy.copy(self)
        g.wf = open(cmd, "w"); g.rf = open(st, "r")      # each open waits for the copy's end
        g.p, g.events, g.held = None, list(self.events), set(self.held)
        shutil.rmtree(d)
        return g

    def warp(self, x, y):
        """Test aid: move the player at the next go().  Not recorded, so the script will not replay it."""
        self._send("warp %d %d" % (x, y))

    # ---- protocol ----
    def status(self):
        """Wait for the next game-step status line (None if the game ended)."""
        import select
        if not select.select([self.rf], [], [], 30)[0]:      # lock-step protocol: no readahead to miss
            self.hung = True; self.cur = None; return None     # game blocked in a modal dialog
        line = self.rf.readline()
        if not line:
            self.cur = None
            return None
        self.cur = parse(line)
        return self.cur

    def _send(self, s):
        self.wf.write(s + "\n")

    def key(self, name, down):
        self._send("key %s %s" % ("down" if down else "up", name))
        self.events.append((self.cur["unit"], "key %s %s" % ("down" if down else "up", name)))
        (self.held.add if down else self.held.discard)(name)

    def key_later(self, name, down, delay):
        """Queue a key event `delay` units ahead: reaches a modal dialog, which stops the status lines."""
        self._send("key %s %s %d" % ("down" if down else "up", name, delay))
        self.events.append((self.cur["unit"] + delay, "key %s %s" % ("down" if down else "up", name)))

    def tap(self, name):
        """key down now, key up on the next unit (needs two go()s)."""
        self.key(name, True)

    def mouse_to(self, x, y, buttons=0):
        x, y = max(0, min(319, int(x))), max(0, min(199, int(y)))
        if (x, y, buttons) == self.mouse:
            return
        self.mouse = (x, y, buttons)
        self._send("mouse %d %d buttons=%d" % (x, y, buttons))
        self.events.append((self.cur["unit"], "mouse %d %d buttons=%d" % (x, y, buttons)))

    def go(self):
        try:
            self._send("go"); self.wf.flush()
        except BrokenPipeError:            # the game is gone: status() reports it
            pass

    def close(self):
        try:
            self._send("quit"); self.wf.flush()
        except Exception:
            pass
        if self.p is None:                 # a fork: nothing to wait for
            for f in (self.wf, self.rf):
                try:
                    f.close()
                except OSError:
                    pass
            return
        try:
            self.p.wait(timeout=10)
        except Exception:
            self.p.kill()

    def _start_arg(self):
        if not self.start_save:
            return "levels/level%02d.spe" % self.level
        a = os.path.abspath(self.start_save)
        return "$ROOT/" + os.path.relpath(a, ROOT) if a.startswith(ROOT + os.sep) else a

    def env_lines(self):
        e = []
        if self.start_save: e.append("ABUSE_HL_KEEPSAVE=1")
        if self.seed: e.append("ABUSE_SEED=%d" % self.seed)
        if self.invincible: e.append("ABUSE_NO_DAMAGE=1")
        return ["# env: " + " ".join(e)] if e else []

    def script_lines(self):
        out = ["# recorded by tools/play.py (closed-loop player)",
               "# args: -f %s%s" % (self._start_arg(), " -nonet" if self.data != "abuse" else ""),
               "# units: %d" % self.max_units]
        if self.data != "abuse":
            out.append("# data: " + self.data)
        out += self.env_lines()
        out += PREFIX
        last = 0
        for u, e in self.events:
            out.append("%d %s" % (max(u, last), e)); last = max(u, last)
        return out

    def verify(self, script_path, units):
        """Replay the saved script open-loop and compare traces with the live session."""
        out = os.path.join(self.tmp, "replay.trace")
        cwd = os.path.join(self.tmp, "cwd2"); shutil.copytree(self.cwd, cwd, symlinks=True)
        args = [BIN, "-script", script_path, "-trace", out, "-frames", str(units)] + \
               [a for a in self.args[self.args.index("-f"):]]
        env = dict(os.environ, ABUSE_SAVE_PATH=os.path.join(self.tmp, "save") + "/",
                   ABUSE_TMP_PATH=os.path.join(self.tmp, "tmp") + "/", ABUSE_SEED=str(self.seed),
                   **({"ABUSE_HL_KEEPSAVE": "1"} if self.start_save else {}),
                   **({"ABUSE_NO_DAMAGE": "1"} if self.invincible else {}))
        subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        def lines(p):
            return [l for l in open(p, "rb").read().split(b"\n") if l and not l.startswith(b"file ")]
        a, b = lines(self.trace), lines(out)
        # the live session ends when the driver stops; the replay runs on to -frames
        return a == b[:len(a)], len(a), len(b)

    def save(self, path, units=None):
        lines = self.script_lines()
        if units:
            lines[2] = "# units: %d" % units
        with open(path, "w") as f:
            f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    lvl = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    data = sys.argv[2] if len(sys.argv) > 2 else "abuse-full"
    g = Game(level=lvl, data=data, max_units=400)
    for i in range(12):
        st = g.status()
        if st is None:
            break
        print({k: v for k, v in st.items() if k != "objs"}, [(o["name"], o["x"], o["y"]) for o in st["objs"][:6]])
        g.go()
    g.close()
