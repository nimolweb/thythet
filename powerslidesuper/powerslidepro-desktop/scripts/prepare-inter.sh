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
