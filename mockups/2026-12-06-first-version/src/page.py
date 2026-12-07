#!/usr/bin/env python3
"""Build the phone review page for encore #1 (first version mockup).
Usage: python3 page.py OUT_DIR   (writes OUT_DIR/index.html; copy ../out/*.png and ../mockup.png to OUT_DIR/img)"""
import html
import json
import os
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

# ---- Pick a color (2026-12-07): numbers come from ../../2026-12-07-colors/src/colors.json (colors.py) ----
CJ = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../2026-12-07-colors/src/colors.json")))
e = html.escape


def sw(hexv, label):
    return f'<span class="sw"><i style="background:{hexv}"></i>{e(label)} <code>{hexv}</code></span>'


def ok(v, need):
    return f'<b class="{"ok" if v >= need else "low"}">{v:.1f}</b>' + ("" if v >= need else " too low")


app_rows = "".join(f'<tr><td><i class="dot2" style="background:{a["hex"]}"></i>{e(a["name"])}</td><td><code>{a["hex"]}</code></td><td>{e(a["word"])}</td></tr>'
                   for a in CJ["apps"])
def color_row(o, pick_n):
    n, pick = o["n"], o["n"] == pick_n
    near = ", ".join(f"{a} ({d})" for a, d in o["nearest"])
    figs = "".join(f'<figure><a href="img/colors/c{n}-{p}.png"><img src="img/colors/c{n}-{p}.png" loading="lazy"></a><figcaption>{t}</figcaption></figure>'
                   for p, t in (("p2", "Playing, over a bright sky"), ("p10", "Start screen"), ("p7", "The ... menu, over a dark video")))
    figs += (f'<figure class="hm"><a href="img/colors/c{n}-home.png"><img src="img/colors/c{n}-home.png" loading="lazy"></a>'
             f'<figcaption>The icon on the home screen, next to Reel</figcaption></figure>')
    g = o.get("grad")
    sws = (f'<span class="sw"><i style="background:linear-gradient(90deg,{g[0]},{g[1]});width:34px"></i>Two-tone <code>{g[0]} to {g[1]}</code></span>' if g else "")
    sws += sw(o["acc"], "Small things" if g else "Color") + sw(o["pressed"], "Pressed") + sw(o["on"], "Text on it") + sw(o["tint"], "Icon tint")
    return f'''<div class="opt{" pick" if pick else ""}" id="color{n}" style="--a:{o["acc"]}">
<div class="oh"><img class="ico" src="img/colors/c{n}-icon.png"><div><div class="on"><span class="num">{n}</span>{e(o["name"])}{' <span class="mp">My pick</span>' if pick else ""}</div>
<div class="why">{e(o["why"][0].upper() + o["why"][1:])}.</div></div></div>
<div class="sws">{sws}</div>
<p class="nums">Text on the buttons {ok(o["c_text"], 4.5)} (needs 4.5) · the line when it sits on a bright video in full screen {ok(o["c_line_bright"], 3)}, on a dark one {ok(o["c_line_dark"], 3)} (needs 3) · closest colors: {e(near)}</p>
<div class="row">{figs}</div></div>'''


R1 = [o for o in CJ["options"] if o.get("round", 1) == 1]
R2 = [o for o in CJ["options"] if o.get("round") == 2]
ref = CJ["ref"]
P1 = next(o for o in R1 if o["n"] == CJ["pick"])
P2 = next(o for o in R2 if o["n"] == CJ["pick2"])
COLORS = f'''<h1>Encore: pick a color, round 2</h1>
<div class="ctx">
<p><b>What this is:</b> six new colors for Encore, numbered 7 to 12 so they can't be mixed up with round 1. You passed on round 1 and said "try more like 6" (Ember orange), so 7, 8 and 9 lean that way but stay clear of #6, Coda and Homebase, and 10, 11 and 12 try new directions, including two-tones like Reel's.</p>
<p>Already decided (<a href="{GITEA}/1">encore #1</a>): it picks up where you stopped with a Start over chip, and the homefront convo makes Encore the video app at install, with a setting to switch (<a href="{GITEA}/14">#14</a>).</p>
<p><b>Answer with the number</b> (for example "12"), or "none, try more like 9".</p>
</div>
<p class="small">The two-tone ones use their two colors on the big things (the icon, Open file, the speed button, the resume bars) and one solid color on the small things (the line, Start over, times). Every number is worked out, not judged by eye: text needs 4.5 to pass, the line needs 3, and "closest colors" is color distance to the other apps and to round 1 (under 10 is easy to mix up, 15 and up is clearly different). Homefront green today scores {ref["c_line_bright"]:.1f} for the line over a bright video.</p>
{"".join(color_row(o, CJ["pick2"]) for o in R2)}
<div class="ctx"><p><b>My pick: {P2["n"]}, {e(P2["name"])}.</b> It keeps #6's warm orange but turns it into a two-tone that ends in indigo, and nothing else on the home screen looks like that (Reel is pink to purple, Shoebox orange to pink, Notebook a flat blue). Text and the line read well over bright and dark video. The small things use a soft rose ({P2["acc"]}) that sits between the two ends.</p></div>
<p class="small"><a href="img/colors/color-sheet-round2.png">All six of round 2 on one sheet</a></p>
<details class="r1"><summary>Round 1, Bo passed (colors 1 to 6)</summary>
<h2>Colors the other apps already use</h2>
<table class="apps">{app_rows}</table>
<p class="small">Ruled out before drawing: teal (Family, Reprise), violet (Notebook), blue (Backroom, and Shoptalk's coming Mattermost blue), lime (Waypoint), amber (Homebase).</p>
{"".join(color_row(o, CJ["pick"]) for o in R1)}
<p class="small">My round 1 pick was {P1["n"]}, {e(P1["name"])}. <a href="img/colors/color-sheet.png">Round 1 on one sheet</a></p>
</details>
<hr class="cut">
'''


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
table.apps{{border-collapse:collapse;font-size:14px;width:100%;max-width:520px}}table.apps td{{padding:4px 6px;border-bottom:1px solid rgba(167,241,213,.12)}}
.dot2{{display:inline-block;width:14px;height:14px;border-radius:4px;margin-right:8px;vertical-align:-2px}}code{{font-size:13px;color:#C9E9DC}}
.opt{{background:#0b2018;border-radius:18px;padding:12px 12px 4px;margin:14px 0;border-left:6px solid var(--a)}}details .opt{{background:#0f2a1f}}.opt.pick{{box-shadow:0 0 0 2px var(--a)}}
.oh{{display:flex;gap:12px;align-items:center}}.ico{{width:60px;height:60px}}.on{{font-size:21px;font-weight:700}}.num{{display:inline-grid;place-items:center;width:30px;height:30px;border-radius:50%;background:var(--a);color:#111;margin-right:8px;font-size:17px}}
.mp{{background:var(--a);color:#111;font-size:12px;padding:3px 9px;border-radius:10px;vertical-align:3px;margin-left:6px}}.why{{font-size:14px;color:#C9E9DC}}
.sws{{display:flex;flex-wrap:wrap;gap:6px 12px;margin:10px 0 4px;font-size:13px}}.sw i{{display:inline-block;width:14px;height:14px;border-radius:4px;margin-right:5px;vertical-align:-2px;box-shadow:0 0 0 1px rgba(255,255,255,.25)}}
.nums{{font-size:13.5px;color:#C9E9DC;margin:6px 0}}.ok{{color:#A7F1D5}}.low{{color:#FFB340}}
.opt figure{{flex-basis:min(62vw,250px)}}.opt figure.hm{{flex-basis:min(70vw,300px)}}details.r1{{background:#0b2018;border-radius:14px;padding:10px 12px;margin:20px 0}}details.r1 summary{{font-size:17px;font-weight:700;color:#C9E9DC;cursor:pointer}}hr.cut{{border:0;border-top:2px solid rgba(167,241,213,.25);margin:36px 0 20px}}
.notes{{font-size:14.5px;color:#C9E9DC;padding-left:18px}}.notes li{{margin:6px 0}}
</style></head><body>
{COLORS}<h1>Encore: your own video player, first version</h1>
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
