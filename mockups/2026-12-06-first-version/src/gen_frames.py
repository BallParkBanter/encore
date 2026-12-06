#!/usr/bin/env python3
"""Made-up video frames for the Encore mockup (encore #1). No real photos or videos are used:
every picture here is drawn from numbers (gradients, noise ridges, sine dunes, color bars).
Usage: python3 gen_frames.py OUT_DIR   -> lake.jpg dunes.jpg coast.jpg aurora.jpg bars.jpg (1280x720)"""
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

W, H = 1280, 720
OUT = sys.argv[1] if len(sys.argv) > 1 else "."
rng = np.random.default_rng(7)


def grad(top, bottom, h=H, w=W, curve=1.0):
    t = np.linspace(0, 1, h)[:, None, None] ** curve
    return np.broadcast_to(np.array(top) * (1 - t) + np.array(bottom) * t, (h, w, 3)).copy()


def ridge(base, rough, seed, n=W):
    """1-D ridge line by summed sines plus smoothed noise (midpoint-displacement look)."""
    r = np.random.default_rng(seed)
    x = np.arange(n)
    y = np.full(n, float(base))
    for k in range(1, 7):
        y += rough / k * np.sin(x / n * np.pi * (k * 1.7 + r.random()) + r.random() * 6)
    noise = np.convolve(r.normal(0, rough / 6, n), np.ones(9) / 9, mode="same")
    return y + noise


def fill_below(img, line, color, shade=0.0):
    ys = np.arange(img.shape[0])[:, None]
    mask = ys >= line[None, :]
    depth = np.clip((ys - line[None, :]) / 300.0, 0, 1)
    col = np.array(color)[None, None, :] * (1 - shade * depth[:, :, None])
    img[mask] = col[mask]


def save(arr, name, blur=0.6):
    im = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8))
    if blur:
        im = im.filter(ImageFilter.GaussianBlur(blur))
    im.save(f"{OUT}/{name}", quality=90)


def lake():
    img = grad((38, 32, 92), (250, 150, 90), curve=0.9)
    yy, xx = np.mgrid[0:H, 0:W]
    sun = np.exp(-(((xx - 820) ** 2 + (yy - 300) ** 2) / (2 * 38.0**2)))
    glow = np.exp(-(((xx - 820) ** 2 + (yy - 300) ** 2) / (2 * 220.0**2)))
    img += sun[..., None] * np.array([255, 230, 180]) * 0.9 + glow[..., None] * np.array([90, 50, 20])
    fill_below(img, ridge(250, 70, 1), (92, 74, 120), 0.3)
    fill_below(img, ridge(320, 50, 2), (60, 48, 88), 0.3)
    fill_below(img, ridge(380, 30, 3), (34, 30, 58), 0.2)
    water = 430
    rows = np.clip(water - 1 - np.arange(H - water), 0, water - 1)
    shift = (np.sin(np.arange(H - water)[:, None] / 3.0 + np.arange(W)[None, :] / 40.0) * 4).astype(int)
    cols = (np.arange(W)[None, :] + shift) % W
    refl = img[rows[:, None], cols]
    img[water:] = refl * 0.62 + np.array([20, 24, 50]) * 0.38
    return img


def dunes():
    img = grad((120, 170, 220), (250, 215, 170), curve=1.3)
    for i, (base, amp, col) in enumerate([(360, 40, (226, 160, 100)), (430, 55, (205, 132, 78)),
                                          (520, 60, (178, 104, 60)), (620, 40, (140, 76, 44))]):
        x = np.arange(W)
        line = base + amp * np.sin(x / (230 + 40 * i) + i * 1.3) + amp * 0.4 * np.sin(x / 71 + i)
        fill_below(img, line, col, 0.35)
    return img


def coast():
    img = grad((120, 180, 228), (214, 234, 246), curve=1.0)
    x = np.arange(W, dtype=float)
    island = np.where((x > 760) & (x < 1180), 331 - 46 * np.sin(np.clip((x - 760) / 420, 0, 1) * np.pi) ** 0.7 + ridge(0, 4, 9), H + 10)
    fill_below(img, island, (84, 112, 104), 0.0)
    fill_below(img, np.full(W, 330.0), (36, 104, 148), 0.3)
    yy, xx = np.mgrid[0:H, 0:W]
    waves = (np.sin(yy * 0.55 + np.sin(xx / 47.0) * 2.5) > 0.93) & (yy > 340) & (rng.random((H, W)) > 0.35)
    img[waves] = img[waves] * 0.55 + 255 * 0.45
    fill_below(img, 610 + 18 * np.sin(x / 150.0) + (x - 640) * 0.04, (226, 206, 160), 0.15)
    return img


def aurora():
    img = grad((6, 10, 28), (16, 34, 52), curve=1.2)
    yy, xx = np.mgrid[0:H, 0:W]
    for k, (c, off) in enumerate([((60, 255, 170), 0), ((120, 120, 255), 2.1)]):
        center = 220 + 60 * np.sin(xx / 210.0 + off) + 25 * np.sin(xx / 57.0 + k)
        band = np.exp(-((yy - center) ** 2) / (2 * 40.0**2)) * (0.6 + 0.4 * np.sin(xx / 13.0 + k) ** 2)
        img += band[..., None] * np.array(c) * 0.55
    stars = rng.random((H, W)) > 0.9985
    img[stars] = 230
    fill_below(img, ridge(560, 30, 5), (8, 14, 18), 0.0)
    return img


def bars():
    img = np.zeros((H, W, 3))
    cols = [(192, 192, 192), (192, 192, 0), (0, 192, 192), (0, 192, 0), (192, 0, 192), (192, 0, 0), (0, 0, 192)]
    bw = W / 7
    for i, c in enumerate(cols):
        img[: int(H * 0.67), int(i * bw): int((i + 1) * bw)] = c
    rev = [(0, 0, 192), (19, 19, 19), (192, 0, 192), (19, 19, 19), (0, 192, 192), (19, 19, 19), (192, 192, 192)]
    for i, c in enumerate(rev):
        img[int(H * 0.67): int(H * 0.75), int(i * bw): int((i + 1) * bw)] = c
    img[int(H * 0.75):] = 19
    img[int(H * 0.75):, : int(W * 0.18)] = (0, 33, 76)
    img[int(H * 0.75):, int(W * 0.18): int(W * 0.36)] = 255
    img[int(H * 0.75):, int(W * 0.36): int(W * 0.54)] = (50, 0, 106)
    im = Image.fromarray(img.astype(np.uint8))
    d = ImageDraw.Draw(im)
    try:
        f = ImageFont.truetype("/home/bobray/.local/share/fonts/AdwaitaSans-Regular.ttf", 54)
    except OSError:
        f = ImageFont.load_default()
    d.rounded_rectangle((470, 250, 810, 340), 14, fill=(10, 10, 12))
    d.text((640, 295), "TEST 1080p", font=f, fill=(240, 240, 240), anchor="mm")
    return np.asarray(im).astype(float)


for name, fn in [("lake.jpg", lake), ("dunes.jpg", dunes), ("coast.jpg", coast), ("aurora.jpg", aurora), ("bars.jpg", bars)]:
    save(fn(), name, 0 if name == "bars.jpg" else 0.6)
print("frames written to", OUT)
