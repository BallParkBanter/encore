#!/usr/bin/env bash
# encore #16 mockup: swipe to remove a video from Recent, in the 0.1.x start screen (burnt copper).
# Made-up titles and the generated thumbnails of ../2026-12-07-copper. Renders 5 phones at 2x.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out
U="file://$PWD/src/index.html"
for p in s1 s2 s3 s4 s5; do
  google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 \
    --window-size=360,800 --virtual-time-budget=2000 --screenshot="out/$p.png" "$U#$p" >/dev/null 2>&1
done
ls out
