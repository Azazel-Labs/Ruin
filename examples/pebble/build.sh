#!/usr/bin/env bash
# Builds watch/build/watch.pbw, the app for the Pebble Time 2, with Pebble's SDK (`pebble` on the PATH).
set -euo pipefail
cd "$(dirname "$0")"
./device.sh
cd watch
pebble build </dev/null
