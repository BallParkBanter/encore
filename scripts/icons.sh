#!/usr/bin/env bash
# App icon: every size comes from ONE file, data/icons/io.github.ballparkbanter.Encore.svg.
# 0.1.0 ships a temporary icon (encore #15 is choosing the real one): to drop in the picked
# icon, replace that SVG and run this script; it rewrites data/icons/hicolor/*/apps/*.png.
set -euo pipefail
cd "$(dirname "$0")/.."
APP=io.github.ballparkbanter.Encore
SVG=data/icons/$APP.svg
for s in 16 24 32 48 64 128 256 512; do
  d=data/icons/hicolor/${s}x${s}/apps; mkdir -p "$d"
  rsvg-convert -w $s -h $s "$SVG" -o "$d/$APP.png"
done
ls data/icons/hicolor
