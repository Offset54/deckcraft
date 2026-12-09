#!/usr/bin/env bash
# Regenerate SlideCraft's app icons from its mark, assets/app-icon/slidecraft-mark.svg.
#
# The mark is provisional (docs/reports/pre-phase-8-gaps.md): to swap it, replace that one SVG
# and run this script. It writes
#   assets/app-icon/slidecraft-1024.png                                  1024 px master
#   assets/app-icon/hicolor/<n>x<n>/apps/io.github.offset54.slidecraft.png  16–512 px (Linux hicolor)
#   assets/app-icon/hicolor/scalable/apps/io.github.offset54.slidecraft.svg  a copy of the mark
#   assets/app-icon/slidecraft.ico                                       Windows (16–256 px)
#   assets/app-icon/slidecraft.icns                                      macOS (16–1024 px)
# The installer identity patch (docs/packaging/slidecraft-installer-identity.patch) points the
# packaging at these files; until it is applied, only About and Backstage show the mark.
#
# Needs rsvg-convert (librsvg) and python3; the .ico is packed by `cargo xtask ico`.
#
# Usage: packaging/slidecraft-icons.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
SVG="$DIR/slidecraft-mark.svg"
ID="io.github.offset54.slidecraft"

command -v rsvg-convert >/dev/null || { echo "error: rsvg-convert not found (install librsvg2-bin)" >&2; exit 1; }

rsvg-convert -w 1024 -h 1024 "$SVG" -o "$DIR/slidecraft-1024.png"
for s in 16 24 32 48 64 128 256 512; do
  mkdir -p "$DIR/hicolor/${s}x${s}/apps"
  rsvg-convert -w "$s" -h "$s" "$SVG" -o "$DIR/hicolor/${s}x${s}/apps/$ID.png"
done
mkdir -p "$DIR/hicolor/scalable/apps"
cp "$SVG" "$DIR/hicolor/scalable/apps/$ID.svg"

ICO_PNGS=()
for s in 16 24 32 48 64 128 256; do ICO_PNGS+=("$DIR/hicolor/${s}x${s}/apps/$ID.png"); done
(cd "$ROOT" && cargo run -q -p xtask -- ico "$DIR/slidecraft.ico" "${ICO_PNGS[@]}")

# An .icns is a list of (type, length, PNG) entries; macOS reads PNG-encoded entries for these
# types, so iconutil is not needed. Sizes: 16, 32, 64, 128, 256, 512, 1024 and their @2x pairs.
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
for s in 16 32 64 128 256 512 1024; do rsvg-convert -w "$s" -h "$s" "$SVG" -o "$TMP/$s.png"; done
python3 -I - "$TMP" "$DIR/slidecraft.icns" <<'PY'
import struct, sys
tmp, out = sys.argv[1], sys.argv[2]
entries = [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256),
           (b"ic09", 512), (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512)]
body = b""
for kind, size in entries:
    png = open(f"{tmp}/{size}.png", "rb").read()
    body += kind + struct.pack(">I", 8 + len(png)) + png
open(out, "wb").write(b"icns" + struct.pack(">I", 8 + len(body)) + body)
PY
echo "wrote SlideCraft icons in $DIR"
