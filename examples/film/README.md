# The secret life of a button

A film of twenty-four minutes about how Ruin works: a button on its way from markup to pixels, in six steps, and
the way back from a click to the page. Ruin draws all of it: each scene is a page of its own, moved by CSS animations
and nothing else, so `ruin view examples/film/1-hatch.html` plays one.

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

## Other languages

The film can be watched with its subtitles, its labels and the player's own words in 16 other languages; the voice stays English.
[`words`](words) has a file for each, such as [`words/fr.txt`](words/fr.txt), with what each scene says on the left and its
translation on the right. Code stays as it is, and so does the button's own *Play*. [`words/words.css`](words/words.css) is added
to a scene in another language: its font, and what makes longer words fit. The player swaps the words as it opens a scene
([`player/src/words.rs`](player/src/words.rs)), so the pages here are only the English ones. When a line changes, its
translations need the new English on their left: a test says which are missing.

The fonts there hold only the letters these words use. They're parts of [Inter](https://github.com/rsms/inter) and
[Noto Sans](https://github.com/notofonts), under the SIL Open Font License in [`words/OFL.txt`](words/OFL.txt).

## Narration

The narrator is Frederick Surrey, a voice made with [ElevenLabs](https://elevenlabs.io). [`voice`](voice) has an MP3 for
each line, at 64 kbit/s, and [`voice/lines.txt`](voice/lines.txt) says when in its scene each one starts. The words are
the subtitles in the scene's own page: each `.say` has when it comes (`--at`) and how long it stays (`--for`). To move a
line, change both.

## Checking it

```sh
cd examples/film/player
cargo test --release
```

That opens every scene, and fails when two lines overlap or [`sounds.txt`](player/src/sounds.txt) names an animation
that isn't there. [The player's page](player/README.md) says how to watch the film with its sound.

## Recording it

```sh
cargo build --release -p ruin --features cli
examples/film/record.sh out/film                 # 1920x1080 at 60 frames a second
examples/film/record.sh out/film 1280x720 30     # a quicker one
examples/film/record.sh out/film 1280x720 30 19-hush   # only that scene again
```

Every frame is drawn at its own time, however long it takes, so a busy computer records the same film. The recording has
no sound. It needs a GPU, and ffmpeg on the path.
