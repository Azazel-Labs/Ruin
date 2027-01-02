#!/usr/bin/env bash
# Times drawing alone in Ruin and ThorVG on the same scenes (bench/src/drawing), at both scales, and compares what they
# drew. Each has three turns on every thread and three on one, by turns with the other, so that a machine that slows down
# slows both. Run it from the sources measured, with both built:
#
#     bench/history/drawing.sh OUT FONT
#
# It leaves OUT/<scale>/<turn>/results.json, and OUT/<scale>/pictures with each scene as both drew it.
set -euo pipefail
out="$1"
font="$2"
ruin=bench/target/release/ruin-bench
thorvg=bench/target/thorvg/ruin-thorvg-drawing
here="$(cd "$(dirname "$0")" && pwd)"

for scale in 1 2; do
  to="$out/${scale}x"
  for round in 1 2 3; do
    "$ruin" --drawing --scale "$scale" --out "$to/ruin-$round"
    # A release from before its display list could be made by hand has no scenes.
    if [ ! -f "$to/ruin-$round/results.json" ]; then rm -rf "$out"; exit 0; fi
    "$thorvg" --scenes "$to/ruin-1" --font "$font" --out "$to/thorvg-$round"
    "$ruin" --drawing --threads 1 --scale "$scale" --out "$to/ruin-one-$round"
    "$thorvg" --threads 0 --scenes "$to/ruin-1" --font "$font" --out "$to/thorvg-one-$round"
  done
  # Fails when a picture differs by more than its edges.
  "$ruin" --drawing-pictures "$to/ruin-1" "$to/thorvg-1" --out "$to/pictures"
  python3 "$here/png.py" "$to/pictures"
  # The rest would be half a gigabyte to keep.
  find "$to" -name '*.bmp' -delete -o -name '*.scene' -delete
done
