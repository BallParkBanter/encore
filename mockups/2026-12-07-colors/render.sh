#!/usr/bin/env bash
# Render the Encore color options (encore #1): 3 phones + icon + home-screen strip per option, into out/.
set -euo pipefail
cd "$(dirname "$0")"
python3 src/colors.py src >/dev/null
SRC="file://$PWD/src/colors.html"
mkdir -p out
shot() { google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor="$3" \
  --default-background-color=00000000 --window-size="$2" --virtual-time-budget=2000 --screenshot="$1" "$4" >/dev/null 2>&1; }
for n in ${ROUNDS:-1 2 3 4 5 6 7 8 9 10 11 12}; do
  for p in p2 p7 p10; do shot "out/c$n-$p.png" 360,800 2 "$SRC#c$n-$p"; done
  shot "out/c$n-icon.png" 128,128 2 "$SRC#c$n-icon"
  shot "out/c$n-home.png" 360,400 2 "$SRC#c$n-home"
done
echo "rendered $(ls out | wc -l) pieces"
python3 src/sheet.py color-sheet.png 1
python3 src/sheet.py color-sheet-round2.png 2
