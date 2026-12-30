#!/usr/bin/env bash
# The last part of build.sh, given the SDK's folder: puts the program, openfpgaOS and what the Pocket asks about a core in
# out/card. The SDK's bank of instruments stays out, as the menu plays no music.
set -euo pipefail
cd "$(dirname "$0")"
sdk=$1
name="Lantern Bay" short=LanternBay author=AzazelLabs platform=lanternbay app=lantern-bay
# Which of openfpgaOS's chips: they differ in what their graphics half draws, which this menu does without.
bitstream=${BITSTREAM:-os25}
core=out/card/Cores/$author.$short assets=out/card/Assets/$platform
rm -rf out/card
mkdir -p "$core" "$assets/common" "$assets/$author.$short" out/card/Platforms

# A set of files that belong together: any other mix of them doesn't start.
runtime() {
  local sum
  sum=$(md5sum <"$sdk/runtime/pocket/$1")
  grep -q "^${sum%% *}  ./pocket/$1" "$sdk/runtime/MANIFEST" || { echo "the SDK's $1 isn't the one its MANIFEST has" >&2; exit 1; }
  cp "$sdk/runtime/pocket/$1" "$2"
}
runtime "$bitstream.rbf_r" "$core/"
runtime loader.bin "$core/"
runtime os.bin "$assets/common/"

fill() {
  sed -e "s/{{NAME}}/$name/g; s/{{SHORT}}/$short/g; s/{{AUTHOR}}/$author/g; s/{{PLATFORM}}/$platform/g" \
    -e "s/{{BITSTREAM}}/$bitstream/g; s/{{VERSION}}/1.0.0/g; s/{{DATE}}/$(date +%F)/g; s/{{YEAR}}/$(date +%Y)/g" \
    "$sdk/src/sdk/platforms/pocket/templates/$1" >"$2"
}
for file in core data input interact video audio variants; do
  fill $file.json "$core/$file.json"
done
fill platform.json "out/card/Platforms/$platform.json"

cp out/$app.elf "$assets/common/"
printf '[os]\nELF=%s.elf\nARGS=\nVARIANT=%s\n' $app "$bitstream" >"$assets/common/$app.ini"
cat >"$assets/$author.$short/$name.json" <<JSON
{
    "instance": {
        "magic": "APF_VER_1",
        "data_slots": [
            { "id": 1, "filename": "os.bin" },
            { "id": 2, "filename": "$app.ini" },
            { "id": 3, "filename": "$app.elf" }
        ]
    }
}
JSON
find out/card -type f | sort
