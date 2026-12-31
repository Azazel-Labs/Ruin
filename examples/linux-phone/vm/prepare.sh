#!/usr/bin/env bash
# Writes in the disk of a phone's system what lets test.py in: its key for SSH, and a user who's signed in by themself
# to a screen that stays on. For run.sh, as root.
set -euo pipefail
disk=$(losetup -fP --show "$1")
root=$(mktemp -d)
trap 'umount "$root/boot" "$root" 2>/dev/null; losetup -d "$disk"; rmdir "$root"' EXIT
mount "${disk}p2" "$root"
mount "${disk}p1" "$root/boot"
sed -i 's/ quiet splash/ console=tty0 console=ttyS0/' "$root"/boot/loader/entries/*.conf

install -d -m 700 "$root/root/.ssh"
install -m 600 out/key.pub "$root/root/.ssh/authorized_keys"
echo 'PermitRootLogin prohibit-password' > "$root/etc/ssh/sshd_config.d/10-test.conf"
install -d "$root/etc/systemd/system/multi-user.target.wants"
ln -sf /usr/lib/systemd/system/sshd.service "$root/etc/systemd/system/multi-user.target.wants/sshd.service"

# Phosh, which has a screen to sign in on.
greeter="$root/etc/phrog/greetd-config.toml"
if [ -f "$greeter" ]; then
  # Drawn on one thread, as this has no GPU: a picture is shown before other threads are done with it.
  printf '\n[initial_session]\ncommand = "systemd-cat env LP_NUM_THREADS=0 phosh-session"\nuser = "user"\n' >> "$greeter"
  rm -f "$root/etc/xdg/autostart/mobi.phosh.PhoshTour-first-login.desktop"
else
  # Plasma Mobile, which hasn't.
  settings="$root/home/user/.config"
  install -d -o 10000 -g 10000 "$settings"
  printf '[%s]\n%s\n\n' 'AC][Display' 'DimDisplayWhenIdle=false
TurnOffDisplayWhenIdle=false' 'AC][SuspendAndShutdown' 'AutoSuspendAction=0' 'Battery][Display' \
    'TurnOffDisplayWhenIdle=false' > "$settings/powerdevilrc"
  printf '[Daemon]\nAutolock=false\nLockOnResume=false\nTimeout=0\n' > "$settings/kscreenlockerrc"
  chown 10000:10000 "$settings/powerdevilrc" "$settings/kscreenlockerrc"
fi
