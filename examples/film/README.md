# The secret life of a button

A nine-minute film about how Ruin works: a button on its way from markup to pixels, in six steps. Ruin draws all of
it: each scene is a page of its own, moved by CSS animations and nothing else, so `ruin view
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
| [`4-territory.html`](4-territory.html) | 1:16.8 to 1:40.8 | Layout measures, shares out the space, and lands where a browser does; and again when there's less room |
| [`step-4.html`](step-4.html) | 1:40.8 to 1:46.5 | Step 4's card: Paint |
| [`5-queue.html`](5-queue.html) | 1:46.5 to 2:03.5 | The drawing order, back to front, which `z-index` takes out of the tree's |
| [`6-press.html`](6-press.html) | 2:03.5 to 2:20.5 | Paint turns a button into four things to draw |
| [`step-5.html`](step-5.html) | 2:20.5 to 2:26.5 | Step 5's card: Mirror |
| [`7-mirror.html`](7-mirror.html) | 2:26.5 to 2:39.5 | Only what changed crosses to the render thread's copy |
| [`step-6.html`](step-6.html) | 2:39.5 to 2:45.3 | Step 6's card: Draw |
| [`8-pixels.html`](8-pixels.html) | 2:45.3 to 3:05.2 | The GPU gives each pixel its color by how much of it the button covers |
| [`9-ruler.html`](9-ruler.html) | 3:05.2 to 3:23.7 | How far a pixel is from the edge: to a side, or to the middle of a corner's curve |
| [`10-quads.html`](10-quads.html) | 3:23.7 to 3:45.8 | The GPU draws a rectangle for each thing on the list, from a record of 36 bytes |
| [`11-shadow.html`](11-shadow.html) | 3:45.8 to 4:14.1 | A border is a box less a smaller one, and a soft shadow is a formula |
| [`12-color.html`](12-color.html) | 4:14.1 to 4:25.9 | Gradients read a strip of colors |
| [`12-picture.html`](12-picture.html) | 4:25.9 to 5:23.3 | Tiny pictures share a sheet; a photo gets a texture at the one size it needs; BC7 art stays packed; a game's own texture is read in place |
| [`13-letter.html`](13-letter.html) | 5:23.3 to 5:53.4 | A small letter is worked out once into a picture, and copied from there |
| [`14-field.html`](14-field.html) | 5:53.4 to 6:21.6 | A big letter is kept as distances to its outline, so it's sharp at any size |
| [`15-curves.html`](15-curves.html) | 6:21.6 to 6:43.4 | Icons and charts: a picture when small, their own curves when big, zoomed or changing |
| [`16-window.html`](16-window.html) | 6:43.4 to 7:07.4 | Clipping multiplies two answers; frosted glass blurs a copy across, then down |
| [`17-bands.html`](17-bands.html) | 7:07.4 to 7:35.7 | The CPU: a band of the screen a thread, sums only at the edges, nothing for what's hidden |
| [`18-match.html`](18-match.html) | 7:35.7 to 7:59.7 | Scrolling moves the pixels it has, and the GPU's and the CPU's pictures match |
| [`19-hush.html`](19-hush.html) | 7:59.7 to 8:15.4 | The next frame: a hover touches one button |
| [`20-again.html`](20-again.html) | 8:15.4 to 8:38.4 | All six steps once more |
| [`21-migrate.html`](21-migrate.html) | 8:38.4 to 8:53.9 | The same page on every screen |

[`scenes.txt`](scenes.txt) has their order and lengths, and [`film.css`](film.css) what they share: the colors, the
buttons with eyes and legs, the subtitles, the notes in the corner, and the slanted sheets that carry one scene into
the next. `pixels.png` in scene 8 is that button drawn by Ruin 32 pixels wide, from [`pixels.html`](pixels.html). The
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
| 1:30.5 | And that is just where a browser puts them. |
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
| 2:39.9 | Step six. Draw: the color of every pixel. |
| 2:46.0 | A screen is a grid of tiny squares. |
| 2:49.3 | Each one asks: how much of me does the button cover? |
| 2:53.5 | All of me? Then its color. |
| 2:55.9 | None of me? Then I stay as I am. |
| 2:58.7 | Half of me? Then half its color. |
| 3:01.7 | And from far away, the edge is smooth. |
| 3:05.9 | How does it know? It measures. |
| 3:08.5 | By a side, that is the distance to the side. |
| 3:12.0 | In a corner, it measures to the middle of the curve, |
| 3:15.1 | and takes that from the radius. |
| 3:18.3 | There is no picture of a button in there. |
| 3:20.7 | Only sums, so it is sharp at any size. |
| 3:24.4 | A full HD screen has two million pixels. |
| 3:28.6 | A GPU works on thousands of them at once. |
| 3:32.2 | And only where there is something to draw. |
| 3:34.9 | So everything on the list gets a rectangle, |
| 3:38.1 | and every letter gets one, too. |
| 3:40.6 | Each one is a tiny record. |
| 3:42.9 | A letter takes just 36 bytes. |
| 3:46.5 | With that ruler, the rest comes easily. |
| 3:49.5 | A border is a big box, minus a smaller one, |
| 3:52.9 | and nobody visits the empty middle. |
| 3:56.2 | A box’s soft shadow is that box, out of focus. |
| 4:00.4 | To blur a picture, every pixel reads hundreds of others. |
| 4:04.6 | But a box is simple, so there is a formula. |
| 4:07.8 | Four samples are enough for each pixel, |
| 4:10.9 | and the shadow comes out finished. |
| 4:14.8 | A gradient is a strip of colors. |
| 4:17.5 | Each pixel asks: how far along am I? |
| 4:21.0 | Across, out from the middle, or around. One strip does for all. |
| 4:26.6 | Pictures come in kinds, and each is kept its own way. |
| 4:30.5 | Tiny plain ones share one sheet. |
| 4:33.3 | A photo gets a place of its own. |
| 4:36.5 | Ruin halves it, and halves it again, |
| 4:39.1 | and sends only the size it needs. |
| 4:42.7 | Game art often comes packed, |
| 4:45.6 | with its smaller copies already made. |
| 4:48.8 | It goes over still packed, in a quarter of the room. |
| 4:53.3 | The GPU unpacks each square as it is read. |
| 4:56.9 | A game’s live picture is never copied. |
| 4:59.7 | Pixels read it in place, new every frame, |
| 5:03.1 | from the smaller copy that fits, if it has them. |
| 5:06.5 | And if it holds light, each pixel turns that into color. |
| 5:10.6 | Whatever the kind, a pixel mixes the four nearest colors. |
| 5:15.9 | Once nothing draws a picture, its room is given back. |
| 5:19.1 | A few wait a while, in case they return. |
| 5:24.0 | A letter is harder. It is all curves. |
| 5:27.6 | Working those out in every pixel, every time, is slow. |
| 5:32.1 | So Ruin does it once, for the size it needs, |
| 5:35.2 | and keeps the little picture on a sheet. |
| 5:38.6 | To write a word, each letter copies its picture, |
| 5:42.9 | in whatever color the word is. |
| 5:46.9 | A letter can also fall between two pixels, |
| 5:50.0 | so there are up to four of each, a quarter apart. |
| 5:54.1 | Now make that picture bigger. |
| 5:56.7 | It turns soft. It only knows one size. |
| 6:00.5 | So from 48 pixels up, a letter is kept another way. |
| 6:04.7 | Every dot holds how far away the outline is, |
| 6:08.4 | three times over, to keep the corners sharp. |
| 6:11.5 | So any pixel can find the edge, |
| 6:14.0 | and one little picture is sharp at any size, |
| 6:17.2 | turned, tilted, or right up close. |
| 6:22.3 | Icons and charts are curves, too. |
| 6:25.6 | Small, an icon gets a picture, like a letter. |
| 6:29.1 | Zoomed in, a picture would go soft again, |
| 6:31.9 | so big, zoomed or changing shapes use their curves. |
| 6:36.2 | Sorted into squares, so each pixel checks only a few. |
| 6:40.3 | You can zoom in all the way. |
| 6:44.1 | This list is longer than its window. |
| 6:46.9 | So every row is told where its window is. |
| 6:49.4 | A pixel works out the row, then the window, |
| 6:52.5 | and multiplies the two. |
| 6:56.2 | Frosted glass takes a copy of what is behind, |
| 6:58.8 | blurs it across, and then down, |
| 7:02.8 | and lays the pane on top. |
| 7:08.1 | No GPU? The processor can draw it all. |
| 7:12.0 | It has a few workers, not thousands, |
| 7:14.9 | so each one takes a band of the screen, |
| 7:17.8 | small enough to fit its quick, nearby memory. |
| 7:21.4 | They do the sums only where there is an edge, |
| 7:25.4 | and fill the rest of the row in one go. |
| 7:29.3 | And what a solid box covers up |
| 7:32.0 | is never drawn at all. The GPU skips it, too. |
| 7:36.4 | And when a page scrolls? |
| 7:38.8 | It slides over the pixels it already has, |
| 7:42.3 | and draws only the new strip. |
| 7:45.4 | Two ways to draw a button, |
| 7:48.7 | but one list, and the same sums. |
| 7:52.4 | So the two pictures match, |
| 7:55.4 | on a gaming PC, or a tiny board with no GPU. |
| 8:00.4 | That was one frame. Now, the next. |
| 8:04.3 | Nothing has changed, so there is almost nothing to do. |
| 8:08.1 | Touch one button… |
| 8:10.2 | and Ruin works out that one again. |
| 8:16.1 | So, the whole way, once more. |
| 8:18.2 | The document says what there is. |
| 8:20.8 | Style says how it looks. |
| 8:23.3 | Layout says where it goes. |
| 8:25.9 | Paint says what to draw, and in what order. |
| 8:28.4 | The mirror takes only what changed. |
| 8:31.0 | And every pixel does its own small sum. |
| 8:34.3 | And there it is: a button. |
| 8:38.9 | And the same page goes almost anywhere: |
| 8:41.5 | to desktops, browsers, phones, game engines… |
| 8:45.1 | even a Game Boy Advance. |
| 8:51.0 | Extraordinary. |

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. It needs a GPU,
and ffmpeg on the path.
