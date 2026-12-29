# Ruin on NumWorks

What grade do you need on the final? A small app for [NumWorks](https://www.numworks.com) graphing calculators, written
in HTML and CSS ([`page.html`](page.html)): type the marks you have, pick the grade you want, and it says what's needed
on everything that has no mark yet. Up and down, or OK, go from mark to mark, left and right pick the grade, plus and
minus change how much a mark counts, and Back leaves.

It runs in NumWorks' own simulator, and hasn't run on a real calculator yet.

![The app in the simulator: marks are typed for homework, quizzes and the midterm, and the panel says what an A takes on the final. With the midterm counting for more it says 103, too late. With 88 on the midterm it says 93, and a 96 on the final makes it 91 overall: got it](final-grade.webp)

The whole of Ruin doesn't fit a chip like this, so the page is compiled ahead of time, as [Ruin on small
devices](../small/README.md) says. What's on the calculator is Ruin's own flexbox layout with a small painter: 82 KB in
all, with its letters. It uses 58 KB of memory, 48 of them its heap, of about 150 KB that the calculator leaves an app,
and 11 KB of its 32 KB of stack. A key draws again only what it changed, and the calculator sleeps until the next one.

## Running it

It's for the N0110 and the models after it: the first, the N0100, has no memory for apps. You need Rust, Node.js and
Arm's gcc (`sudo apt-get install gcc-arm-none-eabi`), on Linux, macOS or WSL:

```sh
rustup target add thumbv7em-none-eabihf
cd examples/numworks
./build.sh
```

That makes `target/numworks/grade.nwa`. Connect the calculator by USB, open
[my.numworks.com/apps](https://my.numworks.com/apps) in Chrome and give it that file. It's then on the calculator's home
screen, until the calculator is reset.

## Checking it without a calculator

| | |
|---|---|
| `cargo test` | Presses the keys of [`tests/steps.txt`](tests/steps.txt), and then 3,000 at random. It checks that drawing and laying out only what changed match doing all of it, compares the page with Ruin's own picture of it, and draws each step in `target/tmp`. |
| `cargo test -p final-grade-glue --features headers` | Checks that [`grade.h`](app/grade.h) is what the Rust half's functions are. |
| `python3 chip/check.py` | After `cargo test` and `./build.sh`: runs the calculator's own program on an emulated Cortex-M7 ([Unicorn](https://www.unicorn-engine.org)), with a stand-in for the calculator's system, and compares every pixel with those pictures. It says how much memory the program takes. It needs `pip install unicorn pyelftools`. |
| `python3 simulator/check.py` | After `cargo test`, `./build.sh simulator` and [`simulator/get.sh`](simulator/get.sh): does the same in NumWorks' own simulator, which is the calculator's software built for a computer. It opens no window, and needs Linux. |

CI does the first three on each push, and the nightly the last. Between them, the calculator's program and its software
have both run, but never together.

The animation is `python3 simulator/check.py --film`, then
`python ../../scripts/webp-anim.py target/film final-grade.webp --fps 20 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the app does is Rust, in
[`src/app.rs`](src/app.rs). The painter is [the ESP32's](../esp32/src/paint.rs), as that display takes the same colors.
NumWorks' interface for apps is C, so [`main.c`](app/main.c) gets the keys and shows the pixels, and
[`glue`](glue/src/lib.rs) is what it calls. There's no `unsafe` code here: the crates
[safer-ffi](https://github.com/getditto/safer_ffi) (the functions C calls, and `grade.h`) and
[emballoc](https://github.com/jfrimmel/emballoc) (the heap) do those parts. NumWorks' own
[nwlink](https://www.npmjs.com/package/nwlink) has the C header and makes the icon.

NumWorks publishes the source of its software and keeps the rights to it, so the simulator is built on your computer and
isn't part of this repository. This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or
endorsed by NumWorks.
