//! The keys and gamepad buttons that press an element wherever the focus is: its `accesskey`.

use super::touch_controls::PAD_BUTTONS;
use super::{Input, KeyEvent, PadButton, Response, keys};
use crate::document::access::AccessAction;
use crate::document::focus::{FocusFrom, KeyOutcome, User};
use crate::document::pads::button_by_label;
use crate::document::{Document, NodeId};
use crate::dom::diag::{Diagnostic, suggest};
use crate::style::computed::Visibility;

pub(crate) const ATTRIBUTE: &str = "accesskey";
/// What a gamepad's button is named with, and a key that types nothing: as `<img src="pad:south">` has them.
const PAD: &str = "pad:";
const KEY: &str = "pad:key/";
/// The keys that type nothing which a page may name, with what a browser calls them where that's something else.
const KEYS: [(&str, &str); 36] = [
    ("Tab", "Tab"),
    ("Enter", "Enter"),
    ("Escape", "Escape"),
    ("Space", " "),
    ("Backspace", "Backspace"),
    ("Delete", "Delete"),
    ("Insert", "Insert"),
    ("Home", "Home"),
    ("End", "End"),
    ("PageUp", "PageUp"),
    ("PageDown", "PageDown"),
    ("ArrowUp", "ArrowUp"),
    ("ArrowDown", "ArrowDown"),
    ("ArrowLeft", "ArrowLeft"),
    ("ArrowRight", "ArrowRight"),
    ("CapsLock", "CapsLock"),
    ("Shift", "Shift"),
    ("Control", "Control"),
    ("Alt", "Alt"),
    ("ContextMenu", "ContextMenu"),
    ("PrintScreen", "PrintScreen"),
    ("ScrollLock", "ScrollLock"),
    ("Pause", "Pause"),
    ("NumLock", "NumLock"),
    ("F1", "F1"),
    ("F2", "F2"),
    ("F3", "F3"),
    ("F4", "F4"),
    ("F5", "F5"),
    ("F6", "F6"),
    ("F7", "F7"),
    ("F8", "F8"),
    ("F9", "F9"),
    ("F10", "F10"),
    ("F11", "F11"),
    ("F12", "F12"),
];

/// One of an `accesskey`'s.
#[derive(Clone, Copy, Debug, PartialEq)]
enum AccessKey {
    /// The key that types this character.
    Typed(char),
    /// One that types nothing, as a browser names it.
    Named(&'static str),
    Pad(PadButton),
}

impl AccessKey {
    /// `None` when `token` is no key: see [`problem`].
    fn read(token: &str) -> Option<AccessKey> {
        let mut chars = token.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            return Some(AccessKey::Typed(c));
        }
        if let Some(key) = token.strip_prefix(KEY) {
            let mut chars = key.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                return Some(AccessKey::Typed(c));
            }
            let named = KEYS.iter().find(|(name, _)| *name == key)?;
            return Some(AccessKey::Named(named.1));
        }
        let button = token.strip_prefix(PAD)?;
        let found = PAD_BUTTONS.iter().find(|(name, _)| *name == button)?;
        Some(AccessKey::Pad(found.1))
    }

    fn is(self, input: &Input<'_>) -> bool {
        match (self, input) {
            (AccessKey::Pad(b), Input::Pad { button, down: true }) => b == *button,
            (AccessKey::Named(name), Input::Key(k)) => k.key == name,
            (AccessKey::Typed(c), Input::Key(k)) => {
                let mut typed = k.key.chars();
                let same = |t: char| t == c || t.to_lowercase().eq(c.to_lowercase());
                (typed.next().is_some_and(same) && typed.next().is_none())
                    // A letter by its place, on a layout that types another script's.
                    || keys::shortcut_letter(k.key, k.code).is_some_and(same)
            }
            _ => false,
        }
    }
}

/// What to say of a `token` that names no key.
fn problem(token: &str) -> (String, String) {
    let list = "a character is a key (`m`), `pad:key/Tab` one that types nothing, and `pad:select` a gamepad's button";
    let key = |name: &str| {
        let same = |(n, _): &&(&'static str, &str)| n.eq_ignore_ascii_case(name);
        let close = || suggest(name, KEYS.iter().map(|(n, _)| *n));
        KEYS.iter().find(same).map(|(n, _)| *n).or_else(close)
    };
    let meant = if let Some(name) = token.strip_prefix(KEY) {
        key(name).map(|n| format!("{KEY}{n}"))
    } else if let Some(name) = token.strip_prefix(PAD) {
        let close = || suggest(name, PAD_BUTTONS.iter().map(|(n, _)| *n));
        button_by_label(name).or_else(close).map(|n| format!("{PAD}{n}"))
    } else {
        key(token).map(|n| format!("{KEY}{n}"))
    };
    let help = match meant {
        Some(name) => format!("did you mean `{name}`? {list}"),
        None => list.to_owned(),
    };
    (
        format!("`{token}` in an `{ATTRIBUTE}` is no key, so nothing hears it"),
        help,
    )
}

impl Document {
    /// Presses the element whose `accesskey` this key or gamepad button is, wherever the user's focus is, as a click on it
    /// would: `<button accesskey="m pad:select">Map</button>` is pressed with M and with Select. A text field gets the
    /// focus.
    ///
    /// [`Document::input`] does this with what nothing else on the page had a use for. A host with several pages on the
    /// screen, a HUD made of three say, sends what the player presses to the one that has the keyboard, and what that one
    /// doesn't take here, to each of the others: so they hear their keys as one page would. It does nothing else with it, so
    /// a HUD that leaves the keyboard to the game has its keys this way too.
    pub fn access_key(&mut self, user: User, input: Input<'_>) -> Response {
        let kept = self.keeps(user, &input);
        let r = self.press_access_key(user, &input).unwrap_or(Response::IGNORED);
        self.as_taken(kept, r)
    }

    /// What `input` pressed by an `accesskey`, if there is one it's of.
    pub(super) fn press_access_key(&mut self, user: User, input: &Input<'_>) -> Option<Response> {
        match input {
            Input::Key(KeyEvent { down, repeat, mods, .. }) => {
                if !down || *repeat || mods.ctrl || mods.alt || mods.meta {
                    return None;
                }
            }
            Input::Pad { down: true, .. } => {}
            _ => return None,
        }
        // Most pages have none.
        let name = self.atoms.get(ATTRIBUTE)?;
        let hears = |doc: &Document, n: NodeId| {
            let keys = doc.tree.element(n).and_then(|e| e.attr(name));
            keys.is_some_and(|a| {
                let mut keys = a.value.split_ascii_whitespace().filter_map(AccessKey::read);
                keys.any(|k| k.is(input))
            })
        };
        let heard: Vec<NodeId> = self
            .tree
            .descendants(self.tree.root())
            .filter(|&n| hears(self, n))
            .collect();
        // The first that a click would do something on: not one that's hidden, disabled, or behind a modal dialog.
        heard.into_iter().find_map(|n| {
            if self.inert(n) || !self.is_visible(n) {
                return None;
            }
            let out = if self.is_text_field(n) {
                match self.focus(user, Some(n), FocusFrom::Keyboard).changed() {
                    true => KeyOutcome::Focused(n),
                    false => KeyOutcome::Ignored,
                }
            } else {
                self.access_action(user, n, AccessAction::Click)
            };
            (out != KeyOutcome::Ignored).then(|| {
                self.users[user.index()].access_key_down = matches!(input, Input::Key(_));
                Response::key(out)
            })
        })
    }

    /// Whether `input` is the text of a key that was an `accesskey`: the T that brought the user to the field with a T for
    /// one isn't typed in it.
    pub(super) fn types_access_key(&mut self, user: User, input: &Input<'_>) -> bool {
        let down = &mut self.users[user.index()].access_key_down;
        if let Input::Key(k) = input
            && !(k.down && k.repeat)
        {
            *down = false;
        }
        *down && matches!(input, Input::Text(_))
    }

    fn is_visible(&self, node: NodeId) -> bool {
        let style = self.current.as_ref().and_then(|(frame, _)| frame.styles.get(node));
        style.is_some_and(|s| s.visibility == Visibility::Visible)
    }

    /// The `accesskey`s in `root`'s subtree that name no key.
    pub(crate) fn access_key_problems(&self, root: NodeId) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        let Some(name) = self.atoms.get(ATTRIBUTE) else {
            return found;
        };
        for n in self.tree.descendants(root) {
            let Some(a) = self.tree.element(n).and_then(|e| e.attr(name)) else {
                continue;
            };
            // Markup's holes are filled later.
            if crate::dom::markup::braces_start(&a.value).is_some() {
                continue;
            }
            for token in a.value.split_ascii_whitespace() {
                if AccessKey::read(token).is_none() {
                    let (message, help) = problem(token);
                    found.push(Diagnostic::error("access-key", self.page, a.value_span, message).with_help(help));
                }
            }
        }
        found
    }

    /// What a screen reader says of `node`'s `accesskey`: the keys, without the gamepad's buttons.
    pub(crate) fn access_key_shortcuts(&self, node: NodeId) -> Option<String> {
        let keys = self.attr(node, ATTRIBUTE)?.split_ascii_whitespace();
        let said = keys.filter_map(|k| match AccessKey::read(k)? {
            AccessKey::Typed(c) => Some(c.to_uppercase().collect::<String>()),
            AccessKey::Named(name) => Some(if name == " " { "Space" } else { name }.to_owned()),
            AccessKey::Pad(_) => None,
        });
        Some(said.collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty())
    }
}

#[cfg(test)]
mod tests;
