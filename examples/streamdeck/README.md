# Ruin on a Stream Deck

A page for someone who's about to go live, on Elgato's [Stream Deck](https://www.elgato.com/us/en/p/stream-deck-mk2-black):
fifteen keys with a little screen in each. It isn't fifteen pictures but one page in HTML and CSS
([`page.html`](page.html)) behind all of them, so what's on it goes on from key to key: the voice runs through the top row,
the light behind a scene slides over to the next, and the red key floods the whole deck and counts down on it.

It runs with a virtual Stream Deck that Linux believes is plugged in, and hasn't run on a real one yet.

![The page on the virtual deck: a press slides the light from Soon to Wheel, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, the deck turns from night to sunrise, a flash sweeps over it as a clip is saved, the microphone is muted and the voice goes flat, and holding the red key ends with a goodbye](going-live.webp)

```sh
cd examples/streamdeck
cargo run
```

Quit Elgato's own app first, as both would draw on the keys. Building it on Linux takes `libudev-dev`, and you have to let
yourself use the deck, once:

```sh
echo 'SUBSYSTEM=="hidraw", KERNELS=="*:0FD9:*", TAG+="uaccess"' | sudo tee /etc/udev/rules.d/70-stream-deck.rules
sudo udevadm control --reload && sudo udevadm trigger
```

With no Stream Deck plugged in, or with `cargo run -- --window`, the page opens in a window, where you see what's between
the keys too. It prints what it asks for (`scene wheel`, `microphone off`, `start the stream`), for a program that streams
to act on. Nothing is streamed, no microphone is read, and nobody is watching.

## A page behind keys

[`deck.rs`](src/deck.rs) puts any page on the keys, and has nothing of this one in it.

- **The gaps are part of the page.** A key shows 72 by 72 pixels, and the 25 between two are there but hidden, as Elgato's
  drawing of the screen has them. So the page is 460 by 266 pixels, and its grid is five columns and three rows of 72 with
  gaps of 25. Things cross from one key to the next at the right pace, and a circle stays round.
- **A key is a finger.** Pressing one is a touch on the middle of what it shows, so `:active` and a transition do the rest,
  such as the bar that fills as you hold the red one. Eight can be held at once.
- **Only what changed is sent.** Ruin says which parts of the page it drew again, and only the keys over those are made
  into JPEGs and sent over USB, and of those only the ones that came out different. A page at rest sends nothing.

The page is drawn on the computer, by Ruin's CPU renderer. [elgato-streamdeck](https://github.com/OpenActionAPI/rust-elgato-streamdeck)
talks to the deck, so there's no `unsafe` code here. It knows the other sizes of Stream Deck too, and so does `deck.rs`, but
this page is drawn for fifteen keys.

## Checking it without a Stream Deck

CI does both of these on each push:

| | |
|---|---|
| `cargo test` | Goes through [`tests/steps.txt`](tests/steps.txt), a list of keys to press and when, checks what the page asks for, and that no key changes unsaid. It draws the steps in `target/tmp/shots`. |
| `cargo test --test usb -- --ignored` | The same steps on Linux, with a [virtual Stream Deck](tests/common/virtual_deck.rs) at the other end of USB. After each thirtieth of a second, every key has to show its part of the page, as the deck got it. Then it starts the program itself and presses two keys. |

The virtual deck is ours: Linux's `uhid` makes the device, and it answers as [Elgato's
protocol](https://docs.elgato.com/streamdeck/hid/stream-deck-classic) says. It fails the test on a report of another size or
kind, on a part of a picture that's out of order, and on a picture that isn't 72 by 72. What it can't tell is how fast a
real one takes pictures in: the program waits for each to be taken, so a slower deck shows fewer frames. To use it,
[`99-virtual-deck.rules`](tests/99-virtual-deck.rules) goes in `/etc/udev/rules.d`, then `sudo modprobe uhid`.

The animation is what the virtual deck got: that second test with `FILM=1`, then
`python ../../scripts/webp-anim.py target/tmp/film going-live.webp --fps 30 --quality 90`. It draws the deck's front around the
keys, and a light ring around one that's down.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Elgato.
