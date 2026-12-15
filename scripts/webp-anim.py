#!/usr/bin/env python3
"""Encodes numbered PNG frames (from `sprig record -o frames/`) as a lossy animated WebP with libwebp's own
animation encoder, through Pillow.

ffmpeg's libwebp_anim leaves blocks of earlier frames behind in lossy clips whose fine detail changes (blur
over stripes, glows), at any quality; libwebp's encoder doesn't. Lossless clips don't need this.

    python scripts/webp-anim.py FRAMES_DIR OUT.webp --fps 30 --quality 90
"""
import argparse
import pathlib

from PIL import Image

parser = argparse.ArgumentParser()
parser.add_argument("frames", type=pathlib.Path)
parser.add_argument("out", type=pathlib.Path)
parser.add_argument("--fps", type=float, default=30)
parser.add_argument("--quality", type=int, default=90)
args = parser.parse_args()

paths = sorted(args.frames.glob("*.png"))
if not paths:
    raise SystemExit(f"no PNG frames in {args.frames}")
frames = [Image.open(p).convert("RGB") for p in paths]
frames[0].save(
    args.out,
    save_all=True,
    append_images=frames[1:],
    duration=round(1000 / args.fps),
    loop=0,
    lossless=False,
    quality=args.quality,
    method=4,
    # Searches each frame's best encoding against the last: about a fifth smaller where most of the frame moves.
    minimize_size=True,
)
size = args.out.stat().st_size // 1024
print(f"wrote {args.out} ({len(frames)} frames at {args.fps:g} fps, quality {args.quality}, {size} KB)")
