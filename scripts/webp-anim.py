#!/usr/bin/env python3
"""Encodes numbered PNG or PPM frames (from `ruin record -o frames/`, or a device's emulator) as an animated WebP with
libwebp's own animation encoder, through Pillow.

ffmpeg's libwebp_anim leaves blocks of earlier frames behind in lossy clips whose fine detail changes (blur
over stripes, glows), at any quality; libwebp's encoder doesn't. Lossless clips from `ruin record` don't need this.

    python scripts/webp-anim.py FRAMES_DIR OUT.webp --fps 30 --quality 90

The clips of the examples for small devices (examples/gba and the others) are lossless, with each pixel made a square of
them so that a small screen isn't blurred. A touchscreen's have a fingers.txt in the folder, with a line for each frame
a finger is down in, `FRAME X Y`, and get a light circle there:

    python scripts/webp-anim.py FRAMES_DIR OUT.webp --fps 30 --lossless --scale 2
"""
import argparse
import pathlib

from PIL import Image, ImageDraw

parser = argparse.ArgumentParser()
parser.add_argument("frames", type=pathlib.Path)
parser.add_argument("out", type=pathlib.Path)
parser.add_argument("--fps", type=float, default=30)
parser.add_argument("--quality", type=int, default=90)
parser.add_argument("--lossless", action="store_true")
parser.add_argument("--scale", type=int, default=1, help="how many pixels wide and high each pixel becomes")
args = parser.parse_args()

paths = sorted(p for p in args.frames.iterdir() if p.suffix in (".png", ".ppm"))
if not paths:
    raise SystemExit(f"no PNG or PPM frames in {args.frames}")
frames = [Image.open(p).convert("RGB") for p in paths]
if args.scale > 1:
    frames = [f.resize((f.width * args.scale, f.height * args.scale), Image.Resampling.NEAREST) for f in frames]
fingers = args.frames / "fingers.txt"
if fingers.exists():
    # Drawn four times as large, for smooth edges.
    r, over = 11 * args.scale, 4
    dot = Image.new("RGBA", (2 * r * over, 2 * r * over))
    ImageDraw.Draw(dot).ellipse(
        (over, over, (2 * r - 1) * over, (2 * r - 1) * over), (255, 255, 255, 110), (255, 255, 255, 230), over * args.scale
    )
    dot = dot.resize((2 * r, 2 * r), Image.Resampling.LANCZOS)
    for line in fingers.read_text().splitlines():
        at, x, y = map(int, line.split())
        frames[at].paste(dot, (x * args.scale - r, y * args.scale - r), dot)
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
size = args.out.stat().st_size // 1024
how = "lossless" if args.lossless else f"quality {args.quality}"
print(f"wrote {args.out} ({len(frames)} frames at {args.fps:g} fps, {how}, {size} KB)")
