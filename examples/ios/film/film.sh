#!/usr/bin/env bash
# Films the sample in the iPhone simulator, on a Mac with Xcode and XcodeGen: out/film.mov.
set -euo pipefail
cd "$(dirname "$0")"
rm -rf out && mkdir out
phone=$(xcrun simctl list devices available -j | python3 -c '
import json, sys
found = json.load(sys.stdin)["devices"]
phones = [(k, d) for k in sorted(found) if "iOS" in k for d in found[k] if d["name"] in ("iPhone 17", "iPhone 16")]
print(phones[-1][0], phones[-1][1]["name"], file=sys.stderr)
print(phones[-1][1]["udid"])')
(cd ../../.. && cargo xtask ios | tail -1) > out/app.txt
xcrun simctl boot "$phone" || true
xcrun simctl bootstatus "$phone" -b
xcrun simctl status_bar "$phone" override --time 9:41 --batteryState charged --batteryLevel 100 --cellularBars 4 --wifiBars 3
xcrun simctl install "$phone" "$(cat out/app.txt)"
xcrun simctl launch "$phone" labs.azazel.ruin.sample
sleep 15
# Once before the film, so that nothing is done for the first time in it.
for look in dark light; do xcrun simctl ui "$phone" appearance $look; sleep 4; done
xcrun simctl io "$phone" screenshot out/start.png
xcodegen generate
xcodebuild build-for-testing -project Film.xcodeproj -scheme Film -destination "id=$phone" -derivedDataPath out/build > out/build.log 2>&1 || { tail -40 out/build.log; exit 1; }
xcrun simctl io "$phone" recordVideo --codec h264 --force out/film.mov 2> out/camera.log &
camera=$!
until grep -q "Recording started" out/camera.log; do sleep 0.05; done
echo "FILM $(python3 -c 'import time; print(f"{time.time():.3f}")') started" | tee out/touches.txt
xcodebuild test-without-building -project Film.xcodeproj -scheme Film -destination "id=$phone" -derivedDataPath out/build \
  > out/test.log 2>&1 || true
grep -o "FILM .*" out/test.log | tee -a out/touches.txt || tail -40 out/test.log
xcrun simctl io "$phone" screenshot out/end.png
kill -INT "$camera"
wait "$camera" || true
rm -rf out/build
