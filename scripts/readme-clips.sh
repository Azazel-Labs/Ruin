#!/usr/bin/env bash
# Records the README's clips (docs/readme/*.webp) with `sprig record`, from the examples and the steps in
# docs/readme/clips/. Needs ffmpeg with libwebp on the path for clips of a sensible size.
#
#   scripts/readme-clips.sh            every clip
#   scripts/readme-clips.sh drag menu  only these
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p sprig-cli
sprig=target/release/sprig
command -v ffmpeg >/dev/null || echo "warning: no ffmpeg on the path; the built-in encoder's clips are several times larger" >&2

# name | page | size | extra options (steps come from docs/readme/clips/<name>.txt when it exists). Lossless
# keeps flat UI exact and small; glow, gradients and blur are lossy (--quality), or they run to megabytes.
clips=(
  "effects|examples/effects.html|960x600|--quality 75"
  "editor|editor.rs|960x600|"
  "dock|editor.rs|960x600|"
  "gallery|gallery.rs|960x600|"
  "flavors|gallery.rs|960x600|"
  "inspector|examples/flex-cards.html|960x600|"
  "table|table.rs|960x600|"
  "im|im.rs|960x600|"
  "widgets|widgets.rs|960x600|"
  "layout|examples/flex-cards.html|960x440|--no-cursor"
  "drag|examples/drag.html|760x420|"
  "input|examples/input.html|860x560|"
  "menu|examples/menu.html|760x440|"
  "animation|examples/animation.html|820x520|--seconds 4 --no-cursor"
  "stress|examples/stress.html|800x380|--seconds 2.4 --fps 20 --no-cursor --quality 50"
  "lottie|examples/loader.html|560x300|--seconds 3 --no-cursor --quality 80"
  "glass|examples/backdrop-animation.html|800x320|--seconds 4 --no-cursor --quality 80"
)

want=" $* "
for clip in "${clips[@]}"; do
  IFS='|' read -r name page size extra <<<"$clip"
  if [ $# -gt 0 ] && [[ "$want" != *" $name "* ]]; then
    continue
  fi
  steps=()
  if [ -f "docs/readme/clips/$name.txt" ]; then
    steps=(--script "docs/readme/clips/$name.txt")
  fi
  # shellcheck disable=SC2086 # extra is a list of options
  "$sprig" record "$page" -o "docs/readme/$name.webp" --size "$size" --gpu "${steps[@]}" $extra
done
