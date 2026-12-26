#!/usr/bin/env bash
# Builds target/LanternBay.pdx, which runs in the Playdate simulator on this computer and on a Playdate. Needs Panic's
# SDK, at PLAYDATE_SDK_PATH or where its installer puts it.
set -euo pipefail
cd "$(dirname "$0")"
case "$(uname -s)" in
  Darwin) sdk="$HOME/Developer/PlaydateSDK" library=liblantern_bay.dylib pdex=pdex.dylib ;;
  Linux) sdk="$HOME/PlaydateSDK" library=liblantern_bay.so pdex=pdex.so ;;
  *) sdk="$USERPROFILE/Documents/PlaydateSDK" library=lantern_bay.dll pdex=pdex.dll ;;
esac
sdk=${PLAYDATE_SDK_PATH:-$sdk}
[ -d "$sdk/bin" ] || { echo "no Playdate SDK in $sdk: get it from play.date/dev, or set PLAYDATE_SDK_PATH"; exit 1; }
# crankstart uses features Rust hasn't finished.
RUSTC_BOOTSTRAP=1 cargo build --locked --release -p lantern_bay
./device.sh
cp "target/release/$library" "Source/$pdex"
cp target/pdex.elf Source/pdex.elf
"$sdk/bin/pdc" -sdkpath "$sdk" Source target/LanternBay.pdx
echo "target/LanternBay.pdx"
