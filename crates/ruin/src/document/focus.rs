//! Users and their input: each user (a player, a person at the screen) has a pointer that hovers and presses,
//! and a focus moved by Tab, the arrow keys or a d-pad, and they act on the page at once without taking each
//! other's state away. An element is `:hover` while any user's pointer is over it, and `:hover-by(2)` while
//! the second user's is; the same goes for `:active`, `:focus`, `:focus-visible` and `:focus-within`.

use crate::dom::{ElementState, NodeId, NodeKind, USERS};
use crate::hash::FastMap;
use crate::layout::Rect;
use crate::style::computed::{Display, Position, Visibility};
use crate::{Change, Modifiers};

use crate::document::Document;

/// One of the users a document tells apart, numbered from 1 up to 8. A page used by one person needs only
/// [`User::FIRST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct User(u8);

impl User {
    /// The first user, and the only one a page used by one person needs.
    pub const FIRST: User = User(1);

    /// Every user a document tells apart, in order.
    pub const ALL: [User; USERS as usize] = [User(1), User(2), User(3), User(4), User(5), User(6), User(7), User(8)];

    /// User `n`, from 1 up to 8; `None` past those.
    pub fn new(n: u8) -> Option<User> {
        (1..=USERS).contains(&n).then_some(User(n))
    }

    /// The user's number, from 1: what `:hover-by(n)` and the others name.
    pub fn number(self) -> u8 {
        self.0
    }

    fn bit(self) -> u8 {
        1 << (self.0 - 1)
    }

    pub(crate) fn index(self) -> usize {
        usize::from(self.0 - 1)
    }
}

/// Which way to go through things in order: on to the next, or back to the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toward {
    Next,
    Previous,
}

/// How the focus came to move, for `:focus-visible`: focus from the keyboard is shown, focus from the pointer
/// isn't, and a script's focus is shown unless the user's last focus was from the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusFrom {
    Keyboard,
    Pointer,
    Script,
}

/// A key that moves a user's focus or acts on what it's on: see [`Document::key_down`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Key {
    /// Moves the focus along the Tab order; with Shift, back.
    Tab,
    /// Activates the focused button or link.
    Enter,
    /// Requests a context menu for the focused element, as Context Menu or Shift+F10.
    /// With the event log enabled this emits `EventKind::ContextMenu` with a keyboard anchor.
    ContextMenu,
    /// Presses the focused button; it's activated when Space is let go.
    Space,
    /// The arrow keys (or a d-pad) follow a CSS `nav-*` route, or choose the nearest focusable element that way. In a text field,
    /// Left and Right move the caret instead (with Shift, the selection's end).
    Up,
    Down,
    Left,
    Right,
    /// In a text field: deletes the selection, or the character before the caret (Backspace) or after it.
    Backspace,
    Delete,
    /// In a text field: moves the caret to the start or the end (with Shift, the selection's end).
    Home,
    End,
    /// Closes the user's on-screen keyboard.
    Escape,
    /// In a text field: selects the whole value (Ctrl+A, for a host to map).
    SelectAll,
    /// Scroll the nearest scroll container of the user's focus (or pointer) by most of its height.
    PageUp,
    PageDown,
    /// In a text field: moves the caret to the start of the word before it, or past the end of the word after it
    /// (with Shift, the selection's end): Ctrl+Left and Ctrl+Right, or Option on a Mac.
    WordLeft,
    WordRight,
    /// In a text field: deletes the selection, or else back to the start of the word before the caret
    /// (Ctrl+Backspace) or on past the end of the word after it (Ctrl+Delete).
    BackspaceWord,
    DeleteWord,
    /// In a text field: copies the selection, for the host to put on its clipboard ([`KeyOutcome::Copied`]).
    Copy,
    /// In a text field: copies the selection and deletes it ([`KeyOutcome::Cut`]).
    Cut,
    /// In a text field: asks the host for its clipboard's text ([`KeyOutcome::Paste`]), which it types in.
    Paste,
}

/// What a key did: see [`Document::key_down`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeyOutcome {
    /// Nothing: the key is the host's (an arrow key with nothing focused can scroll the page).
    Ignored,
    /// The user's focus moved to this element, and its scroll containers scrolled to show it. A host that
    /// scrolls the page itself shows [`Document::element_rect`] too.
    Focused(NodeId),
    /// Taken, with nothing more to do: Space pressing a button, Ctrl+A selecting page text,
    /// an application-owned key, or a scroll key a scroll container at its edge keeps from the page
    /// (`overscroll-behavior`).
    Pressed,
    /// This button or link was activated, as a click would: what that does is the host's to do.
    Activated(NodeId),
    /// The value of this text field or slider changed, or this checkbox or radio button was checked or
    /// unchecked: [`Document::value`] and [`Document::checked`] have it.
    Edited(NodeId),
    /// The user's caret or selection in this text field moved, or the key was taken with nothing to do (Backspace
    /// at the start).
    Caret(NodeId),
    /// Enter in this text field, for a user typing on the host's keyboard: what submitting does is the host's to
    /// do.
    Submitted(NodeId),
    /// The user copied their selection in this text field, or on the page from text that flows in this element:
    /// [`Document::copied`] has the text, for the host to put on its clipboard.
    Copied(NodeId),
    /// The user cut their selection from this text field: copied, as [`KeyOutcome::Copied`], and deleted.
    Cut(NodeId),
    /// The user asked to paste into this text field: the host sends its clipboard's text as
    /// [`crate::document::Input::Text`] (a browser does as its paste event comes in).
    Paste(NodeId),
    /// A key scrolled this scroll container: an arrow key with nowhere to move the focus, Page Up or Down, Home
    /// or End, or Space off a button.
    Scrolled(NodeId),
    /// A drag was dropped on this drop target: [`Document::dropped`] has what it carried.
    Dropped(NodeId),
    /// An arrow key (or the d-pad, or the stick) found nowhere to go `toward`, and nothing scrolled: the focus
    /// stays on `node`, which matches `:nav-blocked` until the user's next key or focus move. `wall` says what
    /// stopped it: true for a `navscope` element around the focus, a `nav-*` route to itself, a control inside
    /// `navkeys="dpad"` or a scroll container that keeps its scrolls (`overscroll-behavior`), and then the key
    /// is taken; false when nothing on the whole page lies that way, and the key isn't, for a host that scrolls
    /// the page to scroll it.
    Blocked { node: NodeId, toward: Key, wall: bool },
}

impl KeyOutcome {
    /// Whether the page took the key: anything but [`KeyOutcome::Ignored`], and a [`KeyOutcome::Blocked`] at
    /// the page's own edge.
    pub fn taken(self) -> bool {
        !matches!(self, KeyOutcome::Ignored | KeyOutcome::Blocked { wall: false, .. })
    }
}

/// One user's input state.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct UserInput {
    /// The element under the user's pointer.
    hovered: Option<NodeId>,
    /// The element the user's pointer is pressing.
    pressed: Option<NodeId>,
    /// The user's focused element.
    focused: Option<NodeId>,
    /// Whether the user's last focus from the keyboard or the pointer was from the pointer, so a script's focus
    /// isn't shown (`:focus-visible`).
    pointer_focus: bool,
    /// The focused element their last key found blocked, and which way (`:nav-blocked`).
    pub(crate) blocked: Option<(NodeId, Key)>,
    /// The button Space pressed, to activate when it's let go.
    space_pressed: Option<NodeId>,
    /// Where the user's pointer is on the page, while it's on it (see [`Document::input`]).
    pub(crate) pointer: Option<(f32, f32)>,
    /// What the pointer is aimed at, when the host said the element ([`Document::point_on`]) and not the point.
    pub(crate) aim: Option<crate::document::looks::Aim>,
    /// What the user's primary button went down on, while it's down: a click when it comes up there too.
    pub(crate) press_target: Option<NodeId>,
    pub(crate) button_down: bool,
    /// A focus given to an element whose style was still to be updated, and where the focus was before: the next
    /// update puts it back there if the element still isn't shown.
    deferred: Option<(NodeId, Option<NodeId>)>,
}

/// What an element's `navkeys` asks of the directional keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NavKeys {
    /// They move the focus, and a field or control handles its own first.
    Auto,
    /// They're the app's (`navkeys="app"`).
    App,
    /// A pad's: Left and Right work the focused control, Up and Down move on (`navkeys="dpad"`).
    Dpad,
}

/// Every user's input state.
pub(crate) type Users = [UserInput; USERS as usize];

/// The tags that are focusable without a `tabindex`.
#[derive(Clone, Copy)]
pub(crate) struct Tags {
    a: Option<crate::dom::Atom>,
    button: Option<crate::dom::Atom>,
    input: Option<crate::dom::Atom>,
    textarea: Option<crate::dom::Atom>,
    select: Option<crate::dom::Atom>,
    href: Option<crate::dom::Atom>,
    tabindex: Option<crate::dom::Atom>,
    disabled: Option<crate::dom::Atom>,
    /// Elements whose children aren't rendered as boxes: fallback content, or an svg's drawing.
    replaced: [Option<crate::dom::Atom>; 3],
}

/// Where an element is in the Tab order: positive `tabindex`es first, in their order, then the rest as they
/// come in the document.
type TabKey = (bool, i32, usize);

impl Document {
    pub(crate) fn tags(&self) -> Tags {
        let a = &self.atoms;
        Tags {
            a: a.get("a"),
            button: a.get("button"),
            input: a.get("input"),
            textarea: a.get("textarea"),
            select: a.get("select"),
            href: a.get("href"),
            tabindex: a.get("tabindex"),
            disabled: a.get("disabled"),
            replaced: [a.get("canvas"), a.svg(), a.get("lottie")],
        }
    }

    /// Turns `state` on or off for one user on one element. The element's own state is on while any user's
    /// is; it's restyled when either changes.
    fn set_user_state(&mut self, node: NodeId, user: User, state: ElementState, on: bool) {
        let Some(n) = self.tree.get_mut(node) else { return };
        if !matches!(n.kind, NodeKind::Element(_)) {
            return;
        }
        let before = n.users.get(state);
        n.users.set(state, user.bit(), on);
        let after = n.users.get(state);
        if before == after {
            return;
        }
        n.state.set(state, after != 0);
        self.restyle_from(node, &[crate::style::Feature::State]);
    }

    /// Turns `state` on or off for one user on element `node` and its ancestors.
    fn set_user_chain(&mut self, node: Option<NodeId>, user: User, state: ElementState, on: bool) {
        let mut next = node;
        while let Some(n) = next {
            next = self.tree.get(n).and_then(|x| x.parent());
            self.set_user_state(n, user, state, on);
        }
    }

    /// Moves one user's `state` from one element and its ancestors to another and its (either can be `None`):
    /// what's on both chains keeps it.
    fn move_user_chain(&mut self, user: User, from: Option<NodeId>, to: Option<NodeId>, state: ElementState) {
        // The chains are walked, not collected: they're only as long as the tree is deep.
        let on_chain = |tree: &crate::dom::Tree, top: Option<NodeId>, n: NodeId| {
            top.is_some_and(|t| t == n || tree.get(t).is_some() && tree.ancestors(t).any(|a| a == n))
        };
        let mut next = from;
        while let Some(n) = next {
            next = self.tree.get(n).and_then(|x| x.parent());
            if !on_chain(&self.tree, to, n) {
                self.set_user_state(n, user, state, false);
            }
        }
        self.set_user_chain(to, user, state, true);
    }

    /// Moves `user`'s pointer onto element `to` (`None`: off every element). It and its ancestors are hovered
    /// by the user (`:hover-by(n)`), and `:hover` while any user hovers them, so an element stays hovered until
    /// every pointer over it has left.
    pub fn set_hovered(&mut self, user: User, to: Option<NodeId>) -> Change {
        let from = std::mem::replace(&mut self.users[user.index()].hovered, to);
        self.move_user_chain(user, from, to, ElementState::HOVER);
        Change::when(from != to)
    }

    /// The element under `user`'s pointer, as [`Document::set_hovered`] left it.
    pub fn hovered(&self, user: User) -> Option<NodeId> {
        self.users[user.index()].hovered
    }

    /// Presses `user`'s pointer on element `on` (`None`: lets it go). It and its ancestors are active for the
    /// user (`:active-by(n)`), and `:active` while any user presses them.
    pub fn set_pressed(&mut self, user: User, on: Option<NodeId>) -> Change {
        let from = std::mem::replace(&mut self.users[user.index()].pressed, on);
        self.move_user_chain(user, from, on, ElementState::ACTIVE);
        // Still active while Space presses it.
        let space = self.users[user.index()].space_pressed;
        self.set_user_chain(space, user, ElementState::ACTIVE, true);
        Change::when(from != on)
    }

    /// An element's tab index: its `tabindex`, or 0 for a button, a link with an `href` and a text field, or
    /// `None` when it can't be focused at all (it's disabled, or nothing makes it focusable). A negative one can
    /// be focused by the pointer or a script, but isn't in the Tab order.
    pub(crate) fn tab_index(&self, node: NodeId, t: &Tags) -> Option<i32> {
        if let Some(index) = self.scroll_part_tab(node) {
            return index;
        }
        let e = self.tree.element(node)?;
        let attr = |name: Option<crate::dom::Atom>| name.and_then(|n| e.attr(n));
        if attr(t.disabled).is_some() {
            return None;
        }
        if let Some(i) = attr(t.tabindex) {
            // As HTML parses it: an integer, with what follows ignored; anything else is as if it weren't there.
            let v = i.value.trim_start();
            let digits = v.strip_prefix(['-', '+']).unwrap_or(v);
            let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
            if end > 0 {
                let n: i32 = digits[..end].parse().unwrap_or(i32::MAX);
                return Some(if v.starts_with('-') { -n } else { n });
            }
        }
        let tag = Some(e.tag);
        let native = tag == t.button
            || tag == t.input
            || tag == t.textarea
            || tag == t.select
            || (tag == t.a && attr(t.href).is_some());
        native.then_some(0)
    }

    /// Whether an element is rendered and visible in the live frame (when there is one), so it can take the
    /// focus.
    pub(crate) fn focus_shown(&self, node: NodeId) -> bool {
        self.shown(node, &self.tags())
    }

    fn shown(&self, node: NodeId, t: &Tags) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return true;
        };
        frame
            .styles
            .get(node)
            .is_some_and(|s| s.visibility == Visibility::Visible && s.display != Display::None)
            && !self.tree.ancestors(node).any(|a| {
                self.tree.element(a).is_some_and(|e| t.replaced.contains(&Some(e.tag)))
                    || frame.styles.get(a).is_some_and(|s| s.display == Display::None)
            })
    }

    /// Whether element `node` can take the focus: a button, a link with an `href`, a text field or anything with
    /// a `tabindex`, that isn't disabled and is rendered and visible in the live frame.
    pub fn is_focusable(&self, node: NodeId) -> bool {
        let t = self.tags();
        self.tab_index(node, &t).is_some() && self.shown(node, &t)
    }

    /// Whether `node` has what it takes to be focused, whether or not it's rendered (there may be no frame yet).
    pub(crate) fn takes_focus(&self, node: NodeId) -> bool {
        self.tab_index(node, &self.tags()).is_some()
    }

    /// Whether `user`'s focus was last moved by a pointer, so focus moved by a script isn't shown.
    pub(crate) fn pointer_focus(&self, user: User) -> bool {
        self.users[user.index()].pointer_focus
    }

    pub(crate) fn set_pointer_focus(&mut self, user: User, on: bool) {
        self.users[user.index()].pointer_focus = on;
    }

    /// `user`'s focused element, if any. In a [`crate::document::FocusDomain`], none once another document there took the
    /// user's focus.
    pub fn focused(&self, user: User) -> Option<NodeId> {
        self.users[user.index()].focused.filter(|_| !self.focus_lost(user))
    }

    /// Whether any user holds the pointer down on something in the page, such as a slider being dragged.
    #[cfg(any(feature = "im", feature = "widgets"))]
    pub(crate) fn press_held(&self) -> bool {
        self.users.iter().any(|u| u.press_target.is_some())
    }

    /// The element holding `user`'s focus here, even one another document in the domain took it from since.
    pub(crate) fn held_focus(&self, user: User) -> Option<NodeId> {
        self.users[user.index()].focused
    }

    /// Moves `user`'s focus to element `node`, or takes it away with `None`. Users focus elements apart, and
    /// two can focus the same one. The element matches `:focus` and `:focus-by(n)` (and `:focus-visible` and
    /// `:focus-visible-by(n)` when `from` says it's to be shown), and it and its ancestors match `:focus-within`
    /// and `:focus-within-by(n)`. Fails for an element that can't be focused (see
    /// [`Document::is_focusable`]), and leaves the focus where it was.
    ///
    /// An element shown by a change the document hasn't styled yet (a class taken off a hidden menu, say) takes
    /// the focus now, as a browser styles the page before it focuses: if the next [`Document::update`] finds it
    /// still hidden, the focus goes back where it was.
    pub fn focus(&mut self, user: User, node: Option<NodeId>, from: FocusFrom) -> Change {
        let Some(n) = node else {
            return Change::when(self.move_focus(user, None, from));
        };
        if !self.may_focus(user, n) || !self.takes_focus(n) {
            return Change::Failed(self.why_not(n));
        }
        let deferred = !self.is_focusable(n);
        if deferred && !self.style_pending() {
            return Change::Failed(self.why_not(n));
        }
        let old = self.users[user.index()].focused;
        let changed = self.move_focus(user, node, from);
        if deferred && changed {
            self.users[user.index()].deferred = Some((n, old));
        }
        Change::when(changed)
    }

    /// Puts back each user's focus that [`Document::focus`] gave an element still unstyled, if the update
    /// that styled it left it hidden. Returns whether any focus moved.
    pub(crate) fn sync_deferred_focus(&mut self) -> bool {
        let mut changed = false;
        for i in 1..=USERS {
            let user = User(i);
            let Some((node, old)) = self.users[user.index()].deferred.take() else {
                continue;
            };
            if self.users[user.index()].focused == Some(node) && !self.focus_shown(node) {
                // A dialog that just opened has another for it, if anything in it takes the focus.
                let within = self.overlay_of(node);
                let next = within.and_then(|o| self.overlay_focus(user, o, true, true));
                if next.is_some() || within.is_some_and(|o| self.is_modal(o)) {
                    changed |= self.move_focus(user, next, FocusFrom::Script);
                    continue;
                }
                let old = old.filter(|&o| self.tree.element(o).is_some() && self.is_focusable(o));
                changed |= self.move_focus(user, old, FocusFrom::Script);
            }
        }
        changed
    }

    /// [`Document::focus`], to an element known to be focusable (or about to be: an on-screen key whose
    /// keyboard just opened).
    pub(crate) fn move_focus(&mut self, user: User, node: Option<NodeId>, from: FocusFrom) -> bool {
        let u = &mut self.users[user.index()];
        let visible = match from {
            FocusFrom::Keyboard => true,
            FocusFrom::Pointer => false,
            FocusFrom::Script => !u.pointer_focus,
        };
        if from != FocusFrom::Script {
            u.pointer_focus = !visible;
        }
        let old = u.focused;
        let was_visible = old.is_some_and(|n| {
            self.tree
                .get(n)
                .is_some_and(|x| x.users.get(ElementState::FOCUS_VISIBLE) & user.bit() != 0)
        });
        // Focusing again what another document in the domain took the focus from takes it back.
        if old == node && (node.is_none() || was_visible == visible) && !self.focus_lost(user) {
            return false;
        }
        if old != node || self.focus_lost(user) {
            self.reset_select_search(user);
        }
        // A button pressed with Space that loses the focus isn't activated.
        self.release_space(user);
        if let Some(o) = old {
            self.set_user_state(o, user, ElementState::FOCUS, false);
            self.set_user_state(o, user, ElementState::FOCUS_VISIBLE, false);
        }
        self.move_user_chain(user, old, node, ElementState::FOCUS_WITHIN);
        if let Some(n) = node {
            self.set_user_state(n, user, ElementState::FOCUS, true);
            self.set_user_state(n, user, ElementState::FOCUS_VISIBLE, visible);
        }
        self.users[user.index()].focused = node;
        self.access_edits += 1;
        self.trails[user.index()].follow(node);
        if old != node {
            self.navigation_focus &= !(1 << user.index());
            // Moved on: no longer blocked.
            self.set_blocked(user, None);
        }
        self.claim_focus(user, node.is_some());
        self.focus_moved(user, node);
        true
    }

    /// Lets go of the button Space pressed for `user`, if any, without activating it.
    pub(crate) fn release_space(&mut self, user: User) {
        if let Some(p) = self.users[user.index()].space_pressed.take() {
            let pressed = self.users[user.index()].pressed;
            self.set_user_chain(Some(p), user, ElementState::ACTIVE, false);
            self.set_user_chain(pressed, user, ElementState::ACTIVE, true);
        }
    }

    /// Takes every user's pointer, press and focus off `node` and what's under it, before they're removed from
    /// the tree: the elements above them stop matching `:hover`, `:active` and `:focus-within` for those users.
    pub(crate) fn release_inside(&mut self, node: NodeId) {
        let inside = |tree: &crate::dom::Tree, n: Option<NodeId>| n.is_some_and(|n| tree.is_inside(n, node));
        for i in 1..=USERS {
            let user = User(i);
            let u = self.users[user.index()];
            if inside(&self.tree, u.pressed) || inside(&self.tree, u.space_pressed) {
                // Both presses' chains off, then what's left of them on again.
                self.set_user_chain(u.pressed, user, ElementState::ACTIVE, false);
                self.set_user_chain(u.space_pressed, user, ElementState::ACTIVE, false);
                let keep = |tree: &crate::dom::Tree, n: Option<NodeId>| n.filter(|&n| !tree.is_inside(n, node));
                let (pressed, space) = (keep(&self.tree, u.pressed), keep(&self.tree, u.space_pressed));
                self.users[user.index()].pressed = pressed;
                self.users[user.index()].space_pressed = space;
                self.set_user_chain(pressed, user, ElementState::ACTIVE, true);
                self.set_user_chain(space, user, ElementState::ACTIVE, true);
            }
            if inside(&self.tree, u.hovered) {
                self.set_hovered(user, None);
            }
            if inside(&self.tree, u.focused) {
                self.move_focus(user, None, FocusFrom::Script);
            }
        }
    }

    /// Lets go of scroll buttons and markers that users pointed at, pressed or focused and that are gone since: a
    /// style took them away. What was around them stops matching `:hover`, `:active` and `:focus-within` too.
    pub(crate) fn forget_gone_boxes(&mut self) {
        for i in 1..=USERS {
            let user = User(i);
            let u = self.users[user.index()];
            let gone = |n: Option<NodeId>| n.is_some_and(|n| self.tree.get(n).is_none());
            if ![u.hovered, u.pressed, u.space_pressed, u.focused, u.press_target]
                .into_iter()
                .any(gone)
            {
                continue;
            }
            let live = |n: Option<NodeId>| n.filter(|&n| self.tree.get(n).is_some());
            let kept = UserInput {
                hovered: live(u.hovered),
                pressed: live(u.pressed),
                space_pressed: live(u.space_pressed),
                focused: live(u.focused),
                press_target: live(u.press_target),
                ..u
            };
            self.users[user.index()] = kept;
            let all: Vec<NodeId> = self.tree.descendants(self.tree.root()).collect();
            for (of, state) in [
                ([kept.hovered, None], ElementState::HOVER),
                ([kept.pressed, kept.space_pressed], ElementState::ACTIVE),
                ([kept.focused, None], ElementState::FOCUS_WITHIN),
            ] {
                for &n in &all {
                    self.set_user_state(n, user, state, false);
                }
                for n in of {
                    self.set_user_chain(n, user, state, true);
                }
            }
        }
    }

    /// Turns off (`on` false, before `node` is moved) or on again (after) the states users hold on `node`'s
    /// ancestors from inside it: `:hover`, `:active` and `:focus-within`. What's inside keeps its own.
    pub(crate) fn chain_above(&mut self, node: NodeId, on: bool) {
        let parent = self.tree.get(node).and_then(|n| n.parent());
        for i in 1..=USERS {
            let user = User(i);
            let u = self.users[user.index()];
            let held = [
                (u.hovered, ElementState::HOVER),
                (u.pressed, ElementState::ACTIVE),
                (u.space_pressed, ElementState::ACTIVE),
                (u.focused, ElementState::FOCUS_WITHIN),
            ];
            let inside = |tree: &crate::dom::Tree, n: Option<NodeId>| n.is_some_and(|n| tree.is_inside(n, node));
            for (n, state) in held {
                if inside(&self.tree, n) {
                    self.set_user_chain(parent, user, state, on);
                }
            }
            // What turning a chain off took from a state held from outside, put back.
            if !on {
                for (n, state) in held {
                    if !inside(&self.tree, n) {
                        self.set_user_chain(n, user, state, true);
                    }
                }
            }
        }
    }

    /// Takes the focus away from every user whose focused element can no longer have it.
    pub(crate) fn check_focus(&mut self, node: NodeId) {
        for i in 1..=USERS {
            let user = User(i);
            if self.focused(user) != Some(node) {
                continue;
            }
            let valid = if self.navigation_focus(user) {
                self.navigation_eligible(node)
            } else {
                self.is_focusable(node)
            };
            if !valid {
                self.focus(user, None, FocusFrom::Script);
            }
        }
    }

    /// Moves `user`'s focus along the Tab order from their focused element, or from the start (the end, going back)
    /// when nothing is: elements with a positive `tabindex` first, lowest first, then those with 0 and the
    /// buttons, links and text fields, in document order, skipping what's disabled or not rendered. It wraps
    /// around. A group of radio buttons is one stop: the one checked, or with none (or one that can't be focused)
    /// the first, and the last going back; the arrow keys move in it. The focus is shown, and the element scrolled
    /// into view. Returns the focused element.
    pub fn focus_next(&mut self, user: User, toward: Toward) -> Option<NodeId> {
        let back = toward == Toward::Previous;
        let t = self.tags();
        let root = self.tree.root();
        // From where the focused element is in the order; one out of it (tabindex -1) is where it is in the
        // document.
        let from: Option<TabKey> = self.focused(user).and_then(|f| {
            let at = self.tree.focus_order(root).position(|n| n == f)?;
            let i = self.tab_index(f, &t).unwrap_or(0);
            Some(if i > 0 { (false, i, at) } else { (true, 0, at) })
        });
        let mut next: Option<(TabKey, NodeId)> = None;
        let mut wrap: Option<(TabKey, NodeId)> = None;
        let mut offer = |key: TabKey, n: NodeId| {
            if from.is_some_and(|f| f == key) {
                return;
            }
            let ahead = from.is_none_or(|f| if back { key < f } else { key > f });
            let best = if ahead && from.is_some() { &mut next } else { &mut wrap };
            if best.is_none_or(|(b, _)| if back { key > b } else { key < b }) {
                *best = Some((key, n));
            }
        };
        let radios = self.grouped_radios();
        // The stop of each group of radio buttons so far, and whether it's checked.
        let mut stops: FastMap<_, (bool, TabKey, NodeId)> = FastMap::default();
        for (at, n) in self.tree.focus_order(root).enumerate() {
            if !matches!(self.tree.node(n).kind, NodeKind::Element(_)) {
                continue;
            }
            let Some(i) = self.tab_index(n, &t).filter(|&i| i >= 0) else {
                continue;
            };
            let key = if i > 0 { (false, i, at) } else { (true, 0, at) };
            if !self.shown(n, &t) || !self.reachable(user, n) {
                continue;
            }
            let Some(&(group, checked)) = radios.get(&n) else {
                offer(key, n);
                continue;
            };
            let stop = stops.entry(group).or_insert((checked, key, n));
            if checked || (!stop.0 && if back { key > stop.1 } else { key < stop.1 }) {
                *stop = (checked, key, n);
            }
        }
        for (_, key, n) in stops.into_values() {
            offer(key, n);
        }
        let (_, n) = next.or(wrap)?;
        self.focus(user, Some(n), FocusFrom::Keyboard);
        self.scroll_into_view(n);
        Some(n)
    }

    /// Follows the focused element's CSS `nav-*` route; or goes back where the user's last directional move
    /// came from, when it went the opposite way and that element still lies `toward` this one and can take the
    /// focus (as a console's menus do: down onto a wide button and up again returns to the key it left); or
    /// chooses the nearest element in the Tab order that lies `toward` it, counting distance across that
    /// direction twice so what's in line comes first. In an element with `-ruin-spatial-navigation-contain: contain`,
    /// what's in it comes before anything nearer outside. Inside a `navscope` element, only what's in it counts (a
    /// `nav-*` route still goes where it says). Returns the focused element, or `None` when nothing is
    /// focused or nothing lies that way. The focus is shown and the target scrolled into view; a self-route
    /// leaves both focus and scroll unchanged.
    pub fn focus_toward(&mut self, user: User, toward: Key) -> Option<NodeId> {
        let from = self.focused(user)?;
        if let Some(target) = self.navigation_target(user, from, toward) {
            // A self-route consumes the direction without refocusing or scrolling.
            if target != from {
                self.set_navigation_focus(user, target);
                self.scroll_into_view(target);
            }
            return Some(target);
        }
        let seen = |doc: &Document, n: NodeId| doc.seen_rect(n, || doc.element_rect(n));
        let at = seen(self, from)?;
        let t = self.tags();
        let center = |r: &Rect| (r.x + 0.5 * r.w, r.y + 0.5 * r.h);
        let (cx, cy) = center(&at);
        let lies = |r: &Rect| {
            let (x, y) = center(r);
            match toward {
                Key::Down => y > cy,
                Key::Up => y < cy,
                Key::Right => x > cx,
                Key::Left => x < cx,
                _ => false,
            }
        };
        // Inside a `navscope`, only what's in it.
        let scope = self.nav_scope(from);
        let can = |doc: &Document, n: NodeId, within: Option<NodeId>| {
            matches!(doc.tree.node(n).kind, NodeKind::Element(_))
                && doc.tab_index(n, &t).is_some_and(|i| i >= 0)
                && doc.shown(n, &t)
                && doc.reachable(user, n)
                && within.is_none_or(|s| doc.tree.is_inside(n, s))
        };
        // Then what's nearest in each `-ruin-spatial-navigation-contain: contain` around it, and only then beyond.
        let containers = self.nav_containers(from, scope).into_iter().map(|n| (Some(n), false));
        for (within, last) in containers.chain([(scope, true)]) {
            // What the last move left waits while something in here lies that way.
            let back = last || within.is_some_and(|c| self.trail_leads_into(user, from, toward, c));
            if back
                && let Some(back) = self.trail_back(user, from, toward, |doc, n| {
                    can(doc, n, within) && seen(doc, n).is_some_and(|r| lies(&r))
                })
            {
                self.focus(user, Some(back), FocusFrom::Keyboard);
                self.scroll_into_view(back);
                return Some(back);
            }
            let mut best: Option<((f32, f32), NodeId)> = None;
            for n in self.tree.focus_order(self.tree.root()) {
                if n == from || (!last && Some(n) == within) || !can(self, n, within) {
                    continue;
                }
                let Some(r) = seen(self, n) else { continue };
                let (x, y) = center(&r);
                // How far it is that way (from edge to edge, 0 when they overlap), and how far off to the side.
                let gap = |a0: f32, a1: f32, b0: f32, b1: f32| (b0 - a1).max(a0 - b1).max(0.0);
                if !lies(&r) {
                    continue;
                }
                let (along, across) = match toward {
                    Key::Down => ((r.y - at.bottom()).max(0.0), gap(at.x, at.right(), r.x, r.right())),
                    Key::Up => ((at.y - r.bottom()).max(0.0), gap(at.x, at.right(), r.x, r.right())),
                    Key::Right => ((r.x - at.right()).max(0.0), gap(at.y, at.bottom(), r.y, r.bottom())),
                    _ => ((at.x - r.right()).max(0.0), gap(at.y, at.bottom(), r.y, r.bottom())),
                };
                // Ties go to the one whose center is nearest.
                let score = (along + 2.0 * across, (x - cx).abs() + (y - cy).abs());
                if best.is_none_or(|(b, _)| score < b) {
                    best = Some((score, n));
                }
            }
            if let Some((_, n)) = best {
                self.trail_moved(user, from, n, toward);
                self.focus(user, Some(n), FocusFrom::Keyboard);
                self.scroll_into_view(n);
                return Some(n);
            }
        }
        None
    }

    /// What [`Document::focus_at`] would focus.
    pub(crate) fn focusable_at(&self, user: User, x: f32, y: f32) -> Option<NodeId> {
        self.focusable_from(user, self.hit_test(x, y))
    }

    /// The nearest element from `at` up that `user` can focus.
    fn focusable_from(&self, user: User, mut at: Option<NodeId>) -> Option<NodeId> {
        while let Some(n) = at {
            if self.is_focusable(n) && self.may_focus(user, n) {
                break;
            }
            at = self.tree.node(n).parent();
        }
        at
    }

    /// Focuses what a press of `user`'s pointer at a point of the live frame focuses: the nearest element that
    /// can take the focus, from the element there up; or takes the user's focus away when there's none. The
    /// focus isn't shown (no `:focus-visible`). In a text field, it puts the user's caret by the point, and opens
    /// their on-screen keyboard if they type on it. Returns the focused element.
    pub fn focus_at(&mut self, user: User, x: f32, y: f32) -> Option<NodeId> {
        let hit = self.hit_test(x, y);
        self.focus_from(user, hit, x, y)
    }

    /// [`Document::focus_at`], of `hit` and what it's in.
    pub(crate) fn focus_from(&mut self, user: User, hit: Option<NodeId>, x: f32, y: f32) -> Option<NodeId> {
        let at = self.focusable_from(user, hit);
        self.focus(user, at, FocusFrom::Pointer);
        if let Some(n) = at.filter(|&n| self.focused(user) == Some(n) && self.is_text_field(n)) {
            self.pointer_in_field(user, n, x, y);
        }
        self.focused(user)
    }

    /// Scrolls the scroll containers element `node` is in, innermost first, as little as shows it in each (its
    /// start, if it doesn't fit). Those outside a `position: fixed` box it's in (a popup's) are left alone: they
    /// don't move it. Returns where it is then (once any `scroll-behavior: smooth` glide is over), as
    /// [`Document::element_rect`] has it, for a host that scrolls the page to show it too.
    pub fn scroll_into_view(&mut self, node: NodeId) -> Option<Rect> {
        let mut rect = self.element_rect(node)?;
        let fixed = |doc: &Document, n: NodeId| {
            doc.current
                .as_ref()
                .and_then(|(f, _)| f.styles.get(n))
                .is_some_and(|s| s.position == Position::Fixed || s.overlay.is_on())
        };
        // How much further a scroll container still gliding will go.
        let left = |doc: &Document, n: NodeId| {
            let (to, at) = (doc.scroll_aim(n), doc.media.scroll_offset(n));
            (to.0 - at.0, to.1 - at.1)
        };
        let mut owed = (0.0, 0.0);
        let mut next = (!fixed(self, node)).then(|| self.tree.node(node).parent()).flatten();
        while let Some(a) = next {
            next = (!fixed(self, a)).then(|| self.tree.node(a).parent()).flatten();
            if self.kept_scroll_range(a).is_none() {
                continue;
            }
            let Some(mut view) = self
                .current
                .as_ref()
                .and_then(|(f, _)| f.layout.box_of(a))
                .map(|b| b.padding_box())
            else {
                continue;
            };
            // Where it'll be once `a` is where it's going.
            let (mut lx, mut ly) = left(self, a);
            rect.x -= lx;
            rect.y -= ly;
            for o in self.tree.ancestors(a) {
                let (sx, sy) = self.media.scroll_offset(o);
                view.x -= sx;
                view.y -= sy;
            }
            // As little as shows it: its start when it's bigger than the view.
            let by = |r0: f32, r1: f32, v0: f32, v1: f32| {
                if r0 < v0 {
                    r0 - v0
                } else if r1 > v1 {
                    (r1 - v1).min(r0 - v0)
                } else {
                    0.0
                }
            };
            let dx = by(rect.x, rect.right(), view.x, view.right());
            let dy = by(rect.y, rect.bottom(), view.y, view.bottom());
            if (dx != 0.0 || dy != 0.0) && self.scroll_onward(a, (dx, dy)) {
                (lx, ly) = left(self, a);
                rect = self.element_rect(node)?;
                rect.x -= owed.0 + lx;
                rect.y -= owed.1 + ly;
            }
            owed = (owed.0 + lx, owed.1 + ly);
        }
        Some(rect)
    }

    /// Handles a key of `user`'s going down: Tab moves their focus along the Tab order (back with `shift`), the
    /// arrow keys move it by direction (when something's focused), Enter activates their focused button or
    /// link, and Space presses their focused button (`:active`) to activate it when it's let go (see
    /// [`Document::key_up`]). Each user's keys act on their own focus alone.
    ///
    /// In a text field, the arrow keys, Home and End move the user's caret, Backspace and Delete delete, and
    /// Enter submits ([`KeyOutcome::Submitted`]) or opens their on-screen keyboard (see
    /// [`Document::set_keyboard_mode`]); typed text comes in through [`Document::insert_text`]. On their open
    /// on-screen keyboard, Enter or Space presses the focused key, and Escape closes it.
    ///
    /// Space presses a checkbox or radio button as it does a button, toggling it when let go. A slider's arrow
    /// keys, Page Up and Down, Home and End move it, and a radio button's arrow keys move the check (and the
    /// focus) through its group: [`KeyOutcome::Edited`]. Inside `navkeys="dpad"`, Up and Down pass over a
    /// slider, a closed drop-down, a radio button or a one-line field to move the focus (into a radio group at
    /// its checked button), Left and Right turn a checkbox off and on, and Enter toggles a checkbox or radio
    /// button.
    ///
    /// An arrow with nowhere to go is [`KeyOutcome::Blocked`]: the focused element matches `:nav-blocked`
    /// (`:nav-blocked(left)` and the rest say which way) until the user's next key or focus move, and each hit
    /// starts its keyframe animations again, for a shake. Inside a `navscope` element, arrows never move the
    /// focus out of it, nor scroll what's around it.
    ///
    /// Of the keys held with it, `mods`, only Shift counts here: [`Document::input`] takes shortcuts.
    pub fn key_down(&mut self, user: User, key: Key, mods: Modifiers) -> KeyOutcome {
        self.key_down_from(user, key, mods.shift, false)
    }

    /// What [`Document::key_down`] does, before `:nav-blocked` and the cues are worked out.
    pub(crate) fn key_down_outcome(&mut self, user: User, key: Key, shift: bool) -> KeyOutcome {
        // A menu open over everything takes them first.
        if let Some(out) = self.edit_menu_key(user, key) {
            return out;
        }
        // An element the app defined takes the keys its behavior takes.
        if let Some(out) = self.behavior_key(user, key, shift) {
            return out;
        }
        // Inside `navkeys="dpad"`, Up and Down leave a one-line field, a slider, a closed drop-down or a radio
        // button for the focus to move on; they keep Left and Right.
        if matches!(key, Key::Up | Key::Down)
            && let Some(n) = self.focused(user)
            && self.dpad_passes(user, n)
        {
            return match self.dpad_toward(user, n, key) {
                Some(KeyOutcome::Pressed) | None => KeyOutcome::Blocked {
                    node: n,
                    toward: key,
                    wall: true,
                },
                Some(out) => out,
            };
        }
        // Inside `navkeys="dpad"`, Left and Right turn a checkbox off and on, as a pad's settings switch does,
        // and never move the focus off it.
        if matches!(key, Key::Left | Key::Right)
            && let Some(n) = self.focused(user)
            && self.nav_keys(n) == NavKeys::Dpad
            && self.attr(n, "disabled").is_none()
            && self.control_kind(n) == Some(crate::document::controls::Kind::Check)
        {
            return if self.set_checked(n, key == Key::Right).changed() {
                KeyOutcome::Edited(n)
            } else {
                KeyOutcome::Pressed
            };
        }
        if let Some(out) = self.field_key(user, key, shift) {
            return out;
        }
        // A select's keys choose its options, or work its open list (a list box's Ctrl+A picks them all).
        if let Some(n) = self.focused(user)
            && let Some(out) = self.select_key(user, n, key, shift)
        {
            return out;
        }
        // Outside a field, the text selected on the page is copied, and all of it selected.
        match key {
            Key::Copy => {
                if let Some(owner) = self.copy_page_selection(user) {
                    return KeyOutcome::Copied(owner);
                }
            }
            Key::SelectAll if self.select_page(user) => return KeyOutcome::Pressed,
            _ => {}
        }
        let t = self.tags();
        let focused = self.focused(user);
        let focused_tag = focused.and_then(|n| self.tree.element(n)).map(|e| Some(e.tag));
        // A slider's keys move it; a radio button's arrows move the check, and the focus with it.
        if let Some(n) = focused
            && let Some(out) = self.control_key(n, key)
        {
            if let KeyOutcome::Edited(to) = out
                && to != n
            {
                self.focus(user, Some(to), FocusFrom::Keyboard);
            }
            return out;
        }
        // Inside `navkeys="app"`, these are the app's, as `EventKind::Key`s.
        if matches!(
            key,
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End | Key::PageUp | Key::PageDown
        ) && focused.is_some_and(|n| self.app_keys(n))
        {
            return KeyOutcome::Pressed;
        }
        if let Some(n) = focused
            && let Some(out) = self.scroll_tab_key(user, n, key)
        {
            return out;
        }
        match key {
            Key::ContextMenu => self.keyboard_context_menu(user),
            Key::Tab => self
                .focus_next(user, if shift { Toward::Previous } else { Toward::Next })
                .map_or(KeyOutcome::Ignored, KeyOutcome::Focused),
            Key::Up | Key::Down | Key::Left | Key::Right
                if focused.is_some_and(|n| self.nav_keys(n) == NavKeys::Dpad) =>
            {
                match focused.and_then(|n| self.dpad_toward(user, n, key)) {
                    Some(KeyOutcome::Pressed) => self.blocked_by(focused, key, true),
                    Some(out) => out,
                    None => self.stuck(user, key, shift),
                }
            }
            Key::Up | Key::Down | Key::Left | Key::Right => match self.focus_toward(user, key) {
                // A route to itself holds the focus.
                Some(n) if focused == Some(n) => self.blocked_by(focused, key, true),
                Some(n) => KeyOutcome::Focused(n),
                None => self.stuck(user, key, shift),
            },
            // Inside `navkeys="dpad"`, Enter (a pad's confirm button) toggles a checkbox or radio button.
            Key::Enter => match focused {
                Some(n) if self.is_scroll_control(n) => self.activate_scroll_part(n).unwrap_or(KeyOutcome::Pressed),
                Some(n) if focused_tag == Some(t.button) || focused_tag == Some(t.a) => {
                    self.follow_target_link(n);
                    KeyOutcome::Activated(n)
                }
                Some(n) if self.is_check(n) && self.nav_keys(n) == NavKeys::Dpad => {
                    self.activate_control(n).unwrap_or(KeyOutcome::Activated(n))
                }
                _ => KeyOutcome::Ignored,
            },
            Key::Space => match focused {
                Some(n) if focused_tag == Some(t.button) || self.is_check(n) || self.is_scroll_control(n) => {
                    let u = &mut self.users[user.index()];
                    if u.space_pressed != Some(n) {
                        u.space_pressed = Some(n);
                        self.set_user_chain(Some(n), user, ElementState::ACTIVE, true);
                    }
                    KeyOutcome::Pressed
                }
                // Space in a text field types.
                Some(n) if self.is_text_field(n) => KeyOutcome::Ignored,
                _ => self.scroll_key(user, key, shift),
            },
            Key::PageUp | Key::PageDown | Key::Home | Key::End => self.scroll_key(user, key, shift),
            Key::Backspace
            | Key::Delete
            | Key::Escape
            | Key::SelectAll
            | Key::WordLeft
            | Key::WordRight
            | Key::BackspaceWord
            | Key::DeleteWord
            | Key::Copy
            | Key::Cut
            | Key::Paste => KeyOutcome::Ignored,
        }
    }

    /// An arrow of `user`'s that can't move the focus: it scrolls the scroll container the focus is in, if one can
    /// move; otherwise the focus is [`KeyOutcome::Blocked`], at a wall when a `navscope` holds it or a scroll
    /// container kept the scroll.
    fn stuck(&mut self, user: User, key: Key, shift: bool) -> KeyOutcome {
        let focused = self.focused(user);
        match self.scroll_key(user, key, shift) {
            KeyOutcome::Ignored => {
                let wall = focused.is_some_and(|n| self.nav_scope(n).is_some());
                self.blocked_by(focused, key, wall)
            }
            KeyOutcome::Pressed => self.blocked_by(focused, key, true),
            out => out,
        }
    }

    /// The focus on `node` blocked `toward`; with nothing focused, the key is the host's.
    fn blocked_by(&self, node: Option<NodeId>, toward: Key, wall: bool) -> KeyOutcome {
        match node {
            Some(node) => KeyOutcome::Blocked { node, toward, wall },
            None => KeyOutcome::Ignored,
        }
    }

    /// Whether `node` is in `navkeys="app"`, which keeps arrows, Home/End and PageUp/PageDown for the app.
    pub(crate) fn app_keys(&self, node: NodeId) -> bool {
        self.nav_keys(node) == NavKeys::App
    }

    /// What the nearest `navkeys` at or above `node` asks of the directional keys.
    pub(crate) fn nav_keys(&self, node: NodeId) -> NavKeys {
        let Some(name) = self.atoms.get("navkeys") else {
            return NavKeys::Auto;
        };
        let mut at = Some(node);
        while let Some(n) = at {
            if let Some(a) = self.tree.element(n).and_then(|e| e.attr(name)) {
                return match a.value.trim() {
                    v if v.eq_ignore_ascii_case("app") => NavKeys::App,
                    v if v.eq_ignore_ascii_case("dpad") => NavKeys::Dpad,
                    _ => NavKeys::Auto,
                };
            }
            at = self.tree.node(n).parent();
        }
        NavKeys::Auto
    }

    /// Moves `user`'s focus from `from` toward `key` inside `navkeys="dpad"`, entering a radio group at its
    /// checked button, as Tab does, for Left and Right to move the check from there. `None` when there's
    /// nowhere to go.
    fn dpad_toward(&mut self, user: User, from: NodeId, key: Key) -> Option<KeyOutcome> {
        let to = self.focus_toward(user, key)?;
        if to == from {
            return Some(KeyOutcome::Pressed);
        }
        Some(match self.checked_radio(to) {
            Some(c) if c != to && c != from && self.is_focusable(c) => {
                self.move_focus(user, Some(c), FocusFrom::Keyboard);
                KeyOutcome::Focused(c)
            }
            _ => KeyOutcome::Focused(to),
        })
    }

    /// Whether Up and Down pass over `user`'s focused `node` to move the focus: it's in `navkeys="dpad"`, and
    /// a one-line text field (with no on-screen keyboard open), a slider, a closed drop-down or a radio button.
    fn dpad_passes(&self, user: User, node: NodeId) -> bool {
        if self.nav_keys(node) != NavKeys::Dpad || self.attr(node, "disabled").is_some() {
            return false;
        }
        if self.is_text_field(node) {
            return !self.is_area(node) && !self.keyboard_open(user);
        }
        self.closed_drop_down(node)
            || self
                .control_kind(node)
                .is_some_and(|k| k != crate::document::controls::Kind::Check)
    }

    /// Scrolls the nearest scroll container of `user`'s focus (or else of their pointer) that can move as `key`
    /// asks: an arrow key by 40 pixels, Page Up and Down (and Space, back with `shift`) by most of its height,
    /// Home and End to its start and end. [`KeyOutcome::Ignored`] when none can, for the host to scroll the page;
    /// [`KeyOutcome::Pressed`] when one that can't keeps the scroll from what's around it (`overscroll-behavior`).
    fn scroll_key(&mut self, user: User, key: Key, shift: bool) -> KeyOutcome {
        const STEP: f32 = 40.0;
        let Some(from) = self.focused(user).or(self.hovered(user)) else {
            return KeyOutcome::Ignored;
        };
        // A `navscope` keeps the keys: what's around it doesn't scroll.
        let scope = self.nav_scope(from);
        let mut at = Some(from);
        while let Some(n) = at {
            at = self.tree.node(n).parent().filter(|_| Some(n) != scope);
            let Some((w, h)) = self.hand_scroll_range(n) else {
                continue;
            };
            let Some(view) = self
                .current
                .as_ref()
                .and_then(|(f, _)| f.layout.box_of(n))
                .map(|b| b.padding_box())
            else {
                continue;
            };
            let (sx, sy) = self.media.scroll_offset(n);
            let page = 0.875 * view.h;
            let delta = match key {
                Key::Up => (0.0, -STEP),
                Key::Down => (0.0, STEP),
                Key::Left => (-STEP, 0.0),
                Key::Right => (STEP, 0.0),
                Key::PageUp => (0.0, -page),
                Key::Space if shift => (0.0, -page),
                Key::PageDown | Key::Space => (0.0, page),
                Key::Home => (-sx, -sy),
                Key::End => (w - sx, h - sy),
                _ => return KeyOutcome::Ignored,
            };
            let moves = |d: f32, s: f32, range: f32| (d < 0.0 && s > 0.0) || (d > 0.0 && s < range);
            if (moves(delta.0, sx, w) || moves(delta.1, sy, h)) && self.scroll_by(n, delta) {
                return KeyOutcome::Scrolled(n);
            }
            // One that keeps its scrolls (`overscroll-behavior`) passes none on to what's around it.
            if self.kept_by(n, delta) != delta {
                return KeyOutcome::Pressed;
            }
        }
        KeyOutcome::Ignored
    }

    /// Handles a key of `user`'s coming up: Space activates the button it pressed, if that's still focused.
    pub fn key_up(&mut self, user: User, key: Key) -> KeyOutcome {
        if key != Key::Space {
            return KeyOutcome::Ignored;
        }
        let Some(n) = self.users[user.index()].space_pressed.take() else {
            return KeyOutcome::Ignored;
        };
        // Still active while the user's pointer presses it.
        let pressed = self.users[user.index()].pressed;
        self.set_user_chain(Some(n), user, ElementState::ACTIVE, false);
        self.set_user_chain(pressed, user, ElementState::ACTIVE, true);
        if self.focused(user) == Some(n) {
            // A checkbox or radio button toggles, as a click does.
            let out = self.activate_control(n).unwrap_or(KeyOutcome::Activated(n));
            self.act_on(user, out);
            out
        } else {
            KeyOutcome::Ignored
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Damage, Viewport};

    const U: User = User::FIRST;

    fn viewport() -> Viewport {
        Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        }
    }

    /// Makes a change, brings the frame up to date and checks it against a fresh one.
    fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
        let out = change(doc);
        let damage = doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        let fresh = doc.frame(viewport()).display_list;
        assert_eq!(live, fresh, "after {damage:?}");
        out
    }

    fn id(doc: &Document, id: &str) -> NodeId {
        doc.element_by_id(id).unwrap()
    }

    fn has(doc: &Document, node: NodeId, state: ElementState) -> bool {
        doc.tree().node(node).state.contains(state)
    }

    const TAB: &str = r#"<html><head><style>
        body { margin: 0; font-size: 14px }
        button { display: block; width: 80px; height: 30px; padding: 0; border: 0 }
        .group:focus-within { background: #eef }
        :focus { color: red }
        button:focus-visible { outline: 3px solid blue }
        #list { height: 60px; overflow: auto }
    </style></head><body>
        <div class="group" id="top"><button id="a">A</button><button id="b">B</button><button id="c" disabled>C</button></div>
        <div><button id="d">D</button><span id="s" tabindex="-1">span</span><p id="e" tabindex="0">E</p></div>
        <p>Read <a id="l" href="x">a link</a> and <a id="n">not one</a>.</p>
        <div id="list"><button id="b1">1</button><button id="b2">2</button><button id="b3">3</button></div>
        <button id="first" tabindex="2">first</button>
        <button style="display: none">none</button><button style="visibility: hidden">hidden</button>
        <canvas><button id="fallback">f</button></canvas>
    </body></html>"#;

    /// Tab goes through positive tabindexes first, then the rest in document order, skipping what's disabled,
    /// not rendered or out of the order, and wraps; Shift+Tab goes back. Each step matches a fresh frame.
    #[test]
    fn tab_order() {
        let mut doc = Document::from_html("tab.html", TAB);
        assert_eq!(doc.update(viewport()), Damage::Full);
        let order = ["first", "a", "b", "d", "e", "l", "b1", "b2", "b3", "first"];
        for want in order {
            let got = step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::NONE));
            assert_eq!(got, KeyOutcome::Focused(id(&doc, want)), "{want}");
            assert!(has(&doc, id(&doc, want), ElementState::FOCUS_VISIBLE));
        }
        for want in ["b3", "b2"] {
            let got = step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::SHIFT));
            assert_eq!(got, KeyOutcome::Focused(id(&doc, want)), "back to {want}");
        }
        // The list scrolled to show the third button, and the second shows without scrolling back.
        let list = id(&doc, "list");
        assert_eq!(doc.scroll_offset(list), (0.0, 30.0));
        // Out of the order, an element focused by a script is where Tab goes on from.
        let s = id(&doc, "s");
        assert!(step(&mut doc, |d| d.focus(U, Some(s), FocusFrom::Script)).changed());
        assert_eq!(
            step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::NONE)),
            KeyOutcome::Focused(id(&doc, "e"))
        );
        // What can't be focused isn't.
        let n = id(&doc, "n");
        assert!(!doc.is_focusable(n));
        assert!(!doc.is_focusable(id(&doc, "c")));
        assert!(!doc.is_focusable(id(&doc, "fallback")));
        assert!(!step(&mut doc, |d| d.focus(U, Some(n), FocusFrom::Script)).changed());
        assert_eq!(doc.focused(U), Some(id(&doc, "e")));
    }

    /// `:focus-within` is on the focused element and its ancestors only, `:focus-visible` only for focus from the
    /// keyboard (or a script after it), and disabling the focused element takes the focus away.
    #[test]
    fn focus_states() {
        let mut doc = Document::from_html("tab.html", TAB);
        doc.update(viewport());
        let (top, a, d) = (id(&doc, "top"), id(&doc, "a"), id(&doc, "d"));
        step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
        assert!(has(&doc, top, ElementState::FOCUS_WITHIN) && has(&doc, a, ElementState::FOCUS_WITHIN));
        assert!(has(&doc, a, ElementState::FOCUS) && has(&doc, a, ElementState::FOCUS_VISIBLE));
        step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Keyboard));
        assert!(!has(&doc, top, ElementState::FOCUS_WITHIN));
        assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, a, ElementState::FOCUS_VISIBLE));
        // A click on a button focuses it, unshown; on nothing focusable, takes the focus away.
        let r = doc.element_rect(a).unwrap();
        let got = step(&mut doc, |doc| doc.focus_at(U, r.x + 5.0, r.y + 5.0));
        assert_eq!(got, Some(a));
        assert!(has(&doc, a, ElementState::FOCUS) && !has(&doc, a, ElementState::FOCUS_VISIBLE));
        // A script's focus after the pointer's isn't shown either; after the keyboard's it is.
        step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Script));
        assert!(!has(&doc, d, ElementState::FOCUS_VISIBLE));
        step(&mut doc, |doc| doc.key_down(U, Key::Tab, Modifiers::NONE));
        step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Script));
        assert!(has(&doc, d, ElementState::FOCUS_VISIBLE));
        // Focused again, shown as it is, nothing changes.
        assert!(!doc.focus(U, Some(d), FocusFrom::Keyboard).changed());
        assert_eq!(step(&mut doc, |doc| doc.focus_at(U, 390.0, 290.0)), None);
        assert!(!has(&doc, d, ElementState::FOCUS) && !has(&doc, top, ElementState::FOCUS_WITHIN));
        // Disabled while focused, it loses the focus.
        step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
        step(&mut doc, |doc| doc.set_attr(a, "disabled", Some("")));
        assert_eq!(doc.focused(U), None);
        assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, top, ElementState::FOCUS_WITHIN));
    }

    /// Enter activates a button or a link, Space a button once it's let go (pressing it meanwhile), and neither
    /// anything else.
    #[test]
    fn activation() {
        let mut doc = Document::from_html("tab.html", TAB);
        doc.update(viewport());
        let (a, l, e) = (id(&doc, "a"), id(&doc, "l"), id(&doc, "e"));
        step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
        assert_eq!(
            step(&mut doc, |doc| doc.key_down(U, Key::Enter, Modifiers::NONE)),
            KeyOutcome::Activated(a)
        );
        assert_eq!(
            step(&mut doc, |doc| doc.key_down(U, Key::Space, Modifiers::NONE)),
            KeyOutcome::Pressed
        );
        assert!(has(&doc, a, ElementState::ACTIVE) && has(&doc, id(&doc, "top"), ElementState::ACTIVE));
        assert_eq!(
            step(&mut doc, |doc| doc.key_up(U, Key::Space)),
            KeyOutcome::Activated(a)
        );
        assert!(!has(&doc, a, ElementState::ACTIVE));
        // Focus moving away while Space is down lets the button go, unactivated.
        step(&mut doc, |doc| doc.key_down(U, Key::Space, Modifiers::NONE));
        step(&mut doc, |doc| doc.key_down(U, Key::Tab, Modifiers::NONE));
        assert!(!has(&doc, a, ElementState::ACTIVE));
        assert_eq!(step(&mut doc, |doc| doc.key_up(U, Key::Space)), KeyOutcome::Ignored);
        step(&mut doc, |doc| doc.focus(U, Some(l), FocusFrom::Keyboard));
        assert_eq!(doc.key_down(U, Key::Enter, Modifiers::NONE), KeyOutcome::Activated(l));
        assert_eq!(doc.key_down(U, Key::Space, Modifiers::NONE), KeyOutcome::Ignored);
        step(&mut doc, |doc| doc.focus(U, Some(e), FocusFrom::Keyboard));
        assert_eq!(doc.key_down(U, Key::Enter, Modifiers::NONE), KeyOutcome::Ignored);
        // A link's rect is what its text covers, inside its paragraph's.
        let r = doc.element_rect(l).unwrap();
        assert!(r.w > 10.0 && r.w < 100.0 && r.h > 10.0 && r.h < 30.0, "{r:?}");
    }

    /// The arrow keys move the focus to the nearest element that way, in line first.
    #[test]
    fn arrows_move_by_direction() {
        let mut html = String::from(
            r#"<html><head><style>
            body { margin: 0 }
            .g { display: grid; grid-template-columns: 50px 50px 50px; gap: 10px }
            button { width: 50px; height: 20px; padding: 0; border: 0 }
            </style></head><body><div class="g">"#,
        );
        for i in 0..9 {
            html += &format!(r#"<button id="b{i}">{i}</button>"#);
        }
        html += "</div></body></html>";
        let mut doc = Document::from_html("grid.html", &html);
        doc.update(viewport());
        let b = |doc: &Document, i: usize| id(doc, &format!("b{i}"));
        // Nothing focused: the keys are the host's.
        assert_eq!(doc.key_down(U, Key::Down, Modifiers::NONE), KeyOutcome::Ignored);
        for (from, key, to) in [
            (4, Key::Up, Some(1)),
            (4, Key::Down, Some(7)),
            (4, Key::Left, Some(3)),
            (4, Key::Right, Some(5)),
            (2, Key::Down, Some(5)),
            (6, Key::Right, Some(7)),
            (0, Key::Left, None),
            (0, Key::Up, None),
            (8, Key::Down, None),
        ] {
            let f = b(&doc, from);
            step(&mut doc, |doc| doc.focus(U, Some(f), FocusFrom::Keyboard));
            let got = step(&mut doc, |doc| doc.key_down(U, key, Modifiers::NONE));
            // Nothing that way on the whole page: blocked at its edge, which the host may scroll.
            let want = to.map_or(
                KeyOutcome::Blocked {
                    node: f,
                    toward: key,
                    wall: false,
                },
                |t| KeyOutcome::Focused(b(&doc, t)),
            );
            assert_eq!(got, want, "{from} {key:?}");
        }
        // With the one beside it disabled, the nearest that way is diagonal.
        let (b4, b5) = (b(&doc, 4), b(&doc, 5));
        step(&mut doc, |doc| doc.set_attr(b5, "disabled", Some("")));
        step(&mut doc, |doc| doc.focus(U, Some(b4), FocusFrom::Keyboard));
        let got = step(&mut doc, |doc| doc.key_down(U, Key::Right, Modifiers::NONE));
        assert!(
            got == KeyOutcome::Focused(b(&doc, 2)) || got == KeyOutcome::Focused(b(&doc, 8)),
            "{got:?}"
        );
    }

    /// Users hover, press and focus apart: an element stays `:hover` until every pointer over it has left, and
    /// each user's keys move their own focus. `:hover-by(n)` and the others style one user's.
    #[test]
    fn users_act_apart() {
        let html = r#"<html><head><style>
            body { margin: 0 }
            button { display: block; width: 80px; height: 30px; padding: 0; border: 0 }
            button:hover-by(1) { color: red }
            button:hover-by(2) { background: blue }
            button:active-by(2) { background: navy }
            button:focus-by(2) { outline: 2px solid green }
            .p:focus-within-by(1) { background: #eee }
        </style></head><body><div class="p" id="p"><button id="a">A</button><button id="b">B</button></div>
        <button id="c">C</button></body></html>"#;
        let mut doc = Document::from_html("users.html", html);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        doc.update(viewport());
        let (p1, p2) = (User::FIRST, User::new(2).unwrap());
        assert_eq!(
            (User::new(0), User::new(9), User::new(8).map(User::number)),
            (None, None, Some(8))
        );
        let (p, a, b, c) = (id(&doc, "p"), id(&doc, "a"), id(&doc, "b"), id(&doc, "c"));
        let users = |doc: &Document, n: NodeId, s: ElementState| doc.tree().node(n).users.get(s);

        // Both pointers on one button; it's hovered until both have left it.
        step(&mut doc, |d| d.set_hovered(p1, Some(a)));
        step(&mut doc, |d| d.set_hovered(p2, Some(a)));
        assert_eq!(users(&doc, a, ElementState::HOVER), 0b11);
        step(&mut doc, |d| d.set_hovered(p1, Some(b)));
        assert!(has(&doc, a, ElementState::HOVER) && has(&doc, b, ElementState::HOVER));
        assert_eq!(
            (users(&doc, a, ElementState::HOVER), users(&doc, p, ElementState::HOVER)),
            (0b10, 0b11)
        );
        step(&mut doc, |d| d.set_hovered(p2, None));
        assert!(!has(&doc, a, ElementState::HOVER) && has(&doc, p, ElementState::HOVER));
        assert_eq!((doc.hovered(p1), doc.hovered(p2)), (Some(b), None));

        // Presses: active until every user lets go.
        step(&mut doc, |d| d.set_pressed(p1, Some(b)));
        step(&mut doc, |d| d.set_pressed(p2, Some(b)));
        step(&mut doc, |d| d.set_pressed(p1, None));
        assert_eq!(users(&doc, b, ElementState::ACTIVE), 0b10);
        assert!(has(&doc, b, ElementState::ACTIVE));
        step(&mut doc, |d| d.set_pressed(p2, None));
        assert!(!has(&doc, b, ElementState::ACTIVE));

        // Each user's Tab moves their own focus; two can focus one button.
        assert_eq!(
            step(&mut doc, |d| d.key_down(p1, Key::Tab, Modifiers::NONE)),
            KeyOutcome::Focused(a)
        );
        assert_eq!(
            step(&mut doc, |d| d.key_down(p2, Key::Tab, Modifiers::NONE)),
            KeyOutcome::Focused(a)
        );
        assert_eq!(users(&doc, a, ElementState::FOCUS), 0b11);
        assert_eq!(
            step(&mut doc, |d| d.key_down(p2, Key::Down, Modifiers::NONE)),
            KeyOutcome::Focused(b)
        );
        assert_eq!(
            step(&mut doc, |d| d.key_down(p2, Key::Tab, Modifiers::NONE)),
            KeyOutcome::Focused(c)
        );
        assert_eq!((doc.focused(p1), doc.focused(p2)), (Some(a), Some(c)));
        assert!(has(&doc, a, ElementState::FOCUS) && has(&doc, c, ElementState::FOCUS));
        assert_eq!(users(&doc, p, ElementState::FOCUS_WITHIN), 0b01);

        // Keys act on their user's focus alone.
        assert_eq!(doc.key_down(p1, Key::Enter, Modifiers::NONE), KeyOutcome::Activated(a));
        assert_eq!(
            step(&mut doc, |d| d.key_down(p2, Key::Space, Modifiers::NONE)),
            KeyOutcome::Pressed
        );
        assert_eq!(users(&doc, c, ElementState::ACTIVE), 0b10);
        assert_eq!(step(&mut doc, |d| d.key_up(p1, Key::Space)), KeyOutcome::Ignored);
        assert_eq!(step(&mut doc, |d| d.key_up(p2, Key::Space)), KeyOutcome::Activated(c));
        assert!(!has(&doc, c, ElementState::ACTIVE));

        // A button disabled under both users' focus loses both.
        step(&mut doc, |d| d.focus(p2, Some(a), FocusFrom::Script));
        step(&mut doc, |d| d.set_attr(a, "disabled", Some("")));
        assert_eq!((doc.focused(p1), doc.focused(p2)), (None, None));
        assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, p, ElementState::FOCUS_WITHIN));
    }
}
