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

## What tested it

- `scripts/web-access.mjs`, new in CI's web job: Chrome's own accessibility tree has the page, with Ruin in a worker and in
  the page itself. `scripts/web-input.mjs` still passes with the elements over the canvas.
- **Orca, a real screen reader**, on Linux with its speech written down (`scripts/orca.sh`): in Chrome it reads names,
  states and values as Tab moves, reads on with its own cursor, clicks a button from there, and says a live region that
  changed. In Ruin's window, and in Godot, it reads the same page. Orca found four things to fix that Chrome's tree didn't show.
- The cost on four samples of 47 to 75 nodes, in headless Chrome on a shared cloud machine: 0.2 to 0.9 ms (the median by
  sample) to build and compare an update and up to 1.3 ms to apply it, ten times a second at most and only while the page
  changes. The slowest were 2.4 and 4.5 ms.

## What still needs a person with a screen reader

- NVDA and Narrator with Chrome, Edge and Firefox; VoiceOver with Safari on a Mac.
- An iPhone with VoiceOver and an Android phone with TalkBack: exploring by finger, double taps, and above all that a
  double tap on a field opens the keyboard.
- A field in a dialog (`aria-modal`) in Safari: the text box is outside the dialog's element, and only `aria-owns` puts it in.
- Godot on Windows and macOS, and a page on a C# control there (`RuinPage`), whose focus goes through another element.
- The C API's C# and Lua bindings: generated, not run here. The C side is tested.

## Choices made, easy to change

- The elements are always there, as browsers don't say whether a reader is on. `?no-access` leaves them out.
- An update goes at most every 100 ms, but at once when the focus moved.
- The C API gives announcements as well as each node's `live`: an engine uses one or the other.

## Known gaps

- A field that's typed into isn't read letter by letter on the web, and nothing has character bounds anywhere.
- A reader's cursor doesn't scroll a list that scrolls to what it reads.
- With Ruin in a worker, Tab never leaves the page for the rest of the site: Ruin answers too late to let go of the key.
  That was so before.
- `aria-controls` isn't in the C API.
- On Linux, AccessKit gives something with an `aria-roledescription` no role that Orca can read, in Ruin's window and in Godot.
  That's to be fixed in AccessKit.
- Godot has no headings or landmarks: they're panels, named in words on Windows and macOS.
- A page can't tell a reader its language.

## Next

1. Hand the tree to the other engines. Unity 6.3 first: its `AccessibilityHierarchy` reaches Narrator, VoiceOver and TalkBack, and
   its nodes match `RuinAccessNode` closely. Then Unreal, whose support is experimental. Bevy has AccessKit too.
2. Unity's web builds could use `ruin_access.js` with the C API's tree: `AccessMirror::update` needs a C function that returns
   its JSON.
3. `scripts/orca.sh` in the nightly, comparing what Orca says of a page with a list that a person has approved.
