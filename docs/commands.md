# Application commands

A tool can offer the same operation on a button, in two menus and on a keyboard. Register one
`Command` per operation. Ruin keeps the label, key hint, toggle mark and availability together.
The application handles the operation once, using the command's stable identifier.

[Run the mixer](../crates/ruin/examples/document/commands.rs) with
`cargo run -p ruin --features widgets --example commands`. It pins a track six ways, including
navigating the Track menu and the track's context menu by keyboard, without opening a window.
The command API itself needs no feature.

## Register once

```rust
use ruin::{Document, PadButton, User};
use ruin::commands::{Command, Scope, Shortcut, State};

let mut doc = Document::from_html("tracks", r#"
    <button id="tool"></button>
    <button id="menu">
        <span class="ru-label"></span>
        <span class="ru-keys"></span>
    </button>
"#);

let pin = Command::new("track.pin", "Pin track")
    .shortcut(Shortcut::primary("p"))
    .gamepad(PadButton::North)
    .state(State::Unchecked);
doc.register_command(pin)?;
for id in ["tool", "menu"] {
    doc.bind_command(doc.element_by_id(id).unwrap(), "track.pin")?;
}
```

An ordinary button gets the caption as its text. In a compound button Ruin fills the direct children
`.ru-label` and `.ru-keys` if present. It keeps other content, including icons. It supplies
`aria-label`, `aria-keyshortcuts`, `disabled` and, on toggles, `aria-pressed`. A menu item also uses
its theme's `on` class for the mark. Style a toolbar toggle with `button[aria-pressed=true]`.

For a retained menu, make an ordinary item with `ui.menu_item(doc, menu, "", "", |_| {})` and
bind its returned node. The menu handles navigation and closing. An immediate UI can bind in
its frame, using a stable widget ID and letting the command supply the visible text.

```rust
let item = ui.menu_item("##track-pin", "").node();
ui.document().bind_command(item, "track.pin").unwrap();
```

## Handle requests in input order

Send `Input::Key`, `Input::Pad` and pointer events to `Document::input` as usual. A shortcut
reports a taken press, which also asks Ruin's window to schedule a frame. Any button activation
counts, including a screen reader's click. In a window's frame callback, or after input in a custom host,
drain the requests and apply each to the model. Publish state back to the document.

```rust
for action in doc.take_commands() {
    if &*action.command == "track.pin" {
        pinned = !pinned;
        let state = if pinned { State::Checked } else { State::Unchecked };
        doc.set_command_state("track.pin", action.scope, state).unwrap();
    }
}
doc.sync_commands(User::FIRST);
```

Each request carries its source, user, target and scope at the time of input. It stays queued across
updates until drained. A target might have been removed since the input. A button also emits the
ordinary activation event, so perform the operation only in the command handler. Turning off the
event log leaves the command queue working.

## Where a command goes

The target is normally the user's focus. Tabbing or clicking into a bound toolbar button keeps the
previous target. Use `bind_command_at(button, id, row)` to send a context action to one row. For a
palette or menu that takes focus, call `set_command_target(user, Some(row))` as it opens and
`set_command_target(user, None)` as it closes. Pinning supplies the keyboard target too.
Removing a row disables actions bound directly to it on the next sync and clears pins to it.

The nearest state set by `set_command_state` decides which scope handles a command, in this order.

1. `Scope::Node(target)`, then each ancestor up to the root. A component can handle all its cells.
2. `Scope::Document`.
3. `Scope::Window`.
4. `Scope::Application`, initialized from the command, enabled by default.

A disabled scope blocks the action even if an outer one enables it. `State::DisabledChecked` and
`State::DisabledUnchecked` preserve the checkmark. Use `clear_command_state` to delegate again.
Ruin reports the scope and the host dispatches to that handler. These scopes belong to one document.
For multiple windows, register a clone of a definition in each document and share application state
in the host. Call `sync_commands(user)` after changing focus to select whose state a shared toolbar
displays. Invocations recheck the acting user's state.

A dialog can block a destructive shortcut while focus is inside it. For example,
`doc.set_command_state("track.remove", Scope::Node(dialog), State::Disabled)` wins over a window
handler. Unpin any earlier target when opening the dialog. For actions that must be unavailable
regardless of target, disable their handling scopes until the dialog closes. Opening a modal alone
leaves application commands available.

## Search and rebind

`doc.command_palette(user, query)` returns presentation data for a custom list. Every search word
must occur in the label or identifier. Results include disabled entries in registration order.
`doc.command_view(user, id)` returns one such row. Display the label and `shortcut.to_string()`
for a present shortcut. Invoke a chosen row with `doc.invoke_command(user, &row.command)`.
This checks again in case availability changed while the list was open.

`Shortcut::primary("p")` accepts either Ctrl or Command. Add `.shift()` for Shift.
`Shortcut::new("Delete", Modifiers::NONE)` and `Shortcut::new("s", Modifiers::CTRL)` specify
exact modifiers. Shortcuts support printable ASCII except space, Delete, Backspace, Insert,
modified Enter and F1 through F24. Ctrl+Alt and AltGr stay available for typing. Shift+F10 stays
with context menus. A text field keeps typing, composition, clipboard, selection and undo/redo keys,
and the gamepad's West and North editing buttons. The d-pad, South and East keep their navigation
roles. Menu type-ahead keeps its printable keys. Held keys run once unless a command opts in with
`.repeat(true)`.

Use `set_command_shortcut` and `set_command_gamepad` to replace a binding, or give `None` to remove
it. They return `Change<CommandError>`. A conflict identifies the previous owner and leaves both
commands intact. A registered shortcut takes precedence over an `accesskey`, even when disabled.

## Design references

[Qt QAction](https://doc.qt.io/qt-6/qaction.html) shares label, enabled and checked state across
controls. [WPF commanding](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/advanced/commanding-overview)
separates the source of a command from the focused target that handles it.
[egui KeyboardShortcut](https://docs.rs/egui/latest/egui/struct.KeyboardShortcut.html) treats
text-editing conflicts explicitly. Ruin uses a per-document registry and an ordered queue so the
host can update its own model after input.
