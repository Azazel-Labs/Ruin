//! Selecting text with a finger, as phones do: one that lies still on a word selects it, and dragged on it takes in
//! word after word. The selection then has a handle at each end to drag, and a menu by it that cuts, copies, pastes
//! and selects everything. A tap on what's selected puts the menu away or brings it back, and one anywhere else ends
//! the selection. It works over text whose `user-select` is `text` and in text fields, for each user apart.
//!
//! The handles and the menu are elements of the page's, two `ruin-handle`s and a `ruin-edit-menu` of
//! `ruin-edit-item`s per user, made the first time they're needed and styled with CSS like any other (the native
//! style gives them the system's look). Only what a touch selected has them: a mouse and a keyboard have their own
//! ways, and changing the selection any other way takes them down. In the native style a mouse's way is that menu too:
//! see [`context`].

use crate::dom::{NodeId, NodeKind, Span, USERS};
use crate::layout::Rect;
use crate::{Change, Modifiers};

use super::select::PageSelection;
use super::{Document, Event, EventKind, FocusFrom, Key, KeyOutcome, Platform, Selection, User};

mod context;
#[cfg(test)]
mod tests;

const USER_COUNT: usize = USERS as usize;

/// How far the menu stays from what's selected, in CSS pixels, and how much room it leaves the handles below it.
const GAP: f32 = 12.0;
const HANDLE: f32 = 28.0;

/// What an item of the menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl Edit {
    const ALL: [Edit; 4] = [Edit::Cut, Edit::Copy, Edit::Paste, Edit::SelectAll];

    /// Its item's `data-action`.
    fn name(self) -> &'static str {
        match self {
            Edit::Cut => "cut",
            Edit::Copy => "copy",
            Edit::Paste => "paste",
            Edit::SelectAll => "select-all",
        }
    }

    /// The custom property a page says it in its own words with.
    fn property(self) -> &'static str {
        match self {
            Edit::Cut => "--ruin-edit-cut",
            Edit::Copy => "--ruin-edit-copy",
            Edit::Paste => "--ruin-edit-paste",
            Edit::SelectAll => "--ruin-edit-select-all",
        }
    }

    /// What it says otherwise, as `platform` writes it.
    fn label(self, platform: Option<Platform>) -> &'static str {
        match self {
            Edit::Cut => "Cut",
            Edit::Copy => "Copy",
            Edit::Paste => "Paste",
            Edit::SelectAll if matches!(platform, None | Some(Platform::Windows | Platform::Android)) => "Select all",
            Edit::SelectAll => "Select All",
        }
    }
}

/// What a press on one of these elements is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    /// The handle at the selection's start, or its end (`true`).
    Handle(bool),
    /// The menu's item, by its place in [`Edit::ALL`].
    Item(usize),
    /// The menu, between its items.
    Menu,
}

/// One user's handles (at the start and the end) and menu.
#[derive(Clone, Copy, Debug)]
struct Tools {
    handles: [NodeId; 2],
    menu: NodeId,
    /// In [`Edit::ALL`]'s order.
    items: [NodeId; 4],
}

/// Text a user selected: in a field, or on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Selected {
    Field(Selection),
    Page(PageSelection),
}

/// A selection a touch made, while it has its handles.
#[derive(Clone, Copy, Debug)]
struct Shown {
    what: Selected,
    /// Whether the menu is up, once nothing moves.
    menu: bool,
    /// What the finger selected first: dragged on, it takes in words from there.
    word: Selected,
    /// From the finger dragging a handle to the end of the selection it moves.
    grab: (f32, f32),
    /// Where a right click opened the menu, on the page. There are no handles then.
    context: Option<(f32, f32)>,
    /// The menu's item the mouse or the keys are on, by its place in [`Edit::ALL`].
    active: Option<usize>,
}

/// Every user's touch selection.
#[derive(Debug, Default)]
pub(crate) struct TouchTools {
    tools: [Option<Tools>; USER_COUNT],
    shown: [Option<Shown>; USER_COUNT],
    /// Whether it's turned off: see [`Document::set_touch_selection`].
    off: bool,
    /// Whether a right click opens no menu: see [`Document::set_edit_menu`].
    menu_off: bool,
    /// Whether Space just chose an item: the character that key goes on to type isn't the field's.
    spaced: [bool; USER_COUNT],
}

/// What lifting a finger (or a mouse's button) now would do with the clipboard: see
/// [`Document::clipboard_under_tap`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ClipboardTap {
    /// It copies (or cuts) this text.
    Copy(String),
    /// It pastes.
    Paste,
}

/// What a press on something a touch selection has started: see [`Document::press_touch_tool`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolPress {
    /// Dragging a handle.
    Handle,
    /// Pressing this item of the menu, which acts when it's let go there.
    Item(NodeId),
    /// Nothing: between the items, or on another user's.
    Nothing,
}

impl Document {
    /// Turns selecting text with a finger on (the default) or off. While it's on, a touch that lies still for half a
    /// second on text whose `user-select` is `text`, or in a text field, selects the word there; the selection gets
    /// a handle at each end and a menu to cut, copy, paste and select everything. A host that selects text its own
    /// way, or wants long presses for something else everywhere, turns it off (`user-select: none` does for a part
    /// of the page).
    pub fn set_touch_selection(&mut self, on: bool) -> Change {
        if !on {
            self.touch_tools.shown = Default::default();
        }
        Change::set(&mut self.touch_tools.off, !on)
    }

    /// Whether a finger selects text: see [`Document::set_touch_selection`].
    pub fn touch_selection(&self) -> bool {
        !self.touch_tools.off
    }

    /// Says how far the host has scrolled its view of the page, for one that lays pages out taller than its window
    /// and scrolls them itself: the page pixel at the window's top left corner. Say it before the update of the
    /// frame that shows it. `position: fixed` boxes then stay where they are in the window, and what Ruin places in
    /// view (the menu for selected text, a select's list, `components::place_popup`'s popups) goes where
    /// it's seen. A fixed box the host places itself with [`Document::set_translate`] is on the page, and scrolls
    /// with it. Whole device pixels keep a fixed box's text sharp.
    pub fn set_page_scroll(&mut self, x: f32, y: f32) -> Change {
        self.skip.paged = true;
        let change = Change::set(&mut self.page_scroll, (x, y));
        if change.changed() {
            self.animating.set_page((x, y));
            self.follow_page();
            self.use_page_bar();
        }
        change
    }

    /// How far the host has scrolled its view of the page: see [`Document::set_page_scroll`].
    pub fn page_scroll(&self) -> (f32, f32) {
        self.page_scroll
    }

    /// What lifting `user`'s finger (or mouse button) now would do with the clipboard: the one down on Copy, Cut or
    /// Paste in the menu a touch selection has. `None` when it's on anything else. For a host that may reach the
    /// clipboard only in the tap's own event, before it hears what the tap did: a browser asks that of a page, and one
    /// that runs Ruin in a worker hears too late.
    pub fn clipboard_under_tap(&self, user: User) -> Option<ClipboardTap> {
        let Some((_, Tool::Item(i))) = self.touch_tool(self.pressed_tool(user)?) else {
            return None;
        };
        match Edit::ALL[i] {
            Edit::Cut | Edit::Copy => {
                let text = match self.touch_tools.shown[user.index()]?.what {
                    Selected::Field(_) => self.selected_text(user)?.to_owned(),
                    Selected::Page(_) => self.page_selection(user)?,
                };
                Some(ClipboardTap::Copy(text))
            }
            Edit::Paste => Some(ClipboardTap::Paste),
            Edit::SelectAll => None,
        }
    }

    /// The text field `node` is, or is in.
    fn field_around(&self, node: NodeId) -> Option<NodeId> {
        std::iter::once(node)
            .chain(self.tree.ancestors(node))
            .find(|&n| self.is_text_field(n))
    }

    /// Whether `user`'s touch on `n`, at page point `at`, selects text if it lies there: it's in a field they may type
    /// in, or on text they can select that isn't part of something to drag.
    pub(super) fn touch_may_select(&self, user: User, n: NodeId, at: (f32, f32)) -> bool {
        if self.touch_tools.off {
            return false;
        }
        match self.field_around(n) {
            Some(field) => self.is_focusable(field) && self.may_focus(user, field),
            None => self.draggable_at(n).is_none() && self.selectable_text_at(n, at),
        }
    }

    /// `user`'s touch on `target` has lain at page point (`x`, `y`) long enough: selects the word there, in a field
    /// focusing it. Past a field's text it puts the caret there, for its menu to paste. Returns whether it did.
    pub(super) fn touch_select(&mut self, user: User, target: NodeId, x: f32, y: f32) -> bool {
        let what = if let Some(field) = self.field_around(target) {
            let was = self.focused(user);
            self.focus_at(user, x, y);
            if self.selection(user).is_none_or(|e| e.field != field) {
                return false;
            }
            self.clear_page_selection(user);
            if self.focused(user) != was && self.events.enabled() {
                self.emit_event(Event::new(user, field, EventKind::Focused));
            }
            if self.on_field_text(user, x) {
                self.select_word(user, self.field_is_password(field));
            }
            self.selection(user).map(Selected::Field)
        } else {
            if self.editing(user).is_some() {
                self.focus(user, None, FocusFrom::Pointer);
            }
            if !self.start_page_selection(user, target, x, y, 2) || !self.settle_page_selection(user) {
                return false;
            }
            self.selections.of(user).map(Selected::Page)
        };
        self.touch_tools.shown[user.index()] = what.map(|what| Shown {
            what,
            menu: false,
            word: what,
            grab: (0.0, 0.0),
            context: None,
            active: None,
        });
        what.is_some()
    }

    /// Whether `x` on the page is by `user`'s caret, just put as near it as the field's text goes: on the text, not past it.
    fn on_field_text(&self, user: User, x: f32) -> bool {
        self.selection(user).is_some_and(|e| {
            self.value(e.field).is_some_and(|v| !v.is_empty())
                && self
                    .field_mark(e.field, e.caret)
                    .is_some_and(|m| (m.x - x).abs() <= m.h)
        })
    }

    /// The finger that selected a word dragged on to page point (`x`, `y`): the selection runs from that word to the
    /// one there.
    pub(super) fn drag_touch_words(&mut self, user: User, x: f32, y: f32) -> KeyOutcome {
        let Some(shown) = self.touch_tools.shown[user.index()] else {
            return KeyOutcome::Ignored;
        };
        match shown.word {
            Selected::Field(e) => {
                let word = e.range();
                let (Some(at), Some(v)) = (self.field_byte_at(e.field, x, y), self.value(e.field)) else {
                    return KeyOutcome::Ignored;
                };
                // From a caret put past the text, or in a password, it selects by characters.
                let there = if word.is_empty() || self.field_is_password(e.field) {
                    at..at
                } else {
                    super::characters::word_at(v, at)
                };
                let (anchor, caret) = if at < word.start {
                    (word.end, there.start)
                } else if at > word.end {
                    (word.start, there.end)
                } else {
                    (word.start, word.end)
                };
                self.select(user, anchor, caret);
            }
            Selected::Page(word) => self.drag_page_words(user, word, x, y),
        }
        self.keep_shown(user)
    }

    /// Takes `user`'s selection, just moved by a finger, as the one shown with handles. Returns what that did.
    fn keep_shown(&mut self, user: User) -> KeyOutcome {
        let u = user.index();
        let now = match self.touch_tools.shown[u].map(|s| s.what) {
            Some(Selected::Field(_)) => self.selection(user).map(Selected::Field),
            Some(Selected::Page(_)) => self.selections.of(user).map(Selected::Page),
            None => None,
        };
        match (&mut self.touch_tools.shown[u], now) {
            (Some(s), Some(now)) => {
                s.what = now;
                match now {
                    Selected::Field(e) => KeyOutcome::Caret(e.field),
                    Selected::Page(_) => KeyOutcome::Pressed,
                }
            }
            (shown, _) => {
                *shown = None;
                KeyOutcome::Ignored
            }
        }
    }

    /// The finger that selected a word or dragged a handle was lifted: the menu comes up.
    pub(super) fn touch_selected(&mut self, user: User) {
        if let Some(s) = &mut self.touch_tools.shown[user.index()] {
            s.menu = true;
        }
    }

    /// `user` tapped at page point (`x`, `y`): on the text a touch selected, its menu goes or comes back, and that's
    /// all the tap does (`true`). Anywhere else, text selected on the page no longer is.
    pub(super) fn tap_touch_selection(&mut self, user: User, x: f32, y: f32) -> bool {
        self.close_edit_menu(user);
        let on = self.touch_tools.shown[user.index()].is_some_and(|s| match s.what {
            Selected::Field(e) => {
                let r = e.range();
                let field = self.hit_test(x, y).and_then(|n| self.field_around(n));
                self.selection(user) == Some(e)
                    && field == Some(e.field)
                    && self
                        .field_byte_at(e.field, x, y)
                        .is_some_and(|at| r.start < at && at < r.end)
            }
            Selected::Page(s) => self.selections.of(user) == Some(s) && self.over_page_selection(user, x, y),
        });
        let shown = &mut self.touch_tools.shown[user.index()];
        if let Some(s) = shown.as_mut().filter(|_| on) {
            s.menu = !s.menu;
            return true;
        }
        *shown = None;
        self.clear_page_selection(user);
        false
    }

    /// Takes down `user`'s handles and menu, and the selection if it's on the page. Returns whether there were any.
    pub(super) fn end_touch_selection(&mut self, user: User) -> bool {
        let Some(s) = self.touch_tools.shown[user.index()].take() else {
            return false;
        };
        if matches!(s.what, Selected::Page(_)) {
            self.clear_page_selection(user);
        }
        true
    }

    /// Takes down `user`'s handles and menu, leaving the selection as it is.
    pub(super) fn drop_touch_tools(&mut self, user: User) {
        self.touch_tools.shown[user.index()] = None;
    }

    /// Whose handle or menu `node` is part of (an index of theirs), and which part.
    fn touch_tool(&self, node: NodeId) -> Option<(usize, Tool)> {
        if !self.placing_touch_tools() {
            return None;
        }
        let part = |n: NodeId| {
            self.touch_tools.tools.iter().enumerate().find_map(|(u, t)| {
                let t = t.as_ref()?;
                if let Some(i) = t.handles.iter().position(|&h| h == n) {
                    return Some((u, Tool::Handle(i == 1)));
                }
                if let Some(i) = t.items.iter().position(|&h| h == n) {
                    return Some((u, Tool::Item(i)));
                }
                (t.menu == n).then_some((u, Tool::Menu))
            })
        };
        std::iter::once(node).chain(self.tree.ancestors(node)).find_map(part)
    }

    /// Takes a press of `user`'s at page point (`x`, `y`), on `node`, when that's part of the handles or menu of a
    /// touch selection.
    pub(super) fn press_touch_tool(&mut self, user: User, node: Option<NodeId>, x: f32, y: f32) -> Option<ToolPress> {
        let (u, tool) = self.touch_tool(node?)?;
        if u != user.index() {
            return Some(ToolPress::Nothing);
        }
        let end = match tool {
            Tool::Menu => return Some(ToolPress::Nothing),
            Tool::Item(i) => return Some(ToolPress::Item(self.touch_tools.tools[u]?.items[i])),
            Tool::Handle(end) => end,
        };
        let mark = self.touch_ends(user)?.0[usize::from(end)];
        // The end being dragged is the caret; the other stays.
        match self.touch_tools.shown[u]?.what {
            Selected::Field(e) => {
                let r = e.range();
                let (anchor, caret) = if end { (r.start, r.end) } else { (r.end, r.start) };
                self.select(user, anchor, caret);
            }
            Selected::Page(_) => self.turn_page_selection(user, end),
        }
        self.keep_shown(user);
        if let Some(s) = &mut self.touch_tools.shown[u] {
            s.grab = (mark.x - x, mark.y + mark.h / 2.0 - y);
        }
        Some(ToolPress::Handle)
    }

    /// `user` dragging a handle to page point (`x`, `y`): the end it's at follows, past the other end too, but a
    /// character always stays selected.
    pub(super) fn drag_touch_handle(&mut self, user: User, x: f32, y: f32) -> KeyOutcome {
        let Some(shown) = self.touch_tools.shown[user.index()] else {
            return KeyOutcome::Ignored;
        };
        let (x, y) = (x + shown.grab.0, y + shown.grab.1);
        match shown.what {
            Selected::Field(e) => {
                if let Some(at) = self.field_byte_at(e.field, x, y).filter(|&at| at != e.anchor) {
                    self.select(user, e.anchor, at);
                }
            }
            Selected::Page(s) => {
                self.drag_page_selection(user, x, y);
                if self.selections.of(user).is_none_or(|s| s.is_empty()) {
                    self.selections.put(user, s);
                }
            }
        }
        self.keep_shown(user)
    }

    /// Does what `node` says when it's an item of `user`'s menu, for a click on it (a tap's, a screen reader's).
    pub(super) fn activate_touch_tool(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        let Some((u, Tool::Item(i))) = self.touch_tool(node) else {
            return None;
        };
        if u != user.index() {
            return Some(KeyOutcome::Ignored);
        }
        self.choose_edit(user, i)
    }

    /// Does what item `i` of `user`'s open menu says. The keys can choose one before the next update has made the
    /// menu's elements.
    fn choose_edit(&mut self, user: User, i: usize) -> Option<KeyOutcome> {
        let u = user.index();
        let Shown { what, context, .. } = self.touch_tools.shown[u]?;
        if !self.edits(what)[i] {
            return Some(KeyOutcome::Pressed);
        }
        if context.is_some() {
            self.touch_tools.shown[u] = None;
        }
        Some(match (Edit::ALL[i], what) {
            (Edit::SelectAll, Selected::Field(e)) => {
                let len = self.value(e.field).map_or(0, str::len);
                self.select(user, 0, len);
                if context.is_some() {
                    return Some(KeyOutcome::Caret(e.field));
                }
                self.keep_shown(user)
            }
            (Edit::SelectAll, Selected::Page(_)) => {
                self.select_page(user);
                self.keep_shown(user)
            }
            // What was copied stays selected, with its handles.
            (Edit::Copy, _) => {
                if let Some(s) = &mut self.touch_tools.shown[u] {
                    s.menu = false;
                }
                match what {
                    Selected::Field(_) => self.copy(user),
                    Selected::Page(_) => self
                        .copy_page_selection(user)
                        .map_or(KeyOutcome::Ignored, KeyOutcome::Copied),
                }
            }
            (Edit::Cut, _) => {
                self.touch_tools.shown[u] = None;
                self.cut(user)
            }
            (Edit::Paste, _) => {
                self.touch_tools.shown[u] = None;
                self.key_down(user, Key::Paste, Modifiers::NONE)
            }
        })
    }

    /// Which of the menu's items do something with `what` selected, in [`Edit::ALL`]'s order.
    fn edits(&self, what: Selected) -> [bool; 4] {
        match what {
            Selected::Field(e) => {
                let len = self.value(e.field).map_or(0, str::len);
                let copies = !e.range().is_empty() && !self.field_is_password(e.field);
                let edits = self.attr(e.field, "readonly").is_none();
                [copies && edits, copies, edits, e.range() != (0..len)]
            }
            Selected::Page(s) => [false, true, false, self.whole_page_selection() != Some(s)],
        }
    }

    /// Where the ends of what `user` selected with a touch are drawn, first the start: each a line as tall as the
    /// text there. And the elements their text is in.
    fn touch_ends(&self, user: User) -> Option<([Rect; 2], [NodeId; 2])> {
        match self.touch_tools.shown[user.index()]?.what {
            Selected::Field(e) => {
                let r = e.range();
                let marks = [self.field_mark(e.field, r.start)?, self.field_mark(e.field, r.end)?];
                Some((marks, [e.field; 2]))
            }
            Selected::Page(_) => self.page_selection_ends(user),
        }
    }

    /// Makes the handles and menu for users whose first touch selection this is, takes down those of a selection
    /// that has changed since, and leaves each menu the items that do something: an update's, before it lays out.
    pub(super) fn sync_touch_tools(&mut self) {
        for u in 0..USER_COUNT {
            if self.touch_tools.tools[u].is_none() && self.touch_tools.shown[u].is_none() {
                continue;
            }
            let Some(user) = User::new(u as u8 + 1) else { continue };
            // The page may have been emptied under them.
            if let Some(t) = self.touch_tools.tools[u] {
                let made = [t.handles[0], t.handles[1], t.menu];
                if made.into_iter().chain(t.items).any(|n| self.tree.get(n).is_none()) {
                    self.touch_tools.tools[u] = None;
                }
            }
            let same = self.touch_tools.shown[u].is_some_and(|s| match s.what {
                Selected::Field(e) => self.selection(user) == Some(e),
                Selected::Page(s) => self.selections.of(user) == Some(s),
            });
            if !same {
                self.touch_tools.shown[u] = None;
            }
            if self.touch_tools.shown[u].is_none() {
                if let Some(t) = self.touch_tools.tools[u] {
                    self.hide_touch_tools(t);
                }
                continue;
            }
            if self.touch_tools.tools[u].is_none() {
                self.touch_tools.tools[u] = Some(self.make_touch_tools(user));
            }
            self.mark_edits(u);
        }
    }

    /// Hides handles and a menu. Returns whether any showed.
    fn hide_touch_tools(&mut self, t: Tools) -> bool {
        let mut shown = false;
        for n in [t.handles[0], t.handles[1], t.menu] {
            shown |= self.set_class(n, "on", false).changed();
        }
        shown
    }

    /// Makes `user`'s handles and menu, hidden, at the page's end.
    fn make_touch_tools(&mut self, user: User) -> Tools {
        let html = self.page_element();
        let number = user.number().to_string();
        let mut handle = |end| self.new_element(html, "ruin-handle", &[("data-user", &number), ("data-end", end)]);
        let handles = [handle("start"), handle("end")];
        let menu = self.new_element(html, "ruin-edit-menu", &[("data-user", &number), ("role", "menu")]);
        let items = Edit::ALL.map(|edit| {
            let attrs = [("data-action", edit.name()), ("role", "menuitem")];
            let item = self.new_element(menu, "ruin-edit-item", &attrs);
            let label = self.tree.create(NodeKind::Text("".into()), Span::default());
            self.tree.append(item, label);
            item
        });
        self.restructured();
        Tools { handles, menu, items }
    }

    /// Whether an update has touch selections' handles and menus to place.
    pub(super) fn placing_touch_tools(&self) -> bool {
        self.touch_tools.shown.iter().any(Option::is_some)
    }

    /// Places each touch selection's handles at its ends, where they're seen, and its menu over it, or under it when
    /// there's no room above, once nothing moves. Returns whether any moved, for the update to paint again.
    pub(super) fn place_touch_tools(&mut self) -> bool {
        let mut moved = false;
        for u in 0..USER_COUNT {
            let Some(user) = User::new(u as u8 + 1) else { continue };
            let (Some(s), Some(t)) = (self.touch_tools.shown[u], self.touch_tools.tools[u]) else {
                continue;
            };
            let (Some((marks, nodes)), Some((page, view))) = (self.touch_ends(user), self.page_and_view()) else {
                self.touch_tools.shown[u] = None;
                moved |= self.hide_touch_tools(t);
                continue;
            };
            let caret = matches!(s.what, Selected::Field(e) if e.range().is_empty());
            for i in 0..2 {
                let (m, handle) = (marks[i], t.handles[i]);
                let mid = m.y + m.h / 2.0;
                // Not one whose end a scroll container has scrolled out of sight.
                let seen = !caret
                    && s.context.is_none()
                    && self.shown_within(nodes[i], page).is_some_and(|r| {
                        (r.x - 2.0..=r.right() + 2.0).contains(&m.x) && (r.y..=r.bottom()).contains(&mid)
                    });
                if seen {
                    moved |= self.set_translate(handle, Some((m.x.round(), m.y.round()))).changed();
                    moved |= self
                        .set_attr(handle, "style", Some(&format!("--ruin-line: {}px", m.h.round())))
                        .changed();
                }
                moved |= self.set_class(handle, "on", seen).changed();
            }
            let place = (s.menu && !self.touch_moving(user))
                .then(|| match s.context {
                    Some(at) => self.context_place(t.menu, view, at),
                    None => self.menu_place(t.menu, view, marks, nodes),
                })
                .flatten();
            // A page whose style doesn't have the menu has none open.
            if s.context.is_some() && place.is_none() {
                self.touch_tools.shown[u] = None;
            }
            if let Some(at) = place {
                moved |= self.set_translate(t.menu, Some(at)).changed();
            }
            moved |= self.set_class(t.menu, "on", place.is_some()).changed();
        }
        moved
    }

    /// The whole page, and the part of it the window shows, clear of what the system covers at its edges.
    fn page_and_view(&self) -> Option<(Rect, Rect)> {
        let frame = self.current()?;
        let ((w, h), v) = (frame.layout.size, frame.viewport);
        let inset = self.env_variables().safe_area_inset;
        let (x, y) = self.page_scroll;
        let view = Rect::new(
            x + inset.left,
            y + inset.top,
            (v.width - inset.left - inset.right).max(0.0),
            (v.height - inset.top - inset.bottom).max(0.0),
        );
        Some((Rect::new(0.0, 0.0, w.max(v.width), h.max(v.height)), view))
    }

    /// Where the menu for a selection from `marks[0]` to `marks[1]` (in `nodes`) goes in `view`; `None` when none of
    /// what's selected is in it.
    fn menu_place(&self, menu: NodeId, view: Rect, marks: [Rect; 2], nodes: [NodeId; 2]) -> Option<(f32, f32)> {
        let size = self.drawn_rect(menu)?;
        // As far as what the ends are in shows, which a long selection reaches out of both ways.
        let shown = nodes.map(|n| self.shown_within(n, view));
        let ends = |(a, b): (f32, f32), r: &Rect| (a.min(r.y), b.max(r.bottom()));
        let (y0, y1) = shown.iter().flatten().fold((f32::INFINITY, f32::NEG_INFINITY), ends);
        let top = marks[0].y.min(marks[1].y).max(y0);
        let bottom = marks[0].bottom().max(marks[1].bottom()).min(y1);
        if bottom <= top {
            return None;
        }
        // Over the middle of one line, or of the text several are in.
        let middle = if (marks[0].y - marks[1].y).abs() < 1.0 {
            (marks[0].x + marks[1].x) / 2.0
        } else {
            let r = self.drawn_rect(nodes[0])?;
            r.x + r.w / 2.0
        };
        let x = (middle - size.w / 2.0)
            .min(view.right() - size.w - 4.0)
            .max(view.x + 4.0);
        let above = top - GAP - size.h;
        let y = if above >= view.y {
            above
        } else {
            (bottom + GAP + HANDLE).min(view.bottom() - size.h - 4.0).max(view.y)
        };
        Some((x.round(), y.round()))
    }
}
