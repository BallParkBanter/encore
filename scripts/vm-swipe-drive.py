#!/usr/bin/env python3
"""Drive the Nura VM copy's pointer like a finger for the encore #16 checks (QMP absolute pointer,
screen 450x1000 = phone 360x800 at scale 1.25). Moves are eased and paced like the motion
prototype's recorder (mockups/2026-12-08-swipe-remove/motion/rec.js). Coordinates are PHONE px.
Every position is logged as `t x y down` (t = seconds since start) to LOG for a finger overlay.
    scripts/vm-swipe-drive.py LOG SCRIPT
SCRIPT: ';'-separated steps: `move x y ms`, `down`, `up`, `wait ms`, `tap x y`."""
import json, socket, sys, time

SW, SH, K = 450, 1000, 1.25
s = socket.socket(socket.AF_UNIX); s.connect("/tmp/nvm-qmp.sock"); f = s.makefile("rw"); f.readline()


def cmd(c):
    f.write(json.dumps(c) + "\n"); f.flush(); return f.readline()


cmd({"execute": "qmp_capabilities"})
log = open(sys.argv[1], "w")
t0 = time.monotonic()
st = {"x": 300.0, "y": 700.0, "down": False}


def ev(events):
    cmd({"execute": "input-send-event", "arguments": {"events": events}})


def pos(x, y):
    st["x"], st["y"] = x, y
    ev([{"type": "abs", "data": {"axis": "x", "value": int(x * K * 32767 / SW)}},
        {"type": "abs", "data": {"axis": "y", "value": int(y * K * 32767 / SH)}}])
    log.write(f"{time.monotonic() - t0:.4f} {x:.1f} {y:.1f} {int(st['down'])}\n")


def btn(down):
    st["down"] = down
    ev([{"type": "btn", "data": {"down": down, "button": "left"}}])
    log.write(f"{time.monotonic() - t0:.4f} {st['x']:.1f} {st['y']:.1f} {int(down)}\n")


def ease(t):
    return 2 * t * t if t < .5 else 1 - (-2 * t + 2) ** 2 / 2


def move(x1, y1, ms):
    x0, y0, a = st["x"], st["y"], time.monotonic()
    while True:
        k = min(1.0, (time.monotonic() - a) * 1000 / max(ms, 1))
        e = ease(k)
        pos(x0 + (x1 - x0) * e, y0 + (y1 - y0) * e)
        if k >= 1:
            break
        time.sleep(0.008)


pos(st["x"], st["y"])
for step in sys.argv[2].split(";"):
    p = step.split()
    if not p:
        continue
    if p[0] == "move":
        move(float(p[1]), float(p[2]), float(p[3]))
    elif p[0] == "down":
        btn(True)
    elif p[0] == "up":
        btn(False)
    elif p[0] == "wait":
        time.sleep(float(p[1]) / 1000)
    elif p[0] == "tap":
        move(float(p[1]), float(p[2]), 300); time.sleep(.15); btn(True); time.sleep(.1); btn(False)
log.close()
