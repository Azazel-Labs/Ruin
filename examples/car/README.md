# Rest Stop, a game for a parked car

A game of pairs for Android Automotive OS, the Android that's built into cars, drawn by Ruin. The page is
[`../rest-stop.html`](../rest-stop.html), the game is [`src/game.rs`](src/game.rs), and [`src/lib.rs`](src/lib.rs) is
all there is to the app around them.

- It plays by touch, or with the car's control knob: turn it to go from tile to tile, push it to a side to go that way,
  and press it to turn a tile over.
- It turns dark at night with the car.
- The car covers it while driving, and the game is still there when it parks, or when the app is opened again.

With the car emulator running, and the Android SDK and NDK installed:

```sh
rustup target add x86_64-linux-android
cargo xtask android --run examples/car
```

`cargo test`, in this folder, plays the game on a PC and measures its page against Google's sizes for cars.
[`check.py`](check.py) plays the app in the emulator. Android Studio makes that emulator from its Automotive images.

[The guide](../../docs/guide.md#a-cars-screen) says what Google asks of an app for cars. Nobody has tried this one in a
real car yet.
