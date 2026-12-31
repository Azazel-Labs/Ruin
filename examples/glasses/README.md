# Ruin on smart glasses

A guide to five constellations for two pairs of glasses with a screen in them: Meta Ray-Ban Display, and the Even
Realities G2. Swipe to go from one to the next, and pinch or tap to look closer at a star. It's one page in HTML and CSS
([`page.html`](page.html)), laid out for each by a media query, with the stars where they really are.

| Meta Ray-Ban Display | Even Realities G2 |
|---|---|
| ![The guide in Chrome at the glasses' size: Orion is drawn line by line, a ring closes on Betelgeuse, then Cassiopeia, the Big Dipper and its star Mizar, Cygnus, and Scorpius with Antares](ray-ban.webp) | ![The same guide in Even's simulator, in shades of green with the sky beside the words](g2.webp) |

**It hasn't run on real glasses yet**, as none of us has a pair. The left one is filmed in Chrome, set up the way Meta says
to test an app, and the right one in Even's own simulator. If you have either,
[say how it went](https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml).

## How each shows it

These screens add light to what you see through them, so black is clear and a filled background would be a glowing pane in
front of your eyes. The page has none: thin lines, dots and letters, with 2 or 3% of the light there could be, and room around them.

- **Meta Ray-Ban Display** has 600 by 600 pixels in color, and its apps are web pages. Ruin draws into a canvas there. A
  swipe comes as an arrow key, a pinch as Enter, and Back goes back in the page's history
  ([`main.js`](ray-ban/main.js)). It's 70 KB to download, where Meta asks for less than 300, and after the first time it
  opens with no network.
- **The Even Realities G2** has 576 by 288 pixels in 16 shades of green, and runs nothing itself: an app is a web page on
  the phone that sends what to show over Bluetooth. Most send text, but it takes pictures too, and four of them fill the
  screen. Ruin draws on the phone, and only the pictures that changed are sent, one at a time ([`main.js`](g2/main.js),
  [`pictures.rs`](src/pictures.rs)). Even says a picture takes a tenth of a second or more, so expect the lines to come in
  fewer steps than here: the simulator doesn't slow down for that.

Nothing is drawn or sent until you do something, which saves the battery.

The whole of Ruin would be 1.9 MB, half a minute on the link to Meta's glasses. So [the page is compiled ahead of
time](../small/README.md), as for the Playdate and other small devices, and Ruin's flexbox layout and a small painter show
it. It needs WebAssembly, which Meta's documentation doesn't mention: it says that the glasses' browser is Chromium, which
has had it since 2017.

## Look at it on a computer

It takes Rust and [`wasm-bindgen`](https://github.com/wasm-bindgen/wasm-bindgen) 0.2.130, and Node.js.
`cargo xtask sdks install glasses` gets what's missing.

```sh
cd examples/glasses
rustup target add wasm32-unknown-unknown
npm ci --ignore-scripts --prefix g2
node build.mjs
node serve.mjs ray-ban 8000
```

Then open http://127.0.0.1:8000 and use the arrow keys and Enter. For the G2, serve that instead and point Even's simulator
at it, which came with `npm ci` and needs no account:

```sh
node serve.mjs g2 8000
npm exec --prefix g2 evenhub-simulator http://127.0.0.1:8000
```

## Put it on glasses

We haven't done either of these, so go by the makers' own steps:

- **Meta Ray-Ban Display:** put `dist/ray-ban` on a web server with HTTPS, and add its address to the glasses as in
  [Meta's guide](https://wearables.developer.meta.com/docs/develop/webapps).
- **Even Realities G2:** `npx @evenrealities/evenhub-cli pack g2/app.json dist/g2 -o stargazer.ehpk` packs it, after you
  give it a `package_id` of your own in [`app.json`](g2/app.json). To install it, you need an account with Even, as in
  [their guide](https://hub.evenrealities.com/docs).

## The checks

```sh
cargo test && cargo test --features g2
node ray-ban/check.mjs
node g2/check.mjs
```

The first uses the guide with no glasses, and compares its words with Ruin's own picture of the page. The other two go
through every constellation and star in Chrome and in Even's simulator, and compare each pixel shown with what the first
drew. Chrome's also sees that nothing runs while nothing moves, and that the guide opens with no network. CI runs them all.
With `--film` they film it instead, and `python ../../scripts/webp-anim.py target/film-g2 g2.webp --fps 10 --lossless`
makes the picture above.

The stars' places, brightness and colors are from the Hipparcos catalogue. When each is up in the evening is as seen from
the northern half of the Earth.
