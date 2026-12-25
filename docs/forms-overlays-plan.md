# Dialogs, popovers and form controls: where this branch is

A note for whoever picks this up. It isn't part of the documentation: delete it when the branch lands.

The branch is `claude/project-thread-4csr8o`, from `main` at 0.219.0. It closes the form and overlay gaps in
[css-backlog.md](css-backlog.md), and what milestone G6 in [design.md](design.md) listed as remaining.

## The order, and why

1. **Dialogs and popovers.** Every app needs them, and the top layer they need is the one deep change: layout, paint
   order, hit testing and focus. Built first, the rest could use it.
2. **The parts of controls** (`::placeholder` and its kin). Cheap, as Ruin's controls are elements already, and what a
   design needs most often.
3. **`field-sizing`, `resize`, `scrollbar-gutter`.**
4. **Input types and validation.**
5. **The C API** for all of it.
6. **The calendar and the color picker,** last, as a date can be typed without one.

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
| The same from C, C# and Lua | `crates/ruin-capi/src/dialogs.rs`, `forms.rs` |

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
- **The pickers** are popovers inside the input's own element, made when first opened, and look the same on every
  platform: the native looks (`crates/ruin/src/document/native`) leave them alone. Their sliders and hex field are
  `ruin-slider` and `ruin-field`, not inputs, so a page's `input { ... }` leaves them alone too. On the on-screen keyboard,
  a date field opens its calendar instead of the keys.
- **Reset** logs an `Edited` for each control it changed, so bindings follow without knowing of resets.
