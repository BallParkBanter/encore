#!/usr/bin/env python3
"""Put the prototype recorder's finger dot (rec.js: 38 px, yellow) on a Nura VM recording, from
the pointer log of scripts/vm-swipe-drive.py, and write a 540x1200 mp4 (the prototype video's size).
    scripts/finger-overlay.py IN.mp4 DRIVE.log OUT.mp4 START_X [ROW_Y]
Sync: the first frame where the swiped row shows red (ROW_Y, phone px) is the moment the drive log
first has the button down and the pointer 9 px left of START_X (where the swipe takes over)."""
import subprocess, sys
import numpy as np
from PIL import Image, ImageDraw

src, logp, out, sx = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
row_y = int(sys.argv[5]) if len(sys.argv) > 5 else 352
OW, OH, K = 540, 1200, 1.5  # output size, phone px -> output px
log = [tuple(map(float, l.split())) for l in open(logp) if l.strip()]
fps_s = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=r_frame_rate",
                        "-of", "csv=p=0", src], capture_output=True, text=True).stdout.strip()
a, b = fps_s.split("/"); fps = float(a) / float(b)
raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-vf", f"scale={OW}:{OH}:flags=lanczos", "-f", "rawvideo",
                      "-pix_fmt", "rgb24", "-"], capture_output=True).stdout
n = len(raw) // (OW * OH * 3)
fr = np.frombuffer(raw[: n * OW * OH * 3], np.uint8).reshape(n, OH, OW, 3)


def red_on_row(f):
    row = f[int(row_y * K), int(12 * K):int(348 * K)].astype(int)
    return int(((row[:, 0] > 150) & (row[:, 1] < 95) & (row[:, 2] < 90)).sum())


v0 = next(i for i in range(n) if red_on_row(fr[i]) > 4) / fps
l0 = next(t for t, x, y, d in log if d and x <= sx - 9)
off = v0 - l0
last_up = max(t for t, x, y, d in log) + off
print(f"sync: video {v0:.3f} s = log {l0:.3f} s")


def pointer(tv):
    tl = tv - off
    best = log[0]
    for e in log:
        if e[0] <= tl:
            best = e
        else:
            break
    return best, tl >= log[0][0]


enc = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{OW}x{OH}", "-r",
                        str(fps), "-i", "-", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-preset", "medium",
                        "-movflags", "+faststart", out], stdin=subprocess.PIPE)
for i in range(n):
    tv = i / fps
    im = Image.fromarray(fr[i]).convert("RGBA")
    (t, x, y, down), started = pointer(tv)
    if started and tv <= last_up + 0.4:
        lay = Image.new("RGBA", im.size, (0, 0, 0, 0))
        d = ImageDraw.Draw(lay)
        r = 9.5 * K * (0.8 if down else 1.0)  # rec.js: 38 px at zoom 2 = 19 phone px across
        cx, cy = x * K, y * K
        d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(255, 214, 102, 153 if down else 89),
                  outline=(255, 214, 102, 230), width=3)
        im = Image.alpha_composite(im, lay)
    enc.stdin.write(im.convert("RGB").tobytes())
enc.stdin.close()
enc.wait()
print(f"wrote {out}: {n} frames, {n / fps:.1f} s")
