#!/usr/bin/env bash
# Packs a built bench for the profiling PC, which runs it with no compiler and no checkout: the program, what it was
# built from, and the scripts that make its record.
#
#     bench/history/pack.sh HARNESS SOURCES OUT
#
# LOCK_ADJUSTED is set when the lockfile had to change to build. Says which commit it is in GITHUB_OUTPUT, as
# `commit`: the artifact is named by it, `profiling-<commit>`, which is how the PC finds it.
set -euo pipefail
harness="$1"
sources="$2"
out="$3"

mkdir -p "$out/history"
cp "$sources/bench/target/release/ruin-bench.exe" "$sources/bench/Cargo.lock" "$out/"
cp "$sources/.bench-source" "$out/source"
cp "$harness"/bench/history/*.py "$out/history/"
if [ -n "${LOCK_ADJUSTED:-}" ]; then touch "$out/lock-adjusted"; fi
echo "commit=$(git -C "$sources" rev-parse HEAD)" >> "$GITHUB_OUTPUT"
