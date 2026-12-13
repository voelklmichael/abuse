#!/bin/bash
# Step 1 exit criterion: same script => byte-identical trace, across repeat
# runs, -O0 vs -O2, ASLR on/off and malloc poisoning.
#   tools/headless-determinism.sh oracle/cases/foo.script [frames]
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SCRIPT=$(realpath "$1"); FRAMES=${2:-1000}
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
make -C "$ROOT/build" headless headless-O2 >/dev/null
run() {  # run <tag> <binary> [env/wrapper...]
  local tag=$1 bin=$2; shift 2
  mkdir -p "$T/$tag.save"
  (cd "$ROOT/data/abuse" && env ABUSE_SAVE_PATH="$T/$tag.save/" "$@" "$bin" \
     -script "$SCRIPT" -trace "$T/$tag.trace" -frames "$FRAMES" >"$T/$tag.out" 2>&1)
}
O0=$ROOT/build/out.headless/abuse.headless; O2=$ROOT/build/out.headless-O2/abuse.headless
run base $O0; run again $O0; run o2 $O2
run noaslr $O0 setarch -R ; run perturb $O0 MALLOC_PERTURB_=165
fail=0
for v in again o2 noaslr perturb; do
  if cmp -s "$T/base.trace" "$T/$v.trace"; then echo "ok    $v"; else echo "DIFF  $v"; fail=1; fi
done
echo "frames: $(wc -l < "$T/base.trace")  trace md5: $(md5sum < "$T/base.trace" | cut -c1-12)"
exit $fail
