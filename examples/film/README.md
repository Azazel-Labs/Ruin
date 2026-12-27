# The secret life of a button

A film of fifteen and a half minutes about how Ruin works: a button on its way from markup to pixels, in six steps, and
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
| [`4-box.html`](4-box.html) | 1:40.8 to 2:04.6 | A box: the word, its padding, border and margin, and two margins that overlap |
| [`4-ask.html`](4-ask.html) | 2:04.6 to 2:29.8 | Widths go down from parent to child, and heights come back up |
| [`4-words.html`](4-words.html) | 2:29.8 to 2:56.2 | Lines of words: where they break, the baseline, a float, and a narrower box |
| [`4-flex.html`](4-flex.html) | 2:56.2 to 3:21.8 | A row: who grows, who shrinks, how far, and wrapping |
| [`4-grid.html`](4-grid.html) | 3:21.8 to 3:47.8 | A grid: set sizes and shares, a cell that spans, and named areas with a second plan for a narrow box |
| [`4-pin.html`](4-pin.html) | 3:47.8 to 4:13.4 | Out of line: a badge on a corner, a bar on the window, and a tooltip tied to its button |
| [`4-keep.html`](4-keep.html) | 4:13.4 to 4:39.2 | Layout keeps its answers, and a change asks only whom it reaches |
| [`step-4.html`](step-4.html) | 4:39.2 to 4:44.9 | Step 4's card: Paint |
| [`5-queue.html`](5-queue.html) | 4:44.9 to 5:01.9 | The drawing order, back to front, which `z-index` takes out of the tree's |
| [`6-press.html`](6-press.html) | 5:01.9 to 5:18.9 | Paint turns a button into four things to draw |
| [`step-5.html`](step-5.html) | 5:18.9 to 5:24.9 | Step 5's card: Mirror |
| [`7-mirror.html`](7-mirror.html) | 5:24.9 to 5:37.9 | Only what changed crosses to the render thread's copy |
| [`7-parcel.html`](7-parcel.html) | 5:37.9 to 6:07.7 | What a change's parcel holds, why they're opened in order, and why there are only two |
| [`7-homes.html`](7-homes.html) | 6:07.7 to 6:34.2 | Which thread a page lives on: the game's, one of its own, or Ruin's window's three |
| [`7-big.html`](7-big.html) | 6:34.2 to 7:08.8 | A big change: the game waits, or plays on with the copy it has; and pages kept apart |
| [`step-6.html`](step-6.html) | 7:08.8 to 7:14.6 | Step 6's card: Draw |
| [`8-pixels.html`](8-pixels.html) | 7:14.6 to 7:34.5 | The GPU gives each pixel its color by how much of it the button covers |
| [`9-ruler.html`](9-ruler.html) | 7:34.5 to 7:53.0 | How far a pixel is from the edge: to a side, or to the middle of a corner's curve |
| [`10-quads.html`](10-quads.html) | 7:53.0 to 8:15.1 | The GPU draws a rectangle for each thing on the list, from a record of 36 bytes |
| [`11-shadow.html`](11-shadow.html) | 8:15.1 to 8:43.4 | A border is a box less a smaller one, and a soft shadow is a formula |
| [`12-color.html`](12-color.html) | 8:43.4 to 8:55.2 | Gradients read a strip of colors |
| [`12-picture.html`](12-picture.html) | 8:55.2 to 9:52.6 | Tiny pictures share a sheet; a photo gets a texture at the one size it needs; BC7 art stays packed; a game's own texture is read in place |
| [`13-letter.html`](13-letter.html) | 9:52.6 to 10:22.7 | A small letter is worked out once into a picture, and copied from there |
| [`14-field.html`](14-field.html) | 10:22.7 to 10:50.9 | A big letter is kept as distances to its outline, so it's sharp at any size |
| [`15-curves.html`](15-curves.html) | 10:50.9 to 11:12.7 | Icons and charts: a picture when small, their own curves when big, zoomed or changing |
| [`16-window.html`](16-window.html) | 11:12.7 to 11:36.7 | Clipping multiplies two answers; frosted glass blurs a copy across, then down |
| [`17-bands.html`](17-bands.html) | 11:36.7 to 12:05.0 | The CPU: a band of the screen a thread, sums only at the edges, nothing for what's hidden |
| [`18-match.html`](18-match.html) | 12:05.0 to 12:29.0 | Scrolling moves the pixels it has, and the GPU's and the CPU's pictures match |
| [`19-hush.html`](19-hush.html) | 12:29.0 to 12:44.7 | The next frame: a hover touches one button |
| [`19-back.html`](19-back.html) | 12:44.7 to 12:50.7 | The way back's card |
| [`19-door.html`](19-door.html) | 12:50.7 to 13:18.1 | Input: a pointer is asked about from front to back, and what nobody takes is the game's |
| [`19-focus.html`](19-focus.html) | 13:18.1 to 13:39.3 | Keys and gamepads go to the focus, which moves to the nearest that way; up to eight have one each |
| [`19-event.html`](19-event.html) | 13:39.3 to 14:06.5 | What a click is, who is told of it, and the list the game reads |
| [`19-names.html`](19-names.html) | 14:06.5 to 14:41.1 | Data binding: a value has a name, and only what reads it is worked out again |
| [`19-post.html`](19-post.html) | 14:41.1 to 15:01.3 | A game and a page on threads of their own send copies |
| [`20-again.html`](20-again.html) | 15:01.3 to 15:24.3 | All six steps once more |
| [`21-migrate.html`](21-migrate.html) | 15:24.3 to 15:39.8 | The same page on every screen |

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
| 1:41.5 | How big is a button? Start with the word inside it. |
| 1:45.5 | Around the word goes padding. That is room to breathe. |
| 1:49.6 | Around that, a border. |
| 1:52.0 | And outside it all, a margin, to keep the neighbors back. |
| 1:56.5 | But stack two, and their margins do not add up. |
| 2:00.7 | They overlap, and the bigger one wins. |
| 2:05.3 | Nobody can be placed until everybody has a size. So they talk. |
| 2:09.7 | The page tells its menu how wide to be. |
| 2:13.5 | The menu tells its buttons, and so on, down to the words. |
| 2:17.7 | Then the answers come back: if I am that wide, I am this tall. |
| 2:22.1 | And each parent grows, to hold its children. |
| 2:25.5 | Mostly, widths go down, and heights come back up. |
| 2:30.5 | Words fill a line, one by one, until the next will not fit. |
| 2:35.1 | Then they start another. |
| 2:38.2 | Big or small, they all stand on the same line: the baseline. |
| 2:43.7 | Put a picture at the side, and the words go around it. |
| 2:48.2 | Make the box narrower, and the lines break again. |
| 2:51.6 | The paragraph gets taller, and pushes down whatever comes after. |
| 2:56.9 | In a row, there is give and take. |
| 3:00.0 | If there is room to spare, some ask for more: two shares, or one, or none. |
| 3:05.6 | If it is tight, they all give a little. |
| 3:08.7 | But nobody gets narrower than their longest word. |
| 3:13.0 | Or a row may wrap. Then nobody has to squeeze. |
| 3:17.3 | Whoever does not fit starts a new line, just as words do. |
| 3:22.5 | A row goes one way. A grid goes both ways at once. |
| 3:26.7 | Some columns have a set size. The rest share what is left. |
| 3:31.5 | One thing can take several squares, and the others fill in around it. |
| 3:36.7 | Or give each piece a name, and draw a little plan. |
| 3:40.8 | If the box gets narrow, use another plan. |
| 3:44.2 | The same pieces, now arranged for a phone. |
| 3:48.5 | Not everyone stands in line. Some step out, and the rest close up. |
| 3:53.2 | A badge is pinned to a corner of its button. |
| 3:56.5 | A health bar is pinned to the window, and the page scrolls under it. |
| 4:00.7 | And a tooltip is tied to its button. Where one goes, the other follows. |
| 4:05.3 | No room above? Then it tries below. |
| 4:08.7 | And nobody in line has to move for any of them. |
| 4:14.1 | That is a lot of questions. So Ruin writes down the answers. |
| 4:19.2 | Now one label changes. |
| 4:21.2 | Its button is asked again. Then the row, and the page. |
| 4:24.6 | Everyone else already has an answer, and nobody bothers them. |
| 4:29.4 | And if the new word fits where the old one was, not even the row is asked. |
| 4:34.3 | So on a page of thousands, a small change stays small. |
| 4:39.6 | Step four. Paint: what to draw, and in what order. |
| 4:45.6 | Paint works from back to front. |
| 4:48.2 | Whoever is drawn last ends up on top. |
| 4:51.5 | In this order, the tooltip gets covered. |
| 4:54.5 | So it asks to go last. |
| 4:58.5 | And now nothing covers it. |
| 5:02.6 | Up close, a button is not one thing. |
| 5:06.1 | It is four simple shapes. |
| 5:08.6 | A shadow. |
| 5:10.4 | A rectangle. |
| 5:12.2 | A border. |
| 5:14.0 | And a word. |
| 5:15.8 | That list is all Ruin draws from. |
| 5:19.3 | Step five. Mirror: a copy, kept up by its changes. |
| 5:25.6 | The page works on one thread. |
| 5:28.3 | Drawing has its own copy of the list, on another. |
| 5:31.3 | When something changes, |
| 5:33.2 | only the change makes the trip. |
| 5:35.7 | And they match again. |
| 5:38.6 | So what is in that little parcel? |
| 5:41.2 | Which items on the list changed, and what they are now. |
| 5:45.5 | If only the clock moved, the box is almost empty. |
| 5:49.1 | Each one builds on the last, so they go in order, and none may be lost. |
| 5:54.8 | If drawing falls behind, it opens what is waiting, and draws once. |
| 5:59.3 | There are only two boxes. Empty ones go back, to be filled again. |
| 6:04.0 | So the page can never get too far ahead. |
| 6:08.4 | A page needs a thread to live on. Which one is up to the game. |
| 6:12.5 | It can share the game’s own. That is simple, but they take turns. |
| 6:18.0 | Or it can have a thread to itself, and then both work at once. |
| 6:22.8 | Ruin’s own window has three: one listens, one keeps the page, one draws. |
| 6:28.7 | A page can even move house. But only one thread may touch it at a time. |
| 6:34.9 | Now for something big. Somebody opens the inventory. |
| 6:38.8 | Hundreds of new things need a look, a size, and a place. |
| 6:43.2 | That can take longer than one frame. |
| 6:46.1 | If the page shares the game’s thread, the game has to wait. |
| 6:50.2 | On its own thread, the game plays on, and draws the copy it has. |
| 6:55.3 | Then the whole change lands at once. Never half a page. |
| 6:59.6 | And pages can be kept apart, each with its own list, and its own copy. |
| 7:04.6 | So while the big one is busy, the health bar keeps up. |
| 7:09.2 | Step six. Draw: the color of every pixel. |
| 7:15.3 | A screen is a grid of tiny squares. |
| 7:18.6 | Each one asks: how much of me does the button cover? |
| 7:22.8 | All of me? Then its color. |
| 7:25.2 | None of me? Then I stay as I am. |
| 7:28.0 | Half of me? Then half its color. |
| 7:31.0 | And from far away, the edge is smooth. |
| 7:35.2 | How does it know? It measures. |
| 7:37.8 | By a side, that is the distance to the side. |
| 7:41.3 | In a corner, it measures to the middle of the curve, |
| 7:44.4 | and takes that from the radius. |
| 7:47.6 | There is no picture of a button in there. |
| 7:50.0 | Only sums, so it is sharp at any size. |
| 7:53.7 | A full HD screen has two million pixels. |
| 7:57.9 | A GPU works on thousands of them at once. |
| 8:01.5 | And only where there is something to draw. |
| 8:04.2 | So everything on the list gets a rectangle, |
| 8:07.4 | and every letter gets one, too. |
| 8:09.9 | Each one is a tiny record. |
| 8:12.2 | A letter takes just 36 bytes. |
| 8:15.8 | With that ruler, the rest comes easily. |
| 8:18.8 | A border is a big box, minus a smaller one, |
| 8:22.2 | and nobody visits the empty middle. |
| 8:25.5 | A box’s soft shadow is that box, out of focus. |
| 8:29.7 | To blur a picture, every pixel reads hundreds of others. |
| 8:33.9 | But a box is simple, so there is a formula. |
| 8:37.1 | Four samples are enough for each pixel, |
| 8:40.2 | and the shadow comes out finished. |
| 8:44.1 | A gradient is a strip of colors. |
| 8:46.8 | Each pixel asks: how far along am I? |
| 8:50.3 | Across, out from the middle, or around. One strip does for all. |
| 8:55.9 | Pictures come in kinds, and each is kept its own way. |
| 8:59.8 | Tiny plain ones share one sheet. |
| 9:02.6 | A photo gets a place of its own. |
| 9:05.8 | Ruin halves it, and halves it again, |
| 9:08.4 | and sends only the size it needs. |
| 9:12.0 | Game art often comes packed, |
| 9:14.9 | with its smaller copies already made. |
| 9:18.1 | It goes over still packed, in a quarter of the room. |
| 9:22.6 | The GPU unpacks each square as it is read. |
| 9:26.2 | A game’s live picture is never copied. |
| 9:29.0 | Pixels read it in place, new every frame, |
| 9:32.4 | from the smaller copy that fits, if it has them. |
| 9:35.8 | And if it holds light, each pixel turns that into color. |
| 9:39.9 | Whatever the kind, a pixel mixes the four nearest colors. |
| 9:45.2 | Once nothing draws a picture, its room is given back. |
| 9:48.4 | A few wait a while, in case they return. |
| 9:53.3 | A letter is harder. It is all curves. |
| 9:56.9 | Working those out in every pixel, every time, is slow. |
| 10:01.4 | So Ruin does it once, for the size it needs, |
| 10:04.5 | and keeps the little picture on a sheet. |
| 10:07.9 | To write a word, each letter copies its picture, |
| 10:12.2 | in whatever color the word is. |
| 10:16.2 | A letter can also fall between two pixels, |
| 10:19.3 | so there are up to four of each, a quarter apart. |
| 10:23.4 | Now make that picture bigger. |
| 10:26.0 | It turns soft. It only knows one size. |
| 10:29.8 | So from 48 pixels up, a letter is kept another way. |
| 10:34.0 | Every dot holds how far away the outline is, |
| 10:37.7 | three times over, to keep the corners sharp. |
| 10:40.8 | So any pixel can find the edge, |
| 10:43.3 | and one little picture is sharp at any size, |
| 10:46.5 | turned, tilted, or right up close. |
| 10:51.6 | Icons and charts are curves, too. |
| 10:54.9 | Small, an icon gets a picture, like a letter. |
| 10:58.4 | Zoomed in, a picture would go soft again, |
| 11:01.2 | so big, zoomed or changing shapes use their curves. |
| 11:05.5 | Sorted into squares, so each pixel checks only a few. |
| 11:09.6 | You can zoom in all the way. |
| 11:13.4 | This list is longer than its window. |
| 11:16.2 | So every row is told where its window is. |
| 11:18.7 | A pixel works out the row, then the window, |
| 11:21.8 | and multiplies the two. |
| 11:25.5 | Frosted glass takes a copy of what is behind, |
| 11:28.1 | blurs it across, and then down, |
| 11:32.1 | and lays the pane on top. |
| 11:37.4 | No GPU? The processor can draw it all. |
| 11:41.3 | It has a few workers, not thousands, |
| 11:44.2 | so each one takes a band of the screen, |
| 11:47.1 | small enough to fit its quick, nearby memory. |
| 11:50.7 | They do the sums only where there is an edge, |
| 11:54.7 | and fill the rest of the row in one go. |
| 11:58.6 | And what a solid box covers up |
| 12:01.3 | is never drawn at all. The GPU skips it, too. |
| 12:05.7 | And when a page scrolls? |
| 12:08.1 | It slides over the pixels it already has, |
| 12:11.6 | and draws only the new strip. |
| 12:14.7 | Two ways to draw a button, |
| 12:18.0 | but one list, and the same sums. |
| 12:21.7 | So the two pictures match, |
| 12:24.7 | on a gaming PC, or a tiny board with no GPU. |
| 12:29.7 | That was one frame. Now, the next. |
| 12:33.6 | Nothing has changed, so there is almost nothing to do. |
| 12:37.4 | Touch one button… |
| 12:39.5 | and Ruin works out that one again. |
| 12:45.2 | That was the way out. Now, the way back. |
| 12:51.4 | A mouse, a finger, a key, a gamepad. They all come in by the same door. |
| 12:56.7 | A pointer is just a spot: so far across, so far down. |
| 13:00.9 | Ruin goes from the front to the back, and asks: is it on you? |
| 13:05.9 | The first to say yes has it. |
| 13:09.1 | A finger is wide, so a near miss still finds the button. |
| 13:13.5 | And if nobody says yes, the game can have it. |
| 13:18.8 | A key has no spot, so it goes to whoever has the focus. |
| 13:23.6 | Press an arrow, or push a stick, and the focus hops to the nearest that way. |
| 13:29.4 | Go back the other way, and it returns to where it came from. |
| 13:33.7 | And up to eight can play at one screen, each with a focus of their own. |
| 13:40.0 | Down on Play, and up on Play: that is a click. |
| 13:43.9 | Slide off before letting go, and it is not. |
| 13:47.4 | By mouse, by key, or by gamepad, the news is the same: activated. |
| 13:53.1 | The button is told first, then its parent, and on up the family. |
| 13:58.1 | Anyone on the way can be listening. |
| 14:00.9 | And it waits on a list, until the game is ready to read it. |
| 14:07.2 | The game knows how much gold you have. The page only knows its name. |
| 14:12.1 | Once, at the start, Ruin notes who reads which name. |
| 14:16.2 | Buy a lamp, and the gold goes down. |
| 14:19.0 | Only the ones that read it get a visit. |
| 14:22.3 | If the answer is the same as before, nothing on the page changes. |
| 14:26.5 | Change it ten times in one frame, and it is still one visit. |
| 14:30.4 | It works backwards, too. Type a name, and the game has it. |
| 14:34.9 | And off go the changes, through all six steps again. |
| 14:41.8 | But what if the game and the page are on different threads? |
| 14:46.2 | The game does not reach across. It sends a copy of its numbers. |
| 14:51.0 | The page keeps that copy, and follows it. |
| 14:54.0 | And the clicks come back the same way. |
| 14:57.0 | So neither has to stop and wait. |
| 15:02.0 | So, the whole way, once more. |
| 15:04.1 | The document says what there is. |
| 15:06.7 | Style says how it looks. |
| 15:09.2 | Layout says where it goes. |
| 15:11.8 | Paint says what to draw, and in what order. |
| 15:14.3 | The mirror takes only what changed. |
| 15:16.9 | And every pixel does its own small sum. |
| 15:20.2 | And there it is: a button. |
| 15:24.8 | And the same page goes almost anywhere: |
| 15:27.4 | to desktops, browsers, phones, game engines… |
| 15:31.0 | even a Game Boy Advance. |
| 15:36.9 | Extraordinary. |

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. It needs a GPU,
and ffmpeg on the path.
