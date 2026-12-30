# Lamplight, an app for a TV

What's on, in rows, and a player, for Android TV, Google TV and Apple TV, drawn by Ruin and used from the couch with a
remote. The page is [`page.html`](page.html), what the keys do is [`src/tv.rs`](src/tv.rs), and [`src/lib.rs`](src/lib.rs)
is all there is to the app around them on Android. The shows are made up, and drawn in SVG: what plays is their pictures, moving by CSS.

<img src="lamplight.webp" width="960" alt="The app in Google's TV emulator: the remote goes along two rows of shows, with a large picture and the story of each above them, then plays one, winds it forward, pauses it and goes back">

- The arrows go along the rows, and each row stays where it was left. The middle button plays a show.
- While it plays, the middle button or play/pause stops it and goes on, the arrows go 10 seconds back or on, and rewind
  and fast forward go a minute. The controls go away by themselves.
- A swipe on the remote of an Apple TV goes along the rows and between them, and on for a while when it's flicked. The
  show with the focus leans the way the finger goes. While a show is paused, a swipe winds it, and so does a finger
  going round the edge.
- Back leaves the player, then goes to the start of the row, to the top, and out of the app, as
  [Google asks](https://developer.android.com/training/tv/get-started/controllers#back-button).
- It goes on where a show was left, the next time too, and keeps the TV from sleeping while one plays.

You need the Android SDK and NDK, which [`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets with
`install tv --extras`, with the emulator and a TV for it. With that TV running, or a real one connected with `adb`:

```sh
cargo xtask android --run examples/tv
```

`cargo test`, in this folder, uses the app on a PC, and checks that nothing is too small to read from the couch or too
near an edge that a TV may cut off. [`check.py`](check.py) uses it in the emulator with a remote's keys.
[`film.py`](film.py) films it for the animation above.

## On an Apple TV

You need a Mac with Apple's chip, Xcode with tvOS (Settings > Components), and Rust for the simulator. With an Apple TV
open in the Simulator app:

```sh
rustup target add aarch64-apple-tvos-sim
cargo xtask ios --run examples/tv
```

[`src/apple.rs`](src/apple.rs) is the app there: a window of UIKit's, as winit has none for tvOS yet, the remote's buttons
and the finger on it. [`src/apple/screen.rs`](src/apple/screen.rs) draws with wgpu, on Metal,
and on the CPU in the simulator, whose GPU wgpu can't use yet.
[`apple/check.sh`](apple/check.sh) uses it in the simulator with a remote's buttons, which needs
[XcodeGen](https://github.com/yonaskolb/XcodeGen). `apple/check.sh film` films it there, as
`apple/out/film.mp4`. The film isn't smooth while the CPU draws, so the animation above is Android's.

## What makes it a TV's

- **The manifest:** a TV's home screen lists the apps with a `LEANBACK_LAUNCHER` activity and a banner
  ([`AndroidManifest.xml`](AndroidManifest.xml)), and Google Play offers it to TVs once it says it needs no touch screen.
- **The keys:** the rows have `navkeys="app"`, which leaves the arrows to the app. A page with no code for them moves the
  focus to what's in that direction.
- **The size:** a TV is 960 by 540 of the page's pixels, whatever its resolution.

It hasn't run on a real TV yet, or on a real Apple TV.
