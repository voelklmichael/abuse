#!/bin/bash
# Differential tests: run `-selftest [groups]` in the C++ baseline and in the mixed C++/Rust binary
# (PORTS="$(cat abuse-rs/PORTS_DONE)" unless PORTS is set) and diff the outputs.
#   tools/selftest.sh [group ...]          make -C build selftest
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/tools/guard.sh"
guard_space 10
PORTS=${PORTS-$(cat "$ROOT/abuse-rs/PORTS_DONE")}
make -C "$ROOT/build" -j4 headless-O2 >/dev/null 2>&1 || { echo "baseline build failed"; exit 2; }
make -C "$ROOT/build" -j4 headless-rs PORTS="$PORTS" >/dev/null 2>&1 || { echo "rs build failed"; exit 2; }
T=$(mktemp -d); cd "$T"
# 30 min cap per run, 1 GiB cap per file (see tools/guard.sh); the temp dir is removed on abnormal exit too
trap '[ "${KEEP:-}" ] || rm -rf "$T"' EXIT
ABUSE_SAVE_PATH=$T/ ABUSE_TMP_PATH=$T/ guard_run 1800 "$ROOT/build/out.headless-O2/abuse.headless" -selftest "$@" > cpp.out 2>cpp.err; echo "cpp exit $?" >> cpp.err
ABUSE_SAVE_PATH=$T/ ABUSE_TMP_PATH=$T/ guard_run 1800 "$ROOT/build/out.headless-O2-rs/abuse.headless" -selftest "$@" > rs.out 2>rs.err; echo "rs exit $?" >> rs.err
lines=$(wc -l < cpp.out)
for g in "$@"; do grep -q "^== $g" cpp.out || { echo "selftest: no such group: $g (output has: $(grep '^== [a-z]' cpp.out | head -5 | tr '\n' ' '))"; exit 2; }; done
if cmp -s cpp.out rs.out && grep -q "^== done" cpp.out; then
  echo "selftest: identical ($lines lines, groups: $(grep -c '^== [a-z]' cpp.out))"; rm -rf "$T"; exit 0
fi
echo "selftest: DIFFERENT (outputs kept in $T)"; KEEP=1; diff cpp.out rs.out | head -20; tail -n2 cpp.err; tail -n2 rs.err; exit 1
