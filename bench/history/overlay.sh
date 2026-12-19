#!/usr/bin/env bash
# Lays the harness checkout's bench/ and toolchain over the checkout of the sources measured, so an earlier release
# is measured by today's scenes with today's compiler, and writes what was measured, and by what, to
# <sources>/.bench-source as record.py arguments, with the build fixes the sources need (fixes.py). Also sets OUT,
# the results directory, for later steps.
#
#     bench/history/overlay.sh HARNESS SOURCES REF
set -euo pipefail
harness="$1"
sources="$2"
ref="$3"

if [ "$(git -C "$harness" rev-parse HEAD)" != "$(git -C "$sources" rev-parse HEAD)" ]; then
  rm -rf "$sources/bench"
  cp -R "$harness/bench" "$sources/bench"
  cp "$harness/rust-toolchain.toml" "$sources/rust-toolchain.toml"
  echo "Measuring $ref ($(git -C "$sources" rev-parse --short HEAD)) with the harness at $(git -C "$harness" rev-parse --short HEAD)"
fi

# What defines the scenes and how they're measured: the bench's code, manifest and assets, and the RmlUi and ThorVG
# runners. Its docs and these history scripts aren't part of it, so changing them doesn't mark the numbers as
# incomparable. (A harness from before a directory existed hashes without it.)
harness_tree() {
  local paths=(src build.rs Cargo.toml shims rmlui assets thorvg) path
  for path in "${paths[@]}"; do
    git -C "$harness" rev-parse --verify --quiet "HEAD:bench/$path" || true
  done | git hash-object --stdin
}

version="$(sed -n '/^\[workspace.package\]/,/^\[/ s/^version = "\([^"]*\)".*/\1/p' "$sources/Cargo.toml" | head -1)"
args=(--version "$version" --commit "$(git -C "$sources" rev-parse HEAD)"
  --date "$(git -C "$sources" log -1 --format=%cI)"
  --harness-commit "$(git -C "$harness" rev-parse HEAD)"
  --harness-tree "$(harness_tree)")
if [[ "$ref" =~ ^v[0-9] ]]; then
  args+=(--tag "$ref")
fi
echo "${args[*]}" > "$sources/.bench-source"
# What the harness changes to build against these sources, recorded in .bench-source.
python="$(command -v python3 || command -v python)"
"$python" "$harness/bench/history/fixes.py" apply "$sources"
echo "OUT=${RUNNER_TEMP:-/tmp}/bench" >> "${GITHUB_ENV:-/dev/null}"
