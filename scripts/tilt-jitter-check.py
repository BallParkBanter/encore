#!/usr/bin/env python3
"""tilt-jitter-check.py: the calm-turning check (encore #17) with a fake accelerometer.

Runs Backroom's fake-sensor.py on a private D-Bus, starts Encore (scripts/dev.sh run) on a
made-up clip, then "turns the phone" on a schedule: brief flips of 100 to 400 ms, fast
jitter, held turns, and a held turn under a finger. Reads Encore's log and prints, for every
schedule item, whether the picture turned and how long after the phone did.

  scripts/tilt-jitter-check.py [clip]     (default ~/build/encore-media/Dunes test subtitles.mkv)

Made-up clips only. Never run against the phone.
"""
import os, re, subprocess, sys, time
from datetime import datetime

W = "/tmp/e17"
os.makedirs(W, exist_ok=True)
for f in ("ctl", "sensor.log", "encore.log", "bus"):
    try:
        os.remove(os.path.join(W, f))
    except FileNotFoundError:
        pass
clip = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/build/encore-media/Dunes test subtitles.mkv")
repo = os.environ.get("ENCORE_REPO") or os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STEP_FINGER = os.environ.get("STEP_FINGER", "finger")  # "poke" for a build without the finger step
open(f"{W}/ctl", "w").write("normal\n")

bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address", f"--address=unix:path={W}/bus"],
                       stdout=subprocess.PIPE, text=True)
addr = bus.stdout.readline().strip()
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=addr)
sensor = subprocess.Popen(["/usr/bin/python3", "-I", os.path.expanduser("~/projects/backroom/scripts/fake-sensor.py"),
                           "--session", "--ctl", f"{W}/ctl", "--log", f"{W}/sensor.log"], env=env)
time.sleep(0.5)

# (seconds after start, what) ; finger steps go to Encore's own demo steps.
T0_OPEN = 1.0
plan = []  # (t, orient, label)
def flip(t, o, ms, label):
    plan.append((t, o, label)); plan.append((t + ms / 1000, "normal", label + " back"))
flip(6.0, "right-up", 100, "flip 100 ms")
flip(7.5, "left-up", 200, "flip 200 ms")
flip(9.0, "right-up", 300, "flip 300 ms")
flip(10.5, "left-up", 400, "flip 400 ms")
for i, o in enumerate(["right-up", "normal", "left-up", "normal", "right-up", "normal"]):
    plan.append((12.0 + i * 0.15, o, "jitter 150 ms x6"))
plan.append((14.5, "right-up", "held right-up"))
plan.append((17.5, "normal", "held normal"))
plan.append((20.9, "left-up", "held left-up while a finger is down (finger 20.0 to 21.0 on Encore's clock)"))
plan.append((23.5, "normal", "held normal 2"))
steps = (f"{int(T0_OPEN*1000)} open {clip}; 19000 {STEP_FINGER} down; 1000 {STEP_FINGER} up; 4000 quit")

log = open(f"{W}/encore.log", "w")
try:
  encore = subprocess.Popen([f"{repo}/scripts/dev.sh", "run", f"ENCORE_DEMO_SENSOR_BUS={addr}",
                           "ENCORE_LOG=warn,encore=debug,nura_player=debug", f"ENCORE_DEMO_STEPS={steps}", "--"],
                          stdout=log, stderr=subprocess.STDOUT)
  start = time.time()
  marks = []
  for t, o, label in sorted(plan):
    d = start + t - time.time()
    if d > 0:
        time.sleep(d)
    with open(f"{W}/ctl", "w") as f:
        f.write(o + "\n")
    marks.append((time.time(), o, label))
  encore.wait(timeout=60)
finally:
  sensor.terminate(); bus.terminate()

# Encore's log: "<iso time> DEBUG nura_player::tilt: tilt: RightUp" (acted on) lines.
acts = []
for line in open(f"{W}/encore.log"):
    line = re.sub(r"\x1b\[[0-9;]*m", "", line)
    m = re.match(r"(\S+)\s+DEBUG\s+nura_player::tilt: tilt: (\w+|finger \w+)$", line.strip())
    if m:
        ts = datetime.fromisoformat(m.group(1).replace("Z", "+00:00")).timestamp()
        acts.append((ts, m.group(2)))
fulls = [l.split("-> ")[1].strip() for l in open(f"{W}/encore.log") if "video: tilt" in l]
print(f"acted on {len(acts)} orientations (first is the claim):")
for ts, o in acts:
    near = max((m for m in marks if m[0] <= ts), key=lambda m: m[0], default=None)
    lbl = f"{near[2]} ({near[1]} written {ts - near[0]:.2f} s before)" if near else "?"
    if o.startswith("finger"):
        lbl = "the window saw a finger"
    print(f"  t={ts - start:6.2f}s {o:8s} <- {lbl}")
print("player changes:", "; ".join(fulls))
