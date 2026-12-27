# A garden diary for Linux phones

An app for a phone that runs Linux itself, with no Android: what's done today on plot 14, and what happened there. It's
an ordinary program in Ruin's own Linux window. The page is [`page.html`](page.html), and it has the look of the phone
it's on: GNOME's on Phosh, KDE's on Plasma Mobile. What it keeps is [`src/diary.rs`](src/diary.rs).

<img src="diary.webp" width="640" alt="The app on two virtual phones, side by side. On Phosh and on Plasma Mobile a finger opens it from its icon, turns the beans on, and types a note on the phone's keyboard, which comes up under the field and goes away again">

- The phone's own keyboard comes up for a field, for the password too, and the page keeps the field above it.
- Turned on its side, the page has two columns.
- A page that lies still uses no CPU.
- [`org.example.Plot14.desktop`](org.example.Plot14.desktop) gives it a name and an icon among the phone's apps. The file
  is named after the app's id, which the window has too (`Options::app_id`). Phones hide an app whose file doesn't say
  that it fits one: `X-Purism-FormFactor=Workstation;Mobile;`.

`cargo run`, in this folder, opens it in a window on a Linux PC.

## On a phone

On the phone itself, or on a PC with the same kind of processor and system, `cargo build --release` makes it. Then copy
three files:

```sh
sudo cp target/release/plot14 /usr/bin/
sudo cp org.example.Plot14.desktop /usr/share/applications/
sudo cp org.example.Plot14.svg /usr/share/icons/hicolor/scalable/apps/
```

Nura (postmarketOS before) is made of Alpine, whose C library is musl. Rust puts musl into the program unless it's told
not to, and a program like that can't open the system's libraries for windows, so build it with:

```sh
RUSTFLAGS="-C target-feature=-crt-static" cargo build --release
```

Without `gpu`, one of the sample's own features, the program has no wgpu in it and draws on the CPU alone.

## On a virtual phone

[`vm/run.sh`](vm/run.sh) downloads Nura (about 2 GB), starts it in QEMU with a phone's screen, and
[`vm/test.py`](vm/test.py) uses the app there with a finger. It runs every night, on both:

```sh
docker run --rm -v "$PWD/../..:/ruin" -w /ruin/examples/linux-phone -e RUSTFLAGS="-C target-feature=-crt-static" \
  rust:alpine sh -c "apk add -q build-base && cargo build"
vm/run.sh phosh
vm/run.sh plasma-mobile
```

`cargo xtask sdks install linux-phone --extras`, in Ruin's folder, says what else that needs. What the screen showed is in
`vm/out`. [`vm/film.py`](vm/film.py) films it for the animation above.

A virtual phone has no GPU, so there the CPU has drawn every page. Nobody has tried it on a real phone yet, nor on Ubuntu
Touch or Sailfish OS, whose keyboards may talk to apps another way.
