# A page shown somewhere else

A game's HUD in OBS, over a Twitch stream, on a phone beside the keyboard, or on a machine that doesn't run the game: the
app stays where it is, and its page is shown there too, live. What goes over is the page and then its changes, not
pictures of it. The other end lays it out, draws it and runs its animations itself, so it's sharp at any size, and
transparent where the page is.

It's one stream, whatever is at the other end:

| At the other end | How the changes get there | What shows them |
|---|---|---|
| OBS, a phone, a second screen | `ruin::cast::Host`, a small web server in the app | The browser player, which the host serves |
| A Twitch extension, a website | Your own server, which passes them on | The browser player, in your page |
| A thin client: the same UI in a program with no game | Your game's own network | `ruin::cast::Player`, in another Ruin |
| The same web page, where a browser should draw it | Nothing: Ruin is there too, as WebAssembly | The browser player, in that page |

It's the feature `cast`. Nothing listens until the app says so.

## In OBS

With the `ruin` command, any page or sample:

```sh
ruin view hud.html --cast
```

It prints an address, `http://127.0.0.1:7979/`. In OBS, add a **Browser** source with that address, as large as your
canvas. In an app with a window, it's `ruin::window::Options::cast`. In a game with a renderer of its own, it's a line a
frame:

```rust
let mut cast = ruin::cast::Host::here(ruin::cast::PORT)?;

// Each frame, after the page's update:
hud.update(viewport);
cast.frame(&mut hud);
```

`frame` never waits for a viewer, and costs next to nothing while there are none. The page's changes go 30 times a second
unless `set_rate` says another number; its animations and transitions run at the viewer's own rate.

- **Size.** The page is laid out at the size the app has it, and scaled to the source's.
- **Pictures and fonts.** `add_folder` gives out the pictures and fonts in the page's folder, and `add_file` one of any
  name. Inter, Ruin's own font, is there already.
- **A second computer that streams.** `Host::network(port, code)` listens to the network, for whoever has the code in the
  address. What's sent isn't encrypted, so keep it to a network you trust.
- **OBS open before the app.** The source finds nothing then. Tick **Refresh browser when scene becomes active** in it, or
  press **Refresh cache of current page** once the app runs. After that it comes back by itself when the app does.
- **A delay.** `?delay=4` at the end of the address (`&delay=4` where it has a code) shows the page four seconds late, to go with a video that is.
- **The game under it.** Capture the game without its HUD and put the HUD over it as a source: it can then be moved,
  scaled and hidden by itself.

## What the audience doesn't see

`data-cast="none"` on an element keeps it, and everything in it, where it is:

```html
<div id="chat" data-cast="none">…</div>
```

It can be set and taken off as the app runs. The page is laid out there as if the element weren't in it, so what's below it
moves up unless it's placed on its own. To keep its room, give its box a size and put `data-cast` on what's inside.

What's typed into a password field never goes, nor do scripts and handlers (`onclick`, `data-on-activated`). A field that
was ever a password's stays one here: when a "show password" button makes it `type="text"`, you see the password and
viewers see an empty field. If your page shows it in another element instead, put `data-cast="none"` on that.

Elements, text, attributes, style sheets, what fields have, scrolling and what the app moves by `set_offset` go. What the
app draws itself doesn't: a `canvas`, a 3D view, a control with `appearance: host()`. Nor do hover, press and focus,
which each end has of its own. A browser draws text and effects its own way, so a page there is close to Ruin's, not
the same to the pixel; and CSS that only Ruin knows, such as an effect of its own, does nothing there.

## Using the page from there

Viewers only look, until the app lets them do more:

```rust
cast.allow_asks(Some(ruin::User::FIRST));
```

A click or an edit in the browser then does what it does in the app: the button's `EventKind::Activated` is in
`Document::events`, and bindings run. Whoever can open the address can do it.

## Over your own network

`Host` is made of two parts that need no web server. A `Source` says what changed, and a `Player` makes the changes
somewhere else:

```rust
use ruin::cast::{Player, Source, Step};

// Where the game runs, after the page's update:
if let Some(step) = source.step(&mut game) {
    send_to_everyone(step.to_json());
}
// To someone who has just come, before any other step:
send(source.whole(&game).to_json());

// At the other end:
player.play(&mut screen, &Step::from_json(&received)?)?;
screen.update(viewport);
for ask in player.asks(&screen) {
    send_back(ask.to_json());
}

// And where the game runs, as the user who sent it:
source.answer(&mut game, user, &Ask::from_json(&received)?);
```

- Steps are numbered, and each builds on the one before. Send them in order and drop none. When `play` says one is
  missing, or someone was too slow, send `whole` again.
- A step is a line of JSON. It compresses well: a busy HUD's stream is a few percent of a video's of the same size.
- `whole` has how far along each animation is, so someone who comes late sees what everyone else does.
- A field shows what's typed at once, and then what the app made of it.
- An answer does only what that element does for a player: an element that's disabled, hidden or never sent takes
  nothing. Which user it's from is yours to say, from who is at the end of that connection.

## With both ends in one web page

Ruin as WebAssembly draws a page into a canvas. Where a browser should draw it instead, put a `Source` and the browser
player in the same web page: Ruin has the page and what it does, and the browser's own text and boxes show it. [The Cloud
Phone sample](../examples/cloud-phone/README.md) does this, for a service whose servers send a phone drawing commands.

Focus isn't in a step, as each end has its own. Here both ends are one person's, so say which element has it after each
step, and give it the browser's:

```rust
// In Rust: the number the player has for the element with the focus.
source.id(document.focused(User::FIRST)?)
```

```js
player.nodes.get(focused)?.focus({ preventScroll: true });
```

Keys go to Ruin alone. Call `preventDefault` on the ones it takes, or Enter clicks the element in the browser too.

## On Twitch

A Twitch video extension is a web page over the video. It can't reach a player's computer, so the steps go through a
server of yours: the game sends them there, and the extension reads them from it. [The player](../crates/ruin/src/cast/player.js)
is one readable script with no WebAssembly, no `eval` and nothing it runs from the stream, as Twitch's review asks:

```js
const player = new RuinPlayer(document);
socket.onmessage = (event) => {
  if (!player.play(JSON.parse(event.data))) askForTheWholePage();
};
```

Hold each step back by as long as the video is late, which Twitch tells the extension (`hlsLatencyBroadcaster`), and the HUD goes with
the picture. A streamer who only wants the HUD in the video needs none of this: OBS puts it there.

`ruin::cast::PLAYER_JS` is the same script, for a server written in Rust.
