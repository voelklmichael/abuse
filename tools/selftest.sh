#!/bin/bash
# Differential tests: run `-selftest [groups]` in the C++ baseline and in the mixed C++/Rust binary
# (PORTS="$(cat abuse-rs/PORTS_DONE)" unless PORTS is set) and diff the outputs.
#   tools/selftest.sh [group ...]          make -C build selftest
ROOT=$(cd "$(dirname "$0")/.." && pwd)
PORTS=${PORTS-$(cat "$ROOT/abuse-rs/PORTS_DONE")}
make -C "$ROOT/build" -j8 headless-O2 >/dev/null 2>&1 || { echo "baseline build failed"; exit 2; }
make -C "$ROOT/build" -j8 headless-rs PORTS="$PORTS" >/dev/null 2>&1 || { echo "rs build failed"; exit 2; }
T=$(mktemp -d); cd "$T"
ABUSE_SAVE_PATH=$T/ "$ROOT/build/out.headless-O2/abuse.headless" -selftest "$@" > cpp.out 2>cpp.err; echo "cpp exit $?" >> cpp.err
ABUSE_SAVE_PATH=$T/ "$ROOT/build/out.headless-O2-rs/abuse.headless" -selftest "$@" > rs.out 2>rs.err; echo "rs exit $?" >> rs.err
lines=$(wc -l < cpp.out)
if cmp -s cpp.out rs.out && grep -q "^== done" cpp.out; then
  echo "selftest: identical ($lines lines, groups: $(grep -c '^== [a-z]' cpp.out))"; rm -rf "$T"; exit 0
fi
echo "selftest: DIFFERENT (outputs kept in $T)"; diff cpp.out rs.out | head -20; tail -n2 cpp.err; tail -n2 rs.err; exit 1
