# The secret life of a button

A film of twenty-four minutes about how Ruin works: a button on its way from markup to pixels, in six steps, and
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
| [`10-tables.html`](10-tables.html) | 9:50.9 to 10:40.9 | What the GPU keeps: the page as a few flat tables, and the rows that go over when something changes |
| [`11-shadow.html`](11-shadow.html) | 10:40.9 to 11:09.2 | A border is a box less a smaller one, and a soft shadow is a formula |
| [`12-color.html`](12-color.html) | 11:09.2 to 11:21.0 | Gradients read a strip of colors |
| [`12-through.html`](12-through.html) | 11:21.0 to 11:51.4 | See-through color: a mix of new and old, in order, and two things that fade each alone or as one |
| [`12-picture.html`](12-picture.html) | 11:51.4 to 12:48.8 | Tiny pictures share a sheet; a photo gets a texture at the one size it needs; BC7 art stays packed; a game's own texture is read in place |
| [`13-letter.html`](13-letter.html) | 12:48.8 to 13:18.9 | A small letter is worked out once into a picture, and copied from there |
| [`14-field.html`](14-field.html) | 13:18.9 to 13:56.1 | Big letters, kept as multi-channel signed distance fields (MSDF): how far the outline is from every dot, and on which side, three times over |
| [`14-join.html`](14-join.html) | 13:56.1 to 14:34.7 | Letters that join: in Arabic each takes a shape that fits its neighbors, two can become one, and Ruin keeps a picture of each shape |
| [`14-emoji.html`](14-emoji.html) | 14:34.7 to 15:07.7 | Emoji: a font made for color lends the face, which is ten shapes with their own paints, painted once and shrunk to fit |
| [`15-curves.html`](15-curves.html) | 15:07.7 to 15:29.5 | Icons and charts: a picture when small, their own curves when big, zoomed or changing |
| [`15-tiles.html`](15-tiles.html) | 15:29.5 to 16:03.9 | In another: Vello covers every outline in tiles, and fills what is between them |
| [`16-window.html`](16-window.html) | 16:03.9 to 16:27.9 | Clipping multiplies two answers; frosted glass blurs a copy across, then down |
| [`16-world.html`](16-world.html) | 16:27.9 to 17:40.3 | A page inside a game's world, in Unreal: no picture of it on a wall, but drawn for the pixels you have, behind what's in front, with depth and a curve of its own |
| [`17-bands.html`](17-bands.html) | 17:40.3 to 18:08.6 | The CPU: a band of the screen a thread, sums only at the edges, nothing for what's hidden |
| [`18-match.html`](18-match.html) | 18:08.6 to 18:32.6 | Scrolling moves the pixels it has, and the GPU's and the CPU's pictures match |
| [`18-wait.html`](18-wait.html) | 18:32.6 to 19:01.2 | The last hop: a finished picture waits for the screen's beat, in a line kept to two |
| [`19-hush.html`](19-hush.html) | 19:01.2 to 19:16.9 | The next frame: a hover touches one button |
| [`19-paint.html`](19-paint.html) | 19:16.9 to 19:48.9 | In the plainest: a program paints everything again in every frame, which suits many games |
| [`19-fade.html`](19-fade.html) | 19:48.9 to 20:19.6 | A fade: one note for the GPU, then only the time, four bytes a frame |
| [`19-back.html`](19-back.html) | 20:19.6 to 20:25.6 | The way back's card |
| [`19-door.html`](19-door.html) | 20:25.6 to 20:53.0 | Input: a pointer is asked about from front to back, and what nobody takes is the game's |
| [`19-focus.html`](19-focus.html) | 20:53.0 to 21:14.2 | Keys and gamepads go to the focus, which moves to the nearest that way; up to eight have one each |
| [`19-event.html`](19-event.html) | 21:14.2 to 21:41.4 | What a click is, who is told of it, and the list the game reads |
| [`19-names.html`](19-names.html) | 21:41.4 to 22:16.0 | Data binding: a value has a name, and only what reads it is worked out again |
| [`19-post.html`](19-post.html) | 22:16.0 to 22:36.2 | A game and a page on threads of their own send copies |
| [`20-again.html`](20-again.html) | 22:36.2 to 22:59.2 | All six steps once more |
| [`20-why.html`](20-why.html) | 22:59.2 to 23:28.6 | Why Ruin does it its way, and its logo |
| [`21-migrate.html`](21-migrate.html) | 23:28.6 to 23:52.8 | The same page on every screen, and what this film is |

[`scenes.txt`](scenes.txt) has their order and lengths, and [`film.css`](film.css) what they share: the colors, the
buttons with eyes and legs, the subtitles, the notes in the corner, and the slanted sheets that carry one scene into
the next. [`cast.css`](cast.css) has who else is in it: the page, the game, and the canvas that draws. `pixels.png` in scene 8 is that button drawn by Ruin 32 pixels wide, from [`pixels.html`](pixels.html). The
letters taken apart are Ruin's own, too: `letters.png` has Inter's glyphs as `ruin::paint::cpu::glyph_mask` makes them
at 20 pixels, `field.png` an *a* from `ruin::text::glyph_field`, and `distance.png` the middle of that one's three
colors. `face.png` is an emoji as Ruin paints it at 160 pixels, from `emoji.ttf`: three of [Noto Color Emoji](https://github.com/googlefonts/noto-emoji)'s,
under the SIL Open Font License in [`emoji-LICENSE.txt`](emoji-LICENSE.txt). The `world-*.webp` pictures are of [the Cold Berth sample](../unreal/ColdBerth) in
Unreal Engine; Manny and the rifle in them are Epic Games', under the [Unreal Engine EULA](https://www.unrealengine.com/eula). The dragon, the two people and the two places are from [the visual novel](../novel).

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
| 9:51.6 | You might think the GPU is sent the whole page again for every frame. It is not. |
| 9:57.9 | It keeps the page, in a few long tables. |
| 10:01.6 | This is the scene, as the GPU knows it. No tree, this time. Just rows. |
| 10:07.6 | One table says what there is, and where. |
| 10:10.7 | One holds the colors. Others hold the clips, and the moves. |
| 10:15.2 | Each thing just gives the numbers of the rows it needs. |
| 10:18.8 | So scroll a list, and one row says how far. A hundred things move with it. |
| 10:24.5 | Change a color, and four bytes go over. |
| 10:27.8 | Something new goes at the end, and is still drawn in its place. |
| 10:32.0 | The processor keeps a copy of every table, so it knows which rows to send. |
| 10:37.1 | And if nothing has changed, it sends nothing at all. |
| 10:41.6 | With that ruler, the rest comes easily. |
| 10:44.6 | A border is a big box, minus a smaller one, |
| 10:48.0 | and nobody visits the empty middle. |
| 10:51.3 | A box’s soft shadow is that box, out of focus. |
| 10:55.5 | To blur a picture, every pixel reads hundreds of others. |
| 10:59.7 | But a box is simple, so there is a formula. |
| 11:02.9 | Four samples are enough for each pixel, |
| 11:06.0 | and the shadow comes out finished. |
| 11:09.9 | A gradient is a strip of colors. |
| 11:12.6 | Each pixel asks: how far along am I? |
| 11:16.1 | Across, out from the middle, or around. One strip does for all. |
| 11:21.7 | Some things are see-through. Then it matters what is behind them. |
| 11:26.6 | Each pixel mixes the two: some of the new color, and some of the old. |
| 11:31.6 | So the order matters, too. Red over blue is not the same as blue over red. |
| 11:37.4 | Fade two at once, and where they cross, one shows through the other. |
| 11:42.0 | If they should fade as one, Ruin draws them together first, and fades the result. |
| 11:47.6 | That takes a little more work, so you have to ask for it. |
| 11:52.1 | Pictures come in kinds, and each is kept its own way. |
| 11:56.0 | Tiny plain ones share one sheet. |
| 11:58.8 | A photo gets a place of its own. |
| 12:02.0 | Ruin halves it, and halves it again, |
| 12:04.6 | and sends only the size it needs. |
| 12:08.2 | Game art often comes packed, |
| 12:11.1 | with its smaller copies already made. |
| 12:14.3 | It goes over still packed, in a quarter of the room. |
| 12:18.8 | The GPU unpacks each square as it is read. |
| 12:22.4 | A game’s live picture is never copied. |
| 12:25.2 | Pixels read it in place, new every frame, |
| 12:28.6 | from the smaller copy that fits, if it has them. |
| 12:32.0 | And if it holds light, each pixel turns that into color. |
| 12:36.1 | Whatever the kind, a pixel mixes the four nearest colors. |
| 12:41.4 | Once nothing draws a picture, its room is given back. |
| 12:44.6 | A few wait a while, in case they return. |
| 12:49.5 | A letter is harder. It is all curves. |
| 12:53.1 | Working those out in every pixel, every time, is slow. |
| 12:57.6 | So Ruin does it once, for the size it needs, |
| 13:00.7 | and keeps the little picture on a sheet. |
| 13:04.1 | To write a word, each letter copies its picture, |
| 13:08.4 | in whatever color the word is. |
| 13:12.4 | A letter can also fall between two pixels, |
| 13:15.5 | so there are up to four of each, a quarter apart. |
| 13:19.6 | Now make that picture bigger. |
| 13:22.2 | It turns soft. It only knows one size. |
| 13:26.0 | So from 48 pixels up, Ruin keeps a letter another way. |
| 13:30.4 | It is called a multi-channel signed distance field. MSDF, for short. |
| 13:35.9 | Every dot holds how far away the outline is, and on which side. |
| 13:40.4 | And it holds that three times, in red, green and blue, to keep the corners sharp. |
| 13:46.0 | So any pixel can find the edge, |
| 13:48.5 | and one little picture is sharp at any size, |
| 13:51.7 | turned, tilted, or right up close. |
| 13:56.8 | So far, each letter has had one shape. |
| 14:00.7 | In Arabic, a letter has up to four: alone, first, in the middle, and last. |
| 14:07.6 | That is so they can join, like handwriting. |
| 14:10.9 | The font holds every shape, and the rules for where each one goes. |
| 14:15.6 | Here are four letters, as they are typed. Each one looks at its neighbors, and takes the shape that fits. |
| 14:22.2 | And these two, side by side, become one. |
| 14:26.0 | Salaam. It means peace. |
| 14:29.1 | So what Ruin keeps is a picture of each shape, not of each letter. |
| 14:35.4 | And then, there are emoji. |
| 14:38.4 | The word can change its color. The face stays yellow. |
| 14:42.7 | The word’s font has no faces in it, so this one comes from another font, made for color. |
| 14:48.3 | Some of those hold a finished picture. This one holds a recipe: |
| 14:52.3 | ten shapes, one on top of another, each with its own paint. |
| 14:56.6 | Ruin paints the face once, up to four times bigger than it needs to be, |
| 15:01.0 | and shrinks that to fit. |
| 15:03.1 | So there is room to grow, and next time, it is ready. |
| 15:08.4 | Icons and charts are curves, too. |
| 15:11.7 | Small, an icon gets a picture, like a letter. |
| 15:15.2 | Zoomed in, a picture would go soft again, |
| 15:18.0 | so big, zoomed or changing shapes use their curves. |
| 15:22.3 | Sorted into squares, so each pixel checks only a few. |
| 15:26.4 | You can zoom in all the way. |
| 15:30.2 | One more universe. Here, everything can be a curve. |
| 15:35.3 | This is Vello. It is made for shapes of every kind: a button, a map, a tiger. |
| 15:42.7 | It covers each outline in tiles, four pixels by four. |
| 15:47.2 | Only the tiles along an edge need careful sums. Between them, it simply fills. |
| 15:53.0 | For a grand drawing that never stops changing, that is a fine place to live. |
| 15:58.1 | But most of a page is boxes and words. So Ruin keeps a short way for each. |
| 16:04.6 | This list is longer than its window. |
| 16:07.4 | So every row is told where its window is. |
| 16:09.9 | A pixel works out the row, then the window, |
| 16:13.0 | and multiplies the two. |
| 16:16.7 | Frosted glass takes a copy of what is behind, |
| 16:19.3 | blurs it across, and then down, |
| 16:23.3 | and lays the pane on top. |
| 16:28.6 | In a game, a page can stand inside the world. |
| 16:32.9 | This shop is HTML and CSS, in a room made by Unreal Engine. |
| 16:38.5 | The usual way is to take a picture of the page, and hang that in the room. |
| 16:42.8 | But a picture has only so many dots. Walk up to it, and there they all are. |
| 16:48.2 | So Ruin takes no picture. It draws the page straight into the room. |
| 16:53.3 | From the camera, a line goes out through every pixel of your screen. |
| 16:57.5 | Where it meets the page, Ruin asks what it always asks: inside the shape, or outside? |
| 17:03.6 | So walk as close as you like. The edges are worked out again, for the pixels you have. |
| 17:08.9 | Each pixel also knows how far away the room is. If something stands in front, the page stays hidden behind it. |
| 17:16.0 | And here, a page can have depth of its own. One line of CSS lifts a button off it, |
| 17:22.2 | and another bends the whole page around you. |
| 17:26.1 | When you look around, nothing on the page is sent again. All that changes is one small record: where the camera is. |
| 17:33.9 | So that is not a picture of a button, on a wall. That is the button. |
| 17:41.0 | No GPU? The processor can draw it all. |
| 17:44.9 | It has a few workers, not thousands, |
| 17:47.8 | so each one takes a band of the screen, |
| 17:50.7 | small enough to fit its quick, nearby memory. |
| 17:54.3 | They do the sums only where there is an edge, |
| 17:58.3 | and fill the rest of the row in one go. |
| 18:02.2 | And what a solid box covers up |
| 18:04.9 | is never drawn at all. The GPU skips it, too. |
| 18:09.3 | And when a page scrolls? |
| 18:11.7 | It slides over the pixels it already has, |
| 18:15.2 | and draws only the new strip. |
| 18:18.3 | Two ways to draw a button, |
| 18:21.6 | but one list, and the same sums. |
| 18:25.3 | So the two pictures match, |
| 18:28.3 | on a gaming PC, or a tiny board with no GPU. |
| 18:33.3 | The picture is finished. But it is not on the screen yet. |
| 18:37.6 | Most screens change on a beat of their own: sixty times a second, or more. |
| 18:42.4 | So a finished picture waits for the next beat. |
| 18:45.5 | And if another is ready early, it waits in line behind it. |
| 18:49.2 | All that waiting is part of the time between a click, and seeing it. |
| 18:53.5 | So Ruin's window asks for a short line: two pictures, at most. |
| 18:58.1 | In a game, the engine keeps the beat. |
| 19:01.9 | That was one frame. Now, the next. |
| 19:05.8 | Nothing has changed, so there is almost nothing to do. |
| 19:09.6 | Touch one button… |
| 19:11.7 | and Ruin works out that one again. |
| 19:17.6 | In the plainest universe of all, a program just paints. |
| 19:22.6 | The background, then the box, then the letters. |
| 19:26.5 | And for the next frame, it wipes the screen, and paints it all again. |
| 19:31.3 | It is simple. Nothing is remembered, so nothing can be out of date. |
| 19:36.5 | Many games live here. Their world moves in every frame anyway. |
| 19:41.4 | But when a page holds still, that is a lot of paint to change nothing. So Ruin remembers. |
| 19:49.6 | Point at a button, and it can fade to a new color. Who works out all the shades in between? |
| 19:56.0 | Not the page. It writes one note: from this color, to that one, |
| 20:01.1 | starting now, for this long, along this curve. |
| 20:04.7 | The GPU keeps the note. After that, each frame tells it only the time. |
| 20:10.5 | That is four bytes. The rest, it works out by itself. |
| 20:14.8 | Move away halfway, and it turns around, from the shade it has reached. |
| 20:20.1 | That was the way out. Now, the way back. |
| 20:26.3 | A mouse, a finger, a key, a gamepad. They all come in by the same door. |
| 20:31.6 | A pointer is just a spot: so far across, so far down. |
| 20:35.8 | Ruin goes from the front to the back, and asks: is it on you? |
| 20:40.8 | The first to say yes has it. |
| 20:44.0 | A finger is wide, so a near miss still finds the button. |
| 20:48.4 | And if nobody says yes, the game can have it. |
| 20:53.7 | A key has no spot, so it goes to whoever has the focus. |
| 20:58.5 | Press an arrow, or push a stick, and the focus hops to the nearest that way. |
| 21:04.3 | Go back the other way, and it returns to where it came from. |
| 21:08.6 | And up to eight can play at one screen, each with a focus of their own. |
| 21:14.9 | Down on Play, and up on Play: that is a click. |
| 21:18.8 | Slide off before letting go, and it is not. |
| 21:22.3 | By mouse, by key, or by gamepad, the news is the same: activated. |
| 21:28.0 | The button is told first, then its parent, and on up the family. |
| 21:33.0 | Anyone on the way can be listening. |
| 21:35.8 | And it waits on a list, until the game is ready to read it. |
| 21:42.1 | The game knows how much gold you have. The page only knows its name. |
| 21:47.0 | Once, at the start, Ruin notes who reads which name. |
| 21:51.1 | Buy a lamp, and the gold goes down. |
| 21:53.9 | Only the ones that read it get a visit. |
| 21:57.2 | If the answer is the same as before, nothing on the page changes. |
| 22:01.4 | Change it ten times in one frame, and it is still one visit. |
| 22:05.3 | It works backwards, too. Type a name, and the game has it. |
| 22:09.8 | And off go the changes, through all six steps again. |
| 22:16.7 | But what if the game and the page are on different threads? |
| 22:21.1 | The game does not reach across. It sends a copy of its numbers. |
| 22:25.9 | The page keeps that copy, and follows it. |
| 22:28.9 | And the clicks come back the same way. |
| 22:31.9 | So neither has to stop and wait. |
| 22:36.9 | So, the whole way, once more. |
| 22:39.0 | The document says what there is. |
| 22:41.6 | Style says how it looks. |
| 22:44.1 | Layout says where it goes. |
| 22:46.7 | Paint says what to draw, and in what order. |
| 22:49.2 | The mirror takes only what changed. |
| 22:51.8 | And every pixel does its own small sum. |
| 22:55.1 | And there it is: a button. |
| 22:59.9 | So why does our button live the way it does? |
| 23:03.7 | Because pages are mostly boxes and words, and mostly, they hold still. |
| 23:09.6 | Because it should look the same with a GPU, or without one. |
| 23:14.0 | And because so many people can already write one. It is only HTML and CSS. |
| 23:20.6 | In other universes, other choices are the right ones. |
| 23:24.6 | But this universe is called Ruin. |
| 23:29.1 | And the same page goes almost anywhere: |
| 23:31.7 | to desktops, browsers, phones, game engines… |
| 23:35.3 | even a Game Boy Advance. |
| 23:39.4 | Hold on. |
| 23:40.7 | This film… there is no video! |
| 23:43.7 | Ruin is drawing it, right now, as you watch! |
| 23:49.9 | Extraordinary. |

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. It needs a GPU,
and ffmpeg on the path.
