#!/bin/bash
# Run oracle cases against the C++ baseline and compare with the goldens.
#   oracle/run.sh                 run every case in oracle/cases, compare
#   oracle/run.sh case1 case2     only these (names without .script)
#   oracle/run.sh --update ...    (re)generate goldens -- baseline only!
#   BIN=path/to/abuse.headless    use another binary (default: -O2 baseline)
# A case may start with header comments:  "# args: <game args>"  "# units: N"
# "# data: <dir under data/>" (default abuse = shareware; abuse-full = registered)
# (units = virtual run length, 1 unit = 1/15 s; default 800).
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/tools/guard.sh"; guard_space 10
BIN=${BIN:-$ROOT/build/out.headless-O2/abuse.headless}
DIFF=$ROOT/tools/oracle-diff/target/release/oracle-diff
UPDATE=0; [ "$1" = "--update" ] && { UPDATE=1; shift; }
cases=("$@"); [ ${#cases[@]} -eq 0 ] && cases=($(cd "$ROOT/oracle/cases" && ls *.script | sed 's/\.script$//'))
T=${ORACLE_TMP:-$(mktemp -d)}; mkdir -p "$T"

run_case() {
  local c=$1 f=$ROOT/oracle/cases/$1.script
  local args=$(sed -n 's/^# args: *//p' "$f" | head -1)
  args=${args//\$ROOT/$ROOT}
  local envs=$(sed -n 's/^# env: *//p' "$f" | head -1)
  local units=$(sed -n 's/^# units: *//p' "$f" | head -1); units=${units:-800}
  local data=$(sed -n 's/^# data: *//p' "$f" | head -1); data=${data:-abuse}
  [ -d "$ROOT/data/$data" ] || { echo "SKIP  $c (no data/$data)"; return 0; }
  mkdir -p "$T/$c.save" "$T/$c.cwd" "$T/$c.tmp"
  # private working dir: the game rewrites fastload.dat / sd_cache.tmp / out_of_mem
  # in its cwd, so parallel runs must not share them.
  for e in "$ROOT"/data/$data/*; do
    case $(basename "$e") in
      fastload.dat|out_of_mem|sd_cache.tmp) ;;
      *) ln -sfn "$e" "$T/$c.cwd/" ;;
    esac
  done
  [ -f "$ROOT/data/$data/sd_cache.tmp" ] && cp "$ROOT/data/$data/sd_cache.tmp" "$T/$c.cwd/"
  ( cd "$T/$c.cwd" && { [ -z "$envs" ] || export $envs; } && ABUSE_SAVE_PATH="$T/$c.save/" ABUSE_TMP_PATH="$T/$c.tmp/" guard_run 600 "$BIN" \
      -script "$f" -trace "$T/$c.trace" -frames "$units" $args >"$T/$c.out" 2>&1 )
  local rc=$?
  [ $rc -eq 0 ] && [ ! -s "$T/$c.trace" ] && rc=99     # e.g. "Out of memory" exits 0 without a trace
  if [ $rc -ne 0 ]; then echo "FAIL  $c (exit $rc, see $T/$c.out)"; return 1; fi
  if [ $UPDATE = 1 ]; then
    gzip -9nc "$T/$c.trace" > "$ROOT/oracle/golden/$c.trace.gz"; echo "wrote golden $c"; return 0
  fi
  [ -f "$ROOT/oracle/golden/$c.trace.gz" ] || { echo "FAIL  $c (no golden)"; return 1; }
  gzip -dc "$ROOT/oracle/golden/$c.trace.gz" > "$T/$c.golden"
  if out=$("$DIFF" "$T/$c.golden" "$T/$c.trace"); then echo "ok    $c"; else
    echo "FAIL  $c"; echo "$out" | sed 's/^/        /'; return 1; fi
}
export -f run_case guard_run; export ROOT BIN DIFF UPDATE T
# each case writes its report to its own file so multi-line failures stay together
printf '%s\n' "${cases[@]}" | xargs -P "${JOBS:-8}" -I{} bash -c 'run_case {} > "$T/{}.result" 2>&1'
rc=0
for c in "${cases[@]}"; do cat "$T/$c.result"; grep -q "^\(FAIL\)" "$T/$c.result" && rc=1; done
[ -z "$ORACLE_TMP" ] && rm -rf "$T"
exit $rc
