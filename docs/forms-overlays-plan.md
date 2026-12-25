# Dialogs, popovers and form controls: where this branch is

A note for whoever picks this up. It isn't part of the documentation: delete it when the branch lands.

The branch is `claude/project-thread-4csr8o`. It has `main` merged in up to `56b8384` (25 December 2026, 0.219.0). It closes the form and overlay gaps in
[css-backlog.md](css-backlog.md), and what milestone G6 in [design.md](design.md) listed as remaining.

## The order, and why

1. **Dialogs and popovers.** Every app needs them, and the top layer they need is the one deep change: layout, paint
   order, hit testing and focus. Built first, the rest could use it.
2. **The parts of controls** (`::placeholder` and its kin). Cheap, as Ruin's controls are elements already, and what a
   design needs most often.
3. **`field-sizing`, `resize`, `scrollbar-gutter`.**
4. **Input types and validation.**
5. **The C API** for all of it.
6. **The calendar and the color picker,** as a date can be typed without one.
7. **A popover beside its button** without naming an anchor, and **`form="id"`,** which a dialog's footer needs.
8. **Tooltips:** `interestfor`, which wasn't on the list but in Chrome, and is most of what a popover is for.

## What works

| Piece | Where |
|---|---|
| `<dialog>`, `popover`, `popovertarget`, `commandfor`/`command`, `closedby`, `form method="dialog"` | `crates/ruin/src/document/overlays.rs` |
| The top layer, `::backdrop`, `:modal`, `:popover-open` | `crates/ruin-css/src/dom/tree.rs` (`top_layer`), `crates/ruin-layout`, `crates/ruin/src/document/generated.rs` |
| `::placeholder`, `::checkmark`, `::picker(select)`, `::picker-icon`, `::file-selector-button` | `crates/ruin-css/src/style/selector/parts.rs` |
| `field-sizing`, `rows`, `scrollbar-gutter` | `crates/ruin-layout/src/layout/builder.rs` |
| `resize` | `crates/ruin/src/document/resize.rs` |
| `submit`, `reset`, `button`, `image`, `file` and `hidden` inputs, and labels that focus or press | `crates/ruin/src/document/buttons.rs` |
| `date`, `time`, `month`, `week`, `datetime-local` as values | `crates/ruin-css/src/style/selector/dates.rs` |
| The calendar and the color picker, `show_picker`, `color` | `crates/ruin/src/document/pickers.rs` and `pickers/` |
| `pattern`, custom messages, `why_invalid` | `crates/ruin/src/document/field/pattern.rs`, `field/validity.rs` |
| Form reset, `report_validity`, `fieldset disabled` | `crates/ruin/src/document/forms.rs` |
| `interestfor`, `interest-delay` | `crates/ruin/src/document/interest.rs` |
| `form="id"` | `form_owner` in `crates/ruin-css/src/style/selector/forms.rs`, `Tree::form_links`, `link_forms` in `forms.rs` |
| What opened a popover is its anchor | `Tree::opener`, `ComputedStyle::placed_by_anchor`, `cascade/cascader.rs` |
| The same from C, C# and Lua | `crates/ruin-capi/src/dialogs.rs`, `forms.rs` |

[`examples/booking.html`](../examples/booking.html) has most of it on one page, with no code: `ruin view examples/booking.html`.

## Choices that are easy to change

- **The top layer.** Its boxes are laid out against the view, by the root alone, and sort above every `z-index`. They stay
  where they are in the tree, so a page that fades `html` itself fades its dialogs too, which browsers don't.
- **Several users.** Whoever opens an overlay has their focus moved into it. A modal dialog holds all eight users and gives
  each their focus back. It doesn't tell a split screen's parts apart: a dialog for one player alone would be a scope on
  `player` regions.
- **A press outside** closes a popover as it goes down, as Ruin's selects do; browsers wait for the release.
- **Events.** `Toggle` and `Close` come before the `Activated` of the button that did it. `Cancel` can't be prevented:
  `closedby="none"` does that.
- **`closedby="any"`** on a dialog that isn't modal works when code or a button opened it, not for `open` in markup.
- **Parts are Ruin's own elements,** so every property applies to them, not the few browsers let through.
- **Placeholders** are in a box of their own now. That breaks `:placeholder-shown ruin-text { color }`, which also colored
  the caret: `::placeholder` replaces it (`changes/field-parts.breaking.md`).
- **`textarea { resize }`** stays `none`, where browsers say `both`: a grip in every text area would surprise pages that
  have none today.
- **`rows`** sets a text area's height. It was 2.4em whatever `rows` said.
- **Files.** Ruin opens no dialog of its own: activating a file input tells the app, which calls `choose_files`.
- **`pattern`** has an engine of its own, as a new dependency needs asking for. It's linear in the value's length, so it
  has no lookaround or backreferences, and says so.
- **The pickers** are popovers inside the input's own element (`ruin-chooser`), made when first opened. They're one design
  everywhere, which `ruin:native` gives each system's colors (`crates/ruin/src/document/native/base.css`). Their sliders and
  hex field are `ruin-slider` and `ruin-field`, not inputs, so a page's `input { ... }` leaves them alone. On the on-screen keyboard,
  a date field opens its calendar instead of the keys.
- **Reset** logs an `Edited` for each control it changed, so bindings follow without knowing of resets.
- **What opened a popover is its anchor** only when its style is placed by one (`position-area`, `anchor()`,
  `anchor-center`), so one centered in the view doesn't move as its button's scroller scrolls. An `anchor-name` of the
  page's comes first.

## What was run

All in the cloud, on Linux, on the code with `main` merged in (its last two commits, which change the bench alone, came
after):

- The library tests of `ruin`, `ruin-css`, `ruin-layout` and `ruin-paint`, the doc tests, and those of `ruin-capi`,
  `ruin-web`, `ruin-app` and the `ruin` command.
- The smoke page, with tiles for all of this, on the CPU and on Mesa's software Vulkan, compared.
- Conformance with Chrome's boxes: 6,871 of 6,909 cases pass, and no case in `conform/passing.txt` was lost.
- `cargo clippy` of the workspace with every feature.
- Before that merge: each of ruin's features built alone, and `cargo check` for Windows, macOS and Android.
- `cargo check` for the web.

GitHub's checks haven't run: pushing this branch starts none.

## Untested

- **A real graphics card.** The GPU comparison ran on Mesa's software Vulkan alone.
- **A window.** Nobody has used any of this by hand: the tests drive it with events, and pictures of the example were
  looked at. Try the calendar and the sliders with a mouse, a touch screen and a gamepad, and the grip of `resize` by touch.
- **Windows, macOS, phones and the web.** They compile, and nothing here is particular to one, but nothing ran there.
- **Screen readers.** The roles and names have tests; no reader has read a dialog, a calendar or a file button aloud.
- **Speed.** Nothing was timed. A page without these features takes the paths it took, but for a check of an empty list
  here and there: a Bench run before landing would say so. A page with `form="id"` walks the whole document to match
  `form:valid`.
- **C# and Lua** were generated and their C functions tested, not run from those languages.

## Next, by how much it seems worth

1. **Leaving:** a closed dialog is gone at once. `transition-behavior: allow-discrete` for `display` and `overlay` would
   let it fade, and `@starting-style` is being built in another thread, which should land first.
2. **The system's file dialog** in Ruin's own window (`rfd`, a dependency to ask for). Now the app opens it.
3. **A list of hours for `time`,** and calendars that look like each system's own: `ruin:native` gives them its colors alone.
4. **The user's own date format and language.** `set_calendar_names` takes them, and nothing reads the system's.
   Today is by UTC, not where the user is, but in the playground.
5. **A modal dialog for one player** of a split screen.
6. **Small ones:** a `legend` across its fieldset's border, `cols` and `size`, `maxlength`'s too-long state, preventing
   `cancel`, `dir="auto"`.
