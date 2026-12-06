#!/usr/bin/env python3
"""Build the phone review page for encore #1 (first version mockup).
Usage: python3 page.py OUT_DIR   (writes OUT_DIR/index.html; copy ../out/*.png and ../mockup.png to OUT_DIR/img)"""
import html
import sys

out = sys.argv[1] if len(sys.argv) > 1 else "."
GITEA = "https://gitea.apps.bray.house/bobray/encore/issues"

PHONES = [
    ("p1", "OPEN FROM FILES", "Encore is the video app",
     "Long-press a video in Files: Open With Encore is first. A plain tap plays it in Encore too, once you pick Encore as the video app in Settings, Default Apps (#6). Downloads and attachments work the same way."),
    ("p2", "PLAYING", "Picks up where you stopped",
     "Backroom's player: pause in the middle, back and ahead 10 seconds, the line with time, sound and full screen. It opens right where you stopped; the chip says so for 6 seconds, and Start over jumps to the beginning."),
    ("p3", "CONTROLS HIDDEN", "Just the video",
     "Everything hides 3 seconds after it starts playing. One tap brings it all back."),
    ("p4", "SCRUBBING", "Drag the line",
     "The line gets thicker under your finger and a bubble shows where you are. The picture follows as you drag. Let go and it plays from there."),
    ("p5", "FULL SCREEN", "Turn the phone, or tap full screen",
     "The video fills the screen, also when the rotation lock is on (the same fix as backroom #9). Back, the name and exit full screen float at the top; the line at the bottom."),
    ("p6", "WEAK CONNECTION", "Waiting, and it says why",
     "When the connection is slower than the video, Encore stops, loads ahead and says so: how much is loaded, and the connection speed against what the video needs. Then it plays smoothly again instead of stuttering. The light part of the line is what is already loaded."),
    ("p7", "... MENU", "Speed, audio, subtitles, info",
     "A sheet from the bottom, in the Homefront look like the Files menus. Speed from 0.5x to 2x in one tap (#7). Audio track (#9) and Subtitles (#8) open their own pages. The video keeps playing behind it, so you hear the new speed at once."),
    ("p8", "SUBTITLES", "Pick one, load one, fix the timing",
     "Subtitles in the file and a matching .srt next to it show up by themselves. Load a subtitle file for anything else. Size, and timing in half-second steps when they run early or late. Audio track is the same kind of list."),
    ("p9", "INFO", "Is the video chip used?",
     "Answers #5. Today it is not: the phone has no working video chip driver yet (homefront #104), so the processor decodes and the graphics chip converts colors and draws. Also dropped frames, how much is loaded, connection speed."),
    ("p10", "START SCREEN", "Opened without a file",
     "Open file, Open address (#12), and the videos you played with a bar showing how far you got. Tap one to carry on. Long-press removes it from the list. Only videos on this phone; nothing is sent anywhere."),
    ("p11", "CAN'T PLAY", "The card",
     "Says why in plain words and what to do. Shown here: 4K HDR, too heavy for this phone. Other reasons use the same card: no decoder for this format, a broken file, or the connection lost for 20 seconds (then the button is Try again, and you keep your place)."),
]

rows = []
for pid, tag, title, cap in PHONES:
    rows.append(
        f'<figure class="{"wide" if pid == "p5" else ""}"><span class="tag">{html.escape(tag)}</span>'
        f'<a href="img/{pid}.png"><img src="img/{pid}.png" loading="lazy"></a>'
        f"<figcaption><b>{html.escape(title)}</b><br>{html.escape(cap)}</figcaption></figure>"
    )

page = f"""<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Encore: first version (mockup)</title><style>
body{{background:#06140E;color:#EDF8F4;font:16px/1.45 system-ui,sans-serif;margin:0;padding:16px 14px 60px}}
h1{{font-size:24px;margin:4px 0 8px}}h2{{font-size:20px;margin:30px 0 6px;color:#29D694}}
.ctx{{background:#0f2a1f;border-radius:14px;padding:12px 14px;margin:10px 0;box-shadow:inset 0 1px 0 rgba(167,241,213,.2)}}.ctx p{{margin:6px 0}}
.small{{font-size:14px}}a{{color:#A7F1D5}}
.row{{display:flex;gap:14px;overflow-x:auto;scroll-snap-type:x mandatory;padding:6px 0 10px}}
figure{{margin:0;flex:0 0 min(82vw,380px);scroll-snap-align:start}}figure.wide{{flex-basis:min(92vw,620px)}}figure img{{width:100%;border-radius:18px;display:block}}
.tag{{display:inline-block;background:#29D694;color:#06140E;font-size:12px;font-weight:700;padding:3px 10px;border-radius:12px;margin-bottom:6px}}
figcaption{{font-size:14px;color:#C9E9DC;margin-top:6px}}figcaption b{{color:#fff}}
.notes{{font-size:14.5px;color:#C9E9DC;padding-left:18px}}.notes li{{margin:6px 0}}
</style></head><body>
<h1>Encore: your own video player, first version</h1>
<div class="ctx">
<p><b>What this is:</b> mockups (drawings, not the app yet) of Encore, the phone video player you decided on today (<a href="{GITEA}/1">encore #1</a>). It is Backroom's video player screen as its own app, in the Homefront look.</p>
<p><b>Why:</b> no player on Flathub plays your iPhone videos smoothly on the phone except the mpv engine (homefront #113), and none of the mpv ones is made for a phone. Encore uses the same engine as Backroom, so both apps share one player and a fix in one is a fix in both.</p>
<p><b>How to read it:</b> swipe sideways through the phones; tap one to see it full size. A dashed amber outline marks what is new compared with Backroom's player. Every picture is made up (drawn scenery and a test pattern), not your videos.</p>
<p><b>What I need from you:</b> yes to the screens, or what to change. Three small choices are at the bottom. Nothing is built until you say so.</p>
</div>
<div class="row">{''.join(rows)}</div>
<p class="small"><a href="img/mockup.png">All eleven phones on one sheet</a></p>

<h2>Battery first</h2>
<ul class="notes">
<li>Another app in front: the picture stops being drawn and decoded, the sound keeps going (<a href="{GITEA}/2">#2</a>).</li>
<li>Screen off or power button: it pauses (<a href="{GITEA}/3">#3</a>).</li>
<li>The phone stays awake only while a video plays; paused, it dims and sleeps as normal (<a href="{GITEA}/4">#4</a>).</li>
<li>These are measured on the phone from the battery itself (5 minutes each: playing, playing hidden, paused, screen off) before it counts as done.</li>
</ul>

<h2>Three choices for you</h2>
<ul class="notes">
<li><b>Picks up where you stopped, without asking</b> (phone 2), or a "Resume from 12:34?" question each time? I picked no question: it saves a tap every time, and Start over is right there for the rare time you want the beginning.</li>
<li><b>Color:</b> the mockup uses the Homefront green. Every other Nura app has its own color (Backroom blue, Reel pink). Keep green, or give Encore its own?</li>
<li><b>Making it the video app:</b> you pick Encore once in Settings, Default Apps, Video, or the homefront convo sets it when it installs Encore. Which do you prefer?</li>
</ul>

<h2>Later, already filed</h2>
<p class="small">Chapters (#10), play a whole folder (#11), open a web or stream address (#12, the button is on the start screen), video sites through yt-dlp (#13). The architecture note (how Backroom and Encore share the player, how streaming and resume work) is in the repo: docs/architecture.md.</p>
<p class="small" style="margin-top:40px">Made Dec 6, 2026 · source: ~/projects/encore, branch mockups/first-version</p>
</body></html>"""

with open(f"{out}/index.html", "w") as f:
    f.write(page)
print("wrote", f"{out}/index.html")
