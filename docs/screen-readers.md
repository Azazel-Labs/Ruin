# Screen readers: where the branch stands

A working note for the branch `claude/project-thread-git9ta`: delete it when the branch lands. What stays is in
[design.md](design.md#accessibility), [the guide](guide.md#a-web-page-that-screen-readers-read) and
[engines.md](engines.md#screen-readers). Nothing here is on main, and there's no pull request, to keep CI free for the
release.

## What works

- **The tree** reads `aria-owns`, `aria-atomic`, `aria-relevant` and `aria-live="off"`. `Announcer` says what live regions
  announce, for hosts whose platform doesn't. Two bugs went with it: `display: none` was read out, and a desktop reader
  wasn't told of an `aria-label` that changed while nothing was drawn again.
- **The C API** has the tree, what changed in it, announcements and the reader's actions (`ruin_document_access_*`), in
  the C# and Lua bindings too.
- **The web**: unseen elements over the canvas (`AccessMirror`), kept by the playground and the sites exported from it. A
  host of your own can use them.
- **Godot 4.5 and newer**: the sample's `RuinView` hands the page to Godot's own screen reader support. It's a prototype
  (`examples/godot/src/access.rs`) and tested in Godot 4.7.2.
- **Unity 6000.3 and newer**: the package's `RuinOverlay` hands the page to Unity's own screen reader support
  (`PageReader.cs`, on its own but for four lines in the component). Written against Unity's published C# sources, and never
  compiled by Unity.
- **Bevy**: `bevy_ruin` makes an entity with Bevy's `AccessibilityNode` for each thing on the page (`examples/bevy/src/access/`), in
  a feature that's on unless turned off.
- **Text fields in Ruin's window and in Bevy**: the caret is told, so Orca says each letter, word and line that the arrow keys come to, in
  a field of one line and of several, and what's selected. Before, it said nothing as the caret moved, nor what was in a field.
- **The language** of the page and of what's in it (`lang`) is told, on the web, in Ruin's window, in Godot, in Bevy and through the C
  API, so that a reader that has several voices picks the one that speaks it. No voice was there to hear it: Orca's words are
  the same.
- **A select's options**: a reader couldn't choose one, in any host. Pressing an option closed the list with nothing chosen,
  as the option itself isn't what's drawn. Now it's chosen, it's where it's drawn, and the arrow keys' place in the list is
  told. The Unity tests found it.

## What tested it

- `scripts/web-access.mjs`, new in CI's web job: Chrome's own accessibility tree has the page, with Ruin in a worker and in
  the page itself. `scripts/web-input.mjs` still passes with the elements over the canvas.
- **Orca, a real screen reader**, on Linux with its speech written down (`scripts/orca.sh`): in Chrome it reads names,
  states and values as Tab moves, reads on with its own cursor, clicks a button from there, and says a live region that
  changed. In Ruin's window, in Godot and in Bevy, it reads the same page. Orca found four things to fix that Chrome's tree didn't show.
- `scripts/orca-check.sh` compares what Orca says of a page in Ruin's window and in Chrome with what's written in `scripts/orca/`:
  the same each time here. The nightly has it as a job that fails nothing yet, as it has never run on GitHub's machines. It found
  that a closed select was read on the web as all of its options, and an open one's weren't a list: both are fixed.
- The C# bindings' tests run Unity's `PageReader.cs` over the real library, with a stand-in for Unity's API that has its rules:
  what's read, that nodes stay the same ones as the page changes, presses, steps, focus both ways, and a game with nodes of
  its own.
- The cost on four samples of 47 to 75 nodes, in headless Chrome on a shared cloud machine: 0.2 to 0.9 ms (the median by
  sample) to build and compare an update and up to 1.3 ms to apply it, ten times a second at most and only while the page
  changes. The slowest were 2.4 and 4.5 ms.

## What still needs a person with a screen reader

- NVDA and Narrator with Chrome, Edge and Firefox; VoiceOver with Safari on a Mac.
- An iPhone with VoiceOver and an Android phone with TalkBack: exploring by finger, double taps, and above all that a
  double tap on a field opens the keyboard.
- A field in a dialog (`aria-modal`) in Safari: the text box is outside the dialog's element, and only `aria-owns` puts it in.
- Godot on Windows and macOS, and a page on a C# control there (`RuinPage`), whose focus goes through another element.
- Unity: whether it compiles there, the Hierarchy Viewer in the editor, then a build with Narrator, and one on a phone. On a phone
  the code relies on Unity's word that it also taps the middle of what's pressed: if one press does nothing there, or two,
  that's in `PageReader.Listen`.
- The C API's Lua bindings: generated, not run here.

## Choices made, easy to change

- The elements are always there, as browsers don't say whether a reader is on. `?no-access` leaves them out.
- An update goes at most every 100 ms, but at once when the focus moved.
- The C API gives announcements as well as each node's `live`: an engine uses one or the other.

## Known gaps

- A field that's typed into isn't read letter by letter on the web, in Unity or in Godot. The C API doesn't have the caret: none
  of the engines it serves takes one that isn't of its own text layout.
- With the caret told, AccessKit also gives the page itself the text of its fields, and Orca says the first field's as the
  window opens ("Player document frame Ann"). NVDA and Narrator are to be heard on that.
- Text that isn't in a field has no places for its characters.
- A reader's cursor doesn't scroll a list that scrolls to what it reads.
- With Ruin in a worker, Tab never leaves the page for the rest of the site: Ruin answers too late to let go of the key.
  That was so before.
- On Linux, AccessKit gives something with an `aria-roledescription` no role that Orca can read, in Ruin's window and in Godot.
  That's to be fixed in AccessKit.
- Godot has no headings or landmarks: they're panels, named in words on Windows and macOS.
- Unity takes no language for what it reads.

## Next

1. Letter by letter on the web. The text box over a field (`ime` in `playground.html`) is emptied after each word, so a reader finds
   nothing in it as the arrow keys move. It would have to keep the line that the caret is on, and its selection, as Ruin says
   them after each key. What depends on the empty box, and needs phones and input methods to try it on: what each edit
   changed is worked out from the box's end, an input method's window opens where the box's text ends, and an answer that
   comes late from the worker mustn't put back text that has been typed over since. A region that says the letter instead
   won't do: the reader says "blank" for the empty box as well.
2. Hand the tree to Unreal, whose support is experimental.
3. A person who uses a screen reader reads `scripts/orca/*.txt`: they're what Orca says now, and nobody has approved them yet. Once
   the nightly's job has passed for a while, take its `continue-on-error` away.
4. An engine's web build (Unity's, Godot's) could read the page through `ruin_access.js`, given a C function that returns
   `AccessMirror::update`'s JSON. None of the samples builds for the web with the C library yet, so there's nothing to try it in.
