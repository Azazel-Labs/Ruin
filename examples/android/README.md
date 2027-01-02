# Ruin on Android

An app's settings, written in HTML and CSS ([`native.html`](../native.html)) and drawn whole by Ruin. The page has one
style, [`ruin:native`](../../docs/guide.md#the-native-style), which is Material on Android: the same page looks like an
iPhone's [on an iPhone](../ios/README.md). It keeps clear of the phone's bars, and follows its dark theme and text size.
It runs in Google's emulator, and hasn't run on a real phone yet.

<img src="settings.webp" width="300" alt="The app in the emulator: a finger turns Skip silence on and Wi-Fi only off, and drags the volume down and up. The phone's dark theme comes on and the page follows, the settings go back, and so does the theme">

## Running it

You need the Android SDK and NDK, and Rust's target for Android.
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets what's missing. With a phone or an emulator connected:

```sh
cargo xtask sdks install android     # and --extras for Android's emulator, with a phone to run in it
cargo xtask android --run
```

To [look into the page](../../docs/inspector.md#a-page-on-another-device) as it runs on the phone, build it with the feature
`inspect`. It listens on the phone alone, and `adb` brings that to the computer over the USB cable. This hasn't been
tried on a phone yet:

```sh
cargo xtask android --run --inspect
ruin inspect 127.0.0.1:7878
```

## How it's made

[`src/lib.rs`](src/lib.rs) is all there is to the app: it opens the page, uses the phone's own fonts, draws only when
something changes, and closes on the back gesture. [An Android app](../../docs/guide.md#an-android-app) in the guide says
what a real one needs.

The animation is [`film/film.py`](film/film.py)'s, from an emulator with a screen of 720 by 1600.

## On a cheap phone

It runs on Android 8 and later, and needs no graphics driver: where there's none, or one that lacks what Ruin's shaders
need, the CPU draws the page. In Google's emulator, with a 720 by 1600 screen, two processors and no GPU, the app takes
about 60 MB of memory on Android 8 and 72 MB on Android 16. Installed on a phone, it's 17 MB. How fast it is on a slow
chip isn't known yet, as an emulator can't say.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Google.
