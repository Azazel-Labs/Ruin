#!/usr/bin/env bash
# Measures several refs back to back on one machine, so the differences between them exclude the runner. Each ref
# is checked out beside the harness, has the harness laid over it (overlay.sh) and is built; then every built ref
# runs the preparation suite once a round, the rounds interleaved and alternating in direction (A B C, C B A,
# A B C, ...), so a machine that speeds up or slows down during the job moves every ref alike. The rounds run on a
# thread of each of two cores (two-cores.sh). Each ref also runs
# the memory suite once (counted, not timed) and the stages suite once (--stages, a separate run, as timing the
# stages costs a little).
#
#     bench/history/compare.sh HARNESS OUT ROUNDS LIBRARIES REF...
#
# HARNESS is a full clone (every commit and tag) at the harness's commit. LIBRARIES is a comma-separated list for
# the bench's --library, or empty for every library. For ref number i (from 0, in the order given) it writes
# OUT/ref-i/: `ref` (as given), `status` (measured, or why it was skipped: a ref that doesn't build or run is
# skipped and the others go on), `source` (record.py arguments from overlay.sh, with the build fixes it needed:
# fixes.py), `Cargo.lock` (what it built with), `lock` (when the lockfile had to change to build),
# `prepare/round-N.json`, `prepare/memory.json` and `prepare/stages.json`.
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
python="$(command -v python3 || command -v python)"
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
  status=0
  if ! (cd "$dir/bench" && cargo build --release --locked); then
    echo "adjusted" > "$result/lock"
    (cd "$dir/bench" && cargo build --release) || status=$?
  fi
  # A build that fails may build with the fixes kept for after a failure (fixes.py retry), such as a commit written
  # against a Glyphux not yet published when it landed. The source file says which it took.
  if [ "$status" -ne 0 ] && "$python" "$harness/bench/history/fixes.py" retry "$harness" "$dir"; then
    status=0
    (cd "$dir/bench" && cargo build --release) || status=$?
  fi
  cp "$dir/.bench-source" "$result/source"
  echo "::endgroup::"
  if [ "$status" -ne 0 ]; then
    skip "$i" "doesn't build"
    continue
  fi
  cp "$CARGO_TARGET_DIR/release/ruin-bench$exe" "$work/bin/ruin-bench-$i$exe"
  cp "$dir/bench/Cargo.lock" "$result/Cargo.lock"
  built+=("$i")
done

# Runs ref $1's bench with the rest of the arguments, from its bench directory, as the release job runs it.
bench() {
  local i="$1"
  shift
  (cd "$work/ref-$i/bench" && "$harness/bench/history/two-cores.sh" "$work/bin/ruin-bench-$i$exe" "$@")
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
