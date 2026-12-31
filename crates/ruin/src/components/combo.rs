//! What the keys do in a [`COMBO`](crate::components::COMBO), and what it says to a screen reader: the same
//! whichever way it was written. They follow the ARIA patterns' combo box that only selects: Down, Up, Home, End and
//! typing open it, and move through its options once it's open; Enter and Space choose, Escape gives up, and Tab
//! leaves it. [`Navigation`](crate::components::menu::Navigation) moves the focus, as it does for menus.

use crate::components::contains_folded;
use crate::components::menu::{Command, Focus, has_class};
use crate::components::slider::passes;
use crate::document::{Document, Key, NodeId, User};

/// How many options Page Up and Page Down go past.
const PAGE: usize = 10;

/// A combo's parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Combo {
    pub(crate) node: NodeId,
    pub(crate) button: NodeId,
    pub(crate) popup: NodeId,
}

impl Combo {
    /// The combo that `node` is, if it's one.
    pub(crate) fn of(doc: &Document, node: NodeId) -> Option<Combo> {
        if !has_class(doc, node, "ru-combo") {
            return None;
        }
        let mut parts = doc.tree().children(node);
        Some(Combo {
            node,
            button: parts.next()?,
            popup: parts.next()?,
        })
    }

    /// The innermost combo that `node` is in.
    pub(crate) fn around(doc: &Document, node: NodeId) -> Option<Combo> {
        let mut at = Some(node);
        while let Some(n) = at {
            if let Some(c) = Combo::of(doc, n) {
                return Some(c);
            }
            at = doc.tree().get(n)?.parent();
        }
        None
    }

    fn is_open(self, doc: &Document) -> bool {
        has_class(doc, self.popup, "open")
    }

    /// Moves the focus into its popup once that's laid out: on the option chosen, or else the first or `last`.
    pub(crate) fn enter(self, last: bool) -> Focus {
        Focus::Edge {
            popup: self.popup,
            last,
            fallback: Some(self.button),
        }
    }

    /// Shows its popup, or hides it, and says so.
    pub(crate) fn show(self, doc: &mut Document, open: bool) {
        doc.set_class(self.popup, "open", open);
        doc.set_attr(self.button, "aria-expanded", Some(if open { "true" } else { "false" }));
    }
}

/// The options in `popup` that can be chosen, in order.
pub(crate) fn options(doc: &Document, popup: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    let all = doc.tree().descendants(popup);
    all.filter(|&n| has_class(doc, n, "ru-option") && doc.is_focusable(n))
}

/// The text field of the search box in `popup`, if it has one.
fn search(doc: &Document, popup: NodeId) -> Option<NodeId> {
    let of = |n| {
        doc.tree()
            .children(n)
            .find(|&n| doc.is_text_field(n) && doc.is_focusable(n))
    };
    let mut boxes = doc.tree().children(popup).filter(|&n| has_class(doc, n, "ru-search"));
    boxes.find_map(of)
}

/// Where the focus goes as `popup` opens: its search box, else the option chosen, else the first (or the `last`).
pub(crate) fn opened(doc: &Document, popup: NodeId, last: bool) -> Option<NodeId> {
    search(doc, popup).or_else(|| {
        let all: Vec<NodeId> = options(doc, popup).collect();
        let chosen = all.iter().find(|&&n| has_class(doc, n, "on"));
        chosen.or(if last { all.last() } else { all.first() }).copied()
    })
}

/// `user`'s `key` with the focus on `node`, a combo's button or something in its popup: what it does, if it isn't
/// left to the page. Enter on an option chooses it as a click does, and is left to that.
pub(crate) fn key(doc: &mut Document, user: User, node: NodeId, key: Key, shift: bool) -> Option<Command> {
    let combo = Combo::around(doc, node)?;
    let Combo { button, popup, .. } = combo;
    let open = combo.is_open(doc);
    let to = |focus| {
        Some(Command {
            close: None,
            open: None,
            focus,
        })
    };
    if !open {
        if node != button && node != combo.node {
            return None;
        }
        let last = match key {
            Key::Up | Key::Down if passes(doc, button) => {
                doc.focus_toward(user, key);
                return None;
            }
            Key::Left | Key::Right => {
                doc.focus_toward(user, key);
                return None;
            }
            Key::Down | Key::Home => false,
            Key::Up | Key::End => true,
            _ => return None,
        };
        return Some(Command {
            close: None,
            open: Some(combo.node),
            focus: combo.enter(last),
        });
    }
    match key {
        Key::Escape => {
            return Some(Command {
                close: Some(combo.node),
                open: None,
                focus: Focus::Node(button),
            });
        }
        Key::Tab => {
            return Some(Command {
                close: Some(combo.node),
                open: None,
                focus: Focus::Exit {
                    from: Some(button),
                    back: shift,
                },
            });
        }
        _ => {}
    }
    // The focus moved into the popup after this key was logged for the button.
    let node = match doc.focused(user) {
        Some(f) if (node == button || node == combo.node) && has_class(doc, f, "ru-option") => f,
        _ => node,
    };
    let all: Vec<NodeId> = options(doc, popup).collect();
    let (first, last) = (*all.first()?, *all.last()?);
    if let Some(at) = all.iter().position(|&n| n == node) {
        return to(Focus::Node(match key {
            Key::Up if at == 0 => search(doc, popup).unwrap_or(first),
            Key::Up => all[at - 1],
            Key::Down => all[(at + 1).min(all.len() - 1)],
            Key::PageUp => all[at.saturating_sub(PAGE)],
            Key::PageDown => all[(at + PAGE).min(all.len() - 1)],
            Key::Home => first,
            Key::End => last,
            _ => return None,
        }));
    }
    if node == button || node == combo.node {
        return match key {
            Key::Down | Key::Home => to(combo.enter(false)),
            Key::Up | Key::End => to(combo.enter(true)),
            _ => None,
        };
    }
    if in_search(doc, node) {
        return match key {
            Key::Down => to(Focus::Node(first)),
            _ => None,
        };
    }
    // Another widget of the app's in the popup, which keeps the arrows from moving the focus by themselves.
    if matches!(key, Key::Up | Key::Down | Key::Left | Key::Right) && takes_no_arrows(doc, popup, node) {
        doc.focus_toward(user, key);
    }
    None
}

/// Whether `node` is a search box, or its text field.
fn in_search(doc: &Document, node: NodeId) -> bool {
    let parent = doc.tree().get(node).and_then(|n| n.parent());
    has_class(doc, node, "ru-search") || parent.is_some_and(|p| has_class(doc, p, "ru-search"))
}

/// Whether `node` is a button that's in `popup` alone, in nothing else that has the arrow keys to itself.
fn takes_no_arrows(doc: &Document, popup: NodeId, node: NodeId) -> bool {
    let mut at = Some(node);
    while let Some(n) = at {
        if n == popup {
            return doc.tag_name(node) == Some("button");
        }
        if doc.attr(n, "navkeys").is_some() {
            return false;
        }
        at = doc.tree().get(n).and_then(|n| n.parent());
    }
    false
}

/// The option that Enter in the search box `node` chooses: the first with the text typed. (The options may not have
/// been filtered by it yet.)
pub(crate) fn found(doc: &Document, node: NodeId) -> Option<NodeId> {
    if !in_search(doc, node) {
        return None;
    }
    let popup = Combo::around(doc, node)?.popup;
    let typed = doc.value(search(doc, popup)?)?;
    if typed.is_empty() {
        return None;
    }
    options(doc, popup).find(|&n| contains_folded(&label(doc, n), typed))
}

/// An option's text.
pub(crate) fn label(doc: &Document, option: NodeId) -> String {
    let mut text = String::new();
    if let Some(label) = doc.tree().children(option).find(|&c| has_class(doc, c, "ru-label")) {
        for n in doc.tree().descendants(label) {
            if let Some(t) = doc.tree().get(n).and_then(|n| n.text()) {
                text.push_str(t);
            }
        }
    }
    text
}

/// Has `option` say whether it's `selected`, if it's a combo's.
pub(crate) fn choice(doc: &mut Document, option: NodeId, selected: bool) {
    let now = Some(if selected { "true" } else { "false" });
    if doc.attr(option, "aria-selected") != now && Combo::around(doc, option).is_some() {
        doc.set_attr(option, "role", Some("option"));
        doc.set_attr(option, "aria-selected", now);
    }
}
