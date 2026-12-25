#!/usr/bin/env bash
# Films the sample in the Vision Pro simulator, on a Mac with Xcode: out/1.mov and out/2.mov, two takes of the same, as a
# busy Mac drops pictures. It moves the Mac's own pointer meanwhile.
set -euo pipefail
cd "$(dirname "$0")"
rm -rf out && mkdir out
swiftc -o out/look look.swift
(cd ../../.. && cargo xtask ios | tail -1) > out/app.txt
headset=$(xcrun simctl list devices available -j | python3 -c '
import json, sys
found = json.load(sys.stdin)["devices"]
headsets = [(k, d) for k in sorted(found) if "visionOS" in k or "xrOS" in k for d in found[k]]
print(headsets[-1][0], headsets[-1][1]["name"], file=sys.stderr)
print(headsets[-1][1]["udid"])')
# Booted after the build, which would slow it down.
xcrun simctl boot "$headset" || true
open -a "$(xcode-select -p)/Applications/Simulator.app" --args -CurrentDeviceUDID "$headset"
xcrun simctl bootstatus "$headset" -b | tail -1
# The highlight over what the user looks at shows best on a dark page.
xcrun simctl ui "$headset" appearance dark
xcrun simctl install "$headset" "$(cat out/app.txt)"
xcrun simctl launch "$headset" labs.azazel.ruin.sample
sleep 45
out/look wake

for take in 1 2; do
  xcrun simctl io "$headset" recordVideo --codec h264 --force out/$take.mov 2> out/camera.log &
  camera=$!
  until grep -q "Recording started" out/camera.log; do sleep 0.05; done
  echo "FILM $(python3 -c 'import time; print(f"{time.time():.3f}")') camera" | tee out/$take.txt
  sleep 1
  out/look | tee -a out/$take.txt
  kill -INT "$camera"
  wait "$camera" || true
done
xcrun simctl shutdown "$headset"
