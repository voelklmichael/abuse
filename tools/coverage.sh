#!/bin/bash
# Line coverage of the oracle corpus (C++ baseline), per source file.
#   make -C build coverage      (builds the --coverage binary, then runs this)
# Output: oracle/coverage.txt  (checked in).  Plain gcov, no extra dependencies.
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
OUT=$ROOT/build/out.headless-cov
find "$OUT" -name '*.gcda' -delete
BIN=$OUT/abuse.headless "$ROOT/oracle/run.sh" >/dev/null || { echo "oracle failed on the coverage build"; exit 1; }
# gcov must be run from a scratch dir (it writes .gcov files into the cwd)
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; cd "$W"
{
  echo "# Line coverage of oracle/cases (gcov, -O0). Columns: covered/total lines, percent, file"
  find "$OUT" -name '*.gcda' | sort | while read g; do
    gcov -n -o "$(dirname "$g")" "$g" 2>/dev/null
  done | awk '
    /^File / { f=$2; gsub(/\x27/,"",f); next }
    /^Lines executed:/ { split($2,a,/[:%]/); pct=a[2]; n=$4; if (f ~ /original\/(abuse|imlib)\// && f !~ /port\/headless/) {
        c=int(pct*n/100+0.5); sub(/.*original\//,"",f); printf "%6d/%-6d %6.1f%%  %s\n", c, n, pct, f } }' | sort -k4
} > "$ROOT/oracle/coverage.txt"
awk 'NR>1 { split($1,a,"/"); c+=a[1]; t+=a[2] } END { printf "TOTAL %d/%d = %.1f%%\n", c, t, 100*c/t }' "$ROOT/oracle/coverage.txt" | tee -a "$ROOT/oracle/coverage.txt"
