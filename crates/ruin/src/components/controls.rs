//! The components of tool and editor UIs: number fields dragged to scrub them, pickers, menus, tabs, split panes,
//! property grids, tree views, toolbars and the rest. They're components like the others: [`crate::components::Kit`] puts
//! them, and [`crate::components::THEME`] styles them.

use crate::components::{Component, NONE, Parts, SELF};

/// A switch: a button drawn as a sliding thumb, on with the class `on`.
pub const TOGGLE: Component = Component {
    name: "toggle",
    markup: concat!(
        r#"<button class="ru-toggle"><span class="ru-switch"><span class="ru-thumb"></span></span>"#,
        r#"<span class="ru-label">_</span></button>"#
    ),
    parts: Parts {
        label: Some(&[1, 0]),
        ..NONE
    },
};

/// A number dragged sideways to scrub it, and clicked to type it: a button showing the value (its handle) and a
/// text field (its body) shown instead with the class `editing`. One of a vector's fields has the class `x`, `y`,
/// `z` or `w`, which shows its axis' color (its icon).
pub const DRAG: Component = Component {
    name: "drag",
    markup: concat!(
        r#"<div class="ru-drag"><button class="ru-num"><span class="ru-axis"></span><span class="ru-value">_</span>"#,
        r#"</button><input class="ru-input ru-edit"><span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[2, 0]),
        body: Some(&[1]),
        value: Some(&[0, 1, 0]),
        handle: Some(&[0]),
        icon: Some(&[0, 0]),
        ..NONE
    },
};

/// A numeric text field with increment/decrement buttons. [`crate::components::SpinControl`] supplies its behavior.
pub const SPIN: Component = Component {
    name: "spin",
    markup: concat!(
        r#"<div class="ru-spin" navkeys="app"><div class="ru-spin-control"><input class="ru-input"><div class="ru-spin-buttons">"#,
        r#"<button class="ru-spin-up">▲</button><button class="ru-spin-down">▼</button></div></div>"#,
        r#"<span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[1, 0]),
        body: Some(&[0, 0]),
        handle: Some(&[0, 1]),
        ..NONE
    },
};

/// A vector: its fields (each a [`DRAG`]) side by side in its body, and a label.
pub const VEC: Component = Component {
    name: "vec",
    markup: r#"<div class="ru-vec"><div class="ru-vec-fields"></div><span class="ru-label">_</span></div>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        body: Some(&[0]),
        ..NONE
    },
};

/// A pick from a list: a button showing the choice (its handle), and a popup of the choices (its body), shown with
/// the class `open` on the popup. Both have `navkeys="app"`: the arrow keys, Page Up and Down, Home and End come to
/// its builder, which sets the button's `aria-expanded` too.
pub const COMBO: Component = Component {
    name: "combo",
    markup: concat!(
        r#"<div class="ru-combo"><button class="ru-pick" role="combobox" aria-haspopup="listbox" aria-expanded="false" "#,
        r#"navkeys="app"><span class="ru-value">_</span><span class="ru-caret"></span></button>"#,
        r#"<div class="ru-popup" role="listbox" navkeys="app"></div><span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[2, 0]),
        body: Some(&[1]),
        value: Some(&[0, 0, 0]),
        handle: Some(&[0]),
        ..NONE
    },
};

/// One choice of a [`COMBO`] or a list: chosen with the class `on`.
pub const OPTION: Component = Component {
    name: "option",
    markup: r#"<button class="ru-option"><span class="ru-mark"></span><span class="ru-label">_</span></button>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        ..NONE
    },
};

/// A search or filter box: its body is the `input`.
pub const SEARCH: Component = Component {
    name: "search",
    markup: r#"<div class="ru-search"><span class="ru-search-icon"></span><input class="ru-input" type="search" placeholder="Search"></div>"#,
    parts: Parts {
        body: Some(&[1]),
        ..NONE
    },
};

/// A box over the page, placed with a translate (it's `position: fixed`) and shown with the class `open`: a context
/// menu, a picker's list.
pub const POPUP: Component = Component {
    name: "popup",
    markup: r#"<div class="ru-popup"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A menu bar: its menus side by side.
pub const MENU_BAR: Component = Component {
    name: "menu bar",
    markup: r#"<nav class="ru-menubar" navkeys="app"></nav>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A menu: a header that opens it (its handle) and a popup of its items (its body), shown with the class `open` on
/// the menu. In another menu's popup, it's a submenu.
pub const MENU: Component = Component {
    name: "menu",
    markup: concat!(
        r#"<div class="ru-menu" navkeys="app"><button class="ru-menu-head"><span class="ru-label">_</span><span class="ru-more"></span>"#,
        r#"</button><div class="ru-popup"></div></div>"#
    ),
    parts: Parts {
        label: Some(&[0, 0, 0]),
        body: Some(&[1]),
        handle: Some(&[0]),
        ..NONE
    },
};

/// A menu's item: a mark (shown with the class `on`), its label, and its shortcut's text (its value).
pub const MENU_ITEM: Component = Component {
    name: "menu item",
    markup: concat!(
        r#"<button class="ru-mitem" tabindex="-1"><span class="ru-mark"></span><span class="ru-label">_</span>"#,
        r#"<span class="ru-keys">_</span></button>"#
    ),
    parts: Parts {
        label: Some(&[1, 0]),
        value: Some(&[2, 0]),
        ..NONE
    },
};

/// A strip of tabs.
pub const TABS: Component = Component {
    name: "tabs",
    markup: r#"<div class="ru-tabs"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A tab: the chosen one has the class `on`.
pub const TAB: Component = Component {
    name: "tab",
    markup: r#"<button class="ru-tab">_</button>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// Two panes and the bar between them, side by side (or one over the other with the class `v`): a [`PANE`], a
/// [`SPLITTER`] and a [`PANE`] go in it.
pub const SPLIT: Component = Component {
    name: "split",
    markup: r#"<div class="ru-split"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A pane of a [`SPLIT`]: the first has the class `first` and its size as its `flex-basis`; the second has the
/// class `second` and takes the rest.
pub const PANE: Component = Component {
    name: "pane",
    markup: r#"<div class="ru-pane"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// The bar between a [`SPLIT`]'s panes, dragged to share the room out: the class `held` while it's dragged.
pub const SPLITTER: Component = Component {
    name: "splitter",
    markup: r#"<div class="ru-splitter"></div>"#,
    parts: Parts {
        handle: Some(SELF),
        ..NONE
    },
};

/// Docked panels ([`crate::components::dock::DockLayout`]): [`SPLIT`]s and [`DOCK_STACK`]s fill it, [`DOCK_FLOAT`]s float over
/// them, and its [`DOCK_GHOST`] follows a dragged tab.
pub const DOCK: Component = Component {
    name: "dock",
    markup: r#"<div class="ru-dock"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A stack of docked panels: a [`TABS`] strip of [`DOCK_TAB`]s, the shown panel's [`DOCK_BODY`] and the
/// [`DOCK_HINT`] of where a tab dragged over it would go.
pub const DOCK_STACK: Component = Component {
    name: "dock stack",
    markup: r#"<section class="ru-dock-stack"></section>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A docked panel's tab: chosen with a click, dragged to another stack by its handle (itself). The shown one has
/// the class `on`, and the one being dragged `dragging`.
pub const DOCK_TAB: Component = Component {
    name: "dock tab",
    markup: r#"<button class="ru-tab ru-dock-tab">_</button>"#,
    parts: Parts {
        label: Some(&[0]),
        body: Some(SELF),
        handle: Some(SELF),
        ..NONE
    },
};

/// What a docked panel shows: it scrolls.
pub const DOCK_BODY: Component = Component {
    name: "dock body",
    markup: r#"<div class="ru-dock-body"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// Where a tab dragged over a [`DOCK_STACK`] would go, drawn over it while it would: the class `on` and the
/// [`crate::components::dock::DropZone`]'s class (`center`, `left`, `right`, `top`, `bottom`), or `tab` for a bar between two
/// tabs, moved across by its translate.
pub const DOCK_HINT: Component = Component {
    name: "dock hint",
    markup: r#"<div class="ru-dock-hint"></div>"#,
    parts: NONE,
};

/// A floating window of docked panels ([`crate::components::dock::Floating`]), over the dock: placed and sized by its style.
/// Its [`DOCK_FLOAT_BAR`] goes first, what's docked in it (a [`DOCK_STACK`] or a [`SPLIT`]) next, and its
/// [`RESIZE_EDGE`]s last, one for each [`crate::components::Edge`].
pub const DOCK_FLOAT: Component = Component {
    name: "dock float",
    markup: r#"<div class="ru-dock-float"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// The bar a [`DOCK_FLOAT`] is moved by: dragged, it moves its window. The class `held` while it's dragged.
pub const DOCK_FLOAT_BAR: Component = Component {
    name: "dock float bar",
    markup: r#"<div class="ru-dock-float-bar"></div>"#,
    parts: Parts {
        handle: Some(SELF),
        ..NONE
    },
};

/// One of the edges or corners a window (a [`DOCK_FLOAT`], or any box positioned to hold it) is sized by, with the
/// class of its [`crate::components::Edge`] (`n`, `se`...), which places it and gives it its cursor: dragged, it sizes its
/// window ([`crate::components::resize_rect`]). The class `held` while it's dragged.
pub const RESIZE_EDGE: Component = Component {
    name: "resize edge",
    markup: r#"<div class="ru-edge"></div>"#,
    parts: Parts {
        handle: Some(SELF),
        ..NONE
    },
};

/// The tab being dragged, following the pointer: the class `on` while there's one, moved by its translate, and
/// `float` while letting it go would float it.
pub const DOCK_GHOST: Component = Component {
    name: "dock ghost",
    markup: r#"<div class="ru-dock-ghost">_</div>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// The close button of a closable panel's tab ([`crate::components::dock::PanelOptions::closable`]), last in its
/// [`DOCK_TAB`]: its press closes the panel.
pub const DOCK_CLOSE: Component = Component {
    name: "dock close",
    markup: concat!(
        r#"<span class="ru-dock-close" title="Close"><svg viewBox="0 0 16 16">"#,
        r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/></svg></span>"#
    ),
    parts: Parts {
        handle: Some(SELF),
        ..NONE
    },
};

/// The pin of a [`DOCK_STACK`] whose panels may hide to the dock's side, at the end of its tab strip, or of a
/// [`DOCK_FLYOUT_BAR`]: its click hides the stack ([`crate::components::dock::DockLayout::unpin`]) or pins it back. The
/// class `on` while pinned (docked), drawn upright; hidden, it's drawn on its side.
pub const DOCK_PIN: Component = Component {
    name: "dock pin",
    markup: concat!(
        r#"<button class="ru-dock-pin" title="Auto-hide"><svg viewBox="0 0 16 16">"#,
        r#"<path d="M5.5 1.5h5M6.5 1.5v5L4 9.5h8L9.5 6.5v-5M8 9.5v5"/></svg></button>"#
    ),
    parts: Parts {
        handle: Some(SELF),
        ..NONE
    },
};

/// A strip along one of a [`DOCK`]'s sides holding the tabs of the stacks hidden there ([`DOCK_SIDE_TAB`]s, in
/// its body), with the [`crate::components::dock::Side`]'s class (`left`, `right`, `top`, `bottom`). On the left and right the
/// tabs run up and down, their text turned to read along the side. The dock has the class `side-left` (and so on)
/// for each side with a strip, keeping the room for it.
pub const DOCK_SIDE: Component = Component {
    name: "dock side",
    markup: r#"<div class="ru-dock-side"><div class="ru-dock-rail"></div></div>"#,
    parts: Parts {
        body: Some(&[0]),
        ..NONE
    },
};

/// A hidden panel's tab on a [`DOCK_SIDE`]: a click, or the pointer resting on it, slides its [`DOCK_FLYOUT`] out
/// showing the panel; it's focusable, and Enter or Space opens it too. The class `on` while its panel is out, and
/// `gap` on the first tab of each hidden stack after the first.
pub const DOCK_SIDE_TAB: Component = Component {
    name: "dock side tab",
    markup: r#"<button class="ru-dock-side-tab">_</button>"#,
    parts: Parts {
        label: Some(&[0]),
        handle: Some(SELF),
        ..NONE
    },
};

/// A hidden stack's panel slid out over a [`DOCK`] from its side: placed by the side's class (`left`...) and
/// sized across by its style. The class `open` while it's out (it slides and fades in), and `shut` once it has
/// slid back (hidden, so nothing in it takes the focus). Its [`DOCK_FLYOUT_BAR`] goes first, the panels'
/// [`DOCK_BODY`]s next (the shown one without `off`), and the [`RESIZE_EDGE`] of its inner side last.
pub const DOCK_FLYOUT: Component = Component {
    name: "dock flyout",
    markup: r#"<div class="ru-dock-flyout shut"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A [`DOCK_FLYOUT`]'s bar: the shown panel's name, and a [`DOCK_PIN`] (put last) that docks its stack back.
/// Dragged, it drags the panel out like its tab. The class `held` while it's dragged.
pub const DOCK_FLYOUT_BAR: Component = Component {
    name: "dock flyout bar",
    markup: r#"<div class="ru-dock-flyout-bar"><span class="ru-dock-flyout-title">_</span></div>"#,
    parts: Parts {
        label: Some(&[0, 0]),
        body: Some(SELF),
        handle: Some(SELF),
        ..NONE
    },
};

/// A docked panel: a title strip and a body that scrolls.
pub const PANEL: Component = Component {
    name: "panel",
    markup: r#"<section class="ru-panel"><header class="ru-panel-title">_</header><div class="ru-panel-body"></div></section>"#,
    parts: Parts {
        label: Some(&[0, 0]),
        body: Some(&[1]),
        ..NONE
    },
};

/// An app's frame, filling the view: a menu bar, a toolbar, a [`SPLIT`] and a status bar go in it, top to bottom.
pub const APP: Component = Component {
    name: "app",
    markup: r#"<div class="ru-app"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A property grid: names in one column and what edits them in the other, a [`PROP`] a row, with one divider between
/// the columns all the way down. Where the divider is belongs to the grid, not to its rows: every row takes its
/// name's width from the grid's `--ru-key-width`, and a row's depth (`--d`, set by the [`PROP_ROWS`] and groups it's
/// in) indents only its name, inside that width. The class `dividing` while a divider is hovered or dragged,
/// and `gutter` when it keeps room at its right edge for [`PROP_RESET`]s. Its builder gives every other row shown the
/// class `alt` ([`crate::components::stripe_props`]).
pub const PROPS: Component = Component {
    name: "props",
    markup: r#"<div class="ru-props"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// The bar over a property grid: a [`SEARCH`] for its rows, and what else narrows them.
pub const PROPS_BAR: Component = Component {
    name: "props bar",
    markup: r#"<div class="ru-propbar"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A property grid's row: its name (its label, in its fill), the divider (its rail) that's dragged to move every
/// row's, and what edits it (its body). The classes `alt` (every other row shown), `mixed` (several objects are
/// edited, with different values), `modified` (from its default), `disabled`, and `off` (filtered out).
pub const PROP: Component = Component {
    name: "prop",
    markup: r#"<div class="ru-prop"><span class="ru-key">_</span><span class="ru-divide"></span><div class="ru-val"></div></div>"#,
    parts: Parts {
        label: Some(&[0, 0]),
        fill: Some(&[0]),
        rail: Some(&[1]),
        body: Some(&[2]),
        ..NONE
    },
};

/// A [`PROP`] with rows under it: its name is a button with an arrow that opens them. It goes first in a
/// [`PROP_NODE`], with its [`PROP_ROWS`] after it. The class `leaf` leaves the arrow out, and `item` shows a grip (its
/// handle) that drags a list's row to another place.
pub const PROP_HEAD: Component = Component {
    name: "prop head",
    markup: concat!(
        r#"<div class="ru-prop"><button class="ru-key"><span class="ru-grab"></span><span class="ru-arrow"></span>"#,
        r#"<span class="ru-name">_</span></button><span class="ru-divide"></span><div class="ru-val"></div></div>"#
    ),
    parts: Parts {
        label: Some(&[0, 2, 0]),
        fill: Some(&[0]),
        handle: Some(&[0, 0]),
        rail: Some(&[1]),
        body: Some(&[2]),
        ..NONE
    },
};

/// A [`PROP`] that can be turned off: its name is a checkbox, checked with the class `on`.
pub const PROP_CHECK: Component = Component {
    name: "prop check",
    markup: concat!(
        r#"<div class="ru-prop"><button class="ru-key"><span class="ru-box"></span><span class="ru-name">_</span>"#,
        r#"</button><span class="ru-divide"></span><div class="ru-val"></div></div>"#
    ),
    parts: Parts {
        label: Some(&[0, 1, 0]),
        fill: Some(&[0]),
        rail: Some(&[1]),
        body: Some(&[2]),
        ..NONE
    },
};

/// A property grid's row with no name and no divider: what it holds (its body) takes the whole width.
pub const PROP_WIDE: Component = Component {
    name: "prop wide",
    markup: r#"<div class="ru-prop wide"><div class="ru-val"></div></div>"#,
    parts: Parts {
        body: Some(&[0]),
        ..NONE
    },
};

/// A [`PROP_HEAD`] and the [`PROP_ROWS`] under it, shown with the class `open`, or `found` while a search finds one
/// of them.
pub const PROP_NODE: Component = Component {
    name: "prop node",
    markup: r#"<div class="ru-pnode"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// The rows under a [`PROP_HEAD`], a level deeper than it.
pub const PROP_ROWS: Component = Component {
    name: "prop rows",
    markup: r#"<div class="ru-rows"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// The arrow at a row's right edge that puts its property back to its default: it goes in the row's body.
pub const PROP_RESET: Component = Component {
    name: "prop reset",
    markup: concat!(
        r#"<button class="ru-reset" title="Reset to default"><svg viewBox="0 0 16 16">"#,
        r#"<path d="M3 6.5h6.5a3.5 3.5 0 0 1 0 7H6M6 3L2.5 6.5L6 10"/></svg></button>"#
    ),
    parts: NONE,
};

/// The cross at the right edge of a list's row that takes it out of the list: it goes in the row's body.
pub const PROP_REMOVE: Component = Component {
    name: "prop remove",
    markup: concat!(
        r#"<button class="ru-reset ru-remove" title="Remove"><svg viewBox="0 0 16 16">"#,
        r#"<path d="M4 4l8 8M12 4l-8 8"/></svg></button>"#
    ),
    parts: NONE,
};

/// A property grid's group of rows: a header the whole width across and its rows, open with the class `open`, or
/// `found` while a search finds one of them.
pub const PROP_GROUP: Component = Component {
    name: "prop group",
    markup: concat!(
        r#"<div class="ru-collapse ru-pgroup"><button class="ru-head"><span class="ru-arrow"></span>"#,
        r#"<span class="ru-label">_</span></button><div class="ru-content ru-rows"></div></div>"#
    ),
    parts: crate::components::COLLAPSE_PARTS,
};

/// A tree view: its rows ([`TREE_ITEM`]s) in one flat run, so a long tree is a list. It has `navkeys="app"`: the
/// arrow keys, Home and End come to its builder as key events, which moves the focus through its rows.
pub const TREE_VIEW: Component = Component {
    name: "tree view",
    markup: r#"<div class="ru-treeview" navkeys="app"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A tree view's row: an arrow (its handle) that opens it, an icon and a label, indented by the custom property
/// `--d` (its depth). The classes `open`, `leaf` (no children: no arrow) and `on` (selected).
pub const TREE_ITEM: Component = Component {
    name: "tree item",
    markup: concat!(
        r#"<button class="ru-titem"><span class="ru-arrow"></span><span class="ru-icon">_</span>"#,
        r#"<span class="ru-label">_</span></button>"#
    ),
    parts: Parts {
        label: Some(&[2, 0]),
        handle: Some(&[0]),
        icon: Some(&[1]),
        ..NONE
    },
};

/// A toolbar: tools and separators side by side.
pub const TOOLBAR: Component = Component {
    name: "toolbar",
    markup: r#"<div class="ru-toolbar"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A toolbar's button: an icon (shown with the class `with-icon`) and a label, on with the class `on`.
pub const TOOL: Component = Component {
    name: "tool",
    markup: r#"<button class="ru-tool"><span class="ru-icon">_</span><span class="ru-label">_</span></button>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        icon: Some(&[0]),
        ..NONE
    },
};

/// A line between a toolbar's tools.
pub const TOOL_SEPARATOR: Component = Component {
    name: "tool separator",
    markup: r#"<div class="ru-toolsep"></div>"#,
    parts: NONE,
};

/// A status bar: its texts side by side, along the bottom of an [`APP`].
pub const STATUS_BAR: Component = Component {
    name: "status bar",
    markup: r#"<footer class="ru-statusbar"></footer>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A tooltip: placed with a translate (it's `position: fixed`), shown with the class `open`.
pub const TOOLTIP: Component = Component {
    name: "tooltip",
    markup: r#"<div class="ru-tooltip">_</div>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// Where toasts show: over the page's corner, one under another. A screen reader says each as it comes.
pub const TOASTS: Component = Component {
    name: "toasts",
    markup: r#"<div class="ru-toasts" aria-live="polite"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A toast: its message, and a button that closes it. Its class is its level's: `debug`, `info`, `warn` or `error`.
pub const TOAST: Component = Component {
    name: "toast",
    markup: concat!(
        r#"<div class="ru-toast"><span class="ru-label">_</span>"#,
        r#"<button type="button" class="ru-toast-close" aria-label="Close"><svg viewBox="0 0 16 16" aria-hidden="true">"#,
        r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/></svg></button></div>"#
    ),
    parts: Parts {
        label: Some(&[0, 0]),
        handle: Some(&[1]),
        ..NONE
    },
};

/// Where captions show: over the page's bottom, one under another, with an image beside them for signs. A screen reader
/// isn't told of them, as who uses one hears what they say.
pub const CAPTIONS: Component = Component {
    name: "captions",
    markup: concat!(
        r#"<div class="ru-captions" aria-live="off"><div class="ru-caption-list"></div>"#,
        r#"<img class="ru-caption-signs" alt="" hidden></div>"#
    ),
    parts: Parts {
        body: Some(&[0]),
        icon: Some(&[1]),
        ..NONE
    },
};

/// A caption: who speaks, and what they say. Its class is `unnamed` with nobody to name.
pub const CAPTION: Component = Component {
    name: "caption",
    markup: r#"<p class="ru-caption"><span class="ru-caption-speaker">_</span><span class="ru-label">_</span></p>"#,
    parts: Parts {
        value: Some(&[0, 0]),
        label: Some(&[1, 0]),
        ..NONE
    },
};

/// A log: its lines one under another, scrolled.
pub const LOG: Component = Component {
    name: "log",
    markup: r#"<div class="ru-log"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A line of a [`LOG`], colored by its level's class: `debug`, `info`, `warn` or `error`.
pub const LOG_LINE: Component = Component {
    name: "log line",
    markup: r#"<p class="ru-logline">_</p>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// The components of this module, in the order [`crate::components::Kit`] keeps their templates once asked for.
pub const CONTROLS: &[Component] = &[
    TOGGLE,
    DRAG,
    SPIN,
    VEC,
    COMBO,
    OPTION,
    SEARCH,
    POPUP,
    MENU_BAR,
    MENU,
    MENU_ITEM,
    TABS,
    TAB,
    SPLIT,
    PANE,
    SPLITTER,
    PANEL,
    APP,
    PROPS,
    PROPS_BAR,
    PROP,
    PROP_GROUP,
    PROP_HEAD,
    PROP_CHECK,
    PROP_WIDE,
    PROP_NODE,
    PROP_ROWS,
    PROP_RESET,
    PROP_REMOVE,
    TREE_VIEW,
    TREE_ITEM,
    TOOLBAR,
    TOOL,
    TOOL_SEPARATOR,
    STATUS_BAR,
    TOOLTIP,
    TOASTS,
    TOAST,
    LOG,
    LOG_LINE,
    COLOR,
    COLOR_SQUARE,
    COLOR_STRIP,
    LIST_BOX,
    TABLE,
    TABLE_HEAD,
    TABLE_HEADING,
    TABLE_BODY,
    TABLE_ROW,
    TABLE_CELL,
    DOCK,
    DOCK_STACK,
    DOCK_TAB,
    DOCK_BODY,
    DOCK_HINT,
    DOCK_GHOST,
    DOCK_FLOAT,
    DOCK_FLOAT_BAR,
    RESIZE_EDGE,
    DOCK_CLOSE,
    DOCK_PIN,
    DOCK_SIDE,
    DOCK_SIDE_TAB,
    DOCK_FLYOUT,
    DOCK_FLYOUT_BAR,
];

/// A color: a button (its handle) showing a chip of the color (its fill) and its hex code (its value), and a popup
/// (its body) holding the picker, shown with the class `open` on the popup. The popup takes the focus itself where
/// what's pressed in it doesn't, so that Escape is heard after a drag in the square.
pub const COLOR: Component = Component {
    name: "color",
    markup: concat!(
        r#"<div class="ru-color"><button class="ru-swatch"><span class="ru-chip"><span class="ru-chip-fill"></span>"#,
        r#"</span><span class="ru-value">_</span></button><div class="ru-popup ru-picker" tabindex="-1"></div>"#,
        r#"<span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[2, 0]),
        body: Some(&[1]),
        value: Some(&[0, 1, 0]),
        handle: Some(&[0]),
        fill: Some(&[0, 0, 0]),
        ..NONE
    },
};

/// A color picker's square of saturation (across) and value (up), pressed and dragged (its handle): its
/// background color is the hue's, and its thumb (its rail) sits at the color.
pub const COLOR_SQUARE: Component = Component {
    name: "color square",
    markup: r#"<div class="ru-sv"><span class="ru-sv-thumb"></span></div>"#,
    parts: Parts {
        handle: Some(SELF),
        rail: Some(&[0]),
        ..NONE
    },
};

/// A color picker's strip of hue, or with the class `alpha` of opacity, pressed and dragged (its handle): its
/// thumb (its rail) at the amount, over its fill (an opacity strip's gradient to the color).
pub const COLOR_STRIP: Component = Component {
    name: "color strip",
    markup: r#"<div class="ru-strip"><span class="ru-strip-fill"></span><span class="ru-strip-thumb"></span></div>"#,
    parts: Parts {
        handle: Some(SELF),
        fill: Some(&[0]),
        rail: Some(&[1]),
        ..NONE
    },
};

/// A list box: a scrolling list (its body) of [`OPTION`]s, chosen with the class `on`, and a label. Its list
/// has `navkeys="app"`: the arrow keys, Home and End come to its builder, which moves the selection.
pub const LIST_BOX: Component = Component {
    name: "list box",
    markup: r#"<div class="ru-listbox"><div class="ru-list" navkeys="app"></div><span class="ru-label">_</span></div>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        body: Some(&[0]),
        ..NONE
    },
};

/// A table: its [`TABLE_HEAD`] over its [`TABLE_BODY`], which scroll sideways together. Its style sets the
/// columns' widths as custom properties (`--ru-c0` and on, and `--ru-cols` for all together), which its
/// headings and cells take.
pub const TABLE: Component = Component {
    name: "table",
    markup: r#"<div class="ru-table"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A table's row of headings ([`TABLE_HEADING`]s).
pub const TABLE_HEAD: Component = Component {
    name: "table head",
    markup: r#"<div class="ru-thead"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A column's heading: a button with its name (its label) and an arrow shown sorted with the class `asc` or
/// `desc`, and an edge (its handle) dragged to size the column.
pub const TABLE_HEADING: Component = Component {
    name: "table heading",
    markup: concat!(
        r#"<div class="ru-th"><button class="ru-th-name"><span class="ru-label">_</span><span class="ru-sort"></span>"#,
        r#"</button><span class="ru-grip"></span></div>"#
    ),
    parts: Parts {
        label: Some(&[0, 0, 0]),
        handle: Some(&[1]),
        ..NONE
    },
};

/// A table's rows ([`TABLE_ROW`]s), scrolling up and down.
pub const TABLE_BODY: Component = Component {
    name: "table body",
    markup: r#"<div class="ru-tbody"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A table's row of cells ([`TABLE_CELL`]s), selected with the class `on`.
pub const TABLE_ROW: Component = Component {
    name: "table row",
    markup: r#"<div class="ru-tr"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A table's cell: its text (its label), or what's built in it (its body).
pub const TABLE_CELL: Component = Component {
    name: "table cell",
    markup: r#"<div class="ru-td"><span class="ru-label">_</span></div>"#,
    parts: Parts {
        label: Some(&[0, 0]),
        body: Some(SELF),
        ..NONE
    },
};
