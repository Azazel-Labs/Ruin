#!/usr/bin/env bash
# Makes the emulator's disk: the menu, and systems for it to start. usage: disk.sh menu.efi disk.img
set -euo pipefail
menu=$1 disk=$2
work=$(mktemp -d)

# A Linux that says hello: Ubuntu's kernel and a shell script, in one file that a PC's firmware can start.
kernel=$(apt-cache depends linux-image-generic | sed -n 's/.*Depends: \(linux-image-[0-9].*-generic\)/\1/p' | head -1)
(cd "$work" && apt-get download "$kernel" && dpkg-deb -x linux-image-*.deb kernel)
mkdir -p "$work/root/bin"
cp /bin/busybox "$work/root/bin/"
cat > "$work/root/init" <<'I'
#!/bin/busybox sh
/bin/busybox mkdir -p /proc /dev
/bin/busybox mount -t proc none /proc
/bin/busybox mount -t devtmpfs none /dev
for to in /dev/tty0 /dev/ttyS0; do
  { echo; echo "Hello from Linux, started by the menu."; /bin/busybox cat /proc/version /proc/cmdline; } > $to
done
exec /bin/busybox sleep 1000
I
chmod +x "$work/root/init"
(cd "$work/root" && find . | cpio -o -H newc --quiet | gzip) > "$work/initrd"
linux() {
  ukify build --linux="$(echo "$work"/kernel/boot/vmlinuz-*)" --initrd="$work/initrd" --cmdline="$2" --output="$work/$1.efi"
}
linux "Tiny Linux" "console=tty0 console=ttyS0 quiet"
linux "Tiny Linux, talkative" "console=ttyS0 console=tty0"
cp "$menu" "$work/menu.efi"
if [ -n "${SIGN_KEY:-}" ]; then
  for f in "$work"/*.efi; do sbsign --key "$SIGN_KEY" --cert "$SIGN_CERT" --output "$f" "$f"; done
fi

truncate -s 256M "$disk"
mformat -i "$disk" -F ::
mmd -i "$disk" ::/EFI ::/EFI/BOOT ::/EFI/Linux ::/EFI/tools
mcopy -i "$disk" "$work/menu.efi" ::/EFI/BOOT/BOOTX64.EFI
mcopy -i "$disk" "$work"/Tiny*.efi ::/EFI/Linux/
mcopy -i "$disk" /usr/share/efi-shell-x64/shellx64.efi ::/EFI/tools/shellx64.efi
