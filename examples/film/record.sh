#!/usr/bin/env bash
# Records the film's scenes with `ruin record`, frame by frame at a fixed time step, and joins them.
#
#   examples/film/record.sh OUT [WIDTHxHEIGHT] [FPS] [SCENE...]
#
# OUT gets film.mp4 and the frames, OUT/frames/00000.png and on. RUIN names the command (default: the release build).
# Needs ffmpeg on the path. The README's clip: scripts/webp-anim.py OUT/frames docs/readme/film.webp --fps ...
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
ruin=${RUIN:-$here/../../target/release/ruin}
out=$1; size=${2:-1920x1080}; fps=${3:-60}; shift $(($# < 3 ? $# : 3))
scale=$(awk -v w="${size%x*}" 'BEGIN { print w / 1280 }')
# Each scene and how long it runs.
mapfile -t scenes < <(grep -v '^#' "$here/scenes.txt" | tr -d '\r')
mkdir -p "$out/frames"
at=0
for scene in "${scenes[@]}"; do
  name=${scene% *}; seconds=${scene#* }
  count=$(awk -v s="$seconds" -v f="$fps" 'BEGIN { print int(s * f + .5) }')
  if [ $# = 0 ] || [[ " $* " == *" $name "* ]]; then
    rm -rf "$out/$name"
    "$ruin" record "$here/$name.html" -o "$out/$name/" --size 1280x720 --scale "$scale" --fps "$fps" --seconds "$seconds" --gpu --no-cursor
    for ((i = 0; i < count; i++)); do
      mv "$out/$name/$(printf %05d $i).png" "$out/frames/$(printf %05d $((at + i))).png"
    done
    rm -rf "$out/$name"
  fi
  at=$((at + count))
done
ffmpeg -v error -y -framerate "$fps" -i "$out/frames/%05d.png" -c:v libx264 -preset slow -crf 17 -pix_fmt yuv420p \
  -color_primaries bt709 -color_trc bt709 -colorspace bt709 -vf "scale=out_color_matrix=bt709:out_range=tv" -movflags +faststart "$out/film.mp4"
echo "wrote $out/film.mp4 ($at frames, $fps fps)"
