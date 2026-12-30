#!/usr/bin/env bash
# Opens a page in a window on a Mac, drawn by the GPU and then by the CPU, with the `ruin` command given. It must still be
# showing it ten seconds later. On a Mac only a program's main thread may run its event loop, and a test has a thread of its
# own, so no test does this.
#
#     scripts/mac-window.sh target/debug/ruin
set -euo pipefail
for renderer in gpu software; do
  "$1" view examples/input.html --renderer "$renderer" --fps &
  window=$!
  sleep 10
  kill "$window" || true
  status=0
  wait "$window" || status=$?
  echo "$renderer: ended with $status"
  test "$status" = 143
done
