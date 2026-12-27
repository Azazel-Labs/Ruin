# A world clock for Wear OS

A watch app drawn by Ruin: the time here, and in ten cities under it. The page is [`page.html`](page.html), the clock is
[`src/clock.rs`](src/clock.rs), and [`src/lib.rs`](src/lib.rs) is all there is to the app around them.

<img src="clock.webp" width="300" alt="The app in the emulator: the crown scrolls from the time down to Tokyo, a finger taps it, the crown goes back up to the time, which has Tokyo's under it, a tap on it picks 24 hours, and the screen dims to outlines on black">

- The crown or bezel scrolls it, as a finger does. A mark slides along the screen's edge to say where the list is.
- Tap a city to keep it under the time. Tap the time for 12 or 24 hours.
- While nobody uses the watch, its screen dims and the page is outlines on black (`@media (update: slow)`).
- It draws when the minute turns or it's touched, and not in between.

You need the Android SDK and NDK, which [`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets with `install wear`;
add `--extras` for an emulator. With a watch or an emulator connected:

```sh
rustup target add armv7-linux-androideabi     # many watches; aarch64-linux-android for 64-bit ones
cargo xtask android --run examples/wear       # and x86_64-linux-android for the emulator on a PC
```

`cargo test`, in this folder, runs its page on a PC and leaves pictures of it in `target/tmp`.
`emulator/check.py` runs the app in the emulator and checks what a watch does to it, and
[`emulator/film.py`](emulator/film.py) films it for the animation above.

It needs Wear OS 3 or later, and stays on the dimmed screen from Wear OS 6 on. Nobody has tried it on a real watch yet.
