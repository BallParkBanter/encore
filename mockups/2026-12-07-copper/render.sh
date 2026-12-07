#!/usr/bin/env bash
# The first-version mockup (../2026-12-06-first-version) in Bo's color, Burnt copper (#7,
# 2026-12-07), for the build's side-by-side checks: every Homefront green value swapped for the
# copper values of ../2026-12-07-colors/src/colors.json (option 7), the played part of the line in
# the lighter copper #F18E55 (3:1 over bright video), the copper silk wallpaper. Renders all 11
# phones at 2x into out/.
set -euo pipefail
cd "$(dirname "$0")"
SRC=../2026-12-06-first-version/src
mkdir -p out src
cp "$SRC"/*.jpg "$SRC"/statusbar.png src/
cp ../2026-12-07-colors/src/silk-7.png src/silk-blur.png
sed -e 's/\.track \.pos { \(.*\)background: #29D694; }/.track .pos { \1background: #F18E55; }/' \
    -e 's/color: #06140E/color: #1A0A03/g' \
    -e 's/#29D694/#C8692E/g; s/#A7F1D5/#F3C7A6/g; s/167,241,213/243,199,166/g' \
    -e 's/#06140E/#180C06/g; s/6,20,14/24,12,6/g; s/14,34,26/42,25,16/g; s/10,26,19/34,19,10/g' \
    -e 's/#EDF8F4/#FEF8F4/g; s/237,248,244/254,248,244/g' \
    "$SRC/index.html" > src/index.html
grep -q '#F18E55' src/index.html
U="file://$PWD/src/index.html"
shot() { google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 \
  --window-size="$2" --virtual-time-budget=2000 --screenshot="$1" "$3" >/dev/null 2>&1; }
for p in p1 p2 p3 p4 p6 p7 p8 p9 p10 p11; do shot "out/$p.png" 360,800 "$U#$p"; done
shot out/p5.png 800,360 "$U#p5"
ls out
