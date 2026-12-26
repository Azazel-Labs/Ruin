# The secret life of a button

A film of twenty minutes about how Ruin works: a button on its way from markup to pixels, in six steps, and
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
| [`3-rules.html`](3-rules.html) | 1:11.8 to 1:43.4 | How it really goes: a button looks up its own rules; the more exact one wins, then the later one; and a font comes down from the parent |
| [`step-3.html`](step-3.html) | 1:43.4 to 1:48.4 | Step 3's card: Layout |
| [`4-territory.html`](4-territory.html) | 1:48.4 to 2:12.4 | Layout measures, shares out the space, and lands where the web's standard says; and again when there's less room |
| [`4-box.html`](4-box.html) | 2:12.4 to 2:36.2 | A box: the word, its padding, border and margin, and two margins that overlap |
| [`4-ask.html`](4-ask.html) | 2:36.2 to 3:01.4 | Widths go down from parent to child, and heights come back up |
| [`4-letters.html`](4-letters.html) | 3:01.4 to 3:30.8 | From text to letters: a font, another that lends what it lacks, pairs moved closer, Arabic put in order, and a word kept for the next time |
| [`4-words.html`](4-words.html) | 3:30.8 to 3:57.2 | Lines of words: where they break, the baseline, a float, and a narrower box |
| [`4-flex.html`](4-flex.html) | 3:57.2 to 4:22.8 | A row: who grows, who shrinks, how far, and wrapping |
| [`4-grid.html`](4-grid.html) | 4:22.8 to 4:48.8 | A grid: set sizes and shares, a cell that spans, and named areas with a second plan for a narrow box |
| [`4-pin.html`](4-pin.html) | 4:48.8 to 5:14.4 | Out of line: a badge on a corner, a bar on the window, and a tooltip tied to its button |
| [`4-keep.html`](4-keep.html) | 5:14.4 to 5:40.2 | Layout keeps its answers, and a change asks only whom it reaches |
| [`step-4.html`](step-4.html) | 5:40.2 to 5:45.9 | Step 4's card: Paint |
| [`5-queue.html`](5-queue.html) | 5:45.9 to 6:02.9 | The drawing order, back to front, which `z-index` takes out of the tree's |
| [`6-press.html`](6-press.html) | 6:02.9 to 6:19.9 | Paint turns a button into four things to draw |
| [`step-5.html`](step-5.html) | 6:19.9 to 6:25.9 | Step 5's card: Mirror |
| [`7-mirror.html`](7-mirror.html) | 6:25.9 to 6:38.9 | Only what changed crosses to the render thread's copy |
| [`7-parcel.html`](7-parcel.html) | 6:38.9 to 7:08.7 | What a change's parcel holds, why they're opened in order, and why there are only two |
| [`7-homes.html`](7-homes.html) | 7:08.7 to 7:35.2 | Which thread a page lives on: the game's, one of its own, or Ruin's window's three |
| [`7-big.html`](7-big.html) | 7:35.2 to 8:09.8 | A big change: the game waits, or plays on with the copy it has; and pages kept apart |
| [`step-6.html`](step-6.html) | 8:09.8 to 8:15.6 | Step 6's card: Draw |
| [`8-pixels.html`](8-pixels.html) | 8:15.6 to 8:35.5 | The GPU gives each pixel its color by how much of it the button covers |
| [`9-ruler.html`](9-ruler.html) | 8:35.5 to 8:54.0 | How far a pixel is from the edge: to a side, or to the middle of a corner's curve |
| [`9-cut.html`](9-cut.html) | 8:54.0 to 9:28.8 | In a parallel universe: Impeller cuts the button into triangles, tests each pixel in four places, and makes its programs before the app ships |
| [`10-quads.html`](10-quads.html) | 9:28.8 to 9:50.9 | The GPU draws a rectangle for each thing on the list, from a record of 36 bytes |
| [`11-shadow.html`](11-shadow.html) | 9:50.9 to 10:19.2 | A border is a box less a smaller one, and a soft shadow is a formula |
| [`12-color.html`](12-color.html) | 10:19.2 to 10:31.0 | Gradients read a strip of colors |
| [`12-through.html`](12-through.html) | 10:31.0 to 11:01.4 | See-through color: a mix of new and old, in order, and two things that fade each alone or as one |
| [`12-picture.html`](12-picture.html) | 11:01.4 to 11:58.8 | Tiny pictures share a sheet; a photo gets a texture at the one size it needs; BC7 art stays packed; a game's own texture is read in place |
| [`13-letter.html`](13-letter.html) | 11:58.8 to 12:28.9 | A small letter is worked out once into a picture, and copied from there |
| [`14-field.html`](14-field.html) | 12:28.9 to 12:57.1 | A big letter is kept as distances to its outline, so it's sharp at any size |
| [`15-curves.html`](15-curves.html) | 12:57.1 to 13:18.9 | Icons and charts: a picture when small, their own curves when big, zoomed or changing |
| [`15-tiles.html`](15-tiles.html) | 13:18.9 to 13:53.3 | In another: Vello covers every outline in tiles, and fills what is between them |
| [`16-window.html`](16-window.html) | 13:53.3 to 14:17.3 | Clipping multiplies two answers; frosted glass blurs a copy across, then down |
| [`17-bands.html`](17-bands.html) | 14:17.3 to 14:45.6 | The CPU: a band of the screen a thread, sums only at the edges, nothing for what's hidden |
| [`18-match.html`](18-match.html) | 14:45.6 to 15:09.6 | Scrolling moves the pixels it has, and the GPU's and the CPU's pictures match |
| [`18-wait.html`](18-wait.html) | 15:09.6 to 15:38.2 | The last hop: a finished picture waits for the screen's beat, in a line kept to two |
| [`19-hush.html`](19-hush.html) | 15:38.2 to 15:53.9 | The next frame: a hover touches one button |
| [`19-paint.html`](19-paint.html) | 15:53.9 to 16:25.9 | In the plainest: a program paints everything again in every frame, which suits many games |
| [`19-fade.html`](19-fade.html) | 16:25.9 to 16:56.6 | A fade: one note for the GPU, then only the time, four bytes a frame |
| [`19-back.html`](19-back.html) | 16:56.6 to 17:02.6 | The way back's card |
| [`19-door.html`](19-door.html) | 17:02.6 to 17:30.0 | Input: a pointer is asked about from front to back, and what nobody takes is the game's |
| [`19-focus.html`](19-focus.html) | 17:30.0 to 17:51.2 | Keys and gamepads go to the focus, which moves to the nearest that way; up to eight have one each |
| [`19-event.html`](19-event.html) | 17:51.2 to 18:18.4 | What a click is, who is told of it, and the list the game reads |
| [`19-names.html`](19-names.html) | 18:18.4 to 18:53.0 | Data binding: a value has a name, and only what reads it is worked out again |
| [`19-post.html`](19-post.html) | 18:53.0 to 19:13.2 | A game and a page on threads of their own send copies |
| [`20-again.html`](20-again.html) | 19:13.2 to 19:36.2 | All six steps once more |
| [`20-why.html`](20-why.html) | 19:36.2 to 20:05.6 | Why Ruin does it its way, and its logo |
| [`21-migrate.html`](21-migrate.html) | 20:05.6 to 20:21.1 | The same page on every screen |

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
| 1:12.5 | In truth, the rules do not go looking for buttons. Each button looks up its own. |
| 1:18.7 | They are filed by name, by class and by kind, so it opens only a few drawers. |
| 1:24.6 | Sometimes two of them disagree. One says gray. One says red. |
| 1:29.4 | The more exact one wins: a rule for Play beats a rule for every button. |
| 1:34.7 | And if it is a tie, the later one wins. |
| 1:37.9 | Some things nobody has to say. The font can come down from the parent. |
| 1:43.8 | Step three. Layout: where each thing goes. |
| 1:49.1 | All dressed up, and nowhere to stand. |
| 1:53.2 | First, each one is measured. |
| 1:56.4 | That leaves some space over, |
| 1:59.0 | which is shared out evenly. |
| 2:02.1 | And that is just where the web’s own standard puts them. |
| 2:06.7 | If the window gets narrower, |
| 2:09.3 | it all happens again. |
| 2:13.1 | How big is a button? Start with the word inside it. |
| 2:17.1 | Around the word goes padding. That is room to breathe. |
| 2:21.2 | Around that, a border. |
| 2:23.6 | And outside it all, a margin, to keep the neighbors back. |
| 2:28.1 | But stack two, and their margins do not add up. |
| 2:32.3 | They overlap, and the bigger one wins. |
| 2:36.9 | Nobody can be placed until everybody has a size. So they talk. |
| 2:41.3 | The page tells its menu how wide to be. |
| 2:45.1 | The menu tells its buttons, and so on, down to the words. |
| 2:49.3 | Then the answers come back: if I am that wide, I am this tall. |
| 2:53.7 | And each parent grows, to hold its children. |
| 2:57.1 | Mostly, widths go down, and heights come back up. |
| 3:02.1 | But before a word can be measured, its letters need a font. |
| 3:06.5 | If that font lacks one, another font lends it. |
| 3:10.3 | Some pairs look too far apart, so they move a little closer. |
| 3:15.2 | Arabic runs from right to left. Ruin puts it in order, even in the middle of an English line. |
| 3:22.6 | That is a lot of work for a word, so it is done once, and kept. |
| 3:27.4 | The next time the word is needed, it is ready. |
| 3:31.5 | Words fill a line, one by one, until the next will not fit. |
| 3:36.1 | Then they start another. |
| 3:39.2 | Big or small, they all stand on the same line: the baseline. |
| 3:44.7 | Put a picture at the side, and the words go around it. |
| 3:49.2 | Make the box narrower, and the lines break again. |
| 3:52.6 | The paragraph gets taller, and pushes down whatever comes after. |
| 3:57.9 | In a row, there is give and take. |
| 4:01.0 | If there is room to spare, some ask for more: two shares, or one, or none. |
| 4:06.6 | If it is tight, they all give a little. |
| 4:09.7 | But nobody gets narrower than their longest word. |
| 4:14.0 | Or a row may wrap. Then nobody has to squeeze. |
| 4:18.3 | Whoever does not fit starts a new line, just as words do. |
| 4:23.5 | A row goes one way. A grid goes both ways at once. |
| 4:27.7 | Some columns have a set size. The rest share what is left. |
| 4:32.5 | One thing can take several squares, and the others fill in around it. |
| 4:37.7 | Or give each piece a name, and draw a little plan. |
| 4:41.8 | If the box gets narrow, use another plan. |
| 4:45.2 | The same pieces, now arranged for a phone. |
| 4:49.5 | Not everyone stands in line. Some step out, and the rest close up. |
| 4:54.2 | A badge is pinned to a corner of its button. |
| 4:57.5 | A health bar is pinned to the window, and the page scrolls under it. |
| 5:01.7 | And a tooltip is tied to its button. Where one goes, the other follows. |
| 5:06.3 | No room above? Then it tries below. |
| 5:09.7 | And nobody in line has to move for any of them. |
| 5:15.1 | That is a lot of questions. So Ruin writes down the answers. |
| 5:20.2 | Now one label changes. |
| 5:22.2 | Its button is asked again. Then the row, and the page. |
| 5:25.6 | Everyone else already has an answer, and nobody bothers them. |
| 5:30.4 | And if the new word fits where the old one was, not even the row is asked. |
| 5:35.3 | So on a page of thousands, a small change stays small. |
| 5:40.6 | Step four. Paint: what to draw, and in what order. |
| 5:46.6 | Paint works from back to front. |
| 5:49.2 | Whoever is drawn last ends up on top. |
| 5:52.5 | In this order, the tooltip gets covered. |
| 5:55.5 | So it asks to go last. |
| 5:59.5 | And now nothing covers it. |
| 6:03.6 | Up close, a button is not one thing. |
| 6:07.1 | It is four simple shapes. |
| 6:09.6 | A shadow. |
| 6:11.4 | A rectangle. |
| 6:13.2 | A border. |
| 6:15.0 | And a word. |
| 6:16.8 | That list is all Ruin draws from. |
| 6:20.3 | Step five. Mirror: a copy, kept up by its changes. |
| 6:26.6 | The page works on one thread. |
| 6:29.3 | Drawing has its own copy of the list, on another. |
| 6:32.3 | When something changes, |
| 6:34.2 | only the change makes the trip. |
| 6:36.7 | And they match again. |
| 6:39.6 | So what is in that little parcel? |
| 6:42.2 | Which items on the list changed, and what they are now. |
| 6:46.5 | If only the clock moved, the box is almost empty. |
| 6:50.1 | Each one builds on the last, so they go in order, and none may be lost. |
| 6:55.8 | If drawing falls behind, it opens what is waiting, and draws once. |
| 7:00.3 | There are only two boxes. Empty ones go back, to be filled again. |
| 7:05.0 | So the page can never get too far ahead. |
| 7:09.4 | A page needs a thread to live on. Which one is up to the game. |
| 7:13.5 | It can share the game’s own. That is simple, but they take turns. |
| 7:19.0 | Or it can have a thread to itself, and then both work at once. |
| 7:23.8 | Ruin’s own window has three: one listens, one keeps the page, one draws. |
| 7:29.7 | A page can even move house. But only one thread may touch it at a time. |
| 7:35.9 | Now for something big. Somebody opens the inventory. |
| 7:39.8 | Hundreds of new things need a look, a size, and a place. |
| 7:44.2 | That can take longer than one frame. |
| 7:47.1 | If the page shares the game’s thread, the game has to wait. |
| 7:51.2 | On its own thread, the game plays on, and draws the copy it has. |
| 7:56.3 | Then the whole change lands at once. Never half a page. |
| 8:00.6 | And pages can be kept apart, each with its own list, and its own copy. |
| 8:05.6 | So while the big one is busy, the health bar keeps up. |
| 8:10.2 | Step six. Draw: the color of every pixel. |
| 8:16.3 | A screen is a grid of tiny squares. |
| 8:19.6 | Each one asks: how much of me does the button cover? |
| 8:23.8 | All of me? Then its color. |
| 8:26.2 | None of me? Then I stay as I am. |
| 8:29.0 | Half of me? Then half its color. |
| 8:32.0 | And from far away, the edge is smooth. |
| 8:36.2 | How does it know? It measures. |
| 8:38.8 | By a side, that is the distance to the side. |
| 8:42.3 | In a corner, it measures to the middle of the curve, |
| 8:45.4 | and takes that from the radius. |
| 8:48.6 | There is no picture of a button in there. |
| 8:51.0 | Only sums, so it is sharp at any size. |
| 8:54.7 | This is not the only universe with a button in it. |
| 8:58.3 | In another, it belongs to Impeller, which draws the apps made with Flutter. |
| 9:03.6 | On a phone, Impeller cuts a shape into triangles. GPUs were built for triangles. |
| 9:10.1 | Then every pixel is tested in four places, to smooth the edge. |
| 9:15.2 | And its programs for the GPU are all made before the app ships, |
| 9:19.2 | so none is still being made as you scroll. |
| 9:22.4 | On a desktop, it measures distances too. Some ideas turn up in every universe. |
| 9:29.5 | A full HD screen has two million pixels. |
| 9:33.7 | A GPU works on thousands of them at once. |
| 9:37.3 | And only where there is something to draw. |
| 9:40.0 | So everything on the list gets a rectangle, |
| 9:43.2 | and every letter gets one, too. |
| 9:45.7 | Each one is a tiny record. |
| 9:48.0 | A letter takes just 36 bytes. |
| 9:51.6 | With that ruler, the rest comes easily. |
| 9:54.6 | A border is a big box, minus a smaller one, |
| 9:58.0 | and nobody visits the empty middle. |
| 10:01.3 | A box’s soft shadow is that box, out of focus. |
| 10:05.5 | To blur a picture, every pixel reads hundreds of others. |
| 10:09.7 | But a box is simple, so there is a formula. |
| 10:12.9 | Four samples are enough for each pixel, |
| 10:16.0 | and the shadow comes out finished. |
| 10:19.9 | A gradient is a strip of colors. |
| 10:22.6 | Each pixel asks: how far along am I? |
| 10:26.1 | Across, out from the middle, or around. One strip does for all. |
| 10:31.7 | Some things are see-through. Then it matters what is behind them. |
| 10:36.6 | Each pixel mixes the two: some of the new color, and some of the old. |
| 10:41.6 | So the order matters, too. Red over blue is not the same as blue over red. |
| 10:47.4 | Fade two at once, and where they cross, one shows through the other. |
| 10:52.0 | If they should fade as one, Ruin draws them together first, and fades the result. |
| 10:57.6 | That takes a little more work, so you have to ask for it. |
| 11:02.1 | Pictures come in kinds, and each is kept its own way. |
| 11:06.0 | Tiny plain ones share one sheet. |
| 11:08.8 | A photo gets a place of its own. |
| 11:12.0 | Ruin halves it, and halves it again, |
| 11:14.6 | and sends only the size it needs. |
| 11:18.2 | Game art often comes packed, |
| 11:21.1 | with its smaller copies already made. |
| 11:24.3 | It goes over still packed, in a quarter of the room. |
| 11:28.8 | The GPU unpacks each square as it is read. |
| 11:32.4 | A game’s live picture is never copied. |
| 11:35.2 | Pixels read it in place, new every frame, |
| 11:38.6 | from the smaller copy that fits, if it has them. |
| 11:42.0 | And if it holds light, each pixel turns that into color. |
| 11:46.1 | Whatever the kind, a pixel mixes the four nearest colors. |
| 11:51.4 | Once nothing draws a picture, its room is given back. |
| 11:54.6 | A few wait a while, in case they return. |
| 11:59.5 | A letter is harder. It is all curves. |
| 12:03.1 | Working those out in every pixel, every time, is slow. |
| 12:07.6 | So Ruin does it once, for the size it needs, |
| 12:10.7 | and keeps the little picture on a sheet. |
| 12:14.1 | To write a word, each letter copies its picture, |
| 12:18.4 | in whatever color the word is. |
| 12:22.4 | A letter can also fall between two pixels, |
| 12:25.5 | so there are up to four of each, a quarter apart. |
| 12:29.6 | Now make that picture bigger. |
| 12:32.2 | It turns soft. It only knows one size. |
| 12:36.0 | So from 48 pixels up, a letter is kept another way. |
| 12:40.2 | Every dot holds how far away the outline is, |
| 12:43.9 | three times over, to keep the corners sharp. |
| 12:47.0 | So any pixel can find the edge, |
| 12:49.5 | and one little picture is sharp at any size, |
| 12:52.7 | turned, tilted, or right up close. |
| 12:57.8 | Icons and charts are curves, too. |
| 13:01.1 | Small, an icon gets a picture, like a letter. |
| 13:04.6 | Zoomed in, a picture would go soft again, |
| 13:07.4 | so big, zoomed or changing shapes use their curves. |
| 13:11.7 | Sorted into squares, so each pixel checks only a few. |
| 13:15.8 | You can zoom in all the way. |
| 13:19.6 | One more universe. Here, everything can be a curve. |
| 13:24.7 | This is Vello. It is made for shapes of every kind: a button, a map, a tiger. |
| 13:32.1 | It covers each outline in tiles, four pixels by four. |
| 13:36.6 | Only the tiles along an edge need careful sums. Between them, it simply fills. |
| 13:42.4 | For a grand drawing that never stops changing, that is a fine place to live. |
| 13:47.5 | But most of a page is boxes and words. So Ruin keeps a short way for each. |
| 13:54.0 | This list is longer than its window. |
| 13:56.8 | So every row is told where its window is. |
| 13:59.3 | A pixel works out the row, then the window, |
| 14:02.4 | and multiplies the two. |
| 14:06.1 | Frosted glass takes a copy of what is behind, |
| 14:08.7 | blurs it across, and then down, |
| 14:12.7 | and lays the pane on top. |
| 14:18.0 | No GPU? The processor can draw it all. |
| 14:21.9 | It has a few workers, not thousands, |
| 14:24.8 | so each one takes a band of the screen, |
| 14:27.7 | small enough to fit its quick, nearby memory. |
| 14:31.3 | They do the sums only where there is an edge, |
| 14:35.3 | and fill the rest of the row in one go. |
| 14:39.2 | And what a solid box covers up |
| 14:41.9 | is never drawn at all. The GPU skips it, too. |
| 14:46.3 | And when a page scrolls? |
| 14:48.7 | It slides over the pixels it already has, |
| 14:52.2 | and draws only the new strip. |
| 14:55.3 | Two ways to draw a button, |
| 14:58.6 | but one list, and the same sums. |
| 15:02.3 | So the two pictures match, |
| 15:05.3 | on a gaming PC, or a tiny board with no GPU. |
| 15:10.3 | The picture is finished. But it is not on the screen yet. |
| 15:14.6 | Most screens change on a beat of their own: sixty times a second, or more. |
| 15:19.4 | So a finished picture waits for the next beat. |
| 15:22.5 | And if another is ready early, it waits in line behind it. |
| 15:26.2 | All that waiting is part of the time between a click, and seeing it. |
| 15:30.5 | So Ruin's window asks for a short line: two pictures, at most. |
| 15:35.1 | In a game, the engine keeps the beat. |
| 15:38.9 | That was one frame. Now, the next. |
| 15:42.8 | Nothing has changed, so there is almost nothing to do. |
| 15:46.6 | Touch one button… |
| 15:48.7 | and Ruin works out that one again. |
| 15:54.6 | In the plainest universe of all, a program just paints. |
| 15:59.6 | The background, then the box, then the letters. |
| 16:03.5 | And for the next frame, it wipes the screen, and paints it all again. |
| 16:08.3 | It is simple. Nothing is remembered, so nothing can be out of date. |
| 16:13.5 | Many games live here. Their world moves in every frame anyway. |
| 16:18.4 | But when a page holds still, that is a lot of paint to change nothing. So Ruin remembers. |
| 16:26.6 | Point at a button, and it can fade to a new color. Who works out all the shades in between? |
| 16:33.0 | Not the page. It writes one note: from this color, to that one, |
| 16:38.1 | starting now, for this long, along this curve. |
| 16:41.7 | The GPU keeps the note. After that, each frame tells it only the time. |
| 16:47.5 | That is four bytes. The rest, it works out by itself. |
| 16:51.8 | Move away halfway, and it turns around, from the shade it has reached. |
| 16:57.1 | That was the way out. Now, the way back. |
| 17:03.3 | A mouse, a finger, a key, a gamepad. They all come in by the same door. |
| 17:08.6 | A pointer is just a spot: so far across, so far down. |
| 17:12.8 | Ruin goes from the front to the back, and asks: is it on you? |
| 17:17.8 | The first to say yes has it. |
| 17:21.0 | A finger is wide, so a near miss still finds the button. |
| 17:25.4 | And if nobody says yes, the game can have it. |
| 17:30.7 | A key has no spot, so it goes to whoever has the focus. |
| 17:35.5 | Press an arrow, or push a stick, and the focus hops to the nearest that way. |
| 17:41.3 | Go back the other way, and it returns to where it came from. |
| 17:45.6 | And up to eight can play at one screen, each with a focus of their own. |
| 17:51.9 | Down on Play, and up on Play: that is a click. |
| 17:55.8 | Slide off before letting go, and it is not. |
| 17:59.3 | By mouse, by key, or by gamepad, the news is the same: activated. |
| 18:05.0 | The button is told first, then its parent, and on up the family. |
| 18:10.0 | Anyone on the way can be listening. |
| 18:12.8 | And it waits on a list, until the game is ready to read it. |
| 18:19.1 | The game knows how much gold you have. The page only knows its name. |
| 18:24.0 | Once, at the start, Ruin notes who reads which name. |
| 18:28.1 | Buy a lamp, and the gold goes down. |
| 18:30.9 | Only the ones that read it get a visit. |
| 18:34.2 | If the answer is the same as before, nothing on the page changes. |
| 18:38.4 | Change it ten times in one frame, and it is still one visit. |
| 18:42.3 | It works backwards, too. Type a name, and the game has it. |
| 18:46.8 | And off go the changes, through all six steps again. |
| 18:53.7 | But what if the game and the page are on different threads? |
| 18:58.1 | The game does not reach across. It sends a copy of its numbers. |
| 19:02.9 | The page keeps that copy, and follows it. |
| 19:05.9 | And the clicks come back the same way. |
| 19:08.9 | So neither has to stop and wait. |
| 19:13.9 | So, the whole way, once more. |
| 19:16.0 | The document says what there is. |
| 19:18.6 | Style says how it looks. |
| 19:21.1 | Layout says where it goes. |
| 19:23.7 | Paint says what to draw, and in what order. |
| 19:26.2 | The mirror takes only what changed. |
| 19:28.8 | And every pixel does its own small sum. |
| 19:32.1 | And there it is: a button. |
| 19:36.9 | So why does our button live the way it does? |
| 19:40.7 | Because pages are mostly boxes and words, and mostly, they hold still. |
| 19:46.6 | Because it should look the same with a GPU, or without one. |
| 19:51.0 | And because so many people can already write one. It is only HTML and CSS. |
| 19:57.6 | In other universes, other choices are the right ones. |
| 20:01.6 | But this universe is called Ruin. |
| 20:06.1 | And the same page goes almost anywhere: |
| 20:08.7 | to desktops, browsers, phones, game engines… |
| 20:12.3 | even a Game Boy Advance. |
| 20:18.2 | Extraordinary. |

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. It needs a GPU,
and ffmpeg on the path.
