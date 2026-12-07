#!/usr/bin/env python3
"""Looks check (mockup-to-phone step 3.1): Encore's measured geometry and colours against the
mockup's numbers (docs/mockup-specs/encore-0.1.0.md). Pass = within 1 px / a small colour
tolerance.
    scripts/measure-looks.py SHOTS_DIR LOG:screen,screen ... > report
Each LOG is the output of an ENCORE_DEMO_STEPS run whose `geom` steps came in the order of the
screens given. Colours are read from SHOTS_DIR/<screen>.png (2x window shots)."""
import os, re, sys
from PIL import Image

# (x, y, w, h); None = not checked. Window coordinates (the mockup's phone y minus its 30 px
# status bar); upright window 360x746, turned full screen 800x360.
UP = {
    "top": (0, 0, 360, 56), "back10": (80, 349, 48, 48), "pause": (144, 337, 72, 72), "fwd10": (232, 349, 48, 48),
    "pill": (12, 678, 336, 52), "time": (26, None, 40, None), "line": (76, None, 120, None),
    "left": (206, None, 44, None), "fs": (306, None, 36, None), "picture": (0, 272, 360, 202),
}
EXPECT = {
    "p2": dict(UP, chip=(None, 624, None, 31)),
    "p4": dict({k: v for k, v in UP.items() if k not in ("back10", "pause", "fwd10")}, bubble=(None, 606, None, None)),
    "p6": dict({k: v for k, v in UP.items() if k not in ("back10", "pause", "fwd10")}, spinner=(148, 341, 64, 64), bufcard=(20, 502, 320, None)),
    "p7": dict(UP, sheet=(0, None, 360, None)),
    "p8": {"sheet": (0, None, 360, None)},
    "p11": {"top": (0, 0, 360, 56), "card": (20, 366, 320, None)},
    "p5": {"back10": (300, 144, 56, 56), "pause": (364, 136, 72, 72), "fwd10": (444, 144, 56, 56),
           "pill": (96, 294, 608, 52), "f_back": (12, 12, 44, 44), "f_exit": (744, 12, 44, 44),
           "f_name": (64, 16, None, None), "picture": (80, 0, 640, 360)},
}
# Colour probes on the 2x shots: (screen, x, y in 1x window coords, expected hex, what)
COLOURS = [
    ("p4", None, None, "#F18E55", "played part of the line (lighter copper)"),
    ("p10", 24, 150, "#C8692E", "Open file button (accent)"),
    ("p7", None, None, "#C8692E", "speed 1x (accent)"),
    ("p2", 305, 52, "#180C06", "top bar (bg at 90 % over black)"),
]
shots = sys.argv[1]
geo = {}
for arg in sys.argv[2:]:
    log, screens = arg.split(":")
    sets, cur = [], None
    for line in open(log, errors="replace"):
        m = re.match(r"geom (\S+) ([-\d.]+) ([-\d.]+) ([-\d.]+) ([-\d.]+)", line)
        if m:
            if cur is None:
                cur = {}
            cur[m.group(1)] = tuple(float(m.group(i)) for i in range(2, 6))
        elif cur is not None and line.startswith("step"):
            sets.append(cur); cur = None
    if cur:
        sets.append(cur)
    for name, s in zip(screens.split(","), sets):
        geo[name] = s
fails = 0; checks = 0
print("| Screen | Piece | Mockup (x, y, w, h) | Encore | Result |\n|---|---|---|---|---|")
for scr, items in EXPECT.items():
    g = geo.get(scr)
    if g is None:
        print(f"| {scr} | (no measurement) | | | MISSING |"); fails += 1; continue
    for piece, exp in items.items():
        got = g.get(piece)
        if got is None:
            print(f"| {scr} | {piece} | {exp} | not shown | FAIL |"); fails += 1; continue
        ok = all(e is None or abs(e - v) <= 1.0 for e, v in zip(exp, got))
        checks += 1; fails += 0 if ok else 1
        fmt = lambda t: ", ".join("-" if v is None else f"{v:g}" for v in t)
        print(f"| {scr} | {piece} | {fmt(exp)} | {fmt(tuple(round(v, 1) for v in got))} | {'pass' if ok else 'FAIL'} |")

def hexrgb(h): return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
def near(a, b, tol=10): return all(abs(x - y) <= tol for x, y in zip(a, b))
print("\n| Screen | Colour | Expected | Found | Result |\n|---|---|---|---|---|")
for scr, x, y, hx, what in COLOURS:
    p = os.path.join(shots, f"{scr}.png")
    if not os.path.exists(p):
        continue
    im = Image.open(p).convert("RGB"); want = hexrgb(hx)
    if x is None:
        # Search the screen for the colour (the line's played part, the selected speed).
        found = any(near(c, want, 6) for _, c in im.getcolors(1 << 20) or [])
        got = hx if found else "not found"; ok = found
    else:
        c = im.getpixel((x * 2, y * 2)); got = "#%02X%02X%02X" % c
        ok = near(c, want, 10) if scr != "p2" else near(c, tuple(round(v * 0.9) for v in want), 4)
    checks += 1; fails += 0 if ok else 1
    print(f"| {scr} | {what} | {hx} | {got} | {'pass' if ok else 'FAIL'} |")
print(f"\n{checks - fails} of {checks} checks pass")
sys.exit(1 if fails else 0)
