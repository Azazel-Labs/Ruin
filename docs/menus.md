# Menu input

`sprig::im` and `sprig::widgets` use the same component navigation for menu bars, standalone menus,
submenus and context menus. The C immediate API (`sprig_ui_menu_bar`, `sprig_ui_menu`, `sprig_ui_menu_item`,
`sprig_ui_menu_check`, `sprig_ui_context_menu`) uses that same implementation.

Send keyboard or gamepad navigation through `Document::input` (C: `sprig_document_key` or the navigation
input API), then run the UI frame and document update as usual. Focus requested by navigation is applied
on the next UI pass, after newly opened items have been laid out. Keep building immediate menus every
frame; the library calls their content callback while they are open.

| Key | Behavior |
| --- | --- |
| Tab / Shift+Tab | Enter a menubar at its first available header, or close the entire open menu and leave it. Popup items are not individual Tab stops. |
| Left / Right on a menubar | Move between headers, wrapping. If a menu is open, switch the open menu too. |
| Down / Up on a top-level header | Open its menu at the first / last available item. |
| Down / Up in a popup | Move between available items, wrapping and skipping separators, disabled items and hidden items. |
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

Menu items and headers can be styled through the shared `sp-` classes. The shared component markup reserves
arrows and Home/End with `navkeys="app"`; writing those classes in plain markup does not install a menu
controller. A custom front end can use `sprig::components::menu` to interpret navigation and apply open/close
commands to its own state.

## Reference and remaining differences

The [W3C menu and menubar pattern](https://www.w3.org/WAI/ARIA/apg/patterns/menubar/) is the keyboard reference.
These are toolkit controls, not a claim of complete ARIA support:

- Disabled items are skipped, consistent with Sprig's disabled buttons. APG describes disabled menu items as focusable.
- Printable-character type-ahead and keyboard context-menu invocation (ContextMenu / Shift+F10) remain to be implemented.
- Only horizontal menu bars with vertical popups are implemented. Shortcut labels are display text; the host routes application shortcuts.
- Menu-specific accessibility roles and state exposure are not yet a complete accessibility integration.
