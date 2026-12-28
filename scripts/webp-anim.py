#!/usr/bin/env python3
"""Encodes numbered PNG or PPM frames (from `ruin record -o frames/`, or a device's emulator) as an animated WebP.

    python scripts/webp-anim.py FRAMES_DIR OUT.webp --fps 30 --quality 90 --size 960x540

Neither ready-made encoder does a lossy one well: ffmpeg's and libwebp's own both leave out what changed too little from
one frame to the next, so a slow change (a blur growing, a light turning) is left out frame after frame and blocks of an
old picture stay behind. This one compares each 16 by 16 block with what it held when it was last written, and writes
it again once that's more than a hair off. Pillow encodes the frames; the animation's container is written here. Frames
larger than `--size` (recorded with `--scale 2`) are shrunk to it.

The clips of the examples for small devices (examples/gba and the others) are lossless, written by libwebp's own
encoder, with each pixel made a square of them so that a small screen isn't blurred. A touchscreen's have a fingers.txt
in the folder, with a line for each frame a finger is down in, `FRAME X Y`, and get a light circle there:

    python scripts/webp-anim.py FRAMES_DIR OUT.webp --fps 30 --lossless --scale 2
"""
import argparse
import io
import pathlib
import struct

from PIL import Image, ImageChops, ImageDraw, ImageFilter

# A block as WebP's own macroblocks, so a written one never shares its color with one left out.
BLOCK = 16
# How far, of 255, any pixel of a block may be from the frame before the block is written again.
HAIR = 3


def chunk(tag, data):
    return tag + struct.pack("<I", len(data)) + data + b"\0" * (len(data) & 1)


def u24(n):
    return struct.pack("<I", n)[:3]


def encoded(image, quality):
    """The chunks of a still WebP that a frame of an animation holds."""
    data = io.BytesIO()
    image.save(data, "WEBP", lossless=False, quality=quality, method=4, exact=True)
    data = data.getvalue()
    out, at = b"", 12
    while at < len(data):
        size = struct.unpack("<I", data[at + 4 : at + 8])[0]
        end = at + 8 + size + (size & 1)
        if data[at : at + 4] in (b"ALPH", b"VP8 "):
            out += data[at:end]
        at = end
    return out


def lossy(images, fps, quality):
    """The bytes of a lossy animation of `images`."""
    # Only a lossy clip needs it.
    import numpy as np

    def blocks(changed):
        """Which blocks of a frame hold a pixel that changed."""
        h, w = changed.shape
        padded = np.zeros((-(-h // BLOCK) * BLOCK, -(-w // BLOCK) * BLOCK), bool)
        padded[:h, :w] = changed
        return padded.reshape(padded.shape[0] // BLOCK, BLOCK, -1, BLOCK).any(axis=(1, 3))

    def spread(grid):
        """`grid` and the blocks round it."""
        out = np.pad(grid, 1)
        out = out | np.roll(out, 1, 0) | np.roll(out, -1, 0)
        out = out | np.roll(out, 1, 1) | np.roll(out, -1, 1)
        return out[1:-1, 1:-1]

    def pixels(grid, shape):
        return grid.repeat(BLOCK, 0).repeat(BLOCK, 1)[: shape[0], : shape[1]]

    written = []  # x, y, width, height, chunks, frames it's shown for
    held = None  # what each block held when it was last written
    for image in images:
        frame = np.asarray(image).astype(np.int16)
        if held is None:
            held = frame.copy()
            written.append([0, 0, *image.size, encoded(image, quality), 1])
            continue
        grid = blocks(np.abs(frame - held).max(axis=2) > HAIR)
        if not grid.any():
            written[-1][5] += 1
            continue
        rows, cols = np.flatnonzero(grid.any(axis=1)), np.flatnonzero(grid.any(axis=0))
        y, x = int(rows[0]) * BLOCK, int(cols[0]) * BLOCK
        bottom = min((int(rows[-1]) + 1) * BLOCK, frame.shape[0])
        right = min((int(cols[-1]) + 1) * BLOCK, frame.shape[1])
        new = pixels(grid, frame.shape)
        held[new] = frame[new]
        # What's left out is transparent. Its colors are kept next to what's written, since WebP smooths over the
        # edges of blocks, and flat beyond, where they'd only cost bytes.
        near = pixels(spread(grid), frame.shape)
        part = np.dstack([np.where(near[..., None], frame, 0), np.where(new, 255, 0)]).astype(np.uint8)
        part = part[y:bottom, x:right]
        if new[y:bottom, x:right].all():
            part = part[..., :3]
        written.append([x, y, right - x, bottom - y, encoded(Image.fromarray(part), quality), 1])

    width, height = written[0][2:4]
    body = b"WEBP"
    # Flags: animated, with transparency.
    body += chunk(b"VP8X", struct.pack("<I", 0x02 | 0x10) + u24(width - 1) + u24(height - 1))
    body += chunk(b"ANIM", struct.pack("<IH", 0, 0))
    shown = 0
    for x, y, w, h, data, count in written:
        # From running totals, so that rounding to milliseconds doesn't add up.
        start, shown = shown, shown + count
        ms = round(shown * 1000 / fps) - round(start * 1000 / fps)
        # Flags 0: blended over the frame before it, which stays.
        body += chunk(b"ANMF", u24(x // 2) + u24(y // 2) + u24(w - 1) + u24(h - 1) + u24(ms) + b"\0" + data)
    return b"RIFF" + struct.pack("<I", len(body)) + body


parser = argparse.ArgumentParser()
parser.add_argument("frames", type=pathlib.Path)
parser.add_argument("out", type=pathlib.Path)
parser.add_argument("--fps", type=float, default=30)
parser.add_argument("--quality", type=int, default=90)
parser.add_argument("--lossless", action="store_true")
parser.add_argument("--skip", type=int, default=0, help="frames to leave out at the start")
parser.add_argument("--size", help="the clip's size, like 960x540: the frames' own unless given")
parser.add_argument("--scale", type=int, default=1, help="how many pixels wide and high each pixel becomes")
parser.add_argument("--finger", type=int, help="a finger's radius, and draws it grey, to show on a phone's white page")
parser.add_argument("--round", type=int, nargs="?", const=0, metavar="RADIUS",
                    help="rounds its corners, as a watch's screen has them: a circle without a radius")  # fmt: skip
parser.add_argument("--steady", type=int, default=0, metavar="N",
                    help="keeps each pixel until it changes by more than N of 255: takes out a video recording's noise")  # fmt: skip
args = parser.parse_args()

paths = sorted(p for p in args.frames.iterdir() if p.suffix in (".png", ".ppm"))
if not paths:
    raise SystemExit(f"no PNG or PPM frames in {args.frames}")
size = tuple(int(n) for n in args.size.split("x")) if args.size else None
frames, shrunk = [], 1
for path in paths:
    frame = Image.open(path).convert("RGB")
    shrunk = size[0] / frame.width if size else 1
    # Shrunk as they're read: a clip's worth of large frames is gigabytes.
    frames.append(frame.resize(size, Image.Resampling.BOX) if size and frame.size != size else frame)
if args.scale > 1:
    frames = [f.resize((f.width * args.scale, f.height * args.scale), Image.Resampling.NEAREST) for f in frames]
for i in range(1, len(frames) if args.steady else 0):
    before, now = frames[i - 1], frames[i]
    r, g, b = ImageChops.difference(before, now).split()
    # A pixel that changed takes its neighbors with it, so that no edge is left half old.
    changed = ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda d: 255 * (d > args.steady))
    frames[i] = Image.composite(now, before, changed.filter(ImageFilter.MaxFilter(5)))
fingers = args.frames / "fingers.txt"
if fingers.exists():
    # Drawn four times as large, for smooth edges.
    r, over = (args.finger or 11) * args.scale, 4
    fill = (110, 110, 120, 120) if args.finger else (255, 255, 255, 110)
    dot = Image.new("RGBA", (2 * r * over, 2 * r * over))
    ImageDraw.Draw(dot).ellipse(
        (over, over, (2 * r - 1) * over, (2 * r - 1) * over), fill, (255, 255, 255, 230), over * args.scale
    )
    dot = dot.resize((2 * r, 2 * r), Image.Resampling.LANCZOS)
    for line in fingers.read_text().splitlines():
        at, x, y = (int(n) for n in line.split())
        x, y = round(x * shrunk), round(y * shrunk)
        frames[at].paste(dot, (x * args.scale - r, y * args.scale - r), dot)
frames = frames[args.skip :]
if args.round is not None:
    w, h = frames[0].size
    screen = Image.new("L", (w * 4, h * 4))
    ImageDraw.Draw(screen).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), (args.round or min(w, h) / 2) * 4, 255)
    screen = screen.resize((w, h), Image.Resampling.LANCZOS)
    for frame in frames:
        frame.putalpha(screen)
# `lossy` uses transparency for what a frame leaves as it was, so a clip with see-through corners isn't for it.
if args.lossless or args.round is not None:
    frames[0].save(
        args.out,
        save_all=True,
        append_images=frames[1:],
        duration=round(1000 / args.fps),
        loop=0,
        lossless=args.lossless,
        quality=args.quality,
        method=4,
        # Searches each frame's best encoding against the last: about a fifth smaller where most of the frame moves.
        minimize_size=True,
    )
else:
    args.out.write_bytes(lossy(frames, args.fps, args.quality))
kb = args.out.stat().st_size // 1024
how = "lossless" if args.lossless else f"quality {args.quality}"
print(f"wrote {args.out} ({len(frames)} frames at {args.fps:g} fps, {how}, {kb} KB)")
