# Menu input

`ruin::im` and `ruin::widgets` use the same component navigation for menu bars, standalone menus,
submenus and context menus. The C immediate API (`ruin_ui_menu_bar`, `ruin_ui_menu`, `ruin_ui_menu_item`,
`ruin_ui_menu_check`, `ruin_ui_context_menu`) uses that same implementation.

Send keyboard or gamepad navigation through `Document::input` (C: `ruin_document_key` or the navigation
input API). Send committed text with `Input::Text` (C: `ruin_document_text`) even when
`text_input()` returns `None`, then run the UI frame and document update as usual. Focus requested by navigation is applied
on the next UI pass, after newly opened items have been laid out. Keep building immediate menus every
frame; the library calls their content callback while they are open.

| Key | Behavior |
| --- | --- |
| Context Menu / Shift+F10 | Request the focused control’s context menu and focus its first available item. |
| Tab / Shift+Tab | Enter a menubar at its first available header, or close the entire open menu and leave it. Popup items are not individual Tab stops. |
| Left / Right on a menubar | Move between headers, wrapping. If a menu is open, switch the open menu too. |
| Down / Up on a top-level header | Open its menu at the first / last available item. |
| Down / Up in a popup | Move between available items, wrapping and skipping separators, disabled items and hidden items. |
| Printable text | Search the current menu by label; repeated single characters cycle, longer prefixes narrow the match. |
| Home / End | First / last available item or header. |
| Right on a submenu header | Open the submenu and focus its first item. |
| Left in a submenu | Close that submenu and return to its header. In a menubar's top-level popup, switch to the previous menu. |
| Right on an ordinary menu item | Switch to the next menubar menu, if there is one. |
| Enter | Open a header's menu, or activate an item once and close the menu chain. Check items toggle their value. |
| Escape | Close the current submenu and return to its header. At the top level, return to the menu header or context-menu invoker. |

Space retains the underlying button's activation-on-release behavior. Pointer clicks, hover switching,
right-click context menus and outside-click dismissal continue to work. A stationary pointer does not
undo keyboard navigation; moving or pressing a pointer enables hover switching again. Navigation moves
the requesting user's focus, leaving other users' focus alone. Open/closed menu state is shared by the UI.

Type-ahead keeps a separate Unicode-lowercased prefix for each user, expires after one second of the
host's document clock, and wraps through available items. It skips separators, disabled and hidden items;
only the `ru-label` slot participates, excluding checkmarks and shortcut labels. Labels are read again on
each committed input, so translations and edits take effect without a search cache. IME preedit does not
search; committed multi-character text does. Navigation keys, pointer presses, external focus changes and
changes of menu scope end the prefix. A paste longer than every label cannot match and does not grow the
retained prefix without bound. Matching does not normalize Unicode, strip accents or use locale collation.

Text and navigation events retain their order within a UI frame: a prefix followed by Enter activates the
matched item. Newly opened immediate popup contents still require a layout/UI pass before navigation can
search them. Space keeps button activation behavior; it is not reserved as a menu search key.

Keyboard context requests use the focused control's drawn bottom-left corner after scrolling it into view,
clamped to the viewport, rather than the pointer location. This includes transforms and scroll offsets.
A request does not activate or edit the control. Escape or choosing an item restores the invoker; a retained
menu registered on a container restores the focused descendant that requested it. Menu state remains shared,
while focus belongs to the requesting user. Held-key repeats do not reopen a menu, and release does not invoke
it again. Extra Ctrl/Alt/Meta modifiers are left to the host; bare F10 is also left to the host.

Custom hosts can map an input directly to `Input::Nav { key: Key::ContextMenu, down: true, shift: false }`.
C hosts send `"ContextMenu"`, or `"F10"` with `RUIN_MOD_SHIFT`, through `ruin_document_key`. An unregistered
control still emits a request for the host to handle; Ruin does not supply a native Cut/Copy/Paste menu.
A missing, disabled, hidden or domain-lost focus does not emit a keyboard context request.

Menu items and headers can be styled through the shared `ru-` classes. The shared component markup reserves
arrows, Home/End and committed text with `navkeys="app"`; writing those classes in plain markup does not install a menu
controller. A custom front end can use `ruin::components::menu` to interpret navigation and apply open/close
commands to its own state.

## Application actions

Rust hosts can [bind a command](commands.md) to a menu item, context action and toolbar button.
The command supplies the label and keyboard hint and updates the checkmark and disabled state.
Read the action once with `Document::take_commands`. The menu still handles closing and focus.

## Reference and remaining differences

The [W3C menu and menubar pattern](https://www.w3.org/WAI/ARIA/apg/patterns/menubar/) is the keyboard reference.
These are toolkit controls, not a claim of complete ARIA support:

- Disabled items are skipped, consistent with Ruin's disabled buttons. APG describes disabled menu items as focusable.
- Only horizontal menu bars with vertical popups are implemented. A shortcut label passed to `menu_item` alone is display text.
- Menus set no ARIA menu roles and no `aria-expanded`, so screen readers aren't told that they're menus.
