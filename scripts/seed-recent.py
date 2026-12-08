#!/usr/bin/env python3
"""Made-up Recent list for the swipe checks (encore #16): the prototype's four titles and drawn
thumbnails (mockups/2026-12-08-swipe-remove/src/*.jpg), never Bo's videos.
    scripts/seed-recent.py DATA_HOME CACHE_HOME [COUNT] [MEDIA_DIR] [CLIP]
Writes DATA_HOME/encore/positions.json and copies the pictures into CACHE_HOME/encore/thumbs
(Encore's own picture cache, so a final removal deletes its copy, as in the app). COUNT > 4 adds
"Test clip N" rows for the scrolling check. Paths point at MEDIA_DIR (made-up test clips)."""
import json, os, shutil, sys, time

data, cache = sys.argv[1], sys.argv[2]
count = int(sys.argv[3]) if len(sys.argv) > 3 else 4
media = sys.argv[4] if len(sys.argv) > 4 else os.path.expanduser("~/build/encore-media")
clip = sys.argv[5] if len(sys.argv) > 5 else "Lake test 1080p H264.mp4"
src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "mockups", "2026-12-08-swipe-remove", "src")
thumbs = os.path.join(cache, "encore", "thumbs")
os.makedirs(thumbs, exist_ok=True)
os.makedirs(os.path.join(data, "encore"), exist_ok=True)
now = int(time.time())
dec = lambda d: int(time.mktime((2026, 12, d, 12, 0, 0, 0, 0, -1)))
rows = [
    ("lake", "Lake at dusk.mp4", "Videos", 754, 1456, now - 3600),
    ("coast", "Coast walk.mov", "Nextcloud", 1880, 3489, now - 86400),
    ("aurora", "Aurora.webm", "Videos", 13, 72, dec(1)),
    ("dunes", "Dunes.mkv", "Downloads", 222, 222, dec(3)),
]
pics = ["lake", "coast", "aurora", "dunes", "bars"]
for i in range(4, count):
    rows.append((pics[i % 5], f"Test clip {i + 1}.mp4", "Videos", 30 + i * 7, 600, dec(1) - i * 86400))
entries = []
for i, (pic, name, place, pos, dur, played) in enumerate(rows[:count]):
    key = f"{i:02d}" + "seed" * 15
    t = os.path.join(thumbs, f"{key}.jpg")
    shutil.copy(os.path.join(src, f"{pic}.jpg"), t)
    entries.append(dict(key=key, path=os.path.join(media, clip), open_path=None, name=name,
                        place=place, size=1000 + i, mtime=1, pos=float(pos), dur=float(dur), played=played, thumb=t))
json.dump({"version": 1, "entries": entries}, open(os.path.join(data, "encore", "positions.json"), "w"), indent=1)
print(f"seeded {len(entries)} rows")
