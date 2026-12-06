#!/usr/bin/env bash
# Render every phone (2x) and the whole sheet from src/index.html into out/ (encore #1 mockup).
set -euo pipefail
cd "$(dirname "$0")/.."
SRC="file://$PWD/src/index.html"
mkdir -p out
shot() { google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor="$3" \
  --window-size="$2" --virtual-time-budget=2000 --screenshot="$1" "$4" >/dev/null 2>&1; }
for p in p1 p2 p3 p4 p6 p7 p8 p9 p10 p11; do shot "out/$p.png" 360,800 2 "$SRC#$p"; done
shot out/p5.png 800,360 2 "$SRC#p5"
shot mockup.png 2040,2230 1 "$SRC"
echo "rendered: $(ls out | wc -l) phones + mockup.png"
