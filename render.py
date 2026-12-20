#!/usr/bin/env python3
"""Generate three procedural, eight-second scenes for slow_motion.py.

Run python3 render.py media using Python 3.10+, NumPy and FFmpeg with libx264.
The output directory must be new. No input media or network access is needed.
"""

import argparse
import os
from pathlib import Path
import subprocess

import numpy as np
from numpy import cos, exp, pi, sin


W, H = (640, 360)
X = np.arange(W, dtype='f') + 0.5
Y = np.arange(H, dtype='f') + 0.5
x = X[None, :]
y = Y[:, None]


def V(c):
    return np.array(c, dtype='f')


def C(s):
    return np.clip(s, 0, 1)


def mix(a, b, m):
    return a + (b - a) * m[..., None]


def sky(colors, heights):
    return np.array([np.interp(Y, heights, c) for c in zip(*colors)], dtype='f').T[:, None, :] + np.zeros((1, W, 1), 'f')


def sparks(im, t, count, seed, sz=1.):
    gen = np.random.default_rng(seed)
    for u, v, p, r in gen.random((count, 4)):
        j, k = (int(v * H), int(u * W))
        j0, j1 = (max(0, j - 6), min(H, j + 7))
        k0, k1 = (max(0, k - 6), min(W, k + 7))
        dx, dy = (x[:, k0:k1] - u * W, y[j0:j1] - v * H)
        glow = (0.75 + 0.25 * sin(2 * t + p * 6.28)) * (0.12 + r * r * 0.82) * sz
        d = dx ** 2 + dy ** 2
        f = exp(-d / (0.25 + r ** 3 * 0.8))[..., None]
        if r > 0.96:
            f += 0.32 * (exp(-dx ** 2 * 5 - dy ** 2 / 9) + exp(-dy ** 2 * 5 - dx ** 2 / 9))[..., None]
        im[j0:j1, k0:k1] += V([224, 229, 255]) * glow * f


def circle(im, u, v, r, color):
    return mix(im, V(color), C(r + 0.55 - np.hypot(x - u, y - v)))


# Fixed seeds keep source identities stable across reruns.
rng = np.random.default_rng(498)
ridges = []
for i in range(6):
    h = 0
    for f in [16, 33, 70, 128, 256, 512, 1024]:
        h = h + np.interp(X, np.linspace(-0.5, 640.5, f), rng.standard_normal(f)) * 14 * (16 / f) ** 0.76
    ridges.append(h.astype('f'))


def alpine(t):
    u = 380 + 13 * sin(t)
    v = 126 - 9 * cos(t)
    b = 228
    im = sky([(5, 22, 43), (16, 70, 86), (66, 145, 141), (230, 194, 122), (255, 216, 134), (3, 25, 39)],
             [0, 77, 128, 179, 205, 360])
    sparks(im, t, 250, 91, 0.67)
    rad = np.hypot(x - u, y - v)
    im += exp(-rad[..., None] ** 2 / 124 ** 2) * V([124, 54, 12])
    im += exp(-rad[..., None] ** 2 / 55 ** 2) * V([62, 44, 30])
    im = circle(im, u, v, 36, [255, 247, 188])
    for i, (knots, shade) in enumerate([
        ([97, 107, 74, 149, 139, 161, 145, 134, 94, 117, 103], [124, 148, 135]),
        ([86, 125, 152, 112, 147, 177, 170, 146, 118, 131, 103], [76, 123, 121]),
        ([114, 137, 112, 150, 162, 183, 197, 166, 148, 127, 106], [37, 97, 104]),
        ([123, 154, 170, 181, 197, 213, 189, 167, 157, 130, 135], [12, 66, 80]),
        ([154, 174, 189, 207, 213, 219, 208, 198, 184, 161, 143], [7, 45, 62]),
        ([170, 184, 213, 225, 238, 239, 230, 210, 194, 178, 163], [4, 26, 43])
    ]):
        q = X - (i + 1) * 1.5 * sin(t + i * 0.35)
        top = np.interp(q, np.linspace(0, W, len(knots)), knots) + np.interp(q, X, ridges[i]) * (0.82 - 0.11 * i)
        top = top.astype('f')
        depth = y - top
        tone = V(shade) + C(depth[..., None] / 65) * V([8, 18, 12])
        tone += (1 - i * 0.19) * exp(-((x - u) / 136) ** 2)[..., None] * V([93, 44, 9])
        if i < 3:
            side = C((np.roll(top, 4) - top) / 9 + 0.35)
            tone += C(1 - depth[..., None] / 34) * side[None, :, None] * V([32, 24, 10])
        if i >= 3:
            trees = np.random.default_rng(300 + i).random(230)
            idx = np.argmin(abs(X[:, None] - q[0] - np.arange(len(trees)) * 2.8), axis=1)
            z = X - q[0] - idx * 2.8
            crowns = (0.8 + 2 * (i - 3)) * trees[idx] ** 2 * C(1.5 - abs(z))
            depth += crowns
        im = mix(im, tone, C(depth + 0.5))
    d = y[b:] - b
    rip = (sin(1.92 * d + 0.046 * x + 2 * t + sin(0.11 * x + d * 0.1 + t))
           + sin(0.87 * d - 0.024 * x - 3 * t) + 0.6 * cos(3.8 * d - 0.078 * x - 4 * t))
    src = (b - 0.86 * d + (1.0 + d * 0.049) * rip).astype(int).clip(0, b - 1)
    water = im[src, np.arange(W)[None, :]]
    water = mix(water, V([2, 35, 51]), 0.23 + 0.37 * d / (360 - b))
    water += V([16, 28, 25]) * ((0.5 + 0.5 * sin(d * 0.72 + t + x * 0.018 + 2 * rip)) * (1.0 - d / 220))[..., None]
    shine = exp(-((x - u + 12 * rip) / (12 + d * 0.45)) ** 2) * C(rip + 0.1)
    water += V([217, 143, 48]) * (shine * (1 - d / 210))[..., None]
    im[b:] = water
    return im


def blur(a, r):
    for ax in [0, 1]:
        a = np.pad(a, ((r + 1, r), (0, 0)), mode='constant')
        s = np.cumsum(a, axis=0, dtype='f')
        a = ((s[2 * r + 1:] - s[:-2 * r - 1]) / (2 * r + 1)).T
    return a


def splat(u, v, c):
    a, b = (u.astype(int), v.astype(int))
    dx, dy = (u - a, v - b)
    ar = np.zeros((H + 16) * (W + 16), 'f')
    for j, wj in [(0, 1 - dy), (1, dy)]:
        for i, wi in [(0, 1 - dx), (1, dx)]:
            ar += np.bincount(((b + j) * (W + 16) + a + i).ravel(), weights=(wi * wj * c).ravel(),
                              minlength=(H + 16) * (W + 16))
    return ar.reshape(H + 16, W + 16)[8:-8, 8:-8]


def current(t):
    im = sky([(1, 3, 20), (4, 20, 51), (0, 7, 24)], [0, 180, 360])
    sparks(im, t, 180, 38, 0.36)
    a = np.linspace(-1.72, 1.72, 310, dtype='f')[None, :]
    z = np.linspace(0, 1, 94, dtype='f')[:, None]
    u = 320 + a * (233 + 315 * z) + 23 * sin(5 * z + 2 * a + t)
    v = (124 + 178 * z ** 1.45 + (42 + 18 * z) * sin(a * 3 - 6 * z + t)
         + 24 * sin(a * 5 + 9 * z - 2 * t) + 10 * cos(z * 14 + t * 2))
    u, v = (u + 8, v + 8)
    k = (u > 1) & (u < W + 13) & (v > 1) & (v < H + 13)
    c = (0.18 + 0.77 * z ** 0.8) * (0.38 + 0.62 * (0.5 + 0.5 * cos(6 * a + 7 * z - t)) ** 2)
    c = c * (0.8 + 0.6 * np.random.default_rng(4694).random(c.shape, dtype='f') ** 2)
    c = c * (0.62 + 1.3 * (0.5 + 0.5 * cos(a * 17 - 13 * z + 3 * t)) ** 14)
    dots = splat(u[k], v[k], c[k])
    soft = blur(dots, 1)
    haze = blur(blur(dots, 4), 6)
    light = blur(blur(dots, 15), 21)
    field = 1.45 * dots + 4 * soft
    hue = C(0.53 + 0.55 * cos(x * 0.009 + y * 0.022 - 1.3 + sin(t)))
    im[:, :, 0] += field * (60 - 22 * hue) + 56 * haze + 66 * light
    im[:, :, 1] += field * (127 + 164 * hue) + 295 * haze + 450 * light
    im[:, :, 2] += field * (380 + 5 * hue) + 470 * haze + 840 * light
    return im


def orbit(t):
    u = 320 + 10 * cos(t)
    v = 177 + 8 * sin(t)
    dx = x - u
    dy = y - v
    r = np.hypot(dx, dy)
    im = sky([(31, 19, 68), (119, 58, 116), (223, 92, 97), (255, 163, 95), (100, 44, 104)],
             [0, 95, 190, 290, 360])
    im += exp(-r[..., None] ** 2 / 206 ** 2) * V([46, 39, 18])
    sparks(im, t, 160, 82, 0.85)
    al = -0.38 + 0.07 * sin(t)
    p = dx * cos(al) + dy * sin(al)
    q = dy * cos(al) - dx * sin(al)
    A = 205
    ratio = 0.265 + 0.045 * cos(t)
    rings = np.hypot(p, q / ratio)
    width = np.hypot(p, q / (ratio * ratio)) / (rings + 0.0001)
    mask = (0.49 * C(1.12 - abs(rings - A) / width)
            + 0.44 * C(1.06 - abs(rings - 235) / width)
            + 0.28 * C(0.96 - abs(rings - 287) / width)
            + 0.19 * C(0.86 - abs(rings - 307) / width))
    im = mix(im, V([255, 220, 171]), mask)
    im += exp(-((r - 107) / 33) ** 2)[..., None] * V([40, 34, 12])
    im = circle(im, u, v, 108, [255, 230, 157])
    x0 = dx + 22 + 17 * sin(t)
    y0 = dy - 15 - 9 * cos(t)
    rr = np.hypot(x0, y0)
    planet = mix(V([38, 18, 65]), V([160, 67, 108]), C((y0 - x0 * 0.38 + 90) / 190) ** 3)
    planet += C((rr[..., None] / 101) ** 8) * V([25, 8, 14])
    im = mix(im, planet, C(102.5 - rr))
    im = mix(im, V([255, 207, 144]), mask * C(q * 0.6))
    for i, (rad, s, f) in enumerate([(205, 15, t + 1.6), (287, 7, 3.6 - t), (235, 5, t + 4.6)]):
        xx, yy = (rad * cos(f), rad * ratio * sin(f))
        sx, sy = (u + xx * cos(al) - yy * sin(al), v + xx * sin(al) + yy * cos(al))
        hide = 1.0 if yy >= 0 else C(r - 107.5) * C(rr - 101.5)
        dist = np.hypot(x - sx, y - sy)
        light = C(1 - np.hypot(x - sx + 0.45 * s, y - sy + 0.55 * s) / (1.65 * s))
        moon = mix(V([164, 54, 93]), V([255, 244, 192]), light ** 0.53)
        im = mix(im, moon, C(s + 0.5 - dist) * hide)
    return im


def encode(folder, scene):
    folder.mkdir()
    ffmpeg = [os.environ.get("FRAMEALIGN_FFMPEG", "ffmpeg"), "-v", "error", "-nostdin", "-n"]
    env = {k: v for k, v in os.environ.items() if k != "FFREPORT"}
    command = ffmpeg + ["-f", "rawvideo", "-pix_fmt", "rgb24", "-r", "24",
                        "-s", "640x360", "-i", "pipe:0"]
    for height, rate, quality in [(360, 940, 20), (180, 320, 23)]:
        command += [
            "-map", "0:v", "-vf", f"scale=-2:{height}:flags=lanczos",
            "-crf", str(quality), "-maxrate", f"{rate}k", "-bufsize", f"{rate * 2}k",
            "-c:v", "libx264", "-threads", "3", "-profile:v", "high", "-level", "3.0",
            "-preset", "fast", "-pix_fmt", "yuv420p", "-g", "48", "-keyint_min", "48",
            "-sc_threshold", "0", "-flags", "+cgop", "-f", "hls", "-hls_time", "2",
            "-hls_list_size", "0", "-hls_playlist_type", "vod", "-hls_flags", "independent_segments",
            "-hls_segment_filename", f"{height}p-%02d.ts", f"{height}p.m3u8",
        ]
    with subprocess.Popen(command, cwd=folder, env=env, stdin=subprocess.PIPE) as process:
        with process.stdin as frames:
            for i in range(192):
                image = scene(2 * pi * i / 192)
                frames.write(np.clip(image + 0.5, 0, 255).astype("uint8").tobytes())
        if process.wait():
            raise SystemExit(f"Encoding failed for {folder.name}")
    # Keep the 360p elementary stream intact for the same-size control.
    subprocess.run(ffmpeg + ["-protocol_whitelist", "file", "-i", "360p.m3u8", "-c", "copy",
                             "-movflags", "+faststart", "fallback.mp4"],
                   cwd=folder, env=env, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory for alpine, current and orbit")
    root = parser.parse_args().output
    if root.exists() or root.is_symlink():
        parser.error("Choose a new output directory.")
    root.mkdir()
    for scene in (alpine, current, orbit):
        print(f"Rendering {scene.__name__}", flush=True)
        encode(root / scene.__name__, scene)
