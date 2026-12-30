# Lamplight, an app for a TV

What's on, in rows, and a player, for Android TV and Google TV, drawn by Ruin and used from the couch with a remote. The
page is [`page.html`](page.html), what the keys do is [`src/tv.rs`](src/tv.rs), and [`src/lib.rs`](src/lib.rs) is all
there is to the app around them. The shows are made up, and drawn in SVG: what plays is their pictures, moving by CSS.

<img src="lamplight.webp" width="960" alt="The app in Google's TV emulator: the remote goes along two rows of shows, with a large picture and the story of each above them, then plays one, winds it forward, pauses it and goes back">

- The arrows go along the rows, and each row stays where it was left. The middle button plays a show.
- While it plays, the middle button or play/pause stops it and goes on, the arrows go 10 seconds back or on, and rewind
  and fast forward go a minute. The controls go away by themselves.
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

## What makes it a TV's

- **The manifest:** a TV's home screen lists the apps with a `LEANBACK_LAUNCHER` activity and a banner
  ([`AndroidManifest.xml`](AndroidManifest.xml)), and Google Play offers it to TVs once it says it needs no touch screen.
- **The keys:** the rows have `navkeys="app"`, which leaves the arrows to the app. A page with no code for them moves the
  focus to what's in that direction.
- **The size:** a TV is 960 by 540 of the page's pixels, whatever its resolution.

It hasn't run on a real TV yet.
