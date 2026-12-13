# Abuse → Rust: Migration Plan (Steps 1–4)

## 0. Findings from the source survey

| Fact | Consequence |
|---|---|
| `original/abuse` + `original/imlib` ≈ 75k lines. `macabuse/` is a separate fork. | Port only `abuse/` + `imlib/` + the Unix port layer. Ignore `macabuse/`, DOS, SGI, AIX, and the `old*.c` files. |
| The `.c` files are **C++** (built with `$(CXX)`): ~195 classes, ~200 `virtual`s, ~1000 `new`/`delete`, a few templates (`isllist`, `stack`). | c2rust can't translate them, so the Rust is written by hand (LLM-assisted), file by file. The C++/Rust boundary uses the Itanium ABI plus thin C++ shims (see §3). |
| The real build list is `abuse_x11R6_SOURCES` in `abuse/Makefile.am` (~60 files), plus the `imlib/*.a` libs. | That list is what gets ported. Anything not in it is dead code. |
| The code assumes 32-bit: about 144 pointer↔`long`/`int` casts, and `read_long` returns `unsigned long`. | Build the oracle with **`-m32`**, and target **`i686-unknown-linux-gnu`** in Rust for steps 3–4. Moving to 64-bit happens later, in steps 5–6. |
| The game data (`abuse.spe`, `art/`, `levels/`, `lisp/`, `sfx/`) is **not in the repo**. | We need the freely distributable shareware data set (for example the classic `abuse-lib` / shareware tarball). It goes under `data/` and is gitignored. Nothing can run without it. |
| The game loop already runs in lockstep: input → packet → `process_packet_commands` → `step()`. A `demo_manager` records and plays back packets, and every tick carries a `make_sync()` checksum. | This is the base for the oracle. Determinism is already built into the design, because network play needs it. |
| Sources of nondeterminism: `jrand_init` seeds from `time(NULL)`; `timing.c`, `level.c` and `calc_speed`/`frame_panic` use wall-clock time; `jmalloc` and object addresses may affect ordering. | The headless mode must virtualise time and RNG, and use a deterministic allocator. |

---

## Step 0. Reproducible C++ baseline

1. Write a new build (a plain `Makefile` or `CMakeLists.txt` under `build/`) to replace the 1997 autotools setup. It compiles exactly the `abuse_x11R6_SOURCES` set plus the imlib libraries, with `g++ -m32 -std=gnu++98 -fpermissive -w -O0 -g -DMANAGE_MEM -DNO_CHECK`.
2. Fix compile errors in modern g++ with **minimal, behaviour-preserving** patches. Each patch is its own commit on top of `original/`, so the baseline stays auditable.
3. Get the X11 build running with the shareware data. This is the human-playable reference.
4. Turn on `-fsanitize=undefined` in a separate build variant to find UB. Rust will not reproduce it automatically: signed overflow, uninitialised reads, out-of-bounds reads.

**Exit criterion:** the original game builds and is playable on X11.

### Step 0 status: done
- `make -C build` builds `build/out/abuse.x11` (32-bit). `make -C build play` runs it in an 8-bit Xephyr window. The X11 port needs a PseudoColor visual.
- Toolchain: needs `g++-multilib`. imlib is linked as archives, as in the original build. With libstdc++'s header wrappers, two C++ overloads replace the C calls: `std::abs(long)` and `std::sqrt<int>`. I compared object code against a `-nostdinc++` build: on i386 both compute the same as the C versions. In Rust, `abs` on `long` is `i32::wrapping_abs`.
- Data: `tools/setup-data.sh ~/Downloads/abuse-sw.zip` rebuilds `data/abuse` from the 1.05 shareware data and applies the patches in `data-patches/`. The 1.05 data is older than the 2.00 engine, so it needs three fixes: `darkest_gray` in `gamma.lsp`, `key_pressed` → `local_key_pressed` in `input.lsp`, and about 135 missing UI strings (`english200.lsp`).
- Build flags that preserve behaviour: `-fno-operator-names` (a variable is called `or`), `-DDST_USA=1`, `-fwrapv`, `-fno-strict-aliasing`, and **`-fstrong-eval-order`**. Without the last one, `p->field = alloc()` computes `p` before a GC can move it. Rust evaluates the right-hand side first too, so the port gets this for free.
- Source patches (in `git diff original/`): typedefs instead of `#define ushort` and friends in `macs.hpp`; Lisp permanent space 0x16000 → 0x100000 (`game.c`); `jmalloc` pool 3 MB → 16 MB.
- **Known hazard for steps 2–3:** collecting permanent space is unsafe. C++ locals hold unrooted pointers into it, and with the original size the game crashes during load. The only permanent-space GC left is the deliberate `(gc)` at the top level of `abuse.lsp`. A temporary-space GC can still run during play. Add a "GC on every allocation" stress mode to the oracle to flush out any remaining hazards.
- Verified: intro, menu, quit dialog, level 1, moving and shooting, and a 60 s random-input soak, all with no crash. Not done yet: a UBSan build variant.

---

## Step 1. Headless mode

Add a new port backend, `imlib/port/headless/`, selected at link time. It implements the same interfaces as `port/x11` and `port/unix`:

| Interface | Headless implementation |
|---|---|
| `video.hpp` (`set_mode`, `update_dirty`, `close_graphics`, palette) | `screen` stays an in-memory `image`. `update_dirty` is a no-op hook that lets the oracle hash the framebuffer and palette. |
| `event.hpp` / `mouse.hpp` (`window_manager::get_event`, `event_waiting`, `set_mouse_position`) | Reads events from an **input script** (see below). Once the script runs out, it sends `JK_ESC`/quit. |
| `timing.hpp` (`time_marker`, `milli_wait`) | A **virtual clock** that advances a fixed Δ per `get_time()` call or per frame. `milli_wait` advances the clock and does not sleep. This makes `calc_speed`/`frame_panic` deterministic. |
| `sound.hpp`, joystick, `jnet` | Stubs. Sound calls get logged to the trace, because sound triggers are observable game behaviour. |

Determinism patches, all behind `#ifdef HEADLESS` or an env var:
- `jrand_init`: `rand_on = $ABUSE_SEED` (default 0) instead of `time(NULL)`.
- `level.c` and any other `time()` user: route it through the virtual clock.
- `jmalloc`: use the deterministic arena allocator, and check that nothing depends on raw addresses (sorting or hashing by pointer). Log any such places.
- File I/O: save games and config go to a per-run temp dir (`ABUSE_SAVE_PATH`).

Command line: `abuse.headless -script in.txt -trace out.trace [-frames N] [game args…]`

**Input script format** (text, one event per line, keyed by frame number):
```
# frame  kind   args
0        key    down JK_ENTER
3        key    up   JK_ENTER
120      mouse  160 100 buttons=1
```

**Exit criterion:** two headless runs with the same script produce byte-identical traces. Test this on two machines, and with `-O0` vs `-O2`.

### Step 1 status: done (except the two-machine test)
- `make -C build headless` builds `build/out.headless/abuse.headless`; `make -C build headless-O2` builds the `-O2` twin. Backend sources: `original/imlib/port/headless/` (`video.c`, `event.c`, `mouse.c`, `timing.c`, `sound.c`, `joystick.c`). The game sources are compiled with `-DHEADLESS`.
- Run: `cd data/abuse && ABUSE_SAVE_PATH=<dir>/ abuse.headless -script in.script -trace out.trace -frames N`.
- **Script "frame" is virtual time, not a drawn-frame count:** unit = 1/15 s of virtual clock. The menus poll without ever drawing a frame, so a drawn-frame key would hang there. `-frames N` also means "stop at N units". The trace has one line per `update_dirty(screen)`: `f=<drawn frame> t=<virtual µs> rand=<rand_on> fb=<fnv1a of framebuffer> pal=<fnv1a of palette>`, plus `  snd ...` lines for sound calls.
- Virtual clock: each `time_marker::get_time()` adds 50 µs, each `milli_wait(ms)` adds `ms`, each drawn frame adds 66.667 ms. Nothing reads the wall clock or sleeps (runs are ~100x faster than real time).
- Determinism patches (all under `HEADLESS`): `jrand_init` seeds from `$ABUSE_SEED` (default 0); the thumbnail time string in saves (`level.c`) and the login name (`view.c`, `username.c`) are constants.
- Port-layer difference from X11: `event_waiting()` also reports events that the GUI pushed with `push_event` (X11 only noticed them when the next X event arrived). The Rust port layer must copy the headless behaviour.
- Debug aids: `ABUSE_HL_DEBUG=1` logs delivered events; `ABUSE_DUMP_FRAMES=1,50 ABUSE_DUMP_DIR=dir` writes `frameNNNNN.ppm` for those drawn frames.
- Tools: `tools/headless-determinism.sh <script> [units]` runs a script five ways (repeat, `-O2`, ASLR off, `MALLOC_PERTURB_`) and compares traces. `tools/gen-bot-script.py SEED UNITS` makes seeded random-play scripts. Cases in `oracle/cases/`: `menu-enter` (menu, then level 1) and `bot-1`/`bot-2` (random play; replaced by the per-level bots in step 2).
- Result: all three cases give byte-identical traces in all five configurations. A different `ABUSE_SEED` changes the trace, as it should. No pointer-dependent behaviour showed up in these runs.
- Not done: the run on a second machine; save-game and config files are not exercised or hashed yet (step 2.1).

---

## Step 2. The oracle

### 2.1 Trace format
At the end of each `game::step()` and each `update_screen()`, write one record (binary, with an optional text dump):
- frame number, `current_level->tick_counter()`, `rand_on`, `make_sync()`
- a hash of the framebuffer (`screen`) and the current palette (FNV-1a or xxhash)
- a hash of the object list: for each object in order, type, x, y, state, frame, health and lvars
- sound/music events issued this frame
- game state (`MENU_STATE`, `RUN_STATE`, …) and the current level name

At the end of the run, also hash every file written (save games, `lastsave.lsp`, config).

The comparison tool `tools/oracle-diff` (Rust) reports the **first divergent frame and field**. In verbose mode it can dump both framebuffers as PNG.

### 2.2 Building the corpus
1. **Recorded human play:** add an event-recording hook to the X11 build, which writes the same script format. Record sessions that cover the menus, each shareware level, death and respawn, save and load, all weapons, and settings.
2. **The existing demo files** from the shareware data, played through `demo_manager`.
3. **Scripted bots:** seeded random input generators (walk/jump/shoot/aim patterns) per level, which produce many cheap long runs.
4. **Editor mode (`-edit`):** scripts that open the dev windows, place objects and save a level. This covers `dev.c`, `devsel.c` and the GUI code.
5. **Coverage-guided growth:** build with `--coverage`, run the corpus and get per-file line coverage with `gcovr`. **Rule: before porting a file, its coverage must be "good enough"** (target ≥ 70% of reachable lines, with uncovered lines reviewed by hand). If it isn't, add scripts first.

Store the corpus as `oracle/cases/*.script` plus `oracle/golden/*.trace`. Goldens are regenerated only from the C++ baseline.

**Exit criterion:** `make oracle` runs the whole corpus in under a few minutes and is green against the goldens. The coverage report is checked in.

### Step 2 status: infrastructure done, corpus v1 (43% line coverage), growth ongoing
- **Run it:** `make -C build oracle` (builds the `-O2` baseline and `tools/oracle-diff`, then runs `oracle/run.sh`). 9 cases, about 2 s, green. `make -C build oracle-update` regenerates goldens (baseline only). `BIN=<binary> oracle/run.sh [case…]` runs a different binary or a subset; `JOBS=n` sets parallelism. Goldens are `oracle/golden/<case>.trace.gz` (about 700 KB for all).
- **Trace, as built:** per drawn frame `f= t= rand= fb= pal=`; per `game::step()` (`abuse/src/hl_trace.c`) `s tick= rand= sync= state= lvl= objs= oh=`, where `oh` hashes every object's type, position, state, frame, direction, hp/mp/fmp, velocities, accelerations, AI fields, flags, fade fields and all `lvars`; `snd` lines for sound calls; and at exit one `file` line (name, length, FNV) per file written to `$ABUSE_SAVE_PATH`. `ABUSE_HL_OBJDUMP=1` adds one line per object per step, for finding which field diverged.
- **`tools/oracle-diff`** (Rust): reports the first divergent line, the last common frame and step records, and each differing field. It does not yet render PNGs of both framebuffers. Use `ABUSE_DUMP_FRAMES` on both builds for that.
- **Case headers:** `# args: <game args>` (for example `-f levels/level02.spe` picks the level that "start game" loads) and `# units: N`.
- **Corpus now:** `menu-enter`, `menu-tour` (clicks each main-menu icon), `bot-level0..4` (seeded random play per level: walk, aim and fire with the mouse, weapon switching, pause, map, respawn after death) and two 6000-unit runs on levels 1 and 3. `tools/gen-bot-script.py SEED UNITS LEVEL` makes more. Note that firing and aiming use the **mouse** (`get_local_input` in `lisp/input.lsp`), not the keyboard.
- **Coverage:** `make -C build coverage` builds an instrumented binary, runs the corpus and writes `oracle/coverage.txt` (plain `gcov`). Overall **41.2%** of 24,682 lines. Files at 0%: `endgame.c`, `automap.c`, `morpher.c`, `transp.c`, `devsel.c`, `input.c`, `pmenu.c`, `scroller.c`, `filesel.c`, `tools.c`, `supmorph.c`, `pcxread.c`. Low: `dev.c` 8%, `demo.c` 10%, `particle.c` 7%, `menu.c` 21%, `collide.c` 34%. **Nothing meets the 70% gate yet**, so the gate still blocks the per-file port for most files. The top of the list (`ant.c`, `items.c`, `statbar.c`, `extend.c`, `lisp_opt.c`, `compiled.c`, `intsect.c`) is above 80%.
- **Scope decision: the level editor is out.** `dev.c`, `devsel.c` and the editor menu bar (`pmenu.c`) are not ported and need no oracle cover. Edit mode needs registered data and a 640x480 screen; it can be started with `-edit -size 640 480`, but no editor cases are kept. Coverage excluding those files is about 47.5%.
- **What needs a human:** the plan's item 1 (recorded play through save/load, all weapons, the load/volume/gamma windows, level transitions and the end of each level). It needs the X11 build plus an event-recording hook. The hook is not written yet.
- **Baseline bugs found and fixed in C++ (found through the richer trace):** `simple_object` never initialised `active`, `last_x` or `last_y`, so heap garbage leaked into object state and made two runs differ (`extend.c`). The Lisp cache file was hardcoded to `/tmp/lcache00.tmp`, so concurrent runs corrupted each other (`cache.c`; headless uses `$ABUSE_TMP_PATH`). Each oracle run gets its own cwd of symlinks, because the game rewrites `fastload.dat` and `sd_cache.tmp` there.
- **Known baseline quirk:** a normal quit (ESC, then confirming) aborts in static destructors, because `art/endgame.spe` is missing from the shareware data and `cache.c` calls `exit()` while a stack image is still in `image_list`. The random bots avoid ESC. The headless exit path uses `_exit` for the same reason.
- **Primary data set: the registered 2.00 data** (`abuse-data-2.00.tar.gz`, the Abuse-SDL data files). `tools/setup-data-200.sh` builds `data/abuse-200` from it. It matches the 2.00 engine natively, so it needs no patches apart from a `gamma.lsp`. It has 22 levels (`level00..21`), `register/`, music, `endgame.spe` and netlevels. Cases select it with `# data: abuse-200`; they run with `-nonet`, since registered mode otherwise starts networking. The setup script also aliases `levels/level01.spe` as `levels/demo1.spe`, because the archive's `demo1.dat` is a version-2 demo that names a level file the archive lacks. With the alias the menu plays the demo after 10 idle seconds (`d200-demo`, `demo.c` at 61%). The shareware cases stay, to cover the unregistered code paths. The older DOS 1.x full data (`Abuse_DOS_EN.zip`) needs the same patches as the shareware data and is not used.
- **Corpus now:** 32 cases (9 shareware, 22 bots `d200-level00..21`, `d200-demo`), about 3.5 s in parallel. Coverage is **43.6%** of all lines.
- **Live closed-loop player (`-live`):** the game sends one status line per game step on fd 4 (player position and hp, view offset, nearby objects, level exits) and takes commands on fd 3 (`key down K`, `key up K`, `mouse X Y buttons=B`, `go`). Commands are scheduled at the next unit boundary, exactly like scripted events, so `tools/play.py` records every session as an ordinary script. Verified: the recorded script replays open-loop to the identical trace (`Game.verify`). `tools/bot_play.py LEVEL [DATA] [UNITS] [SEED]` is a reactive bot on top of it.
- **Result of trying to play through:** the reactive bot (head for the exit, jump when blocked, aim and fire at nearby enemies, use switches, respawn) gets stuck on level 1 at a dead-end corridor, 7 of 8 seeds at the same spot, about 2250 px from the exit, which lies below and behind it. Plain exploration does not find routes, switch puzzles or doors. Finishing a level needs route knowledge: either recorded human play, or a planner that reads the level's tile map. Not solved yet.
- **Still to do for 2.2:** the GC-on-every-allocation stress mode (Step 0 hazard), save/load cases, a second-machine check, and corpus growth against the coverage report.

---

## Step 3. File-by-file rewrite with mixed linking

### 3.1 Build topology
- One Rust crate `abuse-rs`, `crate-type = ["staticlib"]`, target `i686-unknown-linux-gnu`, `panic = "abort"`.
- Each ported C++ file `foo.c` becomes a Rust module `foo.rs` behind a Cargo feature `port_foo`.
- The C++ build links `libabuse_rs.a` and leaves out `foo.o` for every enabled feature. Any file can be **switched between C++ and Rust independently**, which lets you bisect a divergence down to a single file.
- A single staticlib (rather than one `.o` per Rust file) avoids duplicate `std` copies and symbol clashes.

### 3.2 The ABI boundary (the hard part, because the code is C++)
For each file, `nm -C` on the original `foo.o` gives the exact contract:
- **Defined symbols** are what Rust must provide.
- **Undefined symbols** are what Rust must call.
- A script, `tools/abi-check`, checks that the set of defined symbols in Rust plus the shim equals the original. Run it in CI.

How each kind of symbol is handled:

| Symbol kind | Handling |
|---|---|
| Global variables | Global variables are not name-mangled in the Itanium ABI. Define them in Rust as `#[no_mangle] pub static mut x: T`. |
| Free functions | `#[export_name = "_Z…"] pub unsafe extern "C" fn …`, with the mangled name taken from `nm`. Calls in the other direction use `extern "C" { #[link_name = "_Z…"] fn …; }`. |
| Non-virtual member functions | Same pattern, with `this: *mut T` as the first argument. That matches i386 cdecl for g++ member functions. |
| Class layouts | `bindgen` over the headers (`-x c++ -m32`). It generates `#[repr(C)]` structs, including vtable pointers, and layout tests that are checked against `sizeof`/`offsetof`. |
| Constructors, destructors, `new`/`delete`, virtual functions, vtables, typeinfo | Keep a **thin C++ shim** `foo_shim.cc`. It keeps the class definition, so the compiler emits the vtable and ctors, and each method body becomes a one-line forward to an `extern "C"` Rust function. The shims shrink to nothing in step 4. |
| Calls from Rust into virtual methods | A small C++ trampoline (`extern "C" void call_draw(obj*) { obj->draw(); }`), generated for each virtual method that is used. |
| Templates (`isllist`, `stack`) | They are header-only, so they get instantiated in callers. Port each one as a Rust generic once its last C++ user is gone. Until then, keep it in C++. |

### 3.3 Translation rules (to keep the oracle green)
- Use **literal translation first**: same control flow, same integer widths (`i32`/`u16`/`i8` as in C++), `wrapping_*` arithmetic wherever C++ could overflow, and raw pointers. Don't refactor yet; that is step 5.
- `char` is signed on i386, so use `i8`. Mirror C integer promotion and truncation exactly.
- Floating point: same operation order, and no `f32::sin` substitutions. The trig tables (`calctrig.c`, `trig.c`) are ported literally.
- Implement `sprintf`/`printf`-style formatting through `libc::snprintf` until the oracle has proven an equivalent.
- `qsort`: call `libc::qsort` for now, because its unstable order can matter.
- Lisp GC (`lisp_gc.c`) moves objects. Port it together with `lisp.c`, as raw-memory code.

### 3.4 Order (leaves first, from the link-dependency graph)
Generate the graph with `nm` over every `.o` (`tools/depgraph`), then port in topological order. Expected order:
1. **imlib utilities:** `jrand`, `crc`, `macs`, `linked`, `specs` (file I/O), `palette`, `image`, `timage`, `fonts`, `filter`, `sprite`, `supmorph`, `packet`.
2. **Port layer:** the headless backend itself (video, event, timing, sound stubs) in Rust. Add an SDL2/minifb backend later for real play.
3. **Lisp core:** `lisp`, `lisp_gc`, `lisp_opt`, `lcache`, `clisp`, `compiled`, `trig`, `calctrig`.
4. **Engine:** `cache`, `property`, `points`, `seq`, `particle`, `light`, `collide`, `intsect`, `objects`, `extend`, `chars`, `ability`, `items`, `level`, `view`, `game`, `demo`, `loadgame`.
5. **Gameplay logic:** `cop`, `ant`, `sensor`, `statbar`, `transp`, `morpher`, `director`, `endgame`.
6. **UI and editor:** `menu`, `gui`, `help`, `console`, `automap`, `dev`, `devsel`, `jwindow`, `pmenu`, `scroller`, `filesel`, `tools`, `chat`, `text_gui`.
7. **Networking** (`innet`, `net/unix/*`, `sock`, `netcfg`): stub out, or port last. Not covered by the single-player oracle.

### 3.5 Per-file loop
1. Run coverage. If it is below target, add oracle scripts.
2. Run `bindgen` and `nm` to build the contract, and write the shim skeleton.
3. Write `foo.rs` and enable `port_foo`.
4. Build: `cargo build --target i686-…` and link against C++.
5. Run `tools/abi-check`, then `make oracle`.
6. Commit only when the oracle is green. If it isn't, bisect with feature toggles plus `oracle-diff` down to the first divergent frame.

**Exit criterion:** every feature is enabled, and only shims and `main` remain in C++.

### Step 3 status: started (infrastructure done; 62 files ported)
- **Run it:** `make -C build oracle-rs PORTS="jrand crc"` builds `abuse-rs` (cargo, `i686-unknown-linux-gnu`, release, `panic=abort`, no dependencies, so `getenv`/`atoi` are declared by hand), compiles the C++ without those files, links `build/out.headless-O2-rs/abuse.headless`, runs `tools/abi-check` and then the whole oracle. `PORTS` is empty for the pure C++ baseline. Each port is a Cargo feature `port_<file>` that the Makefile derives from `PORTS`; matching is by file basename, so every ported file name must be unique.
- **`tools/abi-check <file>…`** compares the strong symbols (`T D B R V`) of the baseline `.o` against `libabuse_rs.a`. Weak symbols (inline emissions such as `jFILE::file_size()`) are skipped, and so are `__x86.get_pc_thunk`.
- **Shim:** `abuse-rs/shim/shim.cc` (always linked when `PORTS` is set) holds one-line C++ trampolines for virtual calls from Rust. For now it has one: `abuse_bfile_file_size`. Non-virtual member functions are called directly through their mangled names.
- **Ported, oracle green (32/32 cases):** `jrand` (`imlib/jrand.c`, headless seeding only; the X11 `time()` seed is not ported) and `crc` (`abuse/src/crc.c`). `calc_crc` is exercised by light/palette loading; `crc_file` is only called by the network code, so the oracle does not cover it.
- **Foundation for parallel work:** no Cargo features. `abuse-rs/build.rs` includes `src/ports/<name>.rs` for each name in `ABUSE_PORTS` (set by `PORTS=`) and all `src/types/*.rs` (`#[repr(C)]` mirrors with a startup-time `layout_check!` against `shim/common/layout_*.cc`). Shims: `shim/common/*.cc` always, `shim/<port>.cc` only when ported. Rules for workers: `abuse-rs/CONVENTIONS.md`. `abuse-rs/PORTS_DONE` lists merged ports (`make -C build oracle-rs PORTS="$(cat abuse-rs/PORTS_DONE)"`). `tools/new-port-worktree NAME` makes `../abuse-wt/NAME` (branch `port/NAME`, `data/` symlinked).
- **Wave 1 (Workflow, Sonnet worker + independent Sonnet reviewer per file, 14 agents, ~0.5 M tokens):** `linked`, `keys`, `dprint`, `status`, `intsect`, `trig`, `points`, all approved with no review fixes. Merged result: 9 ports, `abi-check` ok, **32/32 oracle cases ok**. Coverage gate policy for step 3: oracle green plus independent review of uncovered lines (most files are far below 70%).
- **Wave 2 (14 agents, ~0.64 M tokens):** `packet`, `palette`, `fonts`, `sprite`, `filter`, `visobj`, `image24`. Merged: 16 ports, `abi-check` ok, 32/32 oracle cases ok. Shared mirrors in `types/image.rs` (image, image_descriptor, dirty_rect, palette, color) were written first by the integrator. Coverage is thin here: `packet`, `image24` and the `quant_*` part of `palette` are not exercised at all, and `palette::black_white`/`make_black_white` use inline x87 asm (fisttp) to reproduce g++'s 80-bit intermediates; nothing verifies them. **Reviewer error caught by the integrator:** the `visobj` reviewer changed `jmalloc`'s size to `i64` (wrong: `long` is 32 bit here); reverted.
- **Differential selftests (added before wave 3):** `-selftest [groups]` runs test drivers (`original/abuse/src/hl_selftest*.c`, headless build only) and `make -C build selftest` / `tools/selftest.sh` diffs the C++ baseline against the mixed binary (`PORTS` defaults to `abuse-rs/PORTS_DONE`). Mandatory for every port; each test must be shown to catch injected bugs. Tests for waves 1-2 were written by 7 Sonnet agents (0.37 M tokens): no divergence found. They also found C++ hazards that tests must avoid (uninitialised heap in `packet` prefix, `sprite` save buffer, `find_closest` over-reading palettes smaller than 256, crashing `quant_palette` pruning and dtor double free).
- **Wave 3 (10 agents, 0.9 M tokens):** `specs`, `image`, `timage`, `supmorph`, `include`; all approved, no review fixes. 21 ports merged: `abi-check` ok, **oracle 32/32, selftest identical (46 groups, 1.14 M lines)**. Integrator fix: `supmorph` and `timage` both defined a `trans_image` mirror/layout table (link error); supmorph now re-exports timage's. Known: `bFILE::read_double` returns an x87 value unrounded in C++ and a rounded f64 in Rust (equal when stored to a double; the game never calls it); reads of uninitialised stack on short reads return 0 in Rust.
- **Wave 4 attempt, stopped:** a 12-file wave with reviewers (24 agents) was cancelled before any output because of the hourly token limit. Rerun as **wave 4b** (4 workers, no reviewers, 0.25 M tokens): `ppmread`, `targa`, `readwav`, `tools`. Merged: 25 ports, oracle 32/32, selftest identical (53 groups, 1.19 M lines). Then `pcxread` alone (1 agent, 0.08 M tokens, 8 injected bugs caught): 26 ports, selftest identical (55 groups, 1.22 M lines). Then `gifread` alone (1 agent, 0.09 M tokens, 10 injected bugs caught): 27 ports, selftest identical (56 groups, 1.23 M lines). **C++ bug found:** on its success path `read_gif` calls `fclose(fp)` twice; with this glibc the original aborts (double free) on any successfully loaded GIF, so GIF loading was already broken in the baseline. The Rust reproduces the double fclose; the selftest interposes `fclose` (guarded, `dlsym(RTLD_NEXT)`) to observe the success path. `ppmread` and `readwav` have no callers in the game; `targa` is reached only through `loader.c`, which the oracle does not exercise, so the selftest is the only check. Layout of `readwav`'s file-local structs is asserted at compile time. **Still C++:** `lbmread`, `mdlread`, `decoder`, `loader`, `texture`, `glread`, `xwdread`, `input`, `jmalloc`, `jwindow`, `guistat`, `pmenu`, `scroller`, `filesel`, the headless port layer, and everything in `abuse/src`.
- **Wave 5 (5 workers + 5 reviewers, ~1.1 M tokens):** `ability`, `lbmread`, `seq`, `specache`, and the small `username version language chat sensor help`. All approved (ability: comment-only fixes). Merged: 37 ports, oracle 32/32, selftest identical (66 groups, 1.55 M lines). Known: `username.rs` hardcodes the headless branch (fine while only the headless build exists; revisit in step 4); `shim/chat.cc` holds a `height<4?4:height` clamp (nit); `seq::size` loaded branch, `help::draw_help`/exit path and `sensor` inside-area/multiplayer branches are covered by review only. C++ bugs preserved: `lbmread` ignores its filename, has an `h++` loop bug and no fopen check; `specache` ctor leaves `fn_list` uninitialised and `clear()` leaves it dangling; `language` crashes on non-string symbols; `chat` memcpy overflow.
- **Wave 6 (4 workers + 4 reviewers, ~0.9 M tokens):** `lisp_opt`, `lcache`, `extend`, `compiled`. All approved (comment-line-reference nits only). Merged: 41 ports, oracle 32/32, selftest identical (70 groups, 1.6 M lines). Integrator fixes: duplicate `cons_cell`/`lisp_symbol` mirrors unified (`types/cons_cell.rs`, `types/lisp_symbol.rs`); the lisp selftests (`seq`, `compiled`, `lcache`, `lisp_opt`) each leaked the 4 MB lisp spaces via repeated `lisp_init`, exhausting jmalloc in the full run, so each now calls `lisp_uninit()`; `extend` test now always calls `clean_up` (leaked light lists corrupted the jmalloc heap in later groups). Known: `lisp_opt`'s two eq-simplification branches are dead code in C++ (preserved); GC-during-`comp_optimize` is untested; `compiled_uninit` does not null `bad_guy_array` (latent double free); `lbreak` out-of-range path is interactive and untested. Pitfall for workers: selftests must free what they allocate (jmalloc heap is shared by all groups in one run).
- **Wave 7 (so far):** `morpher`, `property`, `transp`, `gamma`. Merged: 45 ports, oracle 32/32, selftest identical (74 groups, 1.77 M lines). `transp` is not reached by the oracle (selftest only). `gamma`: x87 80-bit intermediates reproduced with asm (`log`/divide, `(int)(pow*255)` via fisttp); the menu branch is review-only. **Incident:** a looping selftest wrote a 50 GB file and filled the disk; added `tools/guard.sh` (`guard_space`, `guard_run`: timeout + 1 GiB file cap) to `selftest.sh` and `oracle/run.sh`, rules in `CONVENTIONS.md`; `selftest.sh` now rejects unknown group names. `PORTS_DONE` is regenerated from `src/ports` (never overwrite it from a pipeline reading itself).
- **Wave 8 (4 workers, 2 at a time, no reviewers):** `collide`, `particle`, `statbar`, `items`. Merged on branch `integ`: 49 ports, oracle 32/32, selftest identical (81 groups, 1.83 M lines). Review-only: `collide::check_collisions` (needs live objects), `statbar` mouse-cursor branches of `draw_update`, `items` exit paths, `particle` error exits. C++ bugs preserved: `collide` `(y1+y1)/2`, `particle` `y2=x`, `items` uninitialised `foretile::ylevel` and divide-by-zero on sparse micro-image cells. Known: `hl_selftest.c` ends with `_exit(0)`, so coverage builds cannot measure selftests without a gcov flush; `selftest.sh` removes its temp dir on success even with `KEEP`. Default job counts are now `make -j4` / `JOBS=2`. Work is on branch `integ` (worktree `abuse-wt/integ`), not yet fast-forwarded into `master`.
- **Wave 9 (5 workers in parallel, limit raised to 5 by the user, no reviewers):** `director`, `automap`, `console`, `config`, `devsel`. Merged on `integ`: 54 ports, oracle 32/32, selftest identical (86 groups, 1.89 M lines), no duplicate-mirror conflicts. Review-only: `devsel` foretile/backtile/character branches (need the tile cache), `director` `trunc_mul1000` NaN/overflow branches (monotonic headless clock), `console` `shcmd` overflow path (untested by design). Known gap: `director`'s `word_size` short-wrap is not caught by the selftest. C++ bugs preserved: `config` `key_bindings` writes b3 twice and never b4, `config_cleanup` double-frees on a second call, `console::printf` unbounded `vsprintf`, `devsel` uninitialised `last_sel`, `director` uninitialised ctor fields. Commit trailers from workers `config`, `console`, `devsel` say Haiku 5.5 (cosmetic).
- **Wave 10 (5 workers in parallel, no reviewers):** `chars`, `ant`, `endgame`, `text_gui`, `cop`. Merged on `integ`: 59 ports, oracle 32/32, selftest identical (94 groups, 1.98 M lines). `chars` extended the `character_type` mirror to the full layout. **Coverage is thin and needs a second reader:** `cop` (oracle 51.7%, with its selftests 62.75% of `cop.c`; fire success branches, `player_move`, climbing, special powers, `show_kills` are review-only), `ant` (oracle 82.6%; `can_see`, `ant_ai`, `show_stats` reached only by the oracle, the 51 uncovered lines not yet enumerated), `endgame` (oracle 0/269; only `make_mask_lines` and `scan_map` are selftested, `show_end*` is review-only; its `sqrt` runs in f64 where C++ uses x87 extended, swept 1,280 calls identical, first suspect on any divergence), `text_gui` (oracle 0/48; `show_yes_no`, `nice_menu`, `nice_input` read stdin and are review-only). C++ bugs preserved: `ant_congestion` compares `o->x` with `d->y`, `ant_ai` `ANT_LANDING` returns the function address, `cop` `top_ufun` compares with `DFRIS` not `S_DFRIS_TOP`, `text_gui` `change_dir` calls `chdir` twice and `nice_input` has unsigned underflows, `chars` unbounded `strcpy` into 100-byte buffers. **Tooling notes:** `hl_selftest.c` ends with `_exit(0)` so coverage builds cannot measure selftests (suggest `exit(0)`); `PORTS= tools/selftest.sh` (C++-only) does not build because `out.headless-O2-rs` needs a non-empty `PORTS`; running a new group with the default `PORTS` is vacuous until the port is added to `PORTS_DONE`.
- **Lisp core, stage 1 (1 worker, 207 tool calls, 38 min):** `lisp_gc` + `lisp` ported together. Merged on `integ`: 61 ports, oracle 32/32, selftest identical (102 groups, 1.98 M lines). Selftests: tokenizer, ~60 typed programs, seeded random integer programs, sin/cos/atan grids, `(gc)` inside programs, a stress mode wrapping every node in `(progn (gc) ...)`, automatic TMP collection on a 16 KB space, perm-space collection. Review-only: all `lerror`/`lbreak` branches, the `L_PROFILE` report. **Hazard for every Lisp test:** in headless, `lbreak`'s `dgets` loop (`lisp.c:112-116`) never ends on EOF, so any Lisp error in a selftest floods stdout until the guard cap; tests must install a `dgets` hook that exits (as `hl_selftest_lisp.c` does). `lisp_mac.c` is not in the build. C++ bugs preserved: `item_type(c)` names `c` twice, so `item_type(eval(x))` re-evaluates (`listp`, `numberp`, `symbolp`; also 3 sites in `clisp.c`); `do` never stores the step value and takes exactly one body form; `atom` falls into `and`; `lprint` has a `char num[10]` buffer that overflows for 10-character integers; `pairlis` is registered with arity 2 but reads a third argument; `(listp nil)` returns T. **Stage 2, `clisp` (1 worker, 100 tool calls, 16 min):** one commit, because the file is a single translation unit (~3,150 lines of Rust, `clisp_init`, `lget_view`, `get_lprop_number`, `l_caller` with 65 case labels, `c_caller` with 257). Merged on `integ`: **62 ports, oracle 32/32, selftest identical (108 groups, 1.98 M lines)**. Coverage of `clisp.c` by gcov: oracle alone 58.2%, selftest alone 33.8%, both 63.0%. **Review-only and needs a second reader:** about 20 `l_caller` labels (5-7, 13, 17, 18, 21, 34, 41, 43, 49-52, 55, 57-62) and about 118 `c_caller` labels (including 45-68, 100-114, 170-178, 201, 208-221, 247-262, 267-283): everything needing a level, view, figures, fonts, screen, sound, saves or menus (go_state, find_*/add_object family, bmove, view_* builtins, weapon/ammo, tile/palette/font/sound/image loaders, draw/scene builtins, save/load, net builtins). Known differences: `(long)(diff*65536)` in the timing builtin (case 17) uses a Rust saturating cast where x86 `cvttsd2si` gives 0x80000000 on overflow (unreachable from tests); stack objects (`spec_directory`, `time_marker`, `event`) are heap-allocated via trampolines (address never observed). C++ bugs preserved: `fg_tile`/`set_fg_tile` check y against `foreground_width`, the background pair uses `background_width` for both; `shift_down` returns the view's `shift_right` and vice versa; case 228 (`tint_palette`) has no return. The three `item_type` sites in `clisp.c` take plain variables, so the double-evaluation quirk does not occur in this file. `make coverage` overwrites the checked-in `oracle/coverage.txt`, so measure by hand. The Lisp core is complete: `lisp_gc`, `lisp`, `lisp_opt`, `lcache`, `compiled`, `clisp`.
- **Review pass over thin-coverage ports (done; 5 independent reviewers in parallel, ~2.2 M tokens):** merged on `integ`: 62 ports, oracle 32/32, selftest identical (113 groups, 2.07 M lines). **Five real divergences found and fixed**, each with a driver that was DIFFERENT before and identical after unless noted: (1) `clisp` `find_closest`/`find_xclosest` (`l_caller` 5, 6): g++ `-m32 -O2` evaluates call arguments **right to left**, so the Lisp `eval` runs before `current_object->x/y` are read; the Rust read x/y first; (2) `endgame` `make_mask_lines`: `(int)(sqrt(x/(double)(size*2.0))*map_width/2.0)` stays in x87 extended precision (inline `fsqrt`); the f64 port differed for 11 of 300 run lengths (first at size 49; the old selftest only swept 1..40, which is why it passed), now reproduced with x87 asm; (3) `director`: `time_marker::diff_time` returns its double unrounded in `st(0)` and `director.o` multiplies by 1000 in extended precision before truncating: 1 ms gave 0 in C++ and 1 in the port, which changes whether a pan/scroll fires at the boundary; now done in asm; (4) `console` `shell_term::handle_event`: unchecked `shcmd[x+1]` store at the 300th key (one byte past the array) aborted the Rust build because of Rust bounds checks; now raw stores like C++; (5) `clisp` `music_volume` is a C `int` and was declared `u8` (latent layout error, not observable for 0..127, sound is unreachable headless). One fidelity-only fix: `ant` `ANT_RUNNING` re-reads `o->direction` after `next_picture()` (which can run a Lisp hook) as the C++ does; not observable with shipped data. **Lessons: (a) the earlier "x87 reproduced where it matters" claims were wrong twice: any `double` returned from a C++ function or computed inline with `sqrt`/`log`/`pow` and then truncated needs checking against the real `.o` (`g++ -S` with the build flags), not against the source; (b) a call mixing a side-effecting expression with a field read must be checked for g++'s right-to-left argument order; (c) sweeps in selftests must cover the range the game can produce, not just small values.** Reviewed with no divergence found (reading only, nothing run): `cop` (all unexecuted branches, 1,081 lines; `sgun_ai` `create()` argument order rests on a `-m32` sample and the port author's disassembly claim, not on the real `cop.o`), `lisp`/`lisp_gc`/`lisp_opt`/`lcache`/`compiled`/`chars`/`particle` (arity table of 99 functions identical, all object kinds in the GC fixups, every format string), `text_gui`, `devsel`, `statbar`, `items`. Registration table of `clisp_init` (321 registrations) identical. gcov list of never-run `clisp` labels: `c_caller` 116, `l_caller` 29 (the earlier estimate was off). **Not reviewed:** `lisp.c` `eval_user_fun`/`eval_block`/`l_caller` dispatch/`sys_and`/`sys_or`/`sys_funcall` bodies and the tokenizer helpers; callee bodies called from `clisp` (call sites only); `show_end2`/`share_end`/`show_end`, `show_yes_no`/`nice_menu`/`nice_input`, `items` exit paths and `devsel`/`statbar` branches were read, not run. **Latent C++ bugs found, preserved in the Rust:** `mapcar` early return leaves stale `l_ptr_stack` pointers to freed memory; `acons` leaves `i2` unprotected across `new_cons_cell`; `substr` with equal indices leaves the first byte uninitialised; the GC stacks are `jmalloc`ed in bytes, not entries (600/6000 bytes for 600/6000 pointers); `L_POINTER` print overflows `char ptr[10]` by one byte; `endgame::show_end2` reads an uninitialised `ev.type` on its first check (Rust sets `EV_SPURIOUS`, differs only if the garbage equals `EV_KEY` or `EV_MOUSE_BUTTON`). `ANT_LANDING` returns a function address in both builds (the values differ between builds; matters only if Lisp inspects it). **Suggested next: a sweep over every port for the two lessons above** (floating-point values returned from C++ functions or computed inline then truncated; calls that mix a side-effecting expression with a field read), checked against the real `.o` disassembly.
- **Targeted sweep of all 62 ports for the two recurring patterns (done; 7 read-only auditors, disassembly of the real `.o` as ground truth):** (A) x87 precision: only 9 objects contain x87 code (endgame, gamma, palette, image, specs, property, director, lisp, clisp); all sites equivalent. Theoretical only: `bFILE::read_double` (unrounded st0 vs f64; no game caller), `clisp` timing builtin `as i32` saturates where `fistpl` gives 0x80000000 (needs |diff|>=32768 s), `gamma` red-channel `pow` result stays unrounded in st0 in C++ but is rounded in the port (swept all dg 1..128 x 0..255: identical on this glibc; would need an asm block if libm changes). (B) call-argument order (g++ -m32 is right to left): **two real divergences fixed**: `endgame` `show_end2` ex_char positions (first `jrand()` is y, second is x; the old comment claimed the opposite; no selftest or oracle case reaches `show_end2`, so this is verified by disassembly only), and `gamma_correct` `set_symbol_value(make_find_symbol(..), new_lisp_number(dg))` (C++ allocates the number first). One fidelity fix: `clisp` `l_caller` 11/12 read `current_object` before `eval`. Settled: `cop` `sgun_ai` `create()` order matches `cop.o`. Coverage caveat: the order audit of the loaders and imlib files found its candidates by regex plus reading, with disassembly only for `palette::fade_to`; `c_caller` cases 100-296 were verified from source only; l_caller case 0 has the same pattern as 11/12 but was left unchanged.
- **Wave 11 (4 workers in parallel from `integ`, no reviewers; ~1.1 M tokens):** `view`, `light`, `level`, `objects`. Merged on `integ`: **66 ports, oracle 32/32, selftest identical (134 groups, 2.47 M lines)**. All four were told the two sweep lessons (right-to-left call arguments; x87 checked against the real `.o`); none of the four files has real FP code (`objects.o` has only 8 `profile_add_time(.., diff_time())` sites, left in C++ trampolines); the argument-order sites checked in the disassembly: `objects` `draw_tint`/`draw_double_tint` (ctint before `x_center`), cons-cell loads before `new_lisp_*` in `do_damage`/`move`, `level` `make_view_list` (`new` then `create` then ctor; the worker fixed a real bug there), `try_pushback`. Coverage by selftest (gcov): light 99.1%, objects 99.1%, level 93.4%, view 91.8%. **Review-only / weak spots:** `level` `platform_push` failed-path (mutant `||`->`&&` not caught), `draw_objects`/`draw_areas`/`interpolate_draw_objects`, `set_player_defaults`, music-success, save() failure branches; `view` `reset_player` ctor-fun call, `set_local_players` create/delete, real draw calls; `light` HIGH_DETAIL and `delete_light` of a node not in the list (crash in C++). C++ bugs preserved include: `view::set_local_players` NULL `last` deref, `get_movement` uninitialised `b4`; `objects` uchar `sfxvel` of negatives, `change_type` leaves `lvars` dangling; `level` `remove_light` loop, `push_characters` uninitialised `tvy`, `pull_actives` recursing with `o`; `light` use-after-free of `fp` in `calc_light_table`. Mirror notes: `level_go` (level.rs) and `view_object_node`/`view_area_controller` (view.rs) are prefixed duplicates of `game_object`/`object_node`/`area_controller`; unify in step 4. **Flaky selftests, root cause:** every headless process shares `/tmp/lcache00.tmp` (the original's exclusive-open check is inverted), so two concurrent runs corrupted each other's compiled Lisp blocks (symptom: baseline `jmalloc` of ~1.4 GB in `cache_list::lblock`, "Out of memory", run truncated; about 1 in 4 under load). `tools/selftest.sh` now sets a per-run `ABUSE_TMP_PATH` (the oracle already did); 4/4 full runs identical with a competing lcache user. Remaining limit: do not run two full selftests at once, `hl_selftest_specache.c` uses fixed `/tmp/hl_sc_*` names (they appear in the compared output), which gave `csave` diffs when two overlapped.
- **Known deviation:** `dprint.rs` prints a literal `original/imlib/dprint.c` in the (unexercised) `dgets` error message instead of the build-dependent `__FILE__`.
- **Next:** the rest of the leaf list in 3.4 (`macs`, `linked`, `specs`, `palette`, `image`, …). `bindgen` has not been introduced yet; it becomes necessary with the first file that touches class fields (`specs.c`, `image.c`).

---

## Step 4. A single Rust codebase

1. Move `main()` and `game` construction into Rust, and make the crate a `bin`.
2. Replace each C++ shim:
   - Virtual classes become a Rust `#[repr(C)]` struct with a hand-written vtable struct of `fn` pointers. Same dispatch, still unsafe. Conversion to traits waits until step 6.
   - `new`/`delete` become `Box::into_raw`/`Box::from_raw`, or `libc::malloc` where layouts are shared with on-disk data.
   - Templates become Rust generics.
3. Remove every `#[export_name = "_Z…"]` and `extern` block, and convert them to ordinary `use crate::…` paths. Replace bindgen output with owned struct definitions; the bindgen layout tests are kept as regression tests while this happens.
4. Remove the C++ toolchain from the build (`build.rs` should not need `cc`).
5. The oracle now runs as a Rust integration test (`cargo test --release oracle`) against the **frozen C++ goldens**.
6. Add an SDL2 (or minifb) frontend next to headless, so the Rust build is playable.

**Exit criterion:** `cargo build` produces a playable binary with no C/C++ in the tree, and the whole oracle corpus matches the C++ goldens bit for bit.

---

## Risks and mitigations
- **Missing data:** this blocks everything. Get the shareware data first.
- **Modern g++ won't compile 1997 C++:** use `-fpermissive` plus small patches. Fall back to an old g++ in a container (for example gcc 4.x i386) if needed.
- **Hidden nondeterminism** (uninitialised memory, address ordering): run the same script under ASan/valgrind and with randomised malloc. Any trace difference there is a baseline bug, and gets fixed in C++ before porting.
- **The oracle misses behaviour:** the coverage gate per file and hashing the object state (not just the framebuffer) both catch divergences early.
- **ABI mistakes at the boundary:** bindgen layout tests, `abi-check` and UBSan on the C++ side.
- **Networking isn't covered:** state that it is out of scope for 1–4, or add a two-instance loopback oracle later.

## Proposed repo layout
```
original/          untouched 1997 source (+ minimal patch commits)
build/             new Makefile for the C++ baseline (x11 + headless, -m32)
data/              shareware data (gitignored)
oracle/cases/      input scripts      oracle/golden/   C++ traces
tools/             oracle-diff, abi-check, depgraph (Rust)
abuse-rs/          the Rust crate (staticlib in step 3, bin in step 4)
```
