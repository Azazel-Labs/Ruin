#!/usr/bin/env bash
# Measures several refs back to back on one machine, so the differences between them exclude the runner. Each ref
# is checked out beside the harness, has the harness laid over it (overlay.sh) and is built; then every built ref
# runs the preparation suite once a round, the rounds interleaved and alternating in direction (A B C, C B A,
# A B C, ...), so a machine that speeds up or slows down during the job moves every ref alike. Each ref also runs
# the memory suite once (counted, not timed) and the stages suite once (--stages, a separate run, as timing the
# stages costs a little).
#
#     bench/history/compare.sh HARNESS OUT ROUNDS LIBRARIES REF...
#
# HARNESS is a full clone (every commit and tag) at the harness's commit. LIBRARIES is a comma-separated list for
# the bench's --library, or empty for every library. For ref number i (from 0, in the order given) it writes
# OUT/ref-i/: `ref` (as given), `status` (measured, or why it was skipped: a ref that doesn't build or run is
# skipped and the others go on), `source` (record.py arguments from overlay.sh), `Cargo.lock` (what it built
# with), `lock` (when the lockfile had to change to build), `assist` (the Glyphux crates raised to build, one
# "name version" a line), `prepare/round-N.json`, `prepare/memory.json` and `prepare/stages.json`.
set -euo pipefail
harness="$(cd "$1" && pwd)"
out="$2"
rounds="$3"
libraries="$4"
shift 4
refs=("$@")

work="${RUNNER_TEMP:-/tmp}/compare"
mkdir -p "$out" "$work/bin"
# One target directory for every ref: the compared libraries and the other dependencies build once, and each
# ref's own crates (path dependencies, so told apart by path) build beside them.
export CARGO_TARGET_DIR="$work/target"
exe=""
if [ "${RUNNER_OS:-}" = Windows ]; then exe=".exe"; fi
library=()
if [ -n "$libraries" ]; then library=(--library "$libraries"); fi

skip() {
  echo "$2" > "$out/ref-$1/status"
  echo "::warning::Skipping ${refs[$1]}: $2"
}

built=()
for i in "${!refs[@]}"; do
  ref="${refs[$i]}"
  dir="$work/ref-$i"
  result="$out/ref-$i"
  mkdir -p "$result/prepare"
  echo "$ref" > "$result/ref"
  echo "::group::Build $ref"
  if ! git -C "$harness" worktree add --detach --force "$dir" "$ref"; then
    echo "::endgroup::"
    skip "$i" "not found"
    continue
  fi
  "$harness/bench/history/overlay.sh" "$harness" "$dir" "$ref"
  cp "$dir/.bench-source" "$result/source"
  status=0
  if ! (cd "$dir/bench" && cargo build --release --locked); then
    echo "adjusted" > "$result/lock"
    (cd "$dir/bench" && cargo build --release) || status=$?
  fi
  if [ "$status" -ne 0 ]; then
    # A commit written against a Glyphux not yet published when it landed builds with the harness's Glyphux, the
    # first published one with what it needs. The batch says so (`assist`), as the text engine isn't its own.
    raised=()
    while read -r name version; do
      if grep -qE "^$name = \{ version = \"[^\"]+\"" "$dir/Cargo.toml"; then
        sed -i -E "s/^($name = \{ version = \")[^\"]+\"/\1$version\"/" "$dir/Cargo.toml"
        raised+=("$name $version")
      fi
    done < <(awk '/^name = "glyphux/ { n = $3; gsub(/"/, "", n) } /^version = / && n != "" { v = $3; gsub(/"/, "", v); print n, v; n = "" }' "$harness/bench/Cargo.lock")
    if [ "${#raised[@]}" -gt 0 ]; then
      status=0
      (cd "$dir/bench" && cargo build --release) || status=$?
      if [ "$status" -eq 0 ]; then printf '%s\n' "${raised[@]}" > "$result/assist"; fi
    fi
  fi
  echo "::endgroup::"
  if [ "$status" -ne 0 ]; then
    skip "$i" "doesn't build"
    continue
  fi
  cp "$CARGO_TARGET_DIR/release/sprig-bench$exe" "$work/bin/sprig-bench-$i$exe"
  cp "$dir/bench/Cargo.lock" "$result/Cargo.lock"
  built+=("$i")
done

# Runs ref $1's bench with the rest of the arguments, from its bench directory, as the release job runs it.
bench() {
  local i="$1"
  shift
  (cd "$work/ref-$i/bench" && "$work/bin/sprig-bench-$i$exe" "$@")
}

failed=()
for ((round = 1; round <= rounds; round++)); do
  order=("${built[@]}")
  if ((round % 2 == 0)); then
    order=()
    for ((k = ${#built[@]} - 1; k >= 0; k--)); do order+=("${built[$k]}"); done
  fi
  for i in "${order[@]}"; do
    if [[ " ${failed[*]} " == *" $i "* ]]; then continue; fi
    echo "Round $round: ${refs[$i]}"
    if ! bench "$i" "${library[@]}" --json "$out/ref-$i/prepare/round-$round.json" > "$out/ref-$i/prepare/round-$round.md"; then
      failed+=("$i")
      skip "$i" "doesn't run"
    fi
  done
done

for i in "${built[@]}"; do
  if [[ " ${failed[*]} " == *" $i "* ]]; then continue; fi
  bench "$i" "${library[@]}" --memory --json "$out/ref-$i/prepare/memory.json" > /dev/null || true
  # A ref whose stages run fails keeps its rounds.
  bench "$i" "${library[@]}" --stages --json "$out/ref-$i/prepare/stages.json" > /dev/null \
    || rm -f "$out/ref-$i/prepare/stages.json"
  echo "measured" > "$out/ref-$i/status"
done
