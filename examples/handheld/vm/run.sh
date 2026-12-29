#!/usr/bin/env bash
# Plays the launcher in a virtual machine: Debian with no desktop on a handheld's screen of 640 by 480, with an Anbernic
# handheld's buttons, and test.py pressing them, or the script given second. The program must be built already, for this
# computer's kind of processor, in ../target/release/handheld or the place given first. On an ARM computer the machine
# has a handheld's own kind of processor, a Cortex-A53, which QEMU stands in for: slow, but the same instructions.
# It needs python3-pil, qemu-utils, cloud-image-utils, and qemu-system-x86 with ovmf or qemu-system-arm with
# qemu-efi-aarch64. What it saw goes in out/.
set -euo pipefail
cd "$(dirname "$0")"
export PROGRAM="${1:-../target/release/handheld}"
mkdir -p out
case "$(uname -m)" in
  aarch64) image=debian-13-generic-arm64.qcow2 ;;
  *) image=debian-13-generic-amd64.qcow2 ;;
esac
if [ ! -f "out/$image" ]; then
  curl -fsSL --retry 3 -o out/debian.part "https://cloud.debian.org/images/cloud/trixie/latest/$image"
  mv out/debian.part "out/$image"
fi
rm -f out/disk.qcow2 out/key out/key.pub
qemu-img create -q -f qcow2 -b "$image" -F qcow2 out/disk.qcow2 8G
ssh-keygen -q -t ed25519 -N '' -C test -f out/key
sed "s|@KEY@|$(cat out/key.pub)|" user-data > out/user-data
cloud-localds out/seed.img out/user-data
exec python3 "${2:-test.py}"
