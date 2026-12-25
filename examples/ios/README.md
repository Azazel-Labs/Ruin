# Ruin on the iPhone and iPad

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

It opens in Apple's Vision Pro simulator as it is, too: `xcrun simctl install` the bundle it names there. The Mac's pointer
over the simulator is where the user looks, which lights up the control there, and a click is a pinch.

## How it's made

[`src/main.rs`](src/main.rs) is all there is to the app: it opens the page, uses the phone's own fonts, and draws only
when something changes. [An iOS app](../../docs/guide.md#an-ios-app) in the guide says what a real one needs, such as a
developer's signature to run on a phone.

The animation is [`film/film.sh`](film/film.sh)'s, made into a clip by [`film/cut.py`](film/cut.py), which draws the
finger.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Apple.
