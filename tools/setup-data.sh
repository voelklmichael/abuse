#!/usr/bin/env bash
# Rebuild data/abuse from the Abuse 1.05 shareware zip and apply the patches
# needed to run it on the 2.00 engine in original/.
#
#   tools/setup-data.sh [path/to/abuse-sw.zip]     (default: ~/Downloads/abuse-sw.zip)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ZIP="${1:-$HOME/Downloads/abuse-sw.zip}"
DATA="$ROOT/data"
OUT="$DATA/abuse"
PATCHES="$ROOT/data-patches"

[ -f "$ZIP" ] || { echo "zip not found: $ZIP" >&2; exit 1; }

rm -rf "$DATA/_outer" "$OUT"
mkdir -p "$DATA/_outer" "$OUT"

# Outer zip (dosgamesarchive wrapper) contains ABUSE105.ZIP plus DOS config files.
unzip -q -o "$ZIP" -d "$DATA/_outer"
# Inner zip has DOS uppercase names; the Unix engine opens lowercase paths.
unzip -q -o -LL "$DATA/_outer/ABUSE105.ZIP" -d "$OUT"
cp "$DATA/_outer/SNDCARD.CFG" "$OUT/sndcard.cfg"

# --- patches: 1.05 data -> 2.00 engine -------------------------------------

# 1. gamma: the 2.00 engine reads `darkest_gray`; without it the gamma dialog
#    appears on every start (1.05 used darkest_red/green/blue).
cp "$DATA/_outer/GAMMA.LSP" "$OUT/gamma.lsp"
echo "(setq darkest_gray 12)" >> "$OUT/gamma.lsp"

# 2. input: in 2.00 `key_pressed` reads the *current object's* controller and
#    crashes (NULL current_object) when called from the global input hook
#    get_local_input. 2.00 provides `local_key_pressed` for that.
sed -i 's/(key_pressed /(local_key_pressed /g' "$OUT/lisp/input.lsp"

# 3. language: ~135 UI strings the 2.00 engine looks up via symbol_str().
cp "$PATCHES/lisp/english200.lsp" "$OUT/lisp/english200.lsp"
printf '\n(load "lisp/english200.lsp")\n' >> "$OUT/lisp/english.lsp"

echo "data ready in $OUT ($(find "$OUT" -type f | wc -l) files)"
