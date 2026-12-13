# Porting conventions (PLAN.md step 3)

Goal: replace one C++ file by Rust such that **every oracle case still matches the C++ goldens
byte for byte**. Literal translation: same control flow, same integer widths, no refactoring.

## Adding a port `foo` (C++ file `foo.c`) -- touch only these files
- `abuse-rs/src/ports/foo.rs`        the port (required; `foo` = file basename, unique across the tree)
- `abuse-rs/src/types/<class>.rs`    `#[repr(C)]` mirror of a C++ class the port reads/writes (only if it doesn't exist yet)
  + a `layout_check!` there + the matching table in a new `abuse-rs/shim/common/layout_<class>.cc`
- `abuse-rs/shim/foo.cc`             C++ shim, only when needed (see below); linked only when `foo` is in PORTS
- `abuse-rs/shim/common/tramp_foo.cc` one-line trampolines for virtual calls Rust must make; always linked
- do NOT edit lib.rs, Cargo.toml, build/Makefile, tools/, PLAN.md or other ports' files. If you think you must, stop and report.

No Cargo features, no module lists: `build.rs` picks up `ports/*.rs` named in `ABUSE_PORTS` and all `types/*.rs`.
Add the file name to the list in your final report; the integrator merges and updates PLAN.md.

## Build / verify (inside your worktree)
```
make -C build -j8 oracle-rs PORTS="foo"          # builds baseline + mixed binary, abi-check, whole oracle
make -C build -j8 oracle-rs PORTS="jrand crc foo" # (the already merged ports too, if any; see abuse-rs/PORTS_DONE)
```
Done = abi-check ok **and** all oracle cases `ok`. The pure-C++ baseline (`PORTS=` empty) is green by definition.
Run the same thing with `OPT=-O0`-free default only; the oracle binary is -O2.

## Contract of a file
`nm -C build/out.headless-O2/<imlib|abuse/src>/foo.o`: strong symbols `T D B R V` are what you must provide
(Rust or shim); `U` symbols are what you call. Weak symbols `W` (inline functions, vtables, typeinfo emitted
from headers) are NOT yours -- every C++ caller still instantiates them. `tools/abi-check foo` verifies.
Mangled names: copy them from `nm` (no `-C`). Never guess.

## ABI rules (i686 Itanium, g++ -m32)
- Globals: `#[no_mangle] pub static mut name: T` (C++ globals are not mangled).
- Free functions: `#[export_name = "_Z..."] pub unsafe extern "C" fn`. Calls into C++: `extern "C" { #[link_name = "_Z..."] fn ..; }`.
- Non-virtual member functions: same, `this: *mut T` first. Reference params are pointers. `short&` = `*mut i16`.
- Return values: i386 cdecl; <=4 bytes in eax, 8 bytes edx:eax, **struct returns are by hidden pointer** (check; usually avoid).
  `float`/`double` returned in st0 -- Rust handles it with `extern "C"` too.
- Types: `long`/`unsigned long`/pointers = 32 bit (`i32`/`u32`), `short`=`i16`, `char`=`i8` (SIGNED), `int`=`i32`,
  `bool`... check. `uchar`/`ushort`/`ulong` typedefs are in macs.hpp.
- Virtual calls from Rust: a trampoline in `shim/common/tramp_foo.cc`: `extern "C" int abuse_X_method(X *o, ...) { return o->method(...); }`.
  Never index vtables by hand in step 3.
- Classes whose ctor/dtor/virtuals are defined in foo.c (nm shows them as `T`): keep a C++ shim `shim/foo.cc` that includes the
  original header, defines each such method as a forward to an `extern "C"` Rust function (`abuse_foo_method(this, ...)`).
  Constructors/destructors have C1/C2 (D0/D1/D2) variants: the shim, compiled by g++, produces them for free -- that is why they stay in C++.
  The shim must NOT contain logic.
- Field access: mirror the class in `types/` with `#[repr(C)]` including the vptr first if the class has virtuals, and
  add `layout_check!` (checked at process startup; a mismatch aborts with a message). Padding/alignment: i386 aligns
  `double`/`long long` to 4 inside structs; bitfields: avoid mirroring, use accessor trampolines.
- `#define private public` trick is only for layout.cc / shims.
- C++ `new`/`delete` of objects whose class stays in C++: call a trampoline; memory from `jmalloc`/`jfree`: call those.

## Translation rules (keep the oracle green)
- Literal: same control flow and order of evaluation. C++ here is built with `-fstrong-eval-order`, `-fwrapv`.
  Rust arithmetic: use `wrapping_*` everywhere C++ could overflow; shifts: mask like the hardware (x86 masks by 31) --
  use `wrapping_shl/shr`. Mirror integer promotion: `short*short` is `int` arithmetic, assignment to `short` truncates (`as i16`).
- Signed `char` is `i8`. Division/modulo truncate toward zero like Rust; `INT_MIN/-1` traps in both -- avoid inventing behaviour.
- Float: same operation order; use `f32`/`f64` exactly as C++ does (x87 `double` temporaries in C++ at -O2 on i386: if a
  float/double computation exists, tell the integrator; do not guess).
- `printf`-family: call libc (`snprintf`/`sprintf` via extern "C"). `qsort`: libc qsort.
- Unsafe is expected: raw pointers, `*p.add(i)`, no bounds checks, no `Vec`/`String`/`Box` for data that crosses to C++.
  Do not use `std::` allocation for anything C++ frees; use `jmalloc/jfree` (`_Z7jmalloclPc`, `_Z5jfreePv`) or libc.
- Keep names of C++ functions/variables in the Rust (snake_case as in the source) and a `// foo.c:LINE` comment per function.
- Preserve bugs. If the C++ reads uninitialised memory or out of bounds, reproduce what the oracle shows, and report it.
- No panics: panic=abort. Do not add `assert!`/`unwrap` that C++ doesn't have.

## Coverage and review
`oracle/coverage.txt` lists per-file line coverage; most files are well below the 70% gate of PLAN.md. Policy for step 3:
a port may land when the oracle is green, **but** every line gcov marks uncovered must be re-read against the C++ by a second
reviewer (see the review prompt) and reported. If a function is not exercised at all, say so in the report -- do not claim it is verified.
Optional: add an oracle case under `oracle/cases/` only if it is cheap (generate with tools/gen-bot-script.py); never regenerate goldens.

## Lessons from wave 1
- Classes with default-private members: `#define private public` does not help in `layout_*.cc`; use `#define class struct` after the std headers, before including the class header.
- C variadic functions (`dprintf(const char*, ...)`) cannot be defined in stable Rust: the shim defines the variadic function and forwards its `va_list` (a plain `char*` on i386) to a Rust `abuse_*_v` function.
- Classes whose ctor/vtable are defined in the ported file (e.g. `text_status_manager`): the vtable stays in the shim; methods forward to Rust.
- After changing PORTS the Makefile rebuilds the archives via `ports.stamp`; if you see "multiple definition" errors, `rm build/out.headless-O2-rs/ports.stamp`.
- **`long` is 32 bit** (`i32`/`u32`) in this i686 build. A reviewer once "fixed" `jmalloc(long,...)` to `i64`: that pushes two words and misaligns the following arguments. Never widen a C `long`.

## Differential self-tests (mandatory for every port from wave 3 on)
`make -C build selftest` (= `tools/selftest.sh [groups]`) runs `abuse.headless -selftest [groups]` in the C++ baseline and in the
mixed C++/Rust binary (PORTS = abuse-rs/PORTS_DONE, override with `PORTS=...`) and requires byte-identical output.
Test drivers live in `original/abuse/src/hl_selftest_<name>.c` (compiled only into the headless build; see `hl_selftest.hpp`:
`ST_TEST(group) { ... }`, `st_rand/st_range` for seeded inputs, `st_out/st_bytes` to emit observations, `printf` is fine too).
They call the real C++ API (the same code in both builds; which implementation runs depends only on PORTS), with thousands of
random and edge-case inputs, and observe return values, out-params and object state (never pointers or uninitialised bytes).
A test must be proven to bite: temporarily break the Rust port (e.g. change an operator) and check the diff appears, then revert.
Dividing by zero or dereferencing NULL in the C++ is not a test input: it crashes both builds.
Add the new port to PORTS only in your worktree command line; the integrator edits PORTS_DONE.

## Disk and runaway-process safeguards (mandatory for workers, reviewers and the integrator)
A looping selftest once wrote a 50 GB `cpp.out` and filled the root disk, which also blocked every tool.
- Run games, selftests and oracle cases only through `tools/selftest.sh`, `oracle/run.sh` or `tools/guard.sh`'s `guard_run SECS cmd...` (wall-clock timeout + 1 GiB per-file cap). Never run `abuse.headless` bare, and never redirect its output to a file without a cap.
- `tools/guard.sh`'s `guard_space N` aborts if less than N GB are free; the scripts call it (10 GB). Do not remove it.
- Run at most one build/selftest/oracle at a time per worktree, and at most 25 workers in parallel overall (user-approved limit, raised from 5 on 2026-12-13; the machine has 12 cores and ~99 GB free, so keep an eye on load and disk; each worker keeps make -j4 and JOBS=2) (workers share the disk).
- Use a bounded loop in new selftests (fixed iteration counts, no `while(1)`/reading until EOF on interactive input), and test a new `hl_selftest_<name>.c` alone first: `tools/selftest.sh <group>`.
- Do not leave build output behind: when your port is merged, the integrator removes the worktree (`git worktree remove --force`), including its `abuse-rs/target` and `build/out.*`.
- If a run is killed by the guard (exit 124 = timeout, 153 = file size cap), treat it as a bug in your test or port and report it. Do not raise the limits.
- **Lisp tests and `lbreak`:** in headless, any Lisp error enters the Break loop (`lisp.c:112-116`), whose `dgets` never ends on EOF and floods stdout until the guard cap. Every selftest that evaluates Lisp must install a `dgets` hook that `exit(3)`s with a marker (see `hl_selftest_lisp.c`), use only well-typed, bounded programs, and never read stdin.

- **Never run two `tools/selftest.sh` at the same time on one machine** (`hl_selftest_specache.c` uses fixed `/tmp/hl_sc_*` names that are part of the compared output). The shared lisp cache file is already isolated per run via `ABUSE_TMP_PATH` in `tools/selftest.sh`; any other way of starting `abuse.headless` must set `ABUSE_TMP_PATH` (with a trailing `/`) to a private directory.
