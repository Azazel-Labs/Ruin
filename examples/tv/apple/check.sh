#!/usr/bin/env bash
# Uses the sample in the newest Apple TV simulator of this Mac with a remote's buttons (Remote.swift), on a Mac with
# Xcode and XcodeGen. A picture of each step goes to out/pictures. With `film`, it films a tour of it instead, as
# out/film.mp4.
set -euo pipefail
cd "$(dirname "$0")"
film=${1:-}
[ -n "$film" ] || rm -rf out
mkdir -p out
tv=$(xcrun simctl list devices available -j | python3 -c '
import json, re, sys
# The CPU draws in the simulator, so a film is smoother at 1080p.
film = sys.argv[1:] == ["film"]
found = {k: v for k, v in json.load(sys.stdin)["devices"].items() if "tvOS" in k and v}
newest = max(found, key=lambda k: [int(n) for n in re.findall("[0-9]+", k)])
tv = max(found[newest], key=lambda tv: film and "1080p" in tv["name"])
print(newest, tv["name"], file=sys.stderr)
print(tv["udid"])' $film)
xcrun simctl boot "$tv" || true
xcrun simctl bootstatus "$tv" -b
if [ -n "$film" ]; then
  # `--run` opens it on the first TV that runs, which may be another.
  # The path it says is from the repository's root.
  (cd ../../.. && app=$(cargo xtask ios examples/tv | tail -1) && xcrun simctl install "$tv" "$app")
else
  (cd ../../.. && cargo xtask ios --run examples/tv)
  # Again, for what it says: whether the GPU draws it or the CPU.
  xcrun simctl launch --terminate-running-process --stderr="$PWD/out/app.log" "$tv" labs.azazel.ruin.lamplight || true
  sleep 10
  cat out/app.log || true
fi
xcodegen generate
if [ -n "$film" ]; then
  # Xcode records the test (project.yml), as `simctl io recordVideo` never begins on a TV.
  rm -rf out/film out/film.xcresult
  status=0
  xcodebuild test -project Remote.xcodeproj -scheme Film -destination "id=$tv" -derivedDataPath out/build \
    -only-testing:Remote/Film -resultBundlePath out/film.xcresult > out/film.log 2>&1 || status=$?
  grep -E "error:|Test Case|\*\* TEST" out/film.log || tail -60 out/film.log
  [ "$status" = 0 ] || exit "$status"
  xcrun xcresulttool export attachments --path out/film.xcresult --output-path out/film
  mv out/film/*.mp4 out/film.mp4
  exit
fi
status=0
xcodebuild test -project Remote.xcodeproj -scheme Remote -destination "id=$tv" -derivedDataPath out/build \
  -only-testing:Remote/Remote -resultBundlePath out/remote.xcresult > out/test.log 2>&1 || status=$?
grep -E "error:|Test Case|\*\* TEST" out/test.log || tail -60 out/test.log
xcrun xcresulttool export attachments --path out/remote.xcresult --output-path out/pictures || true
if [ "$status" != 0 ]; then
  xcrun simctl spawn "$tv" log show --last 5m --style compact --predicate 'process == "lamplight"' | tail -60 || true
  for report in ~/Library/Logs/DiagnosticReports/lamplight*; do [ -e "$report" ] && head -c 6000 "$report"; done
fi
exit "$status"
