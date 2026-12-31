#!/usr/bin/env bash
# Runs Plot 14 on a Linux phone's system in a virtual machine (it installs nothing): Nura (postmarketOS before) with
# Phosh, or with Plasma Mobile, on a virtual phone's screen, and test.py using it with a finger, or the script given
# third. The program must be built already for musl, in ../target/debug or at the path given second.
# It needs qemu-system-x86, qemu-utils, ovmf, xz-utils, python3-pil and sudo, to write in the system's disk.
# What it saw goes in out/.
#   ./run.sh phosh|plasma-mobile [PROGRAM] [SCRIPT]
set -euo pipefail
cd "$(dirname "$0")"
export PHONE="${1:-phosh}" PROGRAM="${2:-../target/debug/plot14}"
mkdir -p out
[ -f out/key ] || ssh-keygen -q -t ed25519 -N '' -C test -f out/key
if [ ! -f "out/$PHONE.img" ]; then
  # Only the last two weeks' are kept, so the list says which there is.
  read -r url sum < <(curl -fsSL --retry 3 https://images.nura.eco/bpo/index.json | python3 -c '
import json, sys
releases = {r["name"]: r for r in json.load(sys.stdin)["releases"]}
newest = releases[max(name for name in releases if name.startswith("v"))]
of = lambda things, name: next(t for t in things if t["name"] == name)
image = max(of(of(newest["devices"], "generic-x86_64")["interfaces"], sys.argv[1])["images"], key=lambda i: i["timestamp"])
print(image["url"], image["sha256"])' "$PHONE")
  echo "$url"
  curl -fsSL --retry 3 -o "out/$PHONE.xz" "$url"
  echo "$sum  out/$PHONE.xz" | sha256sum -c --quiet
  xz -dc -T0 "out/$PHONE.xz" > "out/$PHONE.part"
  rm "out/$PHONE.xz"
  truncate -s 9G "out/$PHONE.part"
  sudo ./prepare.sh "out/$PHONE.part"
  mv "out/$PHONE.part" "out/$PHONE.img"
fi
qemu-img create -q -f qcow2 -b "$PHONE.img" -F raw out/disk.qcow2
cp /usr/share/OVMF/OVMF_VARS_4M.fd out/uefi.fd
exec python3 "${3:-test.py}"
