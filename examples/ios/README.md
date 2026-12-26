# Ruin on the iPhone, iPad and Vision Pro

An app's settings, written in HTML and CSS ([`native.html`](../native.html)) and drawn whole by Ruin. The page has one
style, [`ruin:native`](../../docs/guide.md#the-native-style), which is iOS's own look here: the same page is Material
[on Android](../android/README.md). It keeps clear of the phone's bars, and follows its dark appearance and text size. It
runs in Apple's simulator, and hasn't run on a real iPhone yet.

<img src="settings.webp" width="300" alt="The app in the simulator: a finger turns Skip silence on and Wi-Fi only off, and drags the volume down and up. The phone's dark appearance comes on, the page follows, the settings go back, and the phone's light one returns">

## Running it

You need a Mac with Xcode 26. With a simulator open:

```sh
rustup target add aarch64-apple-ios-sim     # x86_64-apple-ios on a Mac with an Intel chip
cargo xtask ios --run
```

To [look into the page](../../docs/inspector.md#a-page-on-another-device) as it runs, build it with the feature
`inspect`. The simulator has the Mac's own address. This hasn't been tried yet:

```sh
cargo xtask ios --run --inspect
ruin inspect 127.0.0.1:7878
```

## On an Apple Vision Pro

The same app opens in a window there, unchanged. The control the user looks at lights up, and a pinch presses it or
drags it. It has run in Apple's simulator, but not on a real Vision Pro yet.

![The app in a window in a living room, in the simulator: each row lights up as it's looked at. Skip silence is turned on and Wi-Fi only off, the volume goes down and up, and both settings go back](vision.webp)

With a Vision Pro simulator open, `xcrun simctl install` the bundle that `cargo xtask ios` names there. The Mac's
pointer over the simulator is where the user looks, and a click is a pinch.

## How it's made

[`src/main.rs`](src/main.rs) is all there is to the app: it opens the page, uses the phone's own fonts, and draws only
when something changes. [An iOS app](../../docs/guide.md#an-ios-app) in the guide says what a real one needs, such as a
developer's signature to run on a phone.

The animation is [`film/film.sh`](film/film.sh)'s, made into a clip by [`film/cut.py`](film/cut.py), which draws the
finger. The Vision Pro's is [`vision/film.sh`](vision/film.sh)'s. The simulator takes its time to answer a pinch, so
[`vision/cut.py`](vision/cut.py) shortens the stretches in which nothing moves.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Apple.
