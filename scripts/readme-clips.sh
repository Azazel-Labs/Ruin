#!/usr/bin/env bash
# Records the README's clips (docs/readme/*.webp) with `ruin record`, from the examples and the steps in
# docs/readme/clips/. Needs ffmpeg with libwebp on the path for clips of a sensible size, and Python with Pillow
# and NumPy for the lossy ones.
#
#   scripts/readme-clips.sh            every clip
#   scripts/readme-clips.sh drag menu  only these
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p ruin --features cli,inspector
ruin=target/release/ruin
command -v ffmpeg >/dev/null || echo "warning: no ffmpeg on the path; the built-in encoder's clips are several times larger" >&2

# name | page | size | extra options (steps come from docs/readme/clips/<name>.txt when it exists). Lossless
# keeps flat UI exact and small. Glow, gradients and blur would run to megabytes lossless, so they're lossy, but
# at quality 90 or more: below that, text softens and edges smear, which reads as Ruin drawing them badly. Lossy
# clips are recorded as frames and encoded by scripts/webp-anim.py: ffmpeg's lossy animated WebP leaves blocks of
# earlier frames behind wherever fine detail changes. The 3D ones are recorded at twice the size and shrunk, as a
# high-density screen shows them: 3D views draw one sample a pixel, so their edges are jagged at 1x. `--skip N`
# leaves a lossy clip's first frames out.
clips=(
  "effects|examples/effects.html|960x600|--quality 90"
  "blend|examples/blend.html|880x550|--fps 20 --quality 90"
  "editor|editor.rs|960x600|"
  "dock|editor.rs|960x600|"
  "gallery|gallery.rs|960x600|"
  "flavors|gallery.rs|960x600|"
  "inspector|examples/hero.html|1120x630|"
  "code-inspector|editor.rs|1200x680|"
  "table|table.rs|960x600|"
  "hud|hud.rs|960x540|--fps 15 --quality 90 --skip 1"
  "im|im.rs|960x600|"
  "widgets|widgets.rs|960x600|"
  "layout|examples/flex-cards.html|960x440|--no-cursor"
  "dashboard|examples/grid-dashboard.html|960x600|--no-cursor --quality 90"
  "drag|examples/drag.html|760x420|"
  "input|examples/input.html|860x560|"
  "splitscreen|examples/splitscreen.html|1280x720|--no-cursor --quality 90"
  "directions|examples/directions.html|760x420|--system-fonts"
  "text-fit|examples/text-fit.html|560x500|--scale 1.5"
  "menu|examples/menu.html|760x440|"
  "anchors|examples/anchors.html|960x540|--quality 90"
  "loadout|examples/loadout.html|860x480|--quality 92"
  "squad|examples/squad.html|960x520|--quality 92"
  "heroes|examples/heroes.html|960x540|--quality 92"
  "leaderboard|examples/leaderboard.html|960x540|"
  "settings|examples/settings.html|960x540|--quality 92"
  "animation|examples/animation.html|820x520|--seconds 4 --no-cursor"
  "property|examples/property.html|960x540|--quality 92"
  "cards-3d|examples/cards-3d.html|880x300|--seconds 6.4 --no-cursor --quality 90"
  "library|examples/library.html|960x540|--quality 90"
  "radar|examples/radar.html|960x540|--scale 2 --fps 24 --quality 90"
  "molecule|examples/molecule.html|960x540|--scale 2 --fps 24 --quality 90"
  "city|examples/city.html|960x540|--scale 2 --fps 12 --quality 70"
  "voxels|examples/voxels.html|960x540|--scale 2 --fps 20 --quality 85"
  "visual-novel|examples/visual-novel.html|960x540|--fps 12 --quality 75"
  "orbits|examples/orbits.html|960x540|--scale 2 --fps 24 --quality 90"
  "achievements|examples/achievements.html|960x540|--fps 24 --quality 90"
  "loot|examples/loot.html|960x540|--fps 15 --quality 80"
  "stress|examples/stress.html|800x380|--seconds 2.4 --fps 20 --no-cursor"
  "lottie|examples/loader.html|670x360|--seconds 3 --no-cursor --quality 90"
  "glass|examples/backdrop-animation.html|720x320|--seconds 6 --no-cursor --quality 90"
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
  if [[ "$extra" =~ --quality\ ([0-9]+) ]]; then
    quality=${BASH_REMATCH[1]}
    fps=30
    if [[ "$extra" =~ --fps\ ([0-9]+) ]]; then fps=${BASH_REMATCH[1]}; fi
    skip=0
    if [[ "$extra" =~ --skip\ ([0-9]+) ]]; then skip=${BASH_REMATCH[1]}; fi
    extra=${extra/--quality $quality/}
    extra=${extra/--skip $skip/}
    frames=$(mktemp -d)
    # shellcheck disable=SC2086 # extra is a list of options
    "$ruin" record "$page" -o "$frames/" --size "$size" --gpu "${steps[@]}" $extra
    python scripts/webp-anim.py "$frames" "docs/readme/$name.webp" --fps "$fps" --quality "$quality" \
      --size "$size" --skip "$skip"
    rm -rf "$frames"
  else
    # shellcheck disable=SC2086 # extra is a list of options
    "$ruin" record "$page" -o "docs/readme/$name.webp" --size "$size" --gpu "${steps[@]}" $extra
  fi
done
