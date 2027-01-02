# Ruin on the TI-89

A periodic table in HTML and CSS ([`page.html`](page.html)), for a graphing calculator from 1998. The arrow keys go from
element to element, and so does typing a number.

It runs in an emulator of the calculator, and hasn't run on a real one yet.

![The table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium, each with its name, its weight and what kind of element it is](ti89.webp)

Ruin runs on the calculator itself. Each time you press a key, its flexbox layout works out where the element's symbol,
number, name and weight go, and a small painter draws them. The chip is a 68000, with no floating point of its own, and 256
KB of memory, of which the program needs about 160 KB while it runs. In the emulator it starts in 3.8 seconds, and a key
takes 1.2.

A weight in brackets is the mass number of a long-lived isotope, for elements that have no standard weight.

## Putting it on a calculator

You need a link cable, and TI Connect or [TiLP](http://lpg.ticalc.org/prj_tilp/) to send files with.

Send `elements.89z` and `elemdata.89y`, both to the same folder. Type `elements()` on the home screen, and leave with ESC. It
needs about 160 KB of free memory, so archive what's large first.

It hasn't been tried on a real one, and a program that goes wrong can clear a calculator's memory. Copy off whatever you'd
miss first.

## Building it

On Linux, or in WSL, with Rust and the chip's assembler:

```sh
sudo apt-get install binutils-m68k-linux-gnu
rustup component add rust-src llvm-tools
cd examples/calculator
ti89/build.sh    # ti89/target/elements.89z and elemdata.89y
```

Rust's compiler, LLVM, makes mistakes for the 68000: it stores 32 bits of a 16-bit number, drops the index of some lists, and
puts copies that change the chip's flags between a comparison and what depends on it. [`pack`](pack/src) works around the ones
that this program met, between two of the compiler's steps ([`hidden.rs`](pack/src/hidden.rs), [`older.rs`](pack/src/older.rs)),
and the check below is what says that no others are left in what it draws. It also packs the program, which is larger than
the TI-89 lets one be, for a [small one](ti89/launch.s) to unpack.

## Checking it without a calculator

| | |
|---|---|
| `cargo test` | Goes to every element, by the arrows and by number, checks that laying out only what changed matches doing all of it, compares the page with Ruin's own picture of it, and writes all 118 pictures to `target/tmp`. |
| `python3 emulator/check.py ti89/target target/tmp PedroM-89.89u` | Runs the program in [MAME](https://www.mamedev.org), compares each pixel of all 118 elements with those pictures, goes up, down and by number from ten of them, leaves, and starts it again. |

TI's own software can't be passed on, so the check runs [PedroM](https://github.com/debrouxl/pedrom), a free operating system
for the calculator that has the same calls. So what hasn't been checked is what only a real one does, above all how newer
versions of TI's software let a large program run.

The animation is `FILM=film python3 emulator/check.py …`, then
`python ../../scripts/webp-anim.py film ti89.webp --fps 20 --lossless --scale 3`.
