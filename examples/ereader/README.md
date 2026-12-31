# Ruin on an e-reader

A reading app for the [reMarkable](https://remarkable.com) and Kobo's newer e-readers, written in HTML and CSS
([`page.html`](page.html)): a shelf, four very short books, and letters as large as you like. There's no browser and no
GPU: Ruin draws the page on the processor, in the screen's 16 grays.

![A finger opens a book from the shelf, turns its pages, makes the letters larger from a menu and goes back to the shelf, with one flash along the way that clears the ghosts](reading.webp)

**It hasn't run on a real e-reader yet.** The animation is what the app showed on an emulated reMarkable 2 with its maker's
own system. An emulator has no ink, so how fast the ink moves in it is a guess. The Kobo part has no emulator to run in:
[it has only been compiled](#where-it-has-run).

- **A book is one long row of columns.** `columns: 1` with a set height makes a new column past the side whenever one is
  full, which is a page. Turning it is a scroll by one column ([`reader.rs`](src/reader.rs)). `orphans`, `widows` and
  `break-after` keep lines and breaks where a printer would.
- **Three refreshes.** A button answers in black and white within about a tenth of a second and gets its grays after. A
  page takes any of 16 grays, slower and with no flash. About every sixth page flashes, which clears the ghosts of the
  others, and never while you press something ([`ink.rs`](src/ink.rs)).
- **Only what changed moves.** The app compares the new picture with what's on the screen, dot by dot.
- **It sleeps.** Nothing runs until the next finger.
- **It keeps your place,** by paragraph, so it's still right when the letters are larger.
- **No `unsafe`.** [libremarkable](https://github.com/canselcik/libremarkable) and
  [mezzotint](https://github.com/ophymx/mezzotint) make the calls to the screens, and
  [evdev](https://github.com/emberian/evdev) reads the fingers.

## Look at it on a computer

```sh
cargo run --release
```

It opens a window, on any system. Click a book, then the right or left of the page to turn it, and the middle for the menu.
The arrow keys turn it too.

## Put it on a reMarkable

It takes a computer with Docker. From Ruin's folder:

```sh
docker run --rm -v "$PWD:/ruin" -w /ruin/examples/ereader ubuntu:20.04 bash -c '
  apt-get update && apt-get install -y curl gcc gcc-arm-linux-gnueabihf libc6-dev-armhf-cross
  curl https://sh.rustup.rs -sSf | sh -s -- -y -t armv7-unknown-linux-gnueabihf && . ~/.cargo/env
  CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc \
    cargo build --release --no-default-features --target armv7-unknown-linux-gnueabihf'
scp examples/ereader/target/armv7-unknown-linux-gnueabihf/release/ereader root@10.11.99.1:
```

The reMarkable 1 lets a program draw on its screen. The reMarkable 2 needs [rm2fb](https://github.com/timower/rM2-stuff),
which supports only some versions of its system: check that yours is among them before you install it. Then, over `ssh`,
put the reMarkable's own app away, and start this one:

```sh
systemctl stop xochitl
./ereader                                             # reMarkable 1
LD_PRELOAD=/opt/lib/librm2fb_client.so.1 ./ereader    # reMarkable 2
systemctl start xochitl
```

The Paper Pro has another screen, which the app doesn't know.

## Put it on a Kobo

It's built the same way, and knows the screens of the ones with a MediaTek chip: the Clara BW, Clara Colour, Libra Colour and
Elipsa 2E. Start it from a shell on the Kobo, with Kobo's own app stopped, or both draw on the one screen. On others it says
that it doesn't know their screen, and ends.

## Where it has run

| | |
|---|---|
| reMarkable 2 | Emulated, with its own system. The nightly reads a book there by touch and checks each refresh the screen is told to do ([`check.py`](remarkable/check.py)), on nights when the emulator can be built: that takes downloads from reMarkable and others. |
| reMarkable 1 | Not at all. It takes the same calls as the second one's rm2fb. |
| Kobo | Not at all: it's compiled, and its page is tested on a pretend screen of a Clara's and a Libra's size. How its touch panel lies is from [kobo-core](https://github.com/Nayeem170/kobo-core). |

If you have one, [say how it went](https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml).

`cargo test` reads the books on that pretend screen, and compares every dot with a page that was drawn afresh. To run the
emulator yourself, on Linux with Docker and Python's Pillow, build the program as above, and then:

```sh
bash examples/ereader/remarkable/image.sh
python3 examples/ereader/remarkable/check.py
```

[rM-docker](https://github.com/timower/rM-docker) downloads reMarkable's system from reMarkable. The animation is
[`film.py`](remarkable/film.py)'s.

## How it's made

| | |
|---|---|
| [`page.html`](page.html) | The shelf, a book's page and the menu. |
| [`reader.rs`](src/reader.rs) | The app: which book, which page, how large. |
| [`ink.rs`](src/ink.rs) | Which refresh the screen gets, and where. |
| [`show.rs`](src/show.rs) | Lays the page out, draws it, and waits for a finger. |
| [`device/`](src/device) | The reMarkable's and Kobo's screens, and the touch panel. |

The books are made up, and so are the people who wrote them.
