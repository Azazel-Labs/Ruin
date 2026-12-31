# A world clock for Apple Watch

[The Wear OS sample](../wear)'s page on Apple Watch, in a small Swift app. Apple Watch gives apps no Metal, so Ruin's CPU
renderer draws the page into an image, and SwiftUI shows it.

<img src="clock.webp" width="300" alt="The app in the simulator: the crown scrolls from the time down to Sydney, a finger taps it, the crown goes back up to the time, which has Sydney's under it, and a tap on it picks 24 hours">

- [`App/RuinPage.swift`](App/RuinPage.swift) is the part to copy into an app of your own: it draws a page through
  [Ruin's C API](../../crates/ruin-capi/include/ruin.h), only when it changed, and gives it fingers and the crown.
- [`RuinElement.swift`](../../crates/ruin-capi/bindings/swift/Sources/Ruin/RuinElement.swift) is
  [an element of a page in Swift](../../docs/swift.md), which the clock changes the page with. Copy it too.
- [`App/Clock.swift`](App/Clock.swift) is the clock, and [`App/WorldClock.swift`](App/WorldClock.swift) the app around it.
- When the watch dims its screen, the page takes its `@media (update: slow)` look and is drawn once a minute.

You need a Mac with Xcode 26, and Rust 1.95 or later with its targets for the watch:

```sh
rustup target add aarch64-apple-watchos aarch64-apple-watchos-sim
```

Open `WorldClock.xcodeproj` and run it: a build phase, `build-ruin.sh`, builds Ruin. To run it on a watch, choose your
team under Signing. It's for 64-bit watches (Series 9, Ultra 2 and later): Rust has no ready-made library for the older
ones.

Nobody has tried it on a real watch yet.

The animation is [`film.sh`](film.sh)'s, made into a clip by [`cut.py`](cut.py).
