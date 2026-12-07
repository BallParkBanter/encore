#!/usr/bin/env python3
"""Encore color options (encore #1, Bo 2026-12-07: its own color, show options first).
Computes every derived color and every contrast number shown on the page from a handful of
accent hexes, so nothing on the sheet is eyeballed. Writes colors.json and one recolored
wallpaper per option (silk-N.png, from the Homefront silk-blur.png luminance).
Usage: python3 colors.py OUT_DIR"""
import json
import math
import os
import sys

from PIL import Image

from oklab import cr, de, lch

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1] if len(sys.argv) > 1 else "."
SILK = os.path.join(HERE, "../../2026-12-06-first-version/src/silk-blur.png")

# Accents the other Nura apps already use (read from each repo's style.css / main.rs, 2026-12-07).
APPS = [
    ("Huddle", "#FF6450", "coral (2nd #D63A78)", "huddle/src/main.rs ACCENT"),
    ("Coda", "#FF6B4A", "coral orange", "coda style.css accent_bg_color"),
    ("Homebase", "#F2B33D", "hearth amber", "homebase accent_css"),
    ("Shoebox", "#F1E2C4", "sand", "shoebox accent_css"),
    ("Waypoint", "#C9EE4F", "signal lime", "waypoint style.css"),
    ("Homefront, Shoptalk today", "#29D694", "green", "homefront.css"),
    ("Family", "#2EC4B6", "teal", "family accent_css"),
    ("Reprise", "#2190A4", "deep teal", "reprise accent_bg_color"),
    ("Backroom", "#4AA8FF", "sky blue", "backroom accent_bg_color"),
    ("Shoptalk, planned", "#1C58D9", "Mattermost blue", "Mattermost Denim theme button"),
    ("Vault", "#C9D4E4", "steel", "vault ACCENT"),
    ("Notebook", "#9B7BFF", "violet", "notebook ACCENT"),
    ("Reel", "#F2588F", "pink to purple #B44BE0", "reel accent_css"),
]
EXTRA = {"Huddle": ["#D63A78"], "Reel": ["#B44BE0"]}

# The options. accent, pressed, text on accent, icon tint (line icons, back arrows, the mint's job).
OPTIONS = [
    dict(n=1, name="Magenta", why="the first guess, kept as the baseline",
         acc="#E546C8", pressed="#C42EA8", on="#1F0619", tint="#F6C4EC", icon=("#F06AD6", "#8E1B79")),
    dict(n=2, name="Marquee gold", why="the bulbs around a cinema sign",
         acc="#FFD23F", pressed="#E8B400", on="#1E1602", tint="#FFE9A8", icon=("#FFE066", "#E0A000")),
    dict(n=3, name="Projector cyan", why="the beam from the back of the room",
         acc="#3DE3FF", pressed="#12BFE0", on="#03181D", tint="#B8F3FF", icon=("#4FE6FF", "#0B7FB0")),
    dict(n=4, name="Neon orchid", why="a neon sign over the box office",
         acc="#F49BFF", pressed="#DD72EE", on="#230A27", tint="#FBD6FF", icon=("#F7AEFF", "#A24BC4")),
    dict(n=5, name="Velvet red", why="the seats and the curtain",
         acc="#F23D57", pressed="#D0243F", on="#1E0207", tint="#FFC2CB", icon=("#F5566C", "#9C1230")),
    dict(n=6, name="Ember orange", why="the glow of the exit signs and the snack bar",
         acc="#FF8A3D", pressed="#E86E1F", on="#1F0C02", tint="#FFD2B3", icon=("#FF9A52", "#B8460C")),
]
PICK = 2


def hex2rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def rgb2hex(c):
    return "#%02X%02X%02X" % tuple(max(0, min(255, round(x))) for x in c)


def mix(a, b, t):
    """a over b with alpha t, in sRGB like the browser composites."""
    A, B = hex2rgb(a), hex2rgb(b)
    return rgb2hex([x * t + y * (1 - t) for x, y in zip(A, B)])


def dark(accent, L, C=0.03):
    """A near-black with a whisper of the accent's hue (the Homefront look does this with green)."""
    _, _, H = lch(accent)
    from oklab_inv import fromlch
    return fromlch(L, C, H)


REF = dict(n=0, name="Homefront green (today)", why="", acc="#29D694", pressed="#1FB87E", on="#06140E",
           tint="#A7F1D5", icon=("#34C77B", "#0B5E3A"))
rows = []
for o in OPTIONS + [REF]:
    a = o["acc"]
    o["bg"] = dark(a, 0.17, 0.025)        # like #06140E
    o["base"] = dark(a, 0.235, 0.032)     # like rgb(14,34,26), sheets and glass
    o["fl"] = dark(a, 0.205, 0.03)        # like rgba(10,26,19), floating controls
    # Floating control pill = fl at 74% over the video. Worst cases: bright white sky, black night.
    pill_white, pill_black = mix(o["fl"], "#FFFFFF", .74), mix(o["fl"], "#000000", .74)
    o["c_text"] = round(cr(o["on"], a), 2)                  # button text on the accent (AA = 4.5)
    o["c_line_bright"] = round(cr(a, pill_white), 2)        # played part of the line, bright video (UI = 3)
    o["c_line_dark"] = round(cr(a, pill_black), 2)
    o["c_line_track"] = round(cr(a, mix("#EDF8F4", pill_white, .40)), 2)  # played vs loaded part
    o["c_sheet"] = round(cr(a, o["base"]), 2)               # accent text (times, checks) on the sheet
    o["c_tint"] = round(cr(o["tint"], o["base"]), 2)
    near = sorted(((de(a, h), n) for n, h, *_ in APPS for h in [h] + EXTRA.get(n, [])))
    seen, nn = set(), []
    for d, n in near:
        if n not in seen:
            seen.add(n); nn.append((n, round(d)))
    o["nearest"] = nn[:2]
    L, C, H = lch(a)
    o["oklch"] = [round(L, 2), round(C, 3), round(H)]
    rows.append(o)

# Recolor the Homefront silk: keep its light and shadow, swap green for the option's hue.
silk = Image.open(SILK).convert("L")
for o in rows[:len(OPTIONS)]:
    lo, hi = hex2rgb(o["bg"]), hex2rgb(o["icon"][1])
    lut = [tuple(round(l + (h - l) * min(1, (v / 255) ** 1.25 * 1.15)) for l, h in zip(lo, hi)) for v in range(256)]
    img = Image.merge("RGB", [silk.point([c[i] for c in lut]) for i in range(3)])
    img.save(os.path.join(OUT, f"silk-{o['n']}.png"))

ref = rows.pop()
json.dump(dict(apps=[dict(name=n, hex=h, word=w, src=s) for n, h, w, s in APPS], options=rows, ref=ref, pick=PICK),
          open(os.path.join(OUT, "colors.json"), "w"), indent=1)
for o in rows + [ref]:
    print(f"{o['n']} {o['name']:17s} {o['acc']} text {o['c_text']:5} line bright {o['c_line_bright']:5} "
          f"dark {o['c_line_dark']:5} vs loaded {o['c_line_track']:4} sheet {o['c_sheet']:5} tint {o['c_tint']:5} near {o['nearest']}")
with open(os.path.join(OUT, "palette.js"), "w") as f:
    f.write("const OPTS = " + json.dumps(rows) + ";\n")
