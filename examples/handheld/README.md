# A sample game launcher for retro handhelds

The menu of a Linux handheld such as Anbernic's, as a [Ruin](../../README.md) page: a row of games for each system,
played with the buttons. It finds your own games in a folder, and five small ones are built in, so there's something to
play at once.

![The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it](handheld.webp)

- **It needs no desktop and no GPU.** These handhelds have a small ARM processor, a screen of 640 by 480 or so, and a
  system with no X11 or Wayland and often an old kernel. The launcher draws on the processor and writes only what
  changed to the kernel's framebuffer, `/dev/fb0`. Where there is a desktop, it opens a window.
- **A is the button that says A.** Handhelds have A to the right, as Nintendo does, and an Xbox controller has it below.
  The page shows the buttons of whichever you're using, and says yes to the right one ([`read.rs`](src/pads/read.rs)).
- **The game has the memory to itself.** The menu is a process of its own, which ends when you pick a game and starts
  again after it, where it was ([`main.rs`](src/main.rs)).
- **It's still when you are.** Nothing's drawn until you press a button, and it takes less than 1% of one processor.
- **It fits.** The same page has been laid out for 480 by 320, 640 by 480, 720 by 480, 720 by 720 and larger ones.

## Look at it on a computer

```sh
cargo run --release
```

It opens a window, on any system. A gamepad works, and so do the arrow keys, Enter, Q and E for the shoulder buttons, and
Escape for Start. `cargo run --release -- ROMS` shows the games in a folder.

## Put it on a handheld

A program needs the C library it was built with or a newer one, so build it on something old. On a 64-bit ARM Linux
computer with Docker, from Ruin's folder:

```sh
docker run --rm -v "$PWD:/ruin" -w /ruin/examples/handheld ubuntu:20.04 bash -c '
  export DEBIAN_FRONTEND=noninteractive
  apt-get update && apt-get install -y curl gcc pkg-config libudev-dev
  curl https://sh.rustup.rs -sSf | sh -s -- -y && . ~/.cargo/env
  cargo build --release --no-default-features'
```

Then copy `target/release/handheld` to the handheld's memory card, and beside it a script for its own menu to run, in
the folder where that keeps apps or ports:

```sh
#!/bin/sh
cd "$(dirname "$0")"
./handheld /mnt/mmc/Roms
```

It reads the folders handhelds already have, one for each system, with a picture for a game in `Imgs/` or `images/`:

```text
Roms/GBA/Some Game.gba
Roms/GBA/Imgs/Some Game.png
Roms/Ports/Another Game.sh
Roms/commands.txt
```

A `.sh` runs by itself. `commands.txt` says what runs the rest, a line for each system, with `{}` for the game:

```text
GBA = retroarch -L /path/to/mgba_libretro.so {}
```

If the screen stays black, start it over SSH: it says what's missing. `FRAMEBUFFER=/dev/fb1` picks another screen.

## Where it has run

In a virtual machine with a handheld's kind of processor (a Cortex-A53), a screen of 640 by 480, and a made-up gamepad
with the name and button codes of Anbernic's. The nightly plays it there: every button, a game from the folder, and
another gamepad plugged in. **It hasn't run on a real handheld yet.** If you have one,
[say how it went](https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml).

[`vm/run.sh`](vm/run.sh) does it on your computer, once the launcher's built with `--release`. The picture above is made
there too: `vm/run.sh ../target/release/handheld film.py` films it, and
`python ../../scripts/webp-anim.py vm/out/film handheld.webp --fps 30 --lossless` encodes it.
