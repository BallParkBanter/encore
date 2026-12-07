#!/usr/bin/env python3
"""One picture of all the Encore color options (encore #1) for the Gitea comment.
Usage: python3 sheet.py OUT_PNG ROUND   (needs ../out from ../render.sh)"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUTD = os.path.join(HERE, "../out")
d = json.load(open(os.path.join(HERE, "colors.json")))
RND = int(sys.argv[2]) if len(sys.argv) > 2 else 1
d["options"] = [o for o in d["options"] if o.get("round", 1) == RND]
d["pick"] = d["pick2"] if RND == 2 else d["pick"]
FB = "/home/bobray/projects/nura-design/mockups/auth-looks/img/Figtree-Bold.ttf"
big, mid = ImageFont.truetype(FB, 34), ImageFont.truetype(FB, 22)
PW, PH = 300, 667          # phone at 0.4167 of the 2x render
HW, HH = 300, 333
pad, rowh = 24, 667 + 90
W = pad + 3 * (PW + 16) + HW + 16 + 150 + pad
img = Image.new("RGB", (W, 90 + rowh * len(d["options"])), "#06140E")
dr = ImageDraw.Draw(img)
dr.text((pad, 26), f"Encore colors, round {RND}. Answer with the number.", font=big, fill="#EDF8F4")
y = 90
for o in d["options"]:
    pick = o["n"] == d["pick"]
    dr.rounded_rectangle((pad, y + 6, pad + 40, y + 46), 10, fill=o["acc"])
    t = f'{o["n"]}. {o["name"]}  {o["acc"]}' + (f'  ({o["grad"][0]} to {o["grad"][1]})' if o.get("grad") else "") + ("   MY PICK" if pick else "")
    dr.text((pad + 54, y + 8), t, font=big, fill=o["acc"] if pick else "#EDF8F4")
    dr.text((pad + 54, y + 50), f'closest app colors: {o["nearest"][0][0]} {o["nearest"][0][1]}, {o["nearest"][1][0]} {o["nearest"][1][1]}'
            f'   line over bright video {o["c_line_bright"]}:1 (needs 3)', font=mid, fill="#A7F1D5")
    x, yy = pad, y + 84
    for p in ("p2", "p7", "p10"):
        im = Image.open(os.path.join(OUTD, f'c{o["n"]}-{p}.png')).convert("RGB").resize((PW, PH), Image.LANCZOS)
        img.paste(im, (x, yy)); x += PW + 16
    hm = Image.open(os.path.join(OUTD, f'c{o["n"]}-home.png')).convert("RGB").resize((HW, HH), Image.LANCZOS)
    img.paste(hm, (x, yy)); x += HW + 16
    ic = Image.open(os.path.join(OUTD, f'c{o["n"]}-icon.png')).convert("RGBA").resize((150, 150), Image.LANCZOS)
    img.paste(ic, (x, yy), ic)
    y += rowh
img.save(sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "../color-sheet.png"), optimize=True)
print("sheet", img.size)
