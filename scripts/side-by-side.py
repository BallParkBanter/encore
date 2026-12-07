#!/usr/bin/env python3
"""Side-by-side of the copper mockup (white label) and Encore's own screenshots (green label).
    scripts/side-by-side.py SHOTS_DIR OUT.png [p2 p3 ...]
Mockup phones: mockups/2026-12-07-copper/out/pN.png (720x1600 at 2x, with the 30 px status bar
and 24 px home bar). App shots: ENCORE_DEMO_SHOT_SCALE=2 window shots (720x1492, the app area),
placed under a 60 px (2x) status bar strip. p5 is the turned full screen: the app shot of the
upright 360x800 window is turned back to read like the mockup's 800x360 phone."""
import os, sys
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
MOCK = os.path.join(HERE, "..", "mockups", "2026-12-07-copper", "out")
shots, out = sys.argv[1], sys.argv[2]
names = sys.argv[3:] or ["p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9", "p10", "p11"]
try:
    font = ImageFont.truetype(os.path.join(HERE, "..", "data", "fonts", "Figtree-Bold.ttf"), 34)
except OSError:
    font = ImageFont.load_default()
TITLES = {"p2": "Playing, picked up", "p3": "Controls hidden", "p4": "Scrubbing", "p5": "Turned full screen",
          "p6": "Weak connection", "p7": "The ... menu", "p8": "Subtitles", "p9": "Info", "p10": "Start screen",
          "p11": "Can't play: too heavy"}
pairs = []
for n in names:
    m = Image.open(os.path.join(MOCK, f"{n}.png")).convert("RGB")
    a = Image.open(os.path.join(shots, f"{n}.png")).convert("RGB")
    canvas = Image.new("RGB", m.size, "black")
    if n == "p5":
        canvas.paste(a.rotate(90, expand=True).resize(m.size), (0, 0))
    else:
        canvas.paste(a, (0, 60))
    pairs.append((n, m, canvas))
pad, lab = 24, 70
rows = []
for n, m, a in pairs:
    w, h = m.size
    r = Image.new("RGB", (w * 2 + pad * 3, h + lab + pad), (24, 12, 6))
    d = ImageDraw.Draw(r)
    for i, (img, text, col) in enumerate([(m, f"{n} mockup: {TITLES.get(n, '')}", (255, 255, 255)),
                                          (a, f"{n} Encore 0.1.0", (87, 217, 140))]):
        x = pad + i * (w + pad)
        d.text((x, 16), text, font=font, fill=col)
        r.paste(img, (x, lab))
    rows.append((n, r))
tiles, line = [], []
for n, r in rows:
    if n == "p5":
        if line:
            tiles.append(line); line = []
        tiles.append([r]); continue
    line.append(r)
    if len(line) == 2:
        tiles.append(line); line = []
if line:
    tiles.append(line)
W = max(sum(t.width for t in l) for l in tiles); H = sum(max(t.height for t in l) for l in tiles)
sheet = Image.new("RGB", (W, H), (24, 12, 6)); y = 0
for l in tiles:
    x = 0
    for t in l:
        sheet.paste(t, (x, y)); x += t.width
    y += max(t.height for t in l)
scale = float(os.environ.get("SCALE", "0.5"))
sheet.resize((int(W * scale), int(H * scale)), Image.LANCZOS).save(out)
print(out, sheet.size)
