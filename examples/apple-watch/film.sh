#!/usr/bin/env bash
# Films the sample in Apple's watch simulator, on a Mac with Xcode, as Tests/Film.swift uses it: film.mov in the folder
# given, which cut.py makes the README's animation of.
set -euo pipefail
mkdir -p "$1"
out="$(cd "$1" && pwd)"
cd "$(dirname "$0")"
watch="$(xcrun simctl list devices available -j | python3 -c "
import json, re, sys
systems = {k: v for k, v in json.load(sys.stdin)['devices'].items() if 'watchOS' in k and v}
print(systems[max(systems, key=lambda k: [int(n) for n in re.findall(r'[0-9]+', k)])][0]['udid'])")"
xcrun simctl boot "$watch" || true
xcrun simctl bootstatus "$watch" -b
# What was pinned before.
xcrun simctl uninstall "$watch" labs.azazel.ruin.watch || true
test=(xcodebuild -project WorldClock.xcodeproj -scheme WorldClock -destination "id=$watch" -derivedDataPath "$out/build")
"${test[@]}" build-for-testing > "$out/build.log" 2>&1 || { tail -40 "$out/build.log"; exit 1; }
xcrun simctl io "$watch" recordVideo --codec h264 --force "$out/film.mov" 2> "$out/camera.log" &
camera=$!
until grep -q "Recording started" "$out/camera.log"; do sleep 0.05; done
TEST_RUNNER_FILM="$out" "${test[@]}" -only-testing:WatchTests/Film test-without-building > "$out/test.log" 2>&1 || tail -40 "$out/test.log"
kill -INT "$camera"
wait "$camera" || true
rm -rf "$out/build"
