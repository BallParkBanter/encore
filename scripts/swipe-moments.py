#!/usr/bin/env python3
"""Find the same moments of the encore #16 swipe in two videos (the prototype and the app) and
make a labeled side-by-side (prototype = white label, app = green label).
    scripts/swipe-moments.py PROTO.mp4 APP.mp4 OUT.png [ROW_Y]
Both videos are read at phone size 360x800 (the prototype's 540x1200 and the VM's 450x1000 are
scaled). Per frame: width of the red Remove area on the swiped row (ROW_Y, phone px, default 352,
the row's top part), bright or dark red, and whether the Undo bar is up (its copper Undo button).
Moments: unarmed drag held, armed, sliding off, gap closing, bar up, row coming back after Undo."""
import subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

W, H = 360, 800
ROW_Y = int(sys.argv[4]) if len(sys.argv) > 4 else 352


def frames(path):
    fps = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=r_frame_rate",
                          "-of", "csv=p=0", path], capture_output=True, text=True).stdout.strip()
    a, b = fps.split("/"); fps = float(a) / float(b)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-vf", f"scale={W}:{H}:flags=area", "-f", "rawvideo",
                          "-pix_fmt", "rgb24", "-"], capture_output=True).stdout
    n = len(raw) // (W * H * 3)
    return fps, np.frombuffer(raw[: n * W * H * 3], np.uint8).reshape(n, H, W, 3)


def metrics(f):
    row = f[ROW_Y, 12:348].astype(int)
    r, g, b = row[:, 0], row[:, 1], row[:, 2]
    red = (r > 150) & (g < 95) & (b < 90) & (r - g > 90)
    bright = int(np.median(r[red])) > 225 if red.sum() > 5 else False
    # the Undo button's top part (y 711 on the phone; 8 px lower in the VM, whose window is
    # 753 px tall instead of the phone's 746)
    u = np.concatenate([f[711:715, 250:330], f[719:723, 250:330]]).reshape(-1, 3).astype(int)
    bar = int(((u[:, 0] > 170) & (u[:, 1] > 80) & (u[:, 1] < 130) & (u[:, 2] < 80)).sum()) > 60
    return int(red.sum()), bright, bar


def moments(path):
    fps, fr = frames(path)
    m = [metrics(f) for f in fr]
    out = {}
    # 1 unarmed drag, held: the widest dark red before anything turned bright
    first_bright = next(i for i, x in enumerate(m) if x[1] and x[0] > 150)
    start = next(i for i, x in enumerate(m) if x[0] > 3)
    back = next(i for i in range(start, len(m)) if m[i][0] == 0)  # the first drag sprang back
    top = max(m[i][0] for i in range(start, back))
    held = next(i for i in range(start, back) if m[i][0] >= top - 3)
    out["1 drag, not armed"] = held + int(0.15 * fps)
    # 2 armed: 0.15 s after it turned bright (the pop and the ring)
    out["2 past 60 %: armed"] = first_bright + int(0.15 * fps)
    # release: the red starts growing past the held armed width
    armed_w = m[first_bright + int(0.3 * fps)][0]
    rel = next(i for i in range(first_bright, len(m)) if m[i][0] > max(armed_w, 250) + 12)
    out["3 let go: slides off"] = rel + int(0.10 * fps)
    out["4 gap closing"] = rel + int(0.42 * fps)
    up = next(i for i in range(rel, len(m)) if m[i][2])
    out["5 Undo bar"] = up + int(0.6 * fps)
    gone = next(i for i in range(up, len(m)) if not m[i][2])  # Undo tapped: the bar leaves
    out["6 Undo: row comes back"] = gone + int(0.45 * fps)
    return fps, fr, out


def label(im, text, color):
    d = ImageDraw.Draw(im)
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 15)
    except OSError:
        font = ImageFont.load_default()
    d.rectangle((0, 0, W, 24), fill=color)
    d.text((8, 4), text, fill="black", font=font)


pf, pfr, pm = moments(sys.argv[1])
af, afr, am = moments(sys.argv[2])
keys = list(pm)
crop = (0, 230, W, 800)  # the list and the bar
cw, ch = crop[2] - crop[0], crop[3] - crop[1]
cols = 3
rows = (len(keys) + cols - 1) // cols
sheet = Image.new("RGB", (cols * (cw * 2 + 14) + 10, rows * (ch + 44) + 10), (24, 24, 24))
d = ImageDraw.Draw(sheet)
for k, key in enumerate(keys):
    x = 10 + (k % cols) * (cw * 2 + 14)
    y0 = (k // cols) * (ch + 44)
    for j, (fr, idx, name, col) in enumerate([(pfr, pm[key], "Prototype", "white"), (afr, am[key], "Encore 0.1.3 (VM)", (80, 220, 120))]):
        im = Image.fromarray(fr[min(idx, len(fr) - 1)]).crop(crop)
        label(im, name, col)
        sheet.paste(im, (x + j * (cw + 4), y0 + 30))
    try:
        hf = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 16)
    except OSError:
        hf = None
    d.text((x, y0 + 7), key, fill="white", font=hf)
    print(f"{key}: prototype {pm[key] / pf:.2f} s, app {am[key] / af:.2f} s")
sheet.save(sys.argv[3])
