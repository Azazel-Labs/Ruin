//! The menu a right click in a text field opens on a page with the native style: a system's own fields have one, and
//! nothing of the app's says so. It's the menu a touch selection has, where the click was and with no handles, worked by
//! the mouse or the keys, and gone at the next thing the user does.

use super::{Edit, Selected, Shown, Tool, USER_COUNT};
use crate::Change;
use crate::dom::NodeId;
use crate::layout::Rect;
use crate::style::token::{Tok, tokenize, unescape};

use crate::document::{Document, Event, EventKind, Key, KeyOutcome, Platform, User};

impl Document {
    /// Turns the menu a right click opens in a text field on (the default) or off: Cut, Copy, Paste and Select all, on a
    /// page with the native style (`ruin:native`) alone. A page turns it off itself with
    /// `ruin-edit-menu.context { display: none }`, and an app that opens its own menu for a click has
    /// [`Document::close_edit_menu`].
    pub fn set_edit_menu(&mut self, on: bool) -> Change {
        let change = Change::set(&mut self.touch_tools.menu_off, !on);
        if !on {
            for user in (1..=USER_COUNT as u8).filter_map(User::new) {
                self.close_edit_menu(user);
            }
        }
        change
    }

    /// Whether a right click in a text field opens a menu: see [`Document::set_edit_menu`].
    pub fn edit_menu(&self) -> bool {
        !self.touch_tools.menu_off
    }

    /// Closes the menu `user`'s right click (or Context Menu key) opened in a text field, and says whether there was
    /// one. An app that answers [`EventKind::ContextMenu`] with a menu of its own calls this as it does: the field's is
    /// then never seen. `ruin::im`'s and `ruin::widgets`' context menus do.
    pub fn close_edit_menu(&mut self, user: User) -> bool {
        let shown = &mut self.touch_tools.shown[user.index()];
        let open = shown.is_some_and(|s| s.context.is_some());
        if open {
            *shown = None;
        }
        open
    }

    /// The text field at or around `node` whose menu `user` may open.
    fn edit_menu_field(&self, user: User, node: NodeId) -> Option<NodeId> {
        if self.touch_tools.menu_off || !self.has_native_style() {
            return None;
        }
        self.field_around(node)
            .filter(|&f| self.is_focusable(f) && self.may_focus(user, f))
    }

    /// Takes `user`'s mouse or pen pressing a button that isn't the main one on `node`, at page point (`x`, `y`): their
    /// menu goes, unless it's on it, and a right click (`secondary`) in a field opens one there. Returns whether the
    /// press was the menu's.
    pub(in crate::document) fn press_edit_menu(
        &mut self,
        user: User,
        node: Option<NodeId>,
        (x, y): (f32, f32),
        secondary: bool,
    ) -> bool {
        if node.and_then(|n| self.touch_tool(n)).is_some() {
            return true;
        }
        self.drop_touch_tools(user);
        let Some(field) = node.filter(|_| secondary).and_then(|n| self.edit_menu_field(user, n)) else {
            return false;
        };
        // A click on what's selected is about that. Elsewhere it moves the caret, or on a Mac selects the word.
        let at = self.field_byte_at(field, x, y);
        let on_selected = self.selection(user).is_some_and(|e| {
            let r = e.range();
            e.field == field && !r.is_empty() && at.is_some_and(|at| (r.start..=r.end).contains(&at))
        });
        if !on_selected {
            let was = self.focused(user);
            self.focus_at(user, x, y);
            if self.focused(user) != Some(field) {
                return false;
            }
            if was != Some(field) && self.events.enabled() {
                self.emit_event(Event::new(user, field, EventKind::Focused));
            }
            if self.platform() == Some(Platform::MacOs) && self.on_field_text(user, x) {
                self.select_word(user, self.field_is_password(field));
            }
        }
        self.clear_page_selection(user);
        self.open_edit_menu(user, (x, y), None);
        true
    }

    /// Opens `user`'s menu under the caret of the field they're editing, at its first item, for the Context Menu key.
    pub(in crate::document) fn key_edit_menu(&mut self, user: User) {
        let Some(e) = self
            .selection(user)
            .filter(|e| self.edit_menu_field(user, e.field) == Some(e.field))
        else {
            return;
        };
        if let Some(mark) = self.field_mark(e.field, e.caret) {
            let first = self.edits(Selected::Field(e)).iter().position(|&on| on);
            self.open_edit_menu(user, (mark.x, mark.bottom()), first);
        }
    }

    fn open_edit_menu(&mut self, user: User, at: (f32, f32), active: Option<usize>) {
        let what = self.selection(user).map(Selected::Field);
        // Nothing opens where nothing could be done.
        self.touch_tools.shown[user.index()] = what.filter(|&w| self.edits(w).contains(&true)).map(|what| Shown {
            what,
            menu: true,
            word: what,
            grab: (0.0, 0.0),
            context: Some(at),
            active,
        });
    }

    /// A key of `user`'s, for the menu they have open from a field: Up, Down, Home and End go through its items, Enter
    /// and Space do what the one they're on says, and Escape closes it. Any other closes it and is the field's.
    pub(in crate::document) fn edit_menu_key(&mut self, user: User, key: Key) -> Option<KeyOutcome> {
        let u = user.index();
        let s = self.touch_tools.shown[u].filter(|s| s.context.is_some())?;
        let can = self.edits(s.what);
        let next = |mut order: Box<dyn Iterator<Item = usize>>| order.find(|&i| can[i]);
        let len = Edit::ALL.len();
        let to = match (key, s.active) {
            (Key::Down, Some(at)) => next(Box::new((1..=len).map(move |d| (at + d) % len))),
            (Key::Up, Some(at)) => next(Box::new((1..=len).map(move |d| (at + len - d) % len))),
            (Key::Down | Key::Home, _) => next(Box::new(0..len)),
            (Key::Up | Key::End, _) => next(Box::new((0..len).rev())),
            (Key::Enter | Key::Space, Some(at)) => {
                self.touch_tools.spaced[u] = key == Key::Space;
                return self.choose_edit(user, at);
            }
            // With none picked there's nothing to do, and the field isn't to take them.
            (Key::Enter | Key::Space, None) => {
                self.touch_tools.spaced[u] = key == Key::Space;
                None
            }
            (Key::Escape | Key::ContextMenu, _) => {
                self.touch_tools.shown[u] = None;
                return Some(KeyOutcome::Pressed);
            }
            _ => {
                self.touch_tools.shown[u] = None;
                return None;
            }
        };
        self.pick_edit(user, to.or(s.active));
        Some(KeyOutcome::Pressed)
    }

    /// Whether `text` is what the Space that chose an item of `user`'s menu types, and nobody's to take.
    pub(in crate::document) fn edit_menu_space(&mut self, user: User, text: &str) -> bool {
        std::mem::take(&mut self.touch_tools.spaced[user.index()]) && text == " "
    }

    /// `user`'s mouse moved to page point (`x`, `y`): the item of their menu it's on is the one picked. One the keys
    /// picked stays while the mouse is off the menu.
    pub(in crate::document) fn point_at_edit(&mut self, user: User, x: f32, y: f32) {
        let u = user.index();
        if self.touch_tools.shown[u].is_none() {
            return;
        }
        let tool = self.under(user, x, y).and_then(|n| self.touch_tool(n));
        let was = self.touch_tools.shown[u].and_then(|s| s.active);
        let to = match tool {
            Some((of, Tool::Item(i))) if of == u => {
                let can = self.touch_tools.shown[u].is_some_and(|s| self.edits(s.what)[i]);
                can.then_some(i)
            }
            _ if self.touch_tools.shown[u].is_some_and(|s| s.context.is_none()) => None,
            _ => was,
        };
        if to != was {
            self.pick_edit(user, to);
        }
    }

    /// Makes item `to` of `user`'s menu the one picked, which has class `active`.
    fn pick_edit(&mut self, user: User, to: Option<usize>) {
        if let Some(s) = &mut self.touch_tools.shown[user.index()] {
            s.active = to;
        }
        self.mark_edits(user.index());
    }

    /// Says the open menus' items in the page's words, which changed.
    pub(in crate::document) fn edit_words_changed(&mut self) {
        (0..self.touch_tools.shown.len()).for_each(|u| self.mark_edits(u));
    }

    /// Leaves user `u`'s menu the items that do something. One a click opened shows the others too, unavailable, as a
    /// desktop's does (a style may hide those), but never Cut and Copy in a password.
    pub(super) fn mark_edits(&mut self, u: usize) {
        let (Some(s), Some(t)) = (self.touch_tools.shown[u], self.touch_tools.tools[u]) else {
            return;
        };
        let context = s.context.is_some();
        let password = matches!(s.what, Selected::Field(e) if self.field_is_password(e.field));
        self.set_class(t.menu, "context", context);
        let words = Edit::ALL.map(|edit| self.edit_words(edit));
        for (item, words) in t.items.into_iter().zip(&words) {
            self.set_text(item, words);
        }
        for (i, (item, can)) in t.items.into_iter().zip(self.edits(s.what)).enumerate() {
            let secret = password && matches!(Edit::ALL[i], Edit::Cut | Edit::Copy);
            let shows = can || (context && !secret);
            self.set_attr(item, "hidden", (!shows).then_some(""));
            self.set_attr(item, "aria-disabled", (shows && !can).then_some("true"));
            self.set_class(item, "active", s.active == Some(i));
        }
    }

    /// What the menu calls `edit`: the string in the page's custom property for it (on `html`, so that `:lang()` picks
    /// it), or else the
    /// page's word for it ([`Document::set_word`]), which is English as the platform writes it unless another was given.
    fn edit_words(&self, edit: Edit) -> String {
        let style = self.current().and_then(|f| f.styles.get(self.page_element()));
        let said = style.and_then(|s| s.custom_property(edit.property()));
        said.and_then(|v| {
            tokenize(v).iter().find_map(|t| match t.tok {
                Tok::Str(words) => Some(unescape(words)),
                _ => None,
            })
        })
        .unwrap_or_else(|| {
            let word = edit.label(None);
            let said = self.words.said(word);
            said.unwrap_or_else(|| edit.label(self.platform())).to_owned()
        })
    }

    /// Where a menu opened at `at` goes in `view`: down and right from there, or the other way where there's no room.
    pub(super) fn context_place(&self, menu: NodeId, view: Rect, at: (f32, f32)) -> Option<(f32, f32)> {
        let size = self.drawn_rect(menu)?;
        let along = |at: f32, len: f32, from: f32, to: f32| {
            let before = if at + len <= to { at } else { at - len };
            before.min(to - len).max(from).round()
        };
        Some((
            along(at.0, size.w, view.x, view.right()),
            along(at.1, size.h, view.y, view.bottom()),
        ))
    }
}

#[cfg(test)]
mod tests;
