#!/usr/bin/env bash
# Build data/abuse-200 from the registered Abuse 2.00 data archive (Abuse-SDL
# data files).  Unlike the DOS 1.x data this matches the 2.00 engine, so no
# patches are needed; gamma.lsp is a user config file the game expects to exist.
#
#   tools/setup-data-200.sh [path/to/abuse-data-2.00.tar.gz]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TGZ="${1:-$HOME/Downloads/abuse-data-2.00.tar.gz}"
OUT="$ROOT/data/abuse-200"
[ -f "$TGZ" ] || { echo "archive not found: $TGZ" >&2; exit 1; }
rm -rf "${OUT:?}"; mkdir -p "$OUT"
tar -xzf "$TGZ" -C "$OUT"
echo "(setq darkest_gray 12)" > "$OUT/gamma.lsp"
# levels/demo1.dat (played by the menu after 10 idle seconds) names levels/demo1.spe,
# which the archive does not contain; alias level01 so the demo-playback path runs.
cp "$OUT/levels/level01.spe" "$OUT/levels/demo1.spe"
cp "$OUT/levels/level01.cpf" "$OUT/levels/demo1.cpf"
echo "2.00 data ready in $OUT ($(find "$OUT" -type f | wc -l) files)"
