# Source this from any script that runs the game, tests or builds. Safeguards against runaway
# output / disk exhaustion (a looping selftest once wrote a 50 GB file and filled the disk).
#   guard_space [min_gb]    abort if the volume holding the repo has less than min_gb free (default 10)
#   guard_run SECS cmd...   run cmd with a wall-clock timeout and a 1 GiB cap on any file it writes;
#                           exits 124 on timeout, 153 (SIGXFSZ) if the cap is hit
GUARD_ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
guard_space() {
  local min=${1:-10} avail
  avail=$(df -BG --output=avail "$GUARD_ROOT" | tail -1 | tr -dc 0-9)
  if [ "${avail:-0}" -lt "$min" ]; then
    echo "guard: only ${avail}G free (< ${min}G) -- refusing to continue" >&2; exit 3
  fi
}
guard_run() {
  local secs=$1; shift
  ( ulimit -f 1048576; exec timeout -k 5 "$secs" "$@" )
}
