#!/usr/bin/env bash
# Fetch pinned, OFL-licensed Latin Inter at build time; no network fonts at runtime.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
dest="$root/bibleapp-web/assets/fonts/inter"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
npm pack @fontsource/inter@5.2.5 --ignore-scripts --silent --pack-destination "$tmp"
tar -xzf "$tmp/fontsource-inter-5.2.5.tgz" -C "$tmp"
mkdir -p "$dest"
for weight in 400 600 700; do
  file="inter-latin-${weight}-normal.woff2"
  test -s "$tmp/package/files/$file"
  cp "$tmp/package/files/$file" "$dest/$file"
done
license="$(find "$tmp/package" -maxdepth 1 -type f -iname 'LICENSE*' -print -quit)"
test -n "$license"
cp "$license" "$dest/OFL.txt"
test -s "$dest/OFL.txt"
# egui needs native sfnt outlines, not browser WOFF2 containers. These copies
# are embedded only in the interface atlas, not registered as document fonts.
python -m pip install --quiet 'fonttools[woff]==4.59.0'
python - "$dest" <<'PY'
import sys
from pathlib import Path
from fontTools.ttLib import TTFont
dest = Path(sys.argv[1])
for weight in (400, 600, 700):
    stem = dest / f'inter-latin-{weight}-normal'
    font = TTFont(str(stem) + '.woff2')
    assert any('Inter' in n.toUnicode() for n in font['name'].names if n.nameID in (1, 16)), 'Unexpected Inter family'
    assert font['OS/2'].usWeightClass == weight, 'Unexpected Inter weight'
    font.flavor = None
    font.save(str(stem) + '.ttf')
PY
