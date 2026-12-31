# The film as one file

[The secret life of a button](..) in a file you can send to someone, as Flash films once were: Ruin, the film's pages,
its narrator, its sounds and a player with a seek bar, compiled to WebAssembly and packed into one HTML page of about
20 MB. Open it from a disk or a web page. It asks for nothing else.

[**Play it**](https://azazel-labs.github.io/Ruin/film/) · [from the middle](https://azazel-labs.github.io/Ruin/film/#12:00) ·
[the one file, to keep](https://azazel-labs.github.io/Ruin/film/the-secret-life-of-a-button.html)

Nothing in it is a video. Ruin lays out and draws each scene as you watch, so it's sharp at any size. The CPU draws at
first, so it starts at once, and WebGPU takes over when its shaders are compiled. Without WebGPU the CPU goes on, in any
browser that has WebAssembly with SIMD. Where it can't keep up it shows fewer frames first, then a smaller picture
(`src/pace.rs`), as letters stretched over the screen are what a viewer sees first.

Space plays and pauses, the arrows go 5 seconds back and forward, M mutes, C hides the subtitles, L opens the menu of
languages, and F fills the screen.

## Building it

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
node examples/film/player/pack.mjs film.html
node examples/film/player/check.mjs film.html          # plays it in headless Chrome
node examples/film/player/check.mjs film.html --phone  # and on a phone's screen, --tall for one held upright
```

The film is in the page in a hundred parts. While they arrive the page shows a bar, in plain HTML and the viewer's language,
and the browser compiles what's here already.

## On a website

With `FILM_STREAMED=1`, `pack.mjs film/index.html` makes a page that starts after about 4 MB, with the rest beside it in
`film/files/`: put both on the website. The page fetches the voice, the larger pictures and the fonts of the viewer's
language two minutes before the film gets to them, and only those. Where one isn't here in time, as after a jump on a slow
connection, the film stands still and says what it's waiting for, and goes on by itself. It never plays on without its voice.
Each file is named after what's in it, so a browser keeps those that a newer film still has. The website's page is made this
way, and `check.mjs` tries it on a slow connection and a lost one too.

The film there is the newest release's, played by that release. [Main's](https://azazel-labs.github.io/Ruin/film/main/) is
beside it. To change to the other at the same moment of the film, use the list at the right end of the site's menu, or
right-click the film ([`scripts/film.py`](../../../scripts/film.py)).

The scenes and their lengths come from [`scenes.txt`](../scenes.txt), so a change to the film needs none here.

## In other languages

The narrator speaks English, and all that's written can be in 16 other languages ([`words`](../words)). The film starts in
the one chosen in its menu last, or else in the browser's. A link can name one:
[`#lang=fr`](https://azazel-labs.github.io/Ruin/film/#lang=fr), or `#3:50&lang=fr` for a moment too. With `FILM_ENGLISH=1`,
`pack.mjs` leaves them out.

## On any screen

The scenes are 16 by 9. A screen wider than that, as a phone's is on its side, shows more of them at both sides:
[`src/room.css`](src/room.css) has the backdrops go on there, and moves what waits off the stage further out, so a scene
that gets something new at its edges may need a line in it. The logo goes to the screen's own corner. On a phone
held upright the film is at the top, with its words under it, and buttons for its seven steps, what comes after them and the other universes.

The screen stays on while the film plays. The page asks the browser for that, and where it refuses, plays `awake.mp4`:
thirty minutes of black and silence, out of sight, which is what Safari goes by. It was made with

```sh
ffmpeg -f lavfi -i color=c=black:s=16x16:r=1 -f lavfi -i anullsrc=r=8000:cl=mono -t 1800 -c:v libx264 \
  -profile:v baseline -pix_fmt yuv420p -preset veryslow -crf 51 -g 300 -c:a aac -b:a 6k -movflags +faststart awake.mp4
```

## The sound

The sounds are worked out in code, in [`src/sound.rs`](src/sound.rs): twelve of them, from a pop to a slide.
[`src/sounds.txt`](src/sounds.txt) says what makes which: mostly the scenes' own animations, by name, so a sound stays
with its picture when a scene's timing changes.

```sh
cd examples/film/player
cargo run --release --example soundtrack -- film.wav   # those of the whole film, without the narrator
cargo run --release --example soundtrack -- --list     # each scene's animations as they start
```

The narrator's lines are [the film's own](../voice): an MP3 each, unpacked by the browser just before it's said. The other
sounds are turned down under them.

## The README's preview

GitHub runs no scripts in a README, so Ruin's own shows a moving picture that links here. It's made of the player too:

```sh
cd examples/film/player
cargo run --release --example preview -- target/preview
python ../../../scripts/webp-anim.py target/preview ../../../docs/readme/film.webp --fps 20 --quality 80
```
