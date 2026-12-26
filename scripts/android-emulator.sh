#!/usr/bin/env bash
# Starts an Android emulator that exists already, with no window, and waits until it has booted:
#
#     bash scripts/android-emulator.sh NAME [the emulator's own options...]
#
# Now and then an emulator on GitHub's machines never answers: adb calls it offline for as long as it runs. So one that
# hasn't booted in six minutes is stopped and started again, wiped, three times in all. What it said is in emulator.log.
set -euo pipefail

name=$1
shift
adb="$ANDROID_HOME/platform-tools/adb"
avd="${ANDROID_AVD_HOME:-$HOME/.android/avd}/$name.avd"
wipe=()

for try in 1 2 3; do
  nohup "$ANDROID_HOME/emulator/emulator" -avd "$name" -no-window -no-audio -no-boot-anim -no-snapshot \
    -gpu swiftshader_indirect "$@" "${wipe[@]}" >> emulator.log 2>&1 &
  emulator=$!
  began=$SECONDS
  while [ $((SECONDS - began)) -lt 360 ]; do
    if [ "$(timeout 20 "$adb" shell getprop sys.boot_completed 2> /dev/null | tr -d '\r')" = 1 ]; then
      echo "$name booted in $((SECONDS - began)) s, on try $try"
      exit 0
    fi
    # An emulator that ended by itself won't boot.
    kill -0 "$emulator" 2> /dev/null || break
    # The connection drops now and then while it starts.
    timeout 20 "$adb" reconnect offline > /dev/null 2>&1 || true
    sleep 5
  done
  echo "$name hadn't booted after $((SECONDS - began)) s, on try $try:"
  timeout 20 "$adb" devices -l || true
  kill "$emulator" 2> /dev/null || true
  for _ in $(seq 20); do
    kill -0 "$emulator" 2> /dev/null || break
    sleep 1
  done
  kill -9 "$emulator" 2> /dev/null || true
  timeout 20 "$adb" kill-server || true
  rm -rf "$avd"/*.lock
  wipe=(-wipe-data)
done
exit 1
