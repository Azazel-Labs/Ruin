# Appearing, moving and changing pages

How four things browsers and their libraries do apart are one in Ruin: `@starting-style`, layout animation (FLIP), view
transitions, and animating what's hidden or taken out. A prototype, on a branch: the [status](#status) says what works, what isn't tested and what's next.

## One idea

A CSS transition goes from the style an element had to the one it has. Four changes a page makes lack one
of them:

| What changed | What's missing | Where it comes from |
|---|---|---|
| Something appears | A style before | `@starting-style` says it |
| A box moves or grows because of something else | A place before | The last layout has it: `transition: layout` |
| The page becomes another | A picture before | The last display list has it: a view transition |
| Something leaves | An after | `@exit-style` says it, and the last display list has what to show meanwhile |

So each gives the change what it lacks, and then it's a transition as any other: a [track](../crates/ruin-css/src/style/transition.rs)
on the document's clock, with its easing, delay and events, turned back on its way as CSS turns transitions, the same
at the same time however the page got there. The page is always *at the end* already: styled, laid out, hit and read as
what it has become, with only its drawing on the way. Nothing is styled or laid out while they run.

That fits a game as it does an app. The game changes its state and the markup that shows it, at once and in any order;
nothing waits for an animation to be over to go on, and what's under the pointer is what's drawn there.

## Something appears: `@starting-style`

As CSS has it: rules that say what an element transitions from on the first frame it's drawn. The cascade runs a second
time for those elements alone, with these rules too, and the result stands in for the old style
(`crates/ruin/src/document/transition.rs`). A page without such rules does nothing new. A game's toast, a damage number or a
dialog needs a class less, and no frame to wait.

## Something is laid out elsewhere: `transition: layout`

```css
.row { transition: layout 0.25s ease }
```

FLIP, without the script: after a layout that something changed, each box with it is compared with where it was *seen*, and
the difference runs as a track (`AnimatedValue::Place`: how far off, and how much bigger) which paint applies as it does
a transform. It's Ruin's own property, as no browser has one, and there it's ignored with the rest intact.

Choices made, each easily changed:

- **A name in `transition`, not a property of its own.** It has a duration, a delay, an easing and events like anything
  else that transitions, and nothing new to learn. `all` doesn't include it: a page that has `transition: all` would move
  in ways it doesn't in a browser.
- **The box is resized, not scaled.** Its corners, border and shadow stay right, and its text isn't stretched. What it
  holds is laid out as at the end; that's what `overflow: hidden` or `layout` on what it holds is for.
- **From where it's seen.** One turned back halfway goes from there. One in a box that glides makes up only its own
  difference. Scrolling moves nothing.
- **Not for layouts the clock makes** (a `width` transition beside it) **or a new viewport.** Those move each frame
  already; following each would lag.

`crates/ruin/src/document/glide.rs` finds what glides and starts it. The cost is a look at the boxes with it, twice a layout, on pages
that have some, and none on others.

## The page becomes another: view transitions

```rust
doc.start_view_transition(&["into"]); // The page as it's drawn now is kept.
open_weapon(&mut doc, 5);             // Any change, at once.
doc.update(viewport);                 // From here on it's on its way.
```

What CSS View Transitions Level 1 (and types and classes of Level 2) say, with a difference that suits a retained
renderer: **what was isn't a bitmap.** It's the commands that drew it, with every animation where it was (`Snapshot`). So
there's nothing to capture on the GPU, no texture per element, no wait of a frame, and it's sharp at any size. What is
isn't a picture either: it's the live element, drawn in the transition's box instead of in its place, so a button in it
still lights up under the pointer.

The boxes are elements of Ruin's own (`ruin-view`, `ruin-view-group` and so on) at the end of `<html>`, as a field's caret or a
scrollbar's thumb are, and `::view-transition-group(card)` selects them. So the page's CSS animates them with what
there already is: keyframes, easings, filters, clip paths. The user agent's rules and keyframes are the standard's.
A group that travels does it by a `Place` track, the same as a box with `transition: layout`; its pictures grow by a
transform. Old and new are summed in a layer of their own (`mix-blend-mode: plus-lighter`, which came with this), so
what's the same in both doesn't dim halfway.

Choices made:

- **No callback.** `start_view_transition` keeps the page and the next update is the change's end. A host in C, C# or
  a game loop has no promises to wait on, and a front end that rebuilds its page can call it before it does.
- **Input goes to the page.** A browser's overlay takes the pointer until it's over. In a game that's an input lost.
- **One interrupts another from where it is seen,** instead of skipping to its end first as browsers do.
- **An element's own transform is part of its picture,** not of the way it goes.
- **Of two elements with one name, the first drawn has it.** A browser gives up the whole transition.

## Something leaves: `display` in a transition, and `@exit-style`

```css
.panel { transition: opacity 0.2s, display 0.2s allow-discrete }
.panel.off { opacity: 0; display: none }

.toast { transition: opacity 0.2s, transform 0.2s;
         @starting-style { opacity: 0; transform: translateY(100%) }
         @exit-style { opacity: 0; transform: translateX(100%) } }
```

There are two ways to go. What's **hidden** is still in the tree, so it does as CSS has it: `display` transitions, and holds
off `none` until its time is over (`crates/ruin-css/src/style/shown.rs`). It's sampled into the cascade as `font-size` is, so layout,
paint and input all see an element that's there. `visibility` does the same without `allow-discrete`.

What's **removed** has no style left to transition. The CSS working group has an open proposal for it,
[`@exit-style`](https://github.com/w3c/csswg-drafts/issues/9500), and what holds it up there is what a browser would do
meanwhile: keep the element and break scripts that expect it gone, or take a picture and pay for a texture. Ruin has a third: the
commands that drew it, which view transitions keep already. So `Document::remove` removes, at once: the id is gone, its
state is gone, the list it was in closes up (and glides, with `transition: layout`). In its place is a box of Ruin's own
that shows the commands (`crates/ruin/src/document/leaving.rs`), out of the flow and in no list of children, as a `::before` is generated.
It starts from the opacity, transform, filter and clip path the element was seen with, on their way or not, and goes to those of its
`@exit-style`.

Choices made:

- **Only what's removed leaves,** not each thing in it that has an `@exit-style`: a dialog goes as one.
- **It needs a way to go:** a transition of one of the four properties, or an `animation` in the `@exit-style` itself. Without, it's gone at
  once. An animation without an end is no reason to stay, so nothing stays forever.
- **It takes no input,** and has no events: whoever had listened to it is told it's removed, as before.
- **In what held it:** it scrolls, moves, fades and is clipped with that, over what's there, at the element's `z-index`. When that goes, it
  goes.
- **One that keyframes move, in perspective or on a motion path, leaves as it's seen,** and what its `@exit-style` says is on top of
  that.
- **An element that waits to be `display: none` goes to its `@exit-style` too,** as the proposal has it, so one rule does both.

## Status

What works, with tests:

- `@starting-style`: `crates/ruin/src/document/tests/starting_style.rs`.
- `transition: layout`: `tests/glide.rs`, among them 160 random edits whose every frame is the same as one drawn afresh.
- View transitions: `tests/view_transition.rs`: the first frame is the old page to the pixel, the last the new one, and in between
  the same on the CPU and the GPU (`crates/ruin/tests/gpu/view_transitions.rs`), as the clock alone moves it on. Random
  changes to the page while transitions start, run and interrupt each other give the frames a fresh drawing gives
  (550 seeds of 240 steps).
- What's hidden: `tests/leaving.rs`. What's removed: `tests/exit_style.rs`, with 100 seeds of 240 random steps (things added, taken
  out, moved into others, hidden, scrolled and restyled as they leave) drawn as a fresh drawing has them, and on the GPU in
  `gpu/view_transitions.rs`.
- The smoke page has a tile for each, and `cargo run -p ruin --release --example armory` plays a game's screen with
  all of them.

It turned up two faults of the GPU renderer, fixed in a commit of its own that main can take by itself
("The GPU draws what moves in a layer wherever it goes, and fades what's blended"; run `cargo run -p ruin-capi-gen` after
it, for the shader's HLSL).

Not tested: a real GPU (all of the above ran on lavapipe, on Linux), Windows, macOS and phones, the web build, the engine
integrations, how long a transition takes on a big page, and how it looks next to Chrome's.

Known limits of `transition: layout`:

- A transform on something around it, or the host's own translate, isn't taken into account between the two places.
- With a transform of its own, the transform's origin is the final box's while its size is on its way.
- A box taken out of one that glides loses what that had left to go, and jumps by it.

Known limits of what leaves:

- Only opacity, transform, filter and clip path change on the way: not a background or a size.
- It's drawn after what held it holds, so over siblings that came later in it.
- An `overflow` that clips the holder clips it, and a page that grows with what it holds shrinks under it at once.
- A canvas or an effect in it draws as it is now, as in a view transition's old pictures.
- `::before` and `::after` that go with `display: none` or `content: none` of their own go at once.
- A child taken out with its parent, or a page's elements when all its HTML is replaced, say nothing about how they'd leave.

Known limits of view transitions:

- **A new layout while one runs draws the whole list again** (`Damage::Full`, `Fallback::ViewTransition`), as does a box that
  appears, disappears or changes its layers. Ticks of the clock draw nothing again, and hovers, colors, scrolling and
  text of another wording that moves nothing are patched.
- Each blended layer that something moves in is as big as what clips it, the window mostly. With dozens of names that's
  many full layers on the GPU: `layer_texels` should be bounded by the track's reach.
- Its first update takes about three passes. The old one's commands are cloned.
- The boxes are real children of `<html>` while it runs: `Document::tree`, `:last-child` and the inspector see them. They should be
  generated, as `::before` is.
- A `width`, `height` or `object-fit` on an old or new picture doesn't resize what it shows, and a percentage is of the
  size at the end.
- Interrupting again and again nests each picture in the next, with no cap.
- A canvas or an effect in an old picture draws as it is now. The page's scrollbar is under it all.
- Not there: `view-transition-group` and `-scope`, nested groups, `@view-transition` (Ruin doesn't navigate), a promise or an event
  at its end (`animationend` on its boxes, and `Document::in_view_transition`), and a diagnostic for a name used twice.
- Rust, C, C# and Lua have `start_view_transition` (`ruin_document_start_view_transition`). Python, `ruin::im`, `ruin::bind` and
  `ruin record`'s script don't.

## What's next

In order of what it would give:

1. A front end's shorthand: `data-view-transition` on a button of `ruin::bind`, a step of `ruin record`, Python's `Page`.
2. Splice a new layout into the page's part of the list while one runs, then measure it on the stress page in CI.
3. Bound the layers by what moves in them.
4. Let `ruin::bind`'s and `ruin::im`'s lists use `@exit-style` in an example: they remove through `Document::remove`, so they should
   have it already.
5. Generated boxes in place of real ones.
