# Ruin on Cloud Phone

A till for a market stall, written in HTML and CSS ([`page.html`](page.html)), for [Cloud
Phone](https://www.cloudfone.com): a service that comes with cheap 4G phones, the kind with buttons. The apps don't run on
the phone. They run in a browser on Cloud Phone's servers, which sends the phone what to draw, and the phone sends back
which keys were pressed.

The nine things for sale sit on the screen as the keys 1 to 9 do on the phone, so a sale is typed without looking for
anything. 0 is for paying: type the money that was given, and it says how much change there is. The bill is on #, and the
arrows and the middle key work everywhere. [Try it in a browser](https://azazel-labs.github.io/Ruin/cloud-phone/), with a
computer's keys.

It runs in Chrome set up as [Cloud Phone's guide](https://developer.cloudfone.com/docs/guides/get-started/) says. It hasn't
run on Cloud Phone's own servers yet, nor on a phone. WebAssembly does run there: Ruin's
[playground](https://azazel-labs.github.io/Ruin/playground/) draws in their simulator, and the phone's keys arrive as this sample
expects them.

![The till at 240 by 320: arrows move over the goods, keys add mangoes, fish and more to the bill, a line of the bill goes down by one, 500 is given for 416, and the change is 84](market-stall.webp)

## How it works

Cloud Phone's servers send a phone [drawing commands rather than
pictures](https://developer.cloudfone.com/docs/guides/architecture/). Ruin's own web renderer draws into a canvas, which is
one picture to them. So here Ruin doesn't draw. It has the page, its focus and what the keys do, as WebAssembly in Cloud
Phone's browser, and [`ruin::cast`](../../docs/cast.md) says what changed. `cast`'s player for browsers makes those changes
to the browser's own page, in the same tab, where text stays text:

```text
a key on the phone → main.js → Ruin (WebAssembly) → what changed → player.js → the browser's page → the phone
```

There's no server of your own in it, only files. Both ends of the stream belong to one person, so the page's focus goes
over too: [`web.rs`](src/web.rs) says which element has it, and [`main.js`](web/main.js) gives it the browser's.

What suits a phone like this:

- **Nothing moves by itself.** Each change on the screen crosses the network, at up to about 20 a second. This page has no
  animations or transitions, and between keys it changes nothing.
- **Two sizes.** The smallest screens are 128 by 160 and 240 by 320, and the page has a `@media` rule for the first.
- **Every key does something, and says so.** The keys that aren't goods are named along the bottom, in their own places.
- **The keys under the screen.** The left one comes as Escape, and opens the bill. The right one is Back, an event of
  Cloud Phone's own: it goes back to the shop, and from there leaves the app.

## Running it

You need `node`, the `wasm32-unknown-unknown` target, and `wasm-bindgen` at the version [`Cargo.toml`](Cargo.toml) names.
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets them with `install cloud-phone`.

```sh
node examples/cloud-phone/build.mjs
```

That makes `examples/cloud-phone/out/site`, a folder for any web server. Any browser opens it, and a computer's keys do what
the phone's do. In Chrome's developer tools, add a device of 240 by 320 to see it as the phone would.

Cloud Phone opens apps from public `https` addresses alone. To have it on a phone or in their simulator, put the folder on
a web server, sign up as [one of their
developers](https://developer.cloudfone.com/docs/guides/your-first-widget/), which is free, and add its address there.

## Checking it without a phone

CI does both of these each night, and for each release:

| | |
|---|---|
| `cargo test` | Sells things by the keys alone, and checks the bill, the change and where the focus goes. |
| `node check.mjs` | After `node build.mjs`: opens it in headless Chrome at both sizes, with Cloud Phone's user agent, and presses the same keys. It checks that the browser's page is right, that all of its text fits, and that nothing changes while no key is pressed. |

The animation is `node check.mjs --film`, then the frames of one size, one for each key.

## An app of your own

Change `page.html` and [`src/stall.rs`](src/stall.rs), which is all this app is. What `cast` doesn't send can't be used: a
`canvas` that the app draws, 3D views, and effects that only Ruin has. The browser lays the page out again with its own
fonts, so leave text a little room.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by CloudMosa.
