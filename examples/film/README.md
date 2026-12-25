# The secret life of a button

A film of twelve and a half minutes about how Ruin works: a button on its way from markup to pixels, in six steps, and
the way back from a click to the page. Ruin draws all of it: each scene is a page of its own, moved by CSS animations and nothing else, so `ruin view
examples/film/1-hatch.html` plays one.

| Scene | Time | What it shows |
|---|---|---|
| [`0-button.html`](0-button.html) | 0:00.0 to 0:10.8 | The button, and the six steps between it and the screen |
| [`step-1.html`](step-1.html) | 0:10.8 to 0:15.4 | Step 1's card: Document |
| [`1-hatch.html`](1-hatch.html) | 0:15.4 to 0:28.4 | Markup or Rust becomes the same document |
| [`2-family.html`](2-family.html) | 0:28.4 to 0:48.4 | A document is a tree, but not a scene graph: a node says what it is, not where it goes |
| [`step-2.html`](step-2.html) | 0:48.4 to 0:53.3 | Step 2's card: Style |
| [`3-dress.html`](3-dress.html) | 0:53.3 to 1:11.8 | Each rule of the style sheet finds what it matches |
| [`step-3.html`](step-3.html) | 1:11.8 to 1:16.8 | Step 3's card: Layout |
| [`4-territory.html`](4-territory.html) | 1:16.8 to 1:40.8 | Layout measures, shares out the space, and lands where the web's standard says; and again when there's less room |
| [`step-4.html`](step-4.html) | 1:40.8 to 1:46.5 | Step 4's card: Paint |
| [`5-queue.html`](5-queue.html) | 1:46.5 to 2:03.5 | The drawing order, back to front, which `z-index` takes out of the tree's |
| [`6-press.html`](6-press.html) | 2:03.5 to 2:20.5 | Paint turns a button into four things to draw |
| [`step-5.html`](step-5.html) | 2:20.5 to 2:26.5 | Step 5's card: Mirror |
| [`7-mirror.html`](7-mirror.html) | 2:26.5 to 2:39.5 | Only what changed crosses to the render thread's copy |
| [`7-parcel.html`](7-parcel.html) | 2:39.5 to 3:09.3 | What a change's parcel holds, why they're opened in order, and why there are only two |
| [`7-homes.html`](7-homes.html) | 3:09.3 to 3:35.8 | Which thread a page lives on: the game's, one of its own, or Ruin's window's three |
| [`7-big.html`](7-big.html) | 3:35.8 to 4:10.4 | A big change: the game waits, or plays on with the copy it has; and pages kept apart |
| [`step-6.html`](step-6.html) | 4:10.4 to 4:16.2 | Step 6's card: Draw |
| [`8-pixels.html`](8-pixels.html) | 4:16.2 to 4:36.1 | The GPU gives each pixel its color by how much of it the button covers |
| [`9-ruler.html`](9-ruler.html) | 4:36.1 to 4:54.6 | How far a pixel is from the edge: to a side, or to the middle of a corner's curve |
| [`10-quads.html`](10-quads.html) | 4:54.6 to 5:16.7 | The GPU draws a rectangle for each thing on the list, from a record of 36 bytes |
| [`11-shadow.html`](11-shadow.html) | 5:16.7 to 5:45.0 | A border is a box less a smaller one, and a soft shadow is a formula |
| [`12-color.html`](12-color.html) | 5:45.0 to 5:56.8 | Gradients read a strip of colors |
| [`12-picture.html`](12-picture.html) | 5:56.8 to 6:54.2 | Tiny pictures share a sheet; a photo gets a texture at the one size it needs; BC7 art stays packed; a game's own texture is read in place |
| [`13-letter.html`](13-letter.html) | 6:54.2 to 7:24.3 | A small letter is worked out once into a picture, and copied from there |
| [`14-field.html`](14-field.html) | 7:24.3 to 7:52.5 | A big letter is kept as distances to its outline, so it's sharp at any size |
| [`15-curves.html`](15-curves.html) | 7:52.5 to 8:14.3 | Icons and charts: a picture when small, their own curves when big, zoomed or changing |
| [`16-window.html`](16-window.html) | 8:14.3 to 8:38.3 | Clipping multiplies two answers; frosted glass blurs a copy across, then down |
| [`17-bands.html`](17-bands.html) | 8:38.3 to 9:06.6 | The CPU: a band of the screen a thread, sums only at the edges, nothing for what's hidden |
| [`18-match.html`](18-match.html) | 9:06.6 to 9:30.6 | Scrolling moves the pixels it has, and the GPU's and the CPU's pictures match |
| [`19-hush.html`](19-hush.html) | 9:30.6 to 9:46.3 | The next frame: a hover touches one button |
| [`19-back.html`](19-back.html) | 9:46.3 to 9:52.3 | The way back's card |
| [`19-door.html`](19-door.html) | 9:52.3 to 10:19.7 | Input: a pointer is asked about from front to back, and what nobody takes is the game's |
| [`19-focus.html`](19-focus.html) | 10:19.7 to 10:40.9 | Keys and gamepads go to the focus, which moves to the nearest that way; up to eight have one each |
| [`19-event.html`](19-event.html) | 10:40.9 to 11:08.1 | What a click is, who is told of it, and the list the game reads |
| [`19-names.html`](19-names.html) | 11:08.1 to 11:42.7 | Data binding: a value has a name, and only what reads it is worked out again |
| [`19-post.html`](19-post.html) | 11:42.7 to 12:02.9 | A game and a page on threads of their own send copies |
| [`20-again.html`](20-again.html) | 12:02.9 to 12:25.9 | All six steps once more |
| [`21-migrate.html`](21-migrate.html) | 12:25.9 to 12:41.4 | The same page on every screen |

[`scenes.txt`](scenes.txt) has their order and lengths, and [`film.css`](film.css) what they share: the colors, the
buttons with eyes and legs, the subtitles, the notes in the corner, and the slanted sheets that carry one scene into
the next. [`cast.css`](cast.css) has who else is in it: the page, the game, and the canvas that draws. `pixels.png` in scene 8 is that button drawn by Ruin 32 pixels wide, from [`pixels.html`](pixels.html). The
letters taken apart are Ruin's own, too: `letters.png` has Inter's glyphs as `ruin::paint::cpu::glyph_mask` makes them
at 20 pixels, `field.png` an *a* from `ruin::text::glyph_field`, and `distance.png` the middle of that one's three
colors. The dragon, the two people and the two places are from [the visual novel](../novel).

## Narration

The narrator is Frederick Surrey, a voice made with [ElevenLabs](https://elevenlabs.io). [`voice`](voice) has a sound for each
line, and [`voice/lines.txt`](voice/lines.txt) says when in its scene each one starts. The times here are the film's, and
the subtitles'.

| At | Line |
|---|---|
| 0:03.9 | This is a button. |
| 0:06.0 | To reach your screen, it takes six steps. |
| 0:08.7 | Let’s take them one at a time. |
| 0:11.2 | Step one. Document: what is on the page. |
| 0:16.1 | Every button starts as a line of code. |
| 0:19.7 | Some hatch from HTML. |
| 0:22.6 | Others, from Rust. |
| 0:25.4 | Either way, out comes the same button. |
| 0:29.1 | It joins a family: the rest of the page. |
| 0:31.7 | Together, they make a tree. |
| 0:34.2 | It looks a lot like a scene graph. |
| 0:37.5 | But a scene graph says where each thing goes. |
| 0:41.4 | A document says only what each thing is. |
| 0:45.1 | Where they go comes later. That is layout. |
| 0:48.8 | Step two. Style: how each thing looks. |
| 0:54.1 | They all arrive plain and gray. |
| 0:56.9 | A style sheet is a list of rules. |
| 0:59.4 | This one fits every button. |
| 1:02.2 | This one, only Play. |
| 1:05.3 | This one keeps trying, until it finds Quit. |
| 1:08.9 | And the heading has a rule of its own. |
| 1:12.2 | Step three. Layout: where each thing goes. |
| 1:17.5 | All dressed up, and nowhere to stand. |
| 1:21.6 | First, each one is measured. |
| 1:24.8 | That leaves some space over, |
| 1:27.4 | which is shared out evenly. |
| 1:30.5 | And that is just where the web’s own standard puts them. |
| 1:35.1 | If the window gets narrower, |
| 1:37.7 | it all happens again. |
| 1:41.2 | Step four. Paint: what to draw, and in what order. |
| 1:47.2 | Paint works from back to front. |
| 1:49.8 | Whoever is drawn last ends up on top. |
| 1:53.1 | In this order, the tooltip gets covered. |
| 1:56.1 | So it asks to go last. |
| 2:00.1 | And now nothing covers it. |
| 2:04.2 | Up close, a button is not one thing. |
| 2:07.7 | It is four simple shapes. |
| 2:10.2 | A shadow. |
| 2:12.0 | A rectangle. |
| 2:13.8 | A border. |
| 2:15.6 | And a word. |
| 2:17.4 | That list is all Ruin draws from. |
| 2:20.9 | Step five. Mirror: a copy, kept up by its changes. |
| 2:27.2 | The page works on one thread. |
| 2:29.9 | Drawing has its own copy of the list, on another. |
| 2:32.9 | When something changes, |
| 2:34.8 | only the change makes the trip. |
| 2:37.3 | And they match again. |
| 2:40.2 | So what is in that little parcel? |
| 2:42.8 | Which items on the list changed, and what they are now. |
| 2:47.1 | If only the clock moved, the box is almost empty. |
| 2:50.7 | Each one builds on the last, so they go in order, and none may be lost. |
| 2:56.4 | If drawing falls behind, it opens what is waiting, and draws once. |
| 3:00.9 | There are only two boxes. Empty ones go back, to be filled again. |
| 3:05.6 | So the page can never get too far ahead. |
| 3:10.0 | A page needs a thread to live on. Which one is up to the game. |
| 3:14.1 | It can share the game’s own. That is simple, but they take turns. |
| 3:19.6 | Or it can have a thread to itself, and then both work at once. |
| 3:24.4 | Ruin’s own window has three: one listens, one keeps the page, one draws. |
| 3:30.3 | A page can even move house. But only one thread may touch it at a time. |
| 3:36.5 | Now for something big. Somebody opens the inventory. |
| 3:40.4 | Hundreds of new things need a look, a size, and a place. |
| 3:44.8 | That can take longer than one frame. |
| 3:47.7 | If the page shares the game’s thread, the game has to wait. |
| 3:51.8 | On its own thread, the game plays on, and draws the copy it has. |
| 3:56.9 | Then the whole change lands at once. Never half a page. |
| 4:01.2 | And pages can be kept apart, each with its own list, and its own copy. |
| 4:06.2 | So while the big one is busy, the health bar keeps up. |
| 4:10.8 | Step six. Draw: the color of every pixel. |
| 4:16.9 | A screen is a grid of tiny squares. |
| 4:20.2 | Each one asks: how much of me does the button cover? |
| 4:24.4 | All of me? Then its color. |
| 4:26.8 | None of me? Then I stay as I am. |
| 4:29.6 | Half of me? Then half its color. |
| 4:32.6 | And from far away, the edge is smooth. |
| 4:36.8 | How does it know? It measures. |
| 4:39.4 | By a side, that is the distance to the side. |
| 4:42.9 | In a corner, it measures to the middle of the curve, |
| 4:46.0 | and takes that from the radius. |
| 4:49.2 | There is no picture of a button in there. |
| 4:51.6 | Only sums, so it is sharp at any size. |
| 4:55.3 | A full HD screen has two million pixels. |
| 4:59.5 | A GPU works on thousands of them at once. |
| 5:03.1 | And only where there is something to draw. |
| 5:05.8 | So everything on the list gets a rectangle, |
| 5:09.0 | and every letter gets one, too. |
| 5:11.5 | Each one is a tiny record. |
| 5:13.8 | A letter takes just 36 bytes. |
| 5:17.4 | With that ruler, the rest comes easily. |
| 5:20.4 | A border is a big box, minus a smaller one, |
| 5:23.8 | and nobody visits the empty middle. |
| 5:27.1 | A box’s soft shadow is that box, out of focus. |
| 5:31.3 | To blur a picture, every pixel reads hundreds of others. |
| 5:35.5 | But a box is simple, so there is a formula. |
| 5:38.7 | Four samples are enough for each pixel, |
| 5:41.8 | and the shadow comes out finished. |
| 5:45.7 | A gradient is a strip of colors. |
| 5:48.4 | Each pixel asks: how far along am I? |
| 5:51.9 | Across, out from the middle, or around. One strip does for all. |
| 5:57.5 | Pictures come in kinds, and each is kept its own way. |
| 6:01.4 | Tiny plain ones share one sheet. |
| 6:04.2 | A photo gets a place of its own. |
| 6:07.4 | Ruin halves it, and halves it again, |
| 6:10.0 | and sends only the size it needs. |
| 6:13.6 | Game art often comes packed, |
| 6:16.5 | with its smaller copies already made. |
| 6:19.7 | It goes over still packed, in a quarter of the room. |
| 6:24.2 | The GPU unpacks each square as it is read. |
| 6:27.8 | A game’s live picture is never copied. |
| 6:30.6 | Pixels read it in place, new every frame, |
| 6:34.0 | from the smaller copy that fits, if it has them. |
| 6:37.4 | And if it holds light, each pixel turns that into color. |
| 6:41.5 | Whatever the kind, a pixel mixes the four nearest colors. |
| 6:46.8 | Once nothing draws a picture, its room is given back. |
| 6:50.0 | A few wait a while, in case they return. |
| 6:54.9 | A letter is harder. It is all curves. |
| 6:58.5 | Working those out in every pixel, every time, is slow. |
| 7:03.0 | So Ruin does it once, for the size it needs, |
| 7:06.1 | and keeps the little picture on a sheet. |
| 7:09.5 | To write a word, each letter copies its picture, |
| 7:13.8 | in whatever color the word is. |
| 7:17.8 | A letter can also fall between two pixels, |
| 7:20.9 | so there are up to four of each, a quarter apart. |
| 7:25.0 | Now make that picture bigger. |
| 7:27.6 | It turns soft. It only knows one size. |
| 7:31.4 | So from 48 pixels up, a letter is kept another way. |
| 7:35.6 | Every dot holds how far away the outline is, |
| 7:39.3 | three times over, to keep the corners sharp. |
| 7:42.4 | So any pixel can find the edge, |
| 7:44.9 | and one little picture is sharp at any size, |
| 7:48.1 | turned, tilted, or right up close. |
| 7:53.2 | Icons and charts are curves, too. |
| 7:56.5 | Small, an icon gets a picture, like a letter. |
| 8:00.0 | Zoomed in, a picture would go soft again, |
| 8:02.8 | so big, zoomed or changing shapes use their curves. |
| 8:07.1 | Sorted into squares, so each pixel checks only a few. |
| 8:11.2 | You can zoom in all the way. |
| 8:15.0 | This list is longer than its window. |
| 8:17.8 | So every row is told where its window is. |
| 8:20.3 | A pixel works out the row, then the window, |
| 8:23.4 | and multiplies the two. |
| 8:27.1 | Frosted glass takes a copy of what is behind, |
| 8:29.7 | blurs it across, and then down, |
| 8:33.7 | and lays the pane on top. |
| 8:39.0 | No GPU? The processor can draw it all. |
| 8:42.9 | It has a few workers, not thousands, |
| 8:45.8 | so each one takes a band of the screen, |
| 8:48.7 | small enough to fit its quick, nearby memory. |
| 8:52.3 | They do the sums only where there is an edge, |
| 8:56.3 | and fill the rest of the row in one go. |
| 9:00.2 | And what a solid box covers up |
| 9:02.9 | is never drawn at all. The GPU skips it, too. |
| 9:07.3 | And when a page scrolls? |
| 9:09.7 | It slides over the pixels it already has, |
| 9:13.2 | and draws only the new strip. |
| 9:16.3 | Two ways to draw a button, |
| 9:19.6 | but one list, and the same sums. |
| 9:23.3 | So the two pictures match, |
| 9:26.3 | on a gaming PC, or a tiny board with no GPU. |
| 9:31.3 | That was one frame. Now, the next. |
| 9:35.2 | Nothing has changed, so there is almost nothing to do. |
| 9:39.0 | Touch one button… |
| 9:41.1 | and Ruin works out that one again. |
| 9:46.8 | That was the way out. Now, the way back. |
| 9:53.0 | A mouse, a finger, a key, a gamepad. They all come in by the same door. |
| 9:58.3 | A pointer is just a spot: so far across, so far down. |
| 10:02.5 | Ruin goes from the front to the back, and asks: is it on you? |
| 10:07.5 | The first to say yes has it. |
| 10:10.7 | A finger is wide, so a near miss still finds the button. |
| 10:15.1 | And if nobody says yes, the game can have it. |
| 10:20.4 | A key has no spot, so it goes to whoever has the focus. |
| 10:25.2 | Press an arrow, or push a stick, and the focus hops to the nearest that way. |
| 10:31.0 | Go back the other way, and it returns to where it came from. |
| 10:35.3 | And up to eight can play at one screen, each with a focus of their own. |
| 10:41.6 | Down on Play, and up on Play: that is a click. |
| 10:45.5 | Slide off before letting go, and it is not. |
| 10:49.0 | By mouse, by key, or by gamepad, the news is the same: activated. |
| 10:54.7 | The button is told first, then its parent, and on up the family. |
| 10:59.7 | Anyone on the way can be listening. |
| 11:02.5 | And it waits on a list, until the game is ready to read it. |
| 11:08.8 | The game knows how much gold you have. The page only knows its name. |
| 11:13.7 | Once, at the start, Ruin notes who reads which name. |
| 11:17.8 | Buy a lamp, and the gold goes down. |
| 11:20.6 | Only the ones that read it get a visit. |
| 11:23.9 | If the answer is the same as before, nothing on the page changes. |
| 11:28.1 | Change it ten times in one frame, and it is still one visit. |
| 11:32.0 | It works backwards, too. Type a name, and the game has it. |
| 11:36.5 | And off go the changes, through all six steps again. |
| 11:43.4 | But what if the game and the page are on different threads? |
| 11:47.8 | The game does not reach across. It sends a copy of its numbers. |
| 11:52.6 | The page keeps that copy, and follows it. |
| 11:55.6 | And the clicks come back the same way. |
| 11:58.6 | So neither has to stop and wait. |
| 12:03.6 | So, the whole way, once more. |
| 12:05.7 | The document says what there is. |
| 12:08.3 | Style says how it looks. |
| 12:10.8 | Layout says where it goes. |
| 12:13.4 | Paint says what to draw, and in what order. |
| 12:15.9 | The mirror takes only what changed. |
| 12:18.5 | And every pixel does its own small sum. |
| 12:21.8 | And there it is: a button. |
| 12:26.4 | And the same page goes almost anywhere: |
| 12:29.0 | to desktops, browsers, phones, game engines… |
| 12:32.6 | even a Game Boy Advance. |
| 12:38.5 | Extraordinary. |

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. It needs a GPU,
and ffmpeg on the path.
