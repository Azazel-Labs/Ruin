# Ruin before the operating system

An experiment: a boot menu in HTML and CSS ([`src/menu.html`](src/menu.html)), drawn by a PC's firmware before any
operating system starts. The whole of Ruin runs there, unchanged: it reads the page, lays it out for the screen it finds and
draws it on the processor. It has only run in an emulator, never on a real PC.

![The menu, in the emulator, with Secure Boot on](menu.png)

It lists the systems it finds on the disks, starts the one picked, and can restart, shut down or open the firmware's
settings. [`src/menu.rs`](src/menu.rs) is the menu, and [`src/firmware.rs`](src/firmware.rs) has the firmware's screen, keys,
mouse and disks, through the [uefi](https://crates.io/crates/uefi) crate. There's no `unsafe` code here.

## What was measured

In QEMU with KVM on GitHub's machines (run 51677366320), one processor core, a program of 7.6 MB. "Moving" is the middle
and the slowest of 44 frames as the focus moves between cards, each with a shadow.

| Screen | First picture | Moving | Moving, with Rust's own target |
|---|---|---|---|
| 1280 × 800 | 34 ms | 10 ms, 30 ms | 201 ms, 526 ms |
| 1920 × 1080 | 74 ms | 18 ms, 58 ms | 355 ms, 1029 ms |
| 3840 × 2160 | 277 ms | 69 ms, 266 ms | 1386 ms, 4079 ms |

The menu shows 56 ms after the firmware starts it. Rust's own target, `x86_64-unknown-uefi`, does floating point in software,
which makes Ruin about twenty times slower. [`x86_64-uefi-sse2.json`](x86_64-uefi-sse2.json) is that target with the
processor's own, and needs switches Rust hasn't finished (`RUSTC_BOOTSTRAP=1`, `-Zbuild-std`).

## What isn't there

- It hasn't started on a real PC. It opens the screen for itself alone, which Slint's UEFI demo says doesn't work on real
  hardware; the other way is an `unsafe` function of the uefi crate.
- The mouse is untested, as the emulator's firmware has no driver for one, and no pointer is drawn.
- It looks for systems at a few known places. It doesn't read the firmware's own list, and Windows is untested.
- Between looks at the keys it waits with the processor busy. Sleeping until a set time needs an `unsafe` function too.
- Rust's clock panics there on a PC that doesn't state its counter's speed, so the frame history is off.

## Running it

[`.github/workflows/uefi.yml`](../../.github/workflows/uefi.yml) builds it both ways, makes a disk with a small Linux on it
([`emulator/disk.sh`](emulator/disk.sh)) and uses the menu ([`emulator/run.py`](emulator/run.py)), with Secure Boot off and
on. To only see the page, on any computer: `cargo run --release -- menu.png 1920 1080`.
