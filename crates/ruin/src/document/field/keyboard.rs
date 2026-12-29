//! Ruin's own on-screen keyboards: one per user, made the first time it opens, placed by the field they're
//! editing, with keys that type into it. Its keys follow the field's [`TextInputHints`]: letters (with `@`, or
//! `/` and `.com`, for an address), or a pad of digits; its Enter key is labeled and acts as `enterkeyhint`
//! says; and Shift turns on by itself as `autocapitalize` says. Moving to a field that wants other keys makes
//! only the rows that differ afresh.

use crate::dom::{NodeId, NodeKind, Span};
use crate::layout::Rect;
use crate::style::computed::Overflow;
use crate::{Change, Toward};

use super::layouts::{layout, upper};
use super::{
    Action, Capitalize, EnterKey, InputMode, KeyRow, Keyboard, KeyboardFocus, KeyboardLayout, KeyboardMode, OsKey,
    Shift, TextInputHints,
};
use crate::document::Document;
use crate::document::focus::{FocusFrom, KeyOutcome, User};

/// What the Enter key of a field with `hints` does: as its `enterkeyhint` says, else Search in a search field,
/// else Done.
pub(super) fn enter_kind(hints: TextInputHints) -> EnterKey {
    match hints.enter {
        EnterKey::Default if hints.mode == InputMode::Search => EnterKey::Search,
        EnterKey::Default => EnterKey::Done,
        e => e,
    }
}

/// What an Enter key that does `enter` says.
pub(super) fn enter_label(enter: EnterKey) -> &'static str {
    match enter {
        EnterKey::Default | EnterKey::Done => "Done",
        EnterKey::Enter => "Enter",
        EnterKey::Go => "Go",
        EnterKey::Next => "Next",
        EnterKey::Previous => "Prev",
        EnterKey::Search => "Search",
        EnterKey::Send => "Send",
    }
}

/// A key's `data-key`: its character or text, or what it does.
fn key_name(action: Action) -> String {
    match action {
        Action::Char(c, _) => c.to_string(),
        Action::Text(t) => t.into(),
        Action::Shift => "shift".into(),
        Action::Symbols => "symbols".into(),
        Action::Backspace => "backspace".into(),
        Action::Space => "space".into(),
        Action::Enter => "enter".into(),
    }
}

/// Whether letters typed after `before` start capitalized, as `capitalize` says; `None` when it leaves Shift to
/// the user.
fn auto_shift(capitalize: Capitalize, before: &str) -> Option<Shift> {
    let start = |at: bool| if at { Shift::Once } else { Shift::Off };
    match capitalize {
        Capitalize::Default | Capitalize::None => None,
        Capitalize::Characters => Some(Shift::Locked),
        Capitalize::Words => Some(start(before.chars().next_back().is_none_or(char::is_whitespace))),
        Capitalize::Sentences => {
            let text = before.trim_end();
            let spaced = text.len() < before.len();
            Some(start(
                text.is_empty() || before.ends_with('\n') || (spaced && text.ends_with(['.', '!', '?'])),
            ))
        }
    }
}

impl Document {
    /// Places user `u`'s open keyboard below the field they're editing, or above it when it doesn't fit below,
    /// within the page, or within the field's nearest ancestor that clips its overflow and has room for it.
    pub(super) fn place_keyboard(&mut self, u: usize) -> bool {
        let Some(k) = self.fields.keyboards[u].as_ref().filter(|k| k.open) else {
            return false;
        };
        let root = k.root;
        let Some(field) = self.fields.edits[u].map(|e| e.field) else {
            return false;
        };
        // Where the field is seen: in a window moved with a translate, say, not where it's laid out.
        let Some(at) = self.drawn_rect(field) else {
            return false;
        };
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let Some(r) = frame.layout.box_of(root).map(|b| b.rect) else {
            return false;
        };
        let page = Rect {
            x: 0.0,
            y: 0.0,
            w: frame.layout.size.0.max(frame.viewport.width),
            h: frame.layout.size.1.max(frame.viewport.height),
        };
        // Within the field's nearest ancestor that clips its overflow and has room for the keyboard: a player's
        // view, in split screen, so one player's keys don't cover another's game.
        let clips = |n: NodeId| {
            frame
                .styles
                .get(n)
                .is_some_and(|s| s.overflow_x != Overflow::Visible || s.overflow_y != Overflow::Visible)
        };
        let mut bounds = page;
        let mut up = self.tree.node(field).parent();
        while let Some(n) = up {
            if clips(n)
                && let Some(b) = self.drawn_rect(n)
                && b.w >= r.w
                && b.h >= r.h
            {
                bounds = b;
                break;
            }
            up = self.tree.node(n).parent();
        }
        const GAP: f32 = 4.0;
        let x = at.x.min(bounds.right() - r.w).max(bounds.x);
        let below = at.bottom() + GAP;
        let y = if below + r.h > bounds.bottom() && at.y - GAP - r.h >= bounds.y {
            at.y - GAP - r.h
        } else {
            below
        };
        self.set_translate(root, Some((x.round(), y.round()))).changed()
    }

    /// Whether `user`'s keys can move their focus to `node`: while their on-screen keyboard is open, only to its
    /// keys; otherwise not to any keyboard's.
    pub(crate) fn reachable(&self, user: User, node: NodeId) -> bool {
        if !self.player_may_reach(user, node) {
            return false;
        }
        match &self.fields.keyboards[user.index()] {
            Some(k) if k.open => k.has(node),
            _ => !self.fields.keyboards.iter().flatten().any(|k| k.has(node)) && !self.inert(node),
        }
    }

    /// Whether `user` may focus `node` at all: not another user's on-screen key, nor (unless players share their
    /// UI) another player's UI.
    pub(crate) fn may_focus(&self, user: User, node: NodeId) -> bool {
        self.player_may_reach(user, node)
            && !self
                .fields
                .keyboards
                .iter()
                .enumerate()
                .any(|(u, k)| u != user.index() && k.as_ref().is_some_and(|k| k.has(node)))
            && (self.fields.keyboards[user.index()]
                .as_ref()
                .is_some_and(|k| k.has(node))
                || !self.inert(node))
    }

    /// Chooses how `user` types into text fields: on the host's keyboard, or on Ruin's on-screen one. Leaving
    /// the on-screen keyboard closes it.
    pub fn set_keyboard_mode(&mut self, user: User, mode: KeyboardMode) -> Change {
        let change = Change::set(&mut self.fields.modes[user.index()], mode);
        if mode == KeyboardMode::Host {
            self.close_keyboard(user);
        }
        change
    }

    /// How `user` types into text fields.
    pub fn keyboard_mode(&self, user: User) -> KeyboardMode {
        self.fields.modes[user.index()]
    }

    /// Chooses how `user`'s on-screen keyboard lays out its letters: a region's layout, or a grid for a d-pad
    /// (see [`KeyboardLayout`]). An open keyboard changes at once, remaking only the rows that differ; the
    /// keyboard's `data-layout` names it, for the page's CSS. Pads of digits are the same in every layout.
    pub fn set_keyboard_layout(&mut self, user: User, layout: KeyboardLayout) -> Change {
        let change = Change::set(&mut self.fields.layouts[user.index()], layout);
        if self.keyboard_open(user)
            && let Some(hints) = self.input_hints(user)
        {
            self.fit_keyboard(user, hints);
        }
        change
    }

    /// How `user`'s on-screen keyboard lays out its letters.
    pub fn keyboard_layout(&self, user: User) -> KeyboardLayout {
        self.fields.layouts[user.index()]
    }

    /// Whether `user`'s on-screen keyboard is open.
    pub fn keyboard_open(&self, user: User) -> bool {
        self.fields.keyboards[user.index()].as_ref().is_some_and(|k| k.open)
    }

    /// Opens `user`'s on-screen keyboard by the field they're editing, with the keys the field wants (see
    /// [`Document::input_hints`]), making it the first time, and leaves their focus in the field or moves it to its
    /// first letter or digit, as `focus` says. Returns that key, or `None` when they aren't editing a field or it wants no keyboard
    /// ([`InputMode::None`]).
    pub fn open_keyboard(&mut self, user: User, focus: KeyboardFocus) -> Option<NodeId> {
        let hints = self.input_hints(user)?;
        // A date is quicker to point at than to type a key at a time.
        if let Some(field) = self.editing(user).filter(|&f| self.calendar_kind(f).is_some()) {
            return self
                .show_picker(user, field)
                .changed()
                .then(|| self.focused(user))
                .flatten();
        }
        if hints.mode == InputMode::None {
            return None;
        }
        if self.fields.keyboards[user.index()].is_none() {
            self.make_keyboard(user);
        }
        self.fit_keyboard(user, hints);
        self.show_keyboard(user, true);
        let first = self.first_key(user)?;
        if focus == KeyboardFocus::Key {
            self.move_focus(user, Some(first), FocusFrom::Keyboard);
        }
        Some(first)
    }

    /// The key of `user`'s keyboard their focus starts on: its first letter, else its first digit.
    fn first_key(&self, user: User) -> Option<NodeId> {
        let k = self.fields.keyboards[user.index()].as_ref()?;
        if let Some(start) = k.layout.start().filter(|_| !k.mode.is_pad())
            && let Some(key) = k.keys().find(|k| matches!(k.action, Action::Char(c, _) if c == start))
        {
            return Some(key.node);
        }
        let char_key = |letter: bool| {
            k.keys()
                .find(|k| matches!(k.action, Action::Char(c, _) if !letter || c.is_alphabetic()))
                .map(|k| k.node)
        };
        char_key(true).or_else(|| char_key(false))
    }

    /// Closes `user`'s on-screen keyboard, moving their focus back to the field they're editing if it was on a
    /// key. Returns whether it was open.
    pub fn close_keyboard(&mut self, user: User) -> bool {
        let Some(k) = self.fields.keyboards[user.index()].as_ref().filter(|k| k.open) else {
            return false;
        };
        let on_key = self.focused(user).is_some_and(|n| k.has(n));
        self.show_keyboard(user, false);
        if on_key {
            let field = self.editing(user);
            self.move_focus(user, field, FocusFrom::Keyboard);
        }
        true
    }

    pub(super) fn show_keyboard(&mut self, user: User, open: bool) {
        let Some(k) = self.fields.keyboards[user.index()].as_mut() else {
            return;
        };
        if k.open == open {
            return;
        }
        k.open = open;
        let root = k.root;
        self.set_class(root, "open", open);
    }

    /// Makes `user`'s on-screen keyboard, closed and without keys, at the page's end.
    fn make_keyboard(&mut self, user: User) {
        let html = self.page_element();
        let n = user.number().to_string();
        let root = self.new_element(
            html,
            "ruin-keyboard",
            &[("data-user", &n), ("data-layout", KeyboardLayout::Qwerty.name())],
        );
        self.fields.keyboards[user.index()] = Some(Keyboard {
            root,
            rows: Vec::new(),
            mode: InputMode::None,
            layout: KeyboardLayout::Qwerty,
            enter: EnterKey::Default,
            open: false,
            shift: Shift::Off,
            symbols: false,
        });
        self.restructured();
    }

    /// Gives `user`'s keyboard the keys a field with `hints` wants: the rows that differ from its own are made
    /// afresh (a focused key among them hands the focus to the first key), its Enter key is relabeled, and Shift
    /// set as the field's `autocapitalize` says.
    fn fit_keyboard(&mut self, user: User, hints: TextInputHints) {
        let u = user.index();
        let Some(mut k) = self.fields.keyboards[u].take() else {
            return;
        };
        let layout_now = self.fields.layouts[u];
        let rows = layout(hints.mode, layout_now);
        let same = |r: &KeyRow, actions: &[Action]| r.keys.iter().map(|k| k.action).eq(actions.iter().copied());
        let stale: Vec<usize> = (0..k.rows.len().max(rows.len()))
            .filter(|&i| match (k.rows.get(i), rows.get(i)) {
                (Some(r), Some(a)) => !same(r, a),
                _ => true,
            })
            .collect();
        let refocus = !stale.is_empty()
            && self.focused(user).is_some_and(|n| {
                stale
                    .iter()
                    .any(|&i| k.rows.get(i).is_some_and(|r| r.keys.iter().any(|k| k.node == n)))
            });
        if refocus {
            // Out of the keys about to go, onto the field, which goes on being edited.
            let field = self.editing(user);
            self.move_focus(user, field, FocusFrom::Keyboard);
        }
        let mode_changed = k.mode != hints.mode;
        let layout_changed = k.layout != layout_now;
        k.mode = hints.mode;
        k.layout = layout_now;
        k.enter = enter_kind(hints);
        if hints.mode.is_pad() {
            k.symbols = false;
            k.shift = Shift::Off;
        }
        for &i in &stale {
            let Some(actions) = rows.get(i) else { continue };
            let before = k.rows.get(i).map(|r| r.node);
            let row = self.make_row(&k, k.root, before, actions);
            match k.rows.get_mut(i) {
                Some(slot) => {
                    let old = std::mem::replace(slot, row);
                    // Its keys and their text go with it.
                    let _ = self.remove(old.node);
                }
                None => k.rows.push(row),
            }
        }
        while k.rows.len() > rows.len() {
            let old = k.rows.pop().expect("a row past the layout's");
            let _ = self.remove(old.node);
        }
        let root = k.root;
        self.fields.keyboards[u] = Some(k);
        if mode_changed {
            self.set_attr(root, "data-mode", Some(hints.mode.name()));
        }
        if layout_changed {
            self.set_attr(root, "data-layout", Some(layout_now.name()));
        }
        self.shift_for_caret(user);
        self.relabel(user);
        if refocus && let Some(first) = self.first_key(user) {
            self.move_focus(user, Some(first), FocusFrom::Keyboard);
        }
    }

    /// Makes a row of keys doing `actions`, labeled as keyboard `k` is now, in `root` before its child `before`
    /// (at its end with `None`).
    fn make_row(&mut self, k: &Keyboard, root: NodeId, before: Option<NodeId>, actions: &[Action]) -> KeyRow {
        let node = self.build_element("ruin-keyrow", &[]);
        match before {
            Some(b) => self.tree.insert_before(b, node),
            None => self.tree.append(root, node),
        }
        let mut keys = Vec::with_capacity(actions.len());
        for &action in actions {
            let name = key_name(action);
            let key = if action == Action::Enter {
                let enter = k.enter.name();
                self.new_element(
                    node,
                    "ruin-key",
                    &[("tabindex", "0"), ("data-key", &name), ("data-enter", enter)],
                )
            } else {
                self.new_element(node, "ruin-key", &[("tabindex", "0"), ("data-key", &name)])
            };
            let label = self
                .tree
                .create(NodeKind::Text(k.label(action).as_str().into()), Span::default());
            self.tree.append(key, label);
            keys.push(OsKey {
                node: key,
                label,
                action,
            });
        }
        self.added(root, node, false);
        KeyRow { node, keys }
    }

    /// Fits the open on-screen keyboards to the fields they type into, after something those fields' hints are
    /// read from changed: a field that now wants no keyboard closes its.
    pub(crate) fn refit_keyboards(&mut self) {
        for u in 0..self.fields.keyboards.len() {
            let Some(user) = User::new(u as u8 + 1) else { continue };
            if !self.keyboard_open(user) {
                continue;
            }
            match self.input_hints(user) {
                Some(h) if h.mode != InputMode::None => self.fit_keyboard(user, h),
                _ => {
                    self.close_keyboard(user);
                }
            }
        }
    }

    /// Sets `user`'s Shift as the field's `autocapitalize` says for where their caret is. Returns whether it
    /// changed.
    fn shift_for_caret(&mut self, user: User) -> bool {
        let Some(e) = self.selection(user) else { return false };
        let Some(hints) = self.input_hints_of(e.field) else {
            return false;
        };
        let Some(before) = self.value(e.field).map(|v| &v[..e.range().start]) else {
            return false;
        };
        let want = auto_shift(hints.capitalize, before);
        let Some(k) = self.fields.keyboards[user.index()].as_mut() else {
            return false;
        };
        // Only `characters` locks Shift: a field that doesn't ask for it unlocks it.
        let want = want.or((k.shift == Shift::Locked).then_some(Shift::Off));
        match want {
            Some(s) if !k.mode.is_pad() && s != k.shift => {
                k.shift = s;
                true
            }
            _ => false,
        }
    }

    /// Relabels `user`'s keys for Shift, the page and the Enter key.
    fn relabel(&mut self, user: User) {
        let Some(k) = self.fields.keyboards[user.index()].take() else {
            return;
        };
        for key in k.keys() {
            self.set_text(key.label, &k.label(key.action));
            match key.action {
                Action::Shift => {
                    self.set_class(key.node, "on", k.shift != Shift::Off);
                    self.set_class(key.node, "locked", k.shift == Shift::Locked);
                }
                Action::Enter => {
                    self.set_attr(key.node, "data-enter", Some(k.enter.name()));
                }
                _ => {}
            }
        }
        self.fields.keyboards[user.index()] = Some(k);
    }

    /// What `user`'s on-screen key `node` does, when it's one and their keyboard is open.
    pub(super) fn os_key(&self, user: User, node: NodeId) -> Option<Action> {
        let k = self.fields.keyboards[user.index()].as_ref().filter(|k| k.open)?;
        k.keys().find(|k| k.node == node).map(|k| k.action)
    }

    /// Presses one of `user`'s on-screen keys.
    pub(super) fn press_key(&mut self, user: User, action: Action) -> KeyOutcome {
        let Some(field) = self.editing(user) else {
            return KeyOutcome::Ignored;
        };
        let u = user.index();
        let typed = |d: &mut Document, text: &str| {
            let out = if d.insert_text(user, text) {
                KeyOutcome::Edited(field)
            } else {
                KeyOutcome::Pressed
            };
            if d.shift_for_caret(user) {
                d.relabel(user);
            }
            out
        };
        match action {
            Action::Char(l, s) => {
                let Some(k) = self.fields.keyboards[u].as_mut() else {
                    return KeyOutcome::Ignored;
                };
                let c = if k.symbols {
                    s
                } else if k.shift != Shift::Off {
                    upper(l)
                } else {
                    l
                };
                // Shift holds for one letter, unless it's locked.
                let was_once = k.shift == Shift::Once;
                if was_once {
                    k.shift = Shift::Off;
                }
                let out = typed(self, c.encode_utf8(&mut [0; 4]));
                if was_once {
                    self.relabel(user);
                }
                out
            }
            Action::Text(t) => typed(self, t),
            Action::Space => typed(self, " "),
            Action::Backspace => {
                let out = self.delete(user, true, field);
                if self.shift_for_caret(user) {
                    self.relabel(user);
                }
                out
            }
            Action::Shift | Action::Symbols => {
                let Some(k) = self.fields.keyboards[u].as_mut() else {
                    return KeyOutcome::Ignored;
                };
                if action == Action::Shift {
                    k.shift = if k.shift == Shift::Off { Shift::Once } else { Shift::Off };
                } else {
                    k.symbols = !k.symbols;
                    k.shift = Shift::Off;
                }
                self.relabel(user);
                KeyOutcome::Pressed
            }
            Action::Enter => self.press_enter(user, field),
        }
    }

    /// The on-screen Enter key of `user`, editing `field`: it closes the keyboard (Done), submits the field (Go,
    /// Search, Send, and Enter in a one-line field), types a line break (Enter in a text area), or moves the focus
    /// on or back (Next, Previous).
    fn press_enter(&mut self, user: User, field: NodeId) -> KeyOutcome {
        let hints = self.input_hints_of(field).unwrap_or_default();
        match enter_kind(hints) {
            EnterKey::Next => self.move_on(user, false),
            EnterKey::Previous => self.move_on(user, true),
            EnterKey::Enter if hints.multiline => {
                let out = self.type_line_break(user, field);
                if self.shift_for_caret(user) {
                    self.relabel(user);
                }
                out
            }
            e if e.submits() => {
                self.close_keyboard(user);
                KeyOutcome::Submitted(field)
            }
            _ => {
                self.close_keyboard(user);
                KeyOutcome::Focused(field)
            }
        }
    }

    /// Moves `user`'s focus on from the field they're editing (`back`: back), as Tab (Shift+Tab) does, for an
    /// Enter key that says Next (Previous). Their on-screen keyboard closes, and opens again by the field the
    /// focus lands on, with the focus on its first key if it was on one.
    pub(super) fn move_on(&mut self, user: User, back: bool) -> KeyOutcome {
        let on_key = self.focused(user).is_some_and(|n| self.os_key(user, n).is_some());
        self.close_keyboard(user);
        let Some(to) = self.focus_next(user, if back { Toward::Previous } else { Toward::Next }) else {
            return KeyOutcome::Pressed;
        };
        if self.keyboard_mode(user) == KeyboardMode::OnScreen
            && self.editing(user) == Some(to)
            && let Some(key) = self.open_keyboard(user, KeyboardFocus::when(on_key))
            && on_key
        {
            return KeyOutcome::Focused(key);
        }
        KeyOutcome::Focused(to)
    }
}
