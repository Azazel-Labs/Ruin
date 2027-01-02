//! Dialogs and popovers: `<dialog>` and `popover`, opened over the page in CSS's top layer
//! ([`crate::dom::Tree::top_layer`]), with the focus they take and give back, and what closes them: Escape, a press
//! outside, or a button that names them (`popovertarget`, `commandfor`, and `form method="dialog"`).
//!
//! HTML has one user; Ruin has several. Whoever opens an overlay has their focus moved into it. A modal dialog holds
//! every user, since the page under it is out of reach, and gives each the focus they had when it closes.

use super::*;
use crate::dom::{ElementState, USERS};
use crate::style::cascade::Feature;
use crate::style::computed::Overlay;
use crate::{Change, SetError};

/// What an open overlay is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    /// A dialog opened by [`Document::show_modal`], which the page under it can't be used past.
    Modal,
    /// A popover, by what its `popover` says: see [`PopoverKind`].
    Popover(PopoverKind),
}

/// What a `popover` attribute asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PopoverKind {
    /// `popover` or `popover="auto"`: one at a time (but for those opened from it), closed by Escape and a press
    /// outside.
    Auto,
    /// `popover="hint"`: as `auto`, without closing those.
    Hint,
    /// `popover="manual"`: open until something closes it.
    Manual,
}

/// An overlay that's open.
#[derive(Clone, Debug)]
struct Open {
    node: NodeId,
    shown: Shown,
    /// The button that opened it, for a popover.
    invoker: Option<NodeId>,
    /// The element each user's focus was on, where opening it moved that.
    back: Focuses,
}

/// An element for each user's focus.
type Focuses = [Option<NodeId>; USERS as usize];

/// The overlays that are open over the page, from the lowest, and what dialogs were last closed with.
#[derive(Clone, Debug, Default)]
pub(crate) struct Overlays {
    open: Vec<Open>,
    /// Dialogs [`Document::show_dialog`] opened in the page, and the focus each took from its user.
    in_page: Vec<(NodeId, Focuses)>,
    /// [`Document::dialog_return_value`].
    returned: SlimMap<NodeId, String>,
}

impl Overlays {
    /// The topmost modal dialog, which nothing outside can be reached past.
    pub(crate) fn modal(&self) -> Option<NodeId> {
        let modal = |o: &&Open| o.shown == Shown::Modal;
        self.open.iter().rev().find(modal).map(|o| o.node)
    }

    fn index(&self, node: NodeId) -> Option<usize> {
        self.open.iter().position(|o| o.node == node)
    }

    pub(crate) fn retain(&mut self, live: impl Fn(&NodeId) -> bool) {
        self.open.retain(|o| live(&o.node));
        self.in_page.retain(|(n, _)| live(n));
        self.returned.retain(|n, _| live(n));
    }
}

/// What a press outside, or Escape, does to a dialog: its `closedby`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ClosedBy {
    None,
    /// Escape, or whatever the platform closes a dialog by.
    CloseRequest,
    /// That, or a press outside it.
    Any,
}

impl Document {
    /// Opens `dialog` element `node` over the page, for `user` first: it matches `:modal` and `:open`, its
    /// `::backdrop` covers the page, and nothing outside it can be focused or pressed until it closes. The user's
    /// focus goes to what in it has `autofocus`, or the first thing that can take it; any other user's leaves the
    /// page under it. Escape closes it (unless it has `closedby="none"`), and so does a press outside with
    /// `closedby="any"`.
    ///
    /// [`Change::Unchanged`] is that it's open so already. It fails when `node` isn't a `dialog` on the page
    /// ([`SetError::NotTaken`], [`SetError::Gone`]), or is open in the page or as a popover ([`SetError::Invalid`]):
    /// close it first.
    ///
    /// ```
    /// use ruin::{Change, Document, FocusFrom, User};
    ///
    /// let page = r#"<button id="quit">Quit</button>
    ///     <dialog id="sure"><p>Quit without saving?</p><form method="dialog"><button value="quit">Quit</button></form></dialog>"#;
    /// let mut doc = Document::from_html("quit.html", page);
    /// let [sure, quit] = ["sure", "quit"].map(|id| doc.element_by_id(id).unwrap());
    /// assert_eq!(doc.show_modal(User::FIRST, sure), Change::Changed);
    /// assert!(doc.is_modal(sure));
    /// // Nothing under it can be focused.
    /// assert!(!doc.focus(User::FIRST, Some(quit), FocusFrom::Script).changed());
    /// assert_eq!(doc.close_dialog(User::FIRST, sure, Some("quit")), Change::Changed);
    /// assert_eq!(doc.dialog_return_value(sure), "quit");
    /// ```
    pub fn show_modal(&mut self, user: User, node: NodeId) -> Change {
        if let Err(not) = self.closed_dialog(node, self.is_modal(node)) {
            return not;
        }
        self.close_popovers_over(user, None, false);
        self.close_selects_outside(Some(node));
        self.set_attr(node, "open", Some(""));
        self.open_overlay(node, Shown::Modal, None);
        self.enter_overlay(user, node, true);
        self.emit_overlay(user, node, EventKind::Toggle { open: true });
        Change::Changed
    }

    /// Opens `dialog` element `node` in the page, as its `open` attribute does: it's drawn where its style puts
    /// it, not over everything, and the page around it can still be used. `user`'s focus moves into it.
    ///
    /// It answers as [`Document::show_modal`] does, and fails with [`SetError::Invalid`] when it's open over the page.
    pub fn show_dialog(&mut self, user: User, node: NodeId) -> Change {
        if let Err(not) = self.closed_dialog(node, self.overlays.index(node).is_none()) {
            return not;
        }
        let from = self.popover_around(node, None);
        self.close_popovers_over(user, from, false);
        self.set_attr(node, "open", Some(""));
        self.enter_overlay(user, node, true);
        self.emit_overlay(user, node, EventKind::Toggle { open: true });
        Change::Changed
    }

    /// Whether `node` is a `dialog` on the page that isn't open, or what opening it answers: when it is open, that
    /// nothing changed if that's `as_asked`.
    fn closed_dialog(&self, node: NodeId, as_asked: bool) -> Result<(), Change> {
        if !self.on_page(node) {
            Err(Change::Failed(SetError::Gone))
        } else if self.tag_name(node) != Some("dialog") {
            Err(Change::Failed(SetError::NotTaken))
        } else if self.attr(node, "open").is_none() && self.overlays.index(node).is_none() {
            Ok(())
        } else if as_asked {
            Err(Change::Unchanged)
        } else {
            Err(Change::Failed(SetError::Invalid))
        }
    }

    fn on_page(&self, node: NodeId) -> bool {
        self.tree.get(node).is_some() && self.tree.is_inside(node, self.tree.root())
    }

    /// Closes `dialog` element `node`, opened by [`Document::show_modal`], [`Document::show_dialog`] or its `open`
    /// attribute, with `value` as its [`Document::dialog_return_value`] (`None` leaves that as it was). Each user
    /// whose focus it took gets it back. [`EventKind::Close`] is logged. [`Change::Unchanged`] is that it wasn't open.
    pub fn close_dialog(&mut self, user: User, node: NodeId, value: Option<&str>) -> Change {
        if self.tree.get(node).is_none() {
            return Change::Failed(SetError::Gone);
        }
        if self.tag_name(node) != Some("dialog") {
            return Change::Failed(SetError::NotTaken);
        }
        if self.attr(node, "open").is_none() {
            return Change::Unchanged;
        }
        // Popovers opened from inside it go with it.
        self.close_popovers_in(user, node);
        let (modal, back) = self.end_overlay(node);
        self.set_attr(node, "open", None);
        if let Some(value) = value {
            self.overlays.returned.insert(node, value.to_string());
        }
        self.leave_overlay(node, modal, back);
        self.emit_overlay(user, node, EventKind::Toggle { open: false });
        self.emit_overlay(user, node, EventKind::Close);
        Change::Changed
    }

    /// What `dialog` element `node` was last closed with: the `value` of the button of its `form method="dialog"`
    /// that closed it, or what [`Document::close_dialog`] was given. Empty until then.
    pub fn dialog_return_value(&self, node: NodeId) -> &str {
        self.overlays.returned.get(&node).map_or("", String::as_str)
    }

    /// Whether `node` is a modal dialog that's open, as `:modal` matches.
    pub fn is_modal(&self, node: NodeId) -> bool {
        self.overlays
            .index(node)
            .is_some_and(|i| self.overlays.open[i].shown == Shown::Modal)
    }

    /// Shows element `node`, which has a `popover` attribute, over the page: it matches `:popover-open`, and
    /// nothing it's in clips it. An `auto` one (the default) closes the others that are, but for one it's in or
    /// was opened from, and closes itself at Escape or a press outside; a `hint` leaves `auto` ones open; a
    /// `manual` one stays until it's hidden. `user`'s focus moves only to something in it with `autofocus`.
    ///
    /// `invoker` is the button it was opened from, if any: a press on that leaves it open, for the button to close,
    /// and a popover the button is in stays open under it. A button does all this by itself with
    /// `popovertarget="id"`.
    ///
    /// [`Change::Unchanged`] is that it's shown already. It fails when `node` isn't on the page ([`SetError::Gone`]),
    /// has no `popover` ([`SetError::NotTaken`]), or is a `dialog` that's open as one ([`SetError::Invalid`]).
    pub fn show_popover(&mut self, user: User, node: NodeId, invoker: Option<NodeId>) -> Change {
        if !self.on_page(node) {
            return Change::Failed(SetError::Gone);
        }
        let Some(kind) = self.popover_kind(node) else {
            return Change::Failed(SetError::NotTaken);
        };
        if self.is_popover_open(node) {
            return Change::Unchanged;
        }
        if self.attr(node, "open").is_some() && self.tag_name(node) == Some("dialog") {
            return Change::Failed(SetError::Invalid);
        }
        if kind != PopoverKind::Manual {
            let from = self.popover_around(node, invoker);
            self.close_popovers_over(user, from, kind == PopoverKind::Hint);
        }
        self.open_overlay(node, Shown::Popover(kind), invoker);
        self.enter_overlay(user, node, self.tag_name(node) == Some("dialog"));
        self.emit_overlay(user, node, EventKind::Toggle { open: true });
        Change::Changed
    }

    /// Hides popover `node`, and those opened from it. A user whose focus is in it gets back what they had when it
    /// opened. [`Change::Unchanged`] is that it wasn't shown.
    pub fn hide_popover(&mut self, user: User, node: NodeId) -> Change {
        if self.tree.get(node).is_none() {
            return Change::Failed(SetError::Gone);
        }
        if self.popover_kind(node).is_none() {
            return Change::Failed(SetError::NotTaken);
        }
        Change::when(self.hide_popover_from(user, node, true))
    }

    /// Shows popover `node`, or hides it if it's shown: what a button with `popovertarget` does. Returns whether
    /// it's shown now.
    pub fn toggle_popover(&mut self, user: User, node: NodeId, invoker: Option<NodeId>) -> bool {
        if self.is_popover_open(node) {
            self.hide_popover(user, node);
        } else {
            self.show_popover(user, node, invoker);
        }
        self.is_popover_open(node)
    }

    /// Whether popover `node` is shown, as `:popover-open` matches.
    pub fn is_popover_open(&self, node: NodeId) -> bool {
        self.overlays
            .index(node)
            .is_some_and(|i| self.overlays.open[i].shown != Shown::Modal)
    }

    /// [`Document::hide_popover`]; without `back`, the focus is left for what closed it to move.
    fn hide_popover_from(&mut self, user: User, node: NodeId, back: bool) -> bool {
        if !self.is_popover_open(node) {
            return false;
        }
        self.close_popovers_in(user, node);
        self.close_popover(user, node, back);
        true
    }

    /// Closes open popover `node`, and none of those opened from it.
    fn close_popover(&mut self, user: User, node: NodeId, back: bool) {
        let (_, had) = self.end_overlay(node);
        self.leave_overlay(node, false, if back { had } else { Focuses::default() });
        self.emit_overlay(user, node, EventKind::Toggle { open: false });
    }

    fn popover_kind(&self, node: NodeId) -> Option<PopoverKind> {
        let v = self.attr(node, "popover")?.trim();
        Some(if v.is_empty() || v.eq_ignore_ascii_case("auto") {
            PopoverKind::Auto
        } else if v.eq_ignore_ascii_case("hint") {
            PopoverKind::Hint
        } else {
            PopoverKind::Manual
        })
    }

    /// Puts `node` over the page.
    fn open_overlay(&mut self, node: NodeId, shown: Shown, invoker: Option<NodeId>) {
        self.overlays.open.push(Open {
            node,
            shown,
            invoker,
            back: Default::default(),
        });
        self.tree.raise_to_top_layer(node);
        self.restyle_from(node, &[Feature::State]);
        self.set_state(node, state_of(shown), true);
    }

    /// Takes `node` from over the page, if it's there. Returns whether it was modal, and the focus it took from each
    /// user.
    fn end_overlay(&mut self, node: NodeId) -> (bool, Focuses) {
        let Some(at) = self.overlays.index(node) else {
            let at = self.overlays.in_page.iter().position(|&(n, _)| n == node);
            return (
                false,
                at.map(|at| self.overlays.in_page.remove(at).1).unwrap_or_default(),
            );
        };
        let open = self.overlays.open.remove(at);
        self.tree.leave_top_layer(node);
        self.restyle_from(node, &[Feature::State]);
        self.set_state(node, state_of(open.shown), false);
        (open.shown == Shown::Modal, open.back)
    }

    /// Takes in `node` losing the attribute that let it be open (`open` or `popover`). Of what has an `open`, only a
    /// dialog gives the focus back: a `details` never took it, and Ruin leaves it to the page what one hides.
    pub(crate) fn overlay_attr_removed(&mut self, node: NodeId, name: &str) {
        let popover = self.is_popover_open(node);
        if popover == (name == "popover") && (popover || self.tag_name(node) == Some("dialog")) {
            let (modal, back) = self.end_overlay(node);
            self.leave_overlay(node, modal, back);
        }
    }

    /// Moves `user`'s focus into overlay `node`: to what has `autofocus`, or with `first`, to the first thing that
    /// takes it. Every user a modal dialog keeps from what they were on loses that. What they had is kept.
    fn enter_overlay(&mut self, user: User, node: NodeId, first: bool) {
        let to = self.overlay_focus(user, node, first, false);
        let modal = self.is_modal(node);
        let mut back = [None; USERS as usize];
        for u in User::ALL {
            let had = self.focused(u);
            let inside = had.is_some_and(|n| self.tree.is_inside(n, node));
            let to = if u == user && !inside { to } else { None };
            if to.is_some() || (modal && had.is_some() && !inside) {
                back[u.index()] = had;
                if to.is_none() || !self.focus(u, to, FocusFrom::Script).changed() {
                    self.focus(u, None, FocusFrom::Script);
                }
            }
        }
        if let Some(i) = self.overlays.index(node) {
            self.overlays.open[i].back = back;
        } else {
            // A dialog in the page isn't among them, but gives the focus back all the same.
            self.overlays.in_page.push((node, back));
        }
    }

    /// What in overlay `node` takes the focus when it opens. With `shown`, only of what's rendered: the page is
    /// styled only after it opens, so what's asked before that may turn out to be hidden.
    pub(crate) fn overlay_focus(&self, user: User, node: NodeId, first: bool, shown: bool) -> Option<NodeId> {
        let can = |&n: &NodeId| {
            self.may_focus(user, n)
                && match shown {
                    true => self.is_focusable(n),
                    false => self.takes_focus(n),
                }
        };
        let auto = |&n: &NodeId| self.attr(n, "autofocus").is_some();
        let all = || self.tree.descendants(node).filter(can);
        all().find(auto).or_else(|| all().next().filter(|_| first))
    }

    /// The innermost open overlay `node` is in, for the focus to stay in it.
    pub(crate) fn overlay_of(&self, node: NodeId) -> Option<NodeId> {
        let opened = |o: &&Open| self.tree.is_inside(node, o.node);
        self.overlays.open.iter().rev().find(opened).map(|o| o.node)
    }

    /// Gives the focus back to each user whose focus is in `node`, which has closed, and to those a modal dialog
    /// kept from theirs.
    fn leave_overlay(&mut self, node: NodeId, modal: bool, back: Focuses) {
        for u in User::ALL {
            let now = self.focused(u);
            let inside = now.is_some_and(|n| self.tree.is_inside(n, node));
            if !inside && !(modal && now.is_none()) {
                continue;
            }
            let to = back[u.index()].filter(|&n| self.tree.get(n).is_some());
            if to.is_none() || !self.focus(u, to, FocusFrom::Script).changed() {
                self.focus(u, None, FocusFrom::Script);
            }
        }
    }

    /// The topmost open popover, of those Escape closes, that `node` is in or that holds `invoker`, the button it's
    /// opened from: what stays open under it.
    fn popover_around(&self, node: NodeId, invoker: Option<NodeId>) -> Option<NodeId> {
        let holds = |o: &&Open| {
            matches!(o.shown, Shown::Popover(PopoverKind::Auto | PopoverKind::Hint))
                && std::iter::once(node)
                    .chain(invoker)
                    .any(|n| n != o.node && self.tree.is_inside(n, o.node))
        };
        self.overlays.open.iter().rev().find(holds).map(|o| o.node)
    }

    /// Hides the `auto` and `hint` popovers over popover `under`, or all of them; with `hints`, `hint` ones alone.
    fn close_popovers_over(&mut self, user: User, under: Option<NodeId>, hints: bool) {
        let first = under.and_then(|n| self.overlays.index(n)).map_or(0, |i| i + 1);
        let over: Vec<NodeId> = self.overlays.open[first..]
            .iter()
            .rev()
            .filter(|o| match o.shown {
                Shown::Popover(PopoverKind::Auto) => !hints,
                Shown::Popover(PopoverKind::Hint) => true,
                _ => false,
            })
            .map(|o| o.node)
            .collect();
        for n in over {
            self.hide_popover_from(user, n, false);
        }
    }

    /// Hides the popovers opened from inside `node`, or from a button that is, and those opened from them, the topmost
    /// first. Two may each be opened from a button in the other, so they're all found before any closes.
    fn close_popovers_in(&mut self, user: User, node: NodeId) {
        let mut found = vec![node];
        let mut next = 0;
        while let Some(&from) = found.get(next) {
            for o in &self.overlays.open {
                if matches!(o.shown, Shown::Popover(PopoverKind::Auto | PopoverKind::Hint))
                    && (self.tree.is_inside(o.node, from) || o.invoker.is_some_and(|i| self.tree.is_inside(i, from)))
                    && !found.contains(&o.node)
                {
                    found.push(o.node);
                }
            }
            next += 1;
        }
        let open = self.overlays.open.iter().rev().map(|o| o.node);
        let closing: Vec<NodeId> = open.filter(|n| found[1..].contains(n)).collect();
        for n in closing {
            self.close_popover(user, n, true);
        }
    }

    fn closed_by(&self, dialog: NodeId, modal: bool) -> ClosedBy {
        let v = self.attr(dialog, "closedby").map_or("", str::trim);
        if v.eq_ignore_ascii_case("any") {
            ClosedBy::Any
        } else if v.eq_ignore_ascii_case("closerequest") {
            ClosedBy::CloseRequest
        } else if v.eq_ignore_ascii_case("none") || !modal {
            ClosedBy::None
        } else {
            ClosedBy::CloseRequest
        }
    }

    /// The dialogs [`Document::show_dialog`] opened in the page and not over it, the last first.
    fn page_dialogs(&self) -> Vec<NodeId> {
        self.overlays.in_page.iter().rev().map(|&(n, _)| n).collect()
    }

    /// Escape, which nothing nearer took: closes the topmost popover or dialog that it closes. Returns whether it
    /// closed one. A modal dialog that it doesn't close keeps it from what's under.
    pub(crate) fn escape_overlay(&mut self, user: User) -> bool {
        for o in self.overlays.open.iter().rev() {
            let (node, shown) = (o.node, o.shown);
            match shown {
                Shown::Popover(PopoverKind::Manual) => {}
                Shown::Popover(_) => return self.hide_popover_from(user, node, true),
                Shown::Modal if self.closed_by(node, true) == ClosedBy::None => return false,
                Shown::Modal => return self.cancel_dialog(user, node),
            }
        }
        let asks = |&n: &NodeId| self.closed_by(n, false) >= ClosedBy::CloseRequest;
        match self.page_dialogs().into_iter().find(asks) {
            Some(n) => self.cancel_dialog(user, n),
            None => false,
        }
    }

    /// Closes dialog `node` because `user` asked to be rid of it, not by one of its buttons.
    fn cancel_dialog(&mut self, user: User, node: NodeId) -> bool {
        self.emit_overlay(user, node, EventKind::Cancel);
        self.close_dialog(user, node, None).changed()
    }

    /// Closes what a press of `user`'s at (`x`, `y`), on `target`, is outside of: the `auto` and `hint` popovers
    /// over the one it's in, and a dialog with `closedby="any"`.
    pub(crate) fn close_overlays_outside(&mut self, user: User, target: Option<NodeId>, x: f32, y: f32) {
        if self.overlays.open.is_empty() && self.overlays.in_page.is_empty() {
            return;
        }
        // Ruin's own menus and keyboards are over everything, and outside nothing.
        if target.is_some_and(|n| self.over_all(n)) {
            return;
        }
        // On its backdrop, it's on the dialog, but outside its box.
        let inside = |doc: &Document, node: NodeId| match target {
            Some(t) if t == node => doc.drawn_rect(node).is_none_or(|r| r.contains(x, y)),
            Some(t) => doc.tree.is_inside(t, node),
            None => false,
        };
        // The popover pressed in, or the one whose button is: that and those under it stay.
        let opened_by = |n: NodeId| self.invoked(n).map(|(node, _)| node);
        let of_button = target.and_then(|t| {
            std::iter::once(t)
                .chain(self.tree.ancestors(t))
                .find_map(|n| opened_by(n).filter(|&p| self.is_popover_open(p)))
        });
        let kept = self
            .overlays
            .open
            .iter()
            .rev()
            .find(|o| o.shown != Shown::Modal && (inside(self, o.node) || of_button == Some(o.node)))
            .map(|o| o.node);
        // Those over the topmost dialog only, as those under it can't be open: showing it closed them.
        self.close_popovers_over(user, kept, false);
        let top = self.overlays.open.last();
        if let Some(o) = top.filter(|o| o.shown == Shown::Modal) {
            let node = o.node;
            if self.closed_by(node, true) == ClosedBy::Any && !inside(self, node) {
                self.cancel_dialog(user, node);
            }
            return;
        }
        for n in self.page_dialogs() {
            if self.closed_by(n, false) == ClosedBy::Any && !inside(self, n) {
                self.cancel_dialog(user, n);
            }
        }
    }

    /// Whether `node` is out of reach under a modal dialog.
    pub(crate) fn inert(&self, node: NodeId) -> bool {
        self.overlays
            .modal()
            .is_some_and(|m| !self.tree.is_inside(node, m) && !self.over_all(node))
    }

    /// Whether `node` is in one of Ruin's own boxes over everything: an on-screen keyboard, a menu, a handle.
    fn over_all(&self, node: NodeId) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        std::iter::once(node)
            .chain(self.tree.ancestors(node))
            .any(|n| frame.styles.get(n).is_some_and(|s| s.overlay >= Overlay::TOP))
    }

    /// What button `node` acts on when it's activated, and how: `commandfor` with its `command`, or
    /// `popovertarget` with its `popovertargetaction`.
    fn invoked(&self, node: NodeId) -> Option<(NodeId, Command<'_>)> {
        if self.tag_name(node) != Some("button") && self.tag_name(node) != Some("input") {
            return None;
        }
        if let Some(target) = self.attr(node, "commandfor") {
            let command = self.attr(node, "command")?.trim();
            let named = COMMANDS.iter().find(|(name, _)| command.eq_ignore_ascii_case(name));
            let command = match named {
                Some(&(_, c)) => c,
                None if command.starts_with("--") => Command::Custom(command),
                None => return None,
            };
            return Some((self.element_by_id(target)?, command));
        }
        let target = self.element_by_id(self.attr(node, "popovertarget")?)?;
        let action = self.attr(node, "popovertargetaction").map_or("", str::trim);
        let command = if action.eq_ignore_ascii_case("show") {
            Command::ShowPopover
        } else if action.eq_ignore_ascii_case("hide") {
            Command::HidePopover
        } else {
            Command::TogglePopover
        };
        Some((target, command))
    }

    /// Does what the page says of the button `user` just activated, or of Enter in a field: shows or hides the
    /// popover or dialog it names, or closes the dialog its `form method="dialog"` is in.
    pub(crate) fn act_on(&mut self, user: User, out: KeyOutcome) {
        let (button, submitted) = match out {
            KeyOutcome::Activated(n) => (n, false),
            KeyOutcome::Submitted(n) => (n, true),
            _ => return,
        };
        if submitted {
            // Enter in a field submits its form by its first button that does.
            let Some(form) = self.form_of(button).filter(|&f| self.dialog_form(f)) else {
                return;
            };
            let first = self.tree.descendants(form).find(|&n| self.submits(n));
            self.submit_to_dialog(user, form, first);
            return;
        }
        if self.input.commands.is_some() {
            self.command_button(user, button);
        }
        if let Some((target, command)) = self.invoked(button) {
            match command {
                Command::ShowModal => {
                    self.show_modal(user, target);
                }
                Command::Close => {
                    let value = self.attr(button, "value").map(str::to_string);
                    self.close_dialog(user, target, value.as_deref());
                }
                Command::RequestClose => {
                    if self.attr(target, "open").is_some() {
                        self.cancel_dialog(user, target);
                    }
                }
                Command::ShowPopover => {
                    self.show_popover(user, target, Some(button));
                }
                Command::HidePopover => {
                    self.hide_popover(user, target);
                }
                Command::TogglePopover => {
                    self.toggle_popover(user, target, Some(button));
                }
                Command::Custom(name) => {
                    let name = name.to_string();
                    self.emit(user, target, &name, "");
                }
            }
            return;
        }
        if let Some(form) = self.form_of(button)
            && self.submits(button)
        {
            let own = self.attr(button, "formmethod").map(str::trim);
            if own.map_or_else(|| self.dialog_form(form), |m| m.eq_ignore_ascii_case("dialog")) {
                self.submit_to_dialog(user, form, Some(button));
            }
        }
    }

    /// Whether `form` closes the dialog it's in when it's submitted.
    fn dialog_form(&self, form: NodeId) -> bool {
        self.attr(form, "method")
            .is_some_and(|m| m.trim().eq_ignore_ascii_case("dialog"))
    }

    /// Whether `node` is a button that submits the form it's in.
    fn submits(&self, node: NodeId) -> bool {
        self.is_for_submitting(node) && self.attr(node, "disabled").is_none()
    }

    fn is_for_submitting(&self, node: NodeId) -> bool {
        self.tag_name(node) == Some("button")
            && !self.attr(node, "type").is_some_and(|t| {
                let t = t.trim();
                t.eq_ignore_ascii_case("button") || t.eq_ignore_ascii_case("reset")
            })
    }

    /// The form that `node` submits: the one a button is in when it's for that (not `type="button"` or `"reset"`, and not
    /// disabled), and the one a field is in, for Enter in it, unless the form's first button for that is disabled. `None` for
    /// anything else. Ruin sends a form nowhere but to
    /// close its dialog, so an app that hears of [`EventKind::Activated`] or [`EventKind::Submitted`] asks this, then
    /// [`Document::report_validity`], and reads what the form says.
    ///
    /// ```
    /// use ruin::Document;
    /// let page = "<form id=join><input id=name><button id=go>Join</button><button id=help type=button>?</button></form>";
    /// let doc = Document::from_html("join.html", page);
    /// let [form, name, go, help] = ["join", "name", "go", "help"].map(|id| doc.element_by_id(id).unwrap());
    /// assert_eq!(doc.submits_form(go), Some(form));
    /// assert_eq!(doc.submits_form(name), Some(form));
    /// assert_eq!(doc.submits_form(help), None);
    /// ```
    pub fn submits_form(&self, node: NodeId) -> Option<NodeId> {
        let form = self.form_of(node)?;
        if !self.is_text_field(node) {
            return self.submits(node).then_some(form);
        }
        let button = self.tree.descendants(form).find(|&n| self.is_for_submitting(n));
        let is_on = |n: NodeId| self.attr(n, "disabled").is_none();
        (is_on(node) && button.is_none_or(is_on)).then_some(form)
    }

    /// Whether `node`, a control or a form with its controls, is filled in as it asks, as [`Document::is_valid`] says, and
    /// shows `user` what isn't, as HTML's `reportValidity()` does: every invalid control matches `:user-invalid`, and the
    /// first gets the focus and is scrolled to. What's neither a control nor a form is as it should be.
    ///
    /// ```
    /// use ruin::{Document, User};
    /// let page = r#"<form id="join"><input id="mail" type="email" required><button>Join</button></form>"#;
    /// let mut doc = Document::from_html("join.html", page);
    /// let [form, mail] = ["join", "mail"].map(|id| doc.element_by_id(id).unwrap());
    /// assert!(!doc.report_validity(User::FIRST, form));
    /// doc.set_value(mail, "ada@example.com");
    /// assert!(doc.report_validity(User::FIRST, form));
    /// ```
    pub fn report_validity(&mut self, user: User, node: NodeId) -> bool {
        if self.is_valid(node) != Some(false) {
            return true;
        }
        let within = std::iter::once(node).chain(self.tree.descendants(node));
        let invalid: Vec<NodeId> = within
            .filter(|&n| self.tag_name(n) != Some("form") && self.is_valid(n) == Some(false))
            .collect();
        for &n in &invalid {
            self.set_state(n, ElementState::USER_INTERACTED, true);
        }
        if let Some(&first) = invalid.iter().find(|&&n| self.is_focusable(n)) {
            self.focus(user, Some(first), FocusFrom::Keyboard);
            self.scroll_into_view(first);
        }
        false
    }

    /// Closes the dialog `form` is in, with `button`'s value. An invalid form doesn't: its first invalid control
    /// takes the focus instead, and they all show it.
    fn submit_to_dialog(&mut self, user: User, form: NodeId, button: Option<NodeId>) {
        let dialog = self
            .tree
            .ancestors(form)
            .find(|&a| self.tag_name(a) == Some("dialog") && self.attr(a, "open").is_some());
        let Some(dialog) = dialog else { return };
        let unchecked =
            self.attr(form, "novalidate").is_some() || button.is_some_and(|b| self.attr(b, "formnovalidate").is_some());
        if !unchecked && !self.report_validity(user, form) {
            return;
        }
        let value = button.map(|b| self.attr(b, "value").unwrap_or("").to_string());
        self.close_dialog(user, dialog, value.as_deref());
    }

    fn emit_overlay(&mut self, user: User, node: NodeId, kind: EventKind) {
        if self.events.enabled() {
            self.emit_event(Event::new(user, node, kind));
        }
    }

    /// Whether the popover or dialog that button `node` opens is open; `None` when it opens none.
    pub(crate) fn invoked_open(&self, node: NodeId) -> Option<bool> {
        let (target, command) = self.invoked(node)?;
        match command {
            Command::Custom(_) | Command::Close | Command::RequestClose => None,
            Command::ShowModal => Some(self.attr(target, "open").is_some()),
            _ => {
                self.attr(target, "popover")?;
                Some(self.is_popover_open(target))
            }
        }
    }
}

/// What a button does to the element it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command<'a> {
    ShowModal,
    Close,
    RequestClose,
    ShowPopover,
    HidePopover,
    TogglePopover,
    /// One of the page's own, which starts with `--`: an event for the app, by that name.
    Custom(&'a str),
}

const COMMANDS: [(&str, Command<'static>); 6] = [
    ("show-modal", Command::ShowModal),
    ("close", Command::Close),
    ("request-close", Command::RequestClose),
    ("show-popover", Command::ShowPopover),
    ("hide-popover", Command::HidePopover),
    ("toggle-popover", Command::TogglePopover),
];

fn state_of(shown: Shown) -> ElementState {
    match shown {
        Shown::Modal => ElementState::MODAL,
        Shown::Popover(_) => ElementState::POPOVER_OPEN,
    }
}
