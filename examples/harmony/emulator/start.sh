#!/usr/bin/env bash
# Starts Oniro's emulator of OpenHarmony with no window, as a phone that's just been unpacked, and stays until it's closed:
#
#     start.sh FOLDER     where the emulator's images are: `cargo xtask sdks` says where it put oniro-emulator
#
# Only this computer reaches it: hdc at 127.0.0.1:55555, and its screen by VNC at 127.0.0.1:5977. What it keeps goes in
# examples/harmony/target/emulator, a gigabyte or so, and starts anew each time. It needs QEMU on the PATH, and a
# processor's help: KVM on Linux, the Windows Hypervisor Platform on Windows.
set -euo pipefail
images=$(cd "$1" && pwd)
mkdir -p "$(dirname "$0")/../target/emulator"
cd "$(dirname "$0")/../target/emulator"
case "$(uname -s)" in
  Linux) fast=(-accel kvm -cpu host) ;;
  MINGW* | MSYS*)
    images=$(cygpath -m "$images")
    # Windows's hypervisor doesn't pass on all of `host`.
    fast=(-accel whpx -cpu qemu64,+ssse3,+sse4.1,+sse4.2,+popcnt,+cx16,+xsave,+avx,+avx2,+fma,+f16c,+bmi1,+bmi2,+movbe,+abm)
    ;;
  *) echo "it has run on Linux and Windows alone" >&2; exit 1 ;;
esac
drives=()
for name in updater system vendor userdata; do
  if [[ $name == system || $name == vendor ]]; then
    file="$images/$name.img,format=raw,readonly=on"
  else
    rm -f "$name.qcow2"
    qemu-img create -q -f qcow2 -F raw -b "$images/$name.img" "$name.qcow2"
    file="$name.qcow2,format=qcow2"
  fi
  # The system knows them by their order.
  drives+=(-drive "if=none,id=$name,file=$file" -device "virtio-blk-pci,drive=$name")
done
mount() { echo "ohos.required_mount.$1=/dev/block/$2@$3"; }
# It waits this many times longer than a phone before it takes something for stuck.
slow=4
exec qemu-system-x86_64 -name ruin-harmony -machine q35 "${fast[@]}" -smp 4 -m 4096M -nographic -monitor none \
  -vga none -device virtio-gpu-pci,xres=720,yres=1440,max_outputs=1,addr=08.0 -display vnc=127.0.0.1:77 \
  -device virtio-tablet-pci -rtc base=utc,clock=host -serial file:serial.log "${drives[@]}" \
  -netdev user,id=net0,hostfwd=tcp:127.0.0.1:55555-:55555 -device virtio-net-pci,netdev=net0,romfile= \
  -kernel "$images/bzImage" -initrd "$images/ramdisk.img" -append "ip=dhcp loglevel=4 video=Virtual-1:720x1440 \
console=ttyS0,115200 panic=5 init=init root=/dev/ram0 rw ohos.boot.hardware=emulator ohos.boot.timeout_ratio=$slow \
ohos.boot.appfreeze_ratio=${slow}000 vivid.node_types=0x1 vivid.num_inputs=1 \
$(mount system vdb /usr@ext4@ro,barrier=1@wait,required) $(mount vendor vdc /vendor@ext4@ro,barrier=1@wait,required) \
$(mount misc vda /misc@none@none=@wait,required)"
