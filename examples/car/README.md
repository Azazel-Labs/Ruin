# Rest Stop, a game for a parked car

A game of pairs for Android Automotive OS, the Android that's built into cars, drawn by Ruin. The page is
[`../rest-stop.html`](../rest-stop.html), the game is [`src/game.rs`](src/game.rs), and [`src/lib.rs`](src/lib.rs) is
all there is to the app around them.

<img src="rest-stop.webp" width="704" alt="The game in the emulator: a finger turns over a tent and a bolt, then finds the two tents, the control knob goes from tile to tile and finds the two waves, and the game turns dark with the car">

- It plays by touch, or with the car's control knob: turn it to go from tile to tile, push it to a side to go that way,
  and press it to turn a tile over.
- It turns dark at night with the car.
- The car covers it while driving, and the game is still there when it parks, or when the app is opened again.

You need the Android SDK and NDK, which [`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets with
`install car --extras`, with the emulator and a car for it. With that car running:

```sh
cargo xtask android --run examples/car
```

`cargo test`, in this folder, plays the game on a PC and measures its page against Google's sizes for cars.
[`check.py`](check.py) plays the app in the emulator. [`film.py`](film.py) films it for the
animation above.

[The guide](../../docs/guide.md#a-cars-screen) says what Google asks of an app for cars. Nobody has tried this one in a
real car yet.
