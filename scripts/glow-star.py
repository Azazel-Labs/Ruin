"""Paints the star examples/glow.html draws (glow-star.png): a PNG of 16-bit BT.2100 PQ, which its cICP chunk says, up
to ten times white. Needs NumPy.

    python scripts/glow-star.py examples
"""
import struct
import sys
import zlib

import numpy as np

SIZE = 176
OVER = 2  # samples a pixel, each way
RADIUS = 0.6

# BT.2100: sRGB's primaries as BT.2020's, and PQ's numbers. White is 203 cd/m2.
TO_REC2020 = np.array([[0.627404, 0.329283, 0.043313], [0.069097, 0.919540, 0.011362], [0.016391, 0.088013, 0.895595]])
M1, M2, C1, C2, C3 = 1305 / 8192, 2523 / 32, 107 / 128, 2413 / 128, 2392 / 128


def noise(points, seed, octaves):
    grid = np.random.default_rng(seed).normal(size=(64, 64, 64))
    total, strength = 0, 1
    for octave in range(octaves):
        q = points * 2**octave
        i = np.floor(q).astype(int)
        t = q - i
        t = t * t * (3 - 2 * t)
        for corner in np.ndindex(2, 2, 2):
            weight = np.prod(np.where(corner, t, 1 - t), axis=-1)
            x, y, z = np.moveaxis((i + corner) % 64, -1, 0)
            total = total + strength * weight * grid[x, y, z]
        strength *= 0.55
    return total


def star():
    """Its light, 1 being white."""
    y, x = (np.mgrid[0 : SIZE * OVER, 0 : SIZE * OVER] + 0.5) / (SIZE * OVER) * 2 - 1
    r, turn = np.hypot(x, y), np.arctan2(y, x)
    z = np.sqrt(np.clip(RADIUS**2 - r * r, 0, None))
    ball = np.stack([x, y, z], -1)
    swirl = np.stack([noise(ball * 5, seed, 3) for seed in (1, 2, 3)], -1)
    cells = 1 / (1 + np.exp(-(noise(ball * 7 + swirl * 0.45, 4, 5) - 0.05) * 3.2))
    heat = (0.1 + 0.95 * cells**2.2 + (1 - z / RADIUS) ** 3)[..., None]
    disc = np.concatenate([5.5 * heat**1.25, 2 * heat**2.1, 0.55 * heat**3.6], -1)
    # Rays that thin out from the edge.
    ray = noise(np.stack([np.cos(turn) * 3, np.sin(turn) * 3, r * 2.2], -1) * 1.7, 7, 4)
    out = np.exp(-np.clip(r - RADIUS, 0, None) * (13 - 4 * np.clip(ray, -1, 1.6)))
    out = np.clip(out * (0.55 + 0.35 * np.clip(ray, -1, 2)), 0, None) * np.clip((1 - r) / 0.25, 0, 1)
    inside = np.clip((RADIUS - r) * SIZE * OVER / 2 + 0.5, 0, 1)[..., None]
    light = disc * inside + out[..., None] * [2.6, 0.75, 0.13] * (1 - inside)
    return light.reshape(SIZE, OVER, SIZE, OVER, 3).mean((1, 3))


def png(pixels):
    """A PNG of RGBA16 `pixels` in BT.2020's primaries and PQ, each row with the filter that suits it."""
    data = pixels.astype(">u2").view(np.uint8).reshape(SIZE, -1).astype(np.int16)
    rows, above = [], np.zeros_like(data[0])
    for row in data:
        left, corner = (np.concatenate([np.zeros(8, np.int16), line[:-8]]) for line in (row, above))
        a, b, c = abs(above - corner), abs(left - corner), abs(left + above - 2 * corner)
        paeth = np.where((a <= b) & (a <= c), left, np.where(b <= c, above, corner))
        filters = [0 * row, left, above, (left + above) // 2, paeth]
        tries = [(kind, ((row - f) % 256).astype(np.uint8)) for kind, f in enumerate(filters)]
        kind, best = min(tries, key=lambda t: np.minimum(t[1], 256 - t[1].astype(int)).sum())
        rows.append(bytes([kind]) + best.tobytes())
        above = row
    out = b"\x89PNG\r\n\x1a\n"
    for name, body in [
        (b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 16, 6, 0, 0, 0)),
        (b"cICP", bytes([9, 16, 0, 1])),
        (b"IDAT", zlib.compress(b"".join(rows), 9)),
        (b"IEND", b""),
    ]:
        out += struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))
    return out


light = star()
# Clear where it's dim, so that the page shows through.
alpha = np.clip(light.max(-1) * 3, 0, 1)
straight = light / np.maximum(alpha, 1e-6)[..., None]
y = (np.clip(straight @ TO_REC2020.T, 0, None) * 203 / 10000) ** M1
signal = ((C1 + C2 * y) / (1 + C3 * y)) ** M2
# 10 bits of color and 8 of alpha, for the file's size.
color = np.round(signal * 1023) * 65535 / 1023
pixels = np.concatenate([color, (np.round(alpha * 255) * 257)[..., None]], -1).round()
with open(sys.argv[1] + "/glow-star.png", "wb") as f:
    f.write(png(pixels))
