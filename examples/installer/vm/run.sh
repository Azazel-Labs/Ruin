#!/usr/bin/env bash
# Installs Harbor in a virtual machine (it installs nothing): Debian with no desktop, a virtual screen, keyboard, mouse
# and touch screen, and test.py using them, or the script given second. The two programs must be built already, in
# ../target/debug or the folder given first. It needs qemu-system-x86, qemu-utils, cloud-image-utils and python3-pil.
# What it saw goes in out/.
set -euo pipefail
cd "$(dirname "$0")"
export PROGRAMS="${1:-../target/debug}"
mkdir -p out
if [ ! -f out/debian.qcow2 ]; then
  curl -fsSL --retry 3 -o out/debian.part https://cloud.debian.org/images/cloud/trixie/latest/debian-13-generic-amd64.qcow2
  mv out/debian.part out/debian.qcow2
fi
rm -f out/disk.qcow2 out/key out/key.pub
qemu-img create -q -f qcow2 -b debian.qcow2 -F qcow2 out/disk.qcow2 8G
ssh-keygen -q -t ed25519 -N '' -C test -f out/key
sed "s|@KEY@|$(cat out/key.pub)|" user-data > out/user-data
cloud-localds out/seed.img out/user-data
exec python3 "${2:-test.py}"
