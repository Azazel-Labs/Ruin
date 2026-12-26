# A sample installer

An operating system's installer, on Linux with no desktop: a [Ruin](../../README.md) page that has the whole screen,
the keyboard, the mouse and the touch screen to itself. It asks for a keyboard layout, a disk and a name, and then
installs nothing at all: "Harbor" doesn't exist, the disks are made up, and what it would have done goes in a text file.

![The installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back](installer.webp)

It's two programs, as an installer should be:

- **`installer`** is the page, and runs as an ordinary user. It borrows the screen and keyboard from the system's
  sign-in service, as any user on the console may.
- **`installer-worker`** does the work, and runs as root. It has no page, no fonts, no images and no dependencies in it.
  It listens on a socket that only the installer's group can open, and does one thing: carry out a plan, after checking
  each part of it itself ([`work.rs`](src/work.rs)).

So a mistake in what draws the page isn't root's mistake.

## Look at it on a desktop

```sh
cargo run --bin installer
```

It opens a window, on any system, and with no worker to talk to does the pretend work itself. On Linux it needs the
libraries [the guide](../../docs/guide.md#on-linux-without-a-desktop) names.

## Run it with no desktop

Build both, the worker on its own so that nothing of the page's is in it:

```sh
cargo build --release
cargo build --release --no-default-features --bin installer-worker
```

Then, on a machine with systemd, as root:

```sh
useradd --system --user-group installer
mkdir -p /opt/installer
cp target/release/installer target/release/installer-worker /opt/installer/
cp systemd/*.service /etc/systemd/system/
systemctl daemon-reload
systemctl start installer
```

It takes the first console, in place of its sign-in prompt, until it's finished or stopped. `systemctl enable installer`
starts it with the machine. What it says goes to `journalctl -t installer`.

[`vm/run.sh`](vm/run.sh) does that in a virtual machine, then uses the installer as a person would: it types with a
German keyboard, taps, scrolls, shows another console and comes back, unplugs the screen, and reads what was
"installed". The nightly runs it.

The picture above is made there too: `vm/run.sh ../target/release film.py`, with both programs built as above, films an
installation, and `python ../../scripts/webp-anim.py vm/out/film installer.webp --fps 30` encodes it.
