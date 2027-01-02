# Ruin on HarmonyOS

A shopping list, written in HTML and CSS ([`market.html`](market.html)) and drawn whole by Ruin, in an app for HarmonyOS
itself, with no Android in it. A tap puts a thing in the basket, and the phone's own keyboard adds another. It uses the
phone's font and emoji, keeps clear of its bars, follows its dark mode and text size, and keeps the list when it's closed.

It runs in an emulator of [OpenHarmony](https://www.openharmony.cn/en/), the open-source system that HarmonyOS is built
on. It hasn't run on a phone or tablet of Huawei's yet, or in Huawei's own emulator: both need a Huawei developer's
account.

<img src="market.webp" width="300" alt="The app in the emulator: a finger puts the bread and the lemons in the basket, kiwis are typed on the system's keyboard and join the list with their picture, and Clear empties the basket">

## Running it

You need OpenHarmony's SDK, Java, Node.js and Rust's targets for HarmonyOS, `aarch64-unknown-linux-ohos` for phones and
`x86_64-unknown-linux-ohos` for the emulator. [`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets what's missing,
with no account. On Windows or Linux:

```sh
cargo xtask sdks install harmony     # and --extras for the emulator, which needs QEMU
cargo xtask harmony                  # for a phone: target/hap/arm64-v8a/app.hap
cargo xtask harmony --run            # builds for the device that's connected, installs it and opens it
```

The app isn't signed. OpenHarmony's emulator installs it as it is, but a phone or tablet of Huawei's takes only an app
signed with a developer's certificate, which Huawei gives to those with an account.

## How it's made

- [`src/lib.rs`](src/lib.rs) starts the app, and [`src/list.rs`](src/list.rs) is the list and what it does to the page. Its
  tests run on any computer: `cargo test`.
- [`src/app.rs`](src/app.rs) is the window, by [winit](https://github.com/rust-windowing/winit)'s beta and its backend for
  OpenHarmony: touch, the keyboard, the bars, dark mode and the size of text. `ruin::window` is on winit's last release,
  which has no HarmonyOS, so the sample brings its own until it has.
- [`src/screen`](src/screen) puts the page on the window: with the GPU, through Vulkan or OpenGL ES, or drawn by the CPU
  where there's none. The emulator has none, so **the way through a phone's GPU has been built but never run**.
- [`ets/entryability/EntryAbility.ets`](ets/entryability/EntryAbility.ets) is what the system opens, a few lines of ArkTS
  that load the Rust library.
- `cargo xtask harmony` packs it all with the SDK's own tools, without DevEco Studio.

[`emulator/check.py`](emulator/check.py) uses the app as a person would and says what broke, and
[`emulator/film.py`](emulator/film.py) made the animation. [On HarmonyOS](../../docs/guide.md#a-harmonyos-app) in the guide
says what an app of your own needs.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Huawei or the OpenHarmony
project.
