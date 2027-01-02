//! Keyboard navigation for the shared menu components. Front ends apply the requested open/close
//! changes to their own state; focus and pointer arbitration stay the same in both.

use crate::Toward;
use crate::components::combo;
use crate::document::{Document, FocusFrom, Key, Modifiers, NodeId, User};

/// Where a menu command puts focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Node(NodeId),
    /// Restore the header or invoking context after closing a menu.
    Restore(Option<NodeId>),
    /// Resolve after layout, when newly opened items can take focus. In a picker's popup it's the search box, else
    /// the option chosen, else the first or last one.
    Edge {
        popup: NodeId,
        last: bool,
        fallback: Option<NodeId>,
    },
    /// Leave the entire menu, relative to its top-level header or invoking context.
    Exit {
        from: Option<NodeId>,
        back: bool,
    },
}

/// A keyboard operation. Close the entire subtree of `close` before opening `open`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub close: Option<NodeId>,
    pub open: Option<NodeId>,
    pub focus: Focus,
}

/// Deferred focus and pointer arbitration for one UI's menus.
#[derive(Default)]
pub struct Navigation {
    pending: Vec<(User, Focus)>,
    pointers: Option<Vec<Option<(u32, u32)>>>,
    searches: Vec<(User, crate::document::TypeAhead, NodeId)>,
    /// What was typed on a picker's button, which opened it, for the options once they're laid out.
    typed: Vec<(User, String, f64)>,
}

impl Navigation {
    /// Apply focus requested before the most recent document update.
    pub fn begin(&mut self, doc: &mut Document) {
        self.open_pickers(doc);
        for (user, focus) in self.pending.drain(..) {
            let node = match focus {
                Focus::Node(n) => Some(n),
                Focus::Restore(n) => n,
                Focus::Edge { popup, last, fallback } => edge(doc, popup, last).or(fallback),
                Focus::Exit { from, back } => {
                    if let Some(n) = from {
                        doc.focus(user, Some(n), FocusFrom::Keyboard);
                    }
                    doc.focus_next(user, if back { Toward::Previous } else { Toward::Next });
                    continue;
                }
            };
            if let Some(n) = node {
                doc.focus(user, Some(n), FocusFrom::Keyboard);
                doc.scroll_into_view(n);
            }
        }
        self.searches.retain(|(u, _, node)| doc.focused(*u) == Some(*node));
    }

    /// Moves the focus into the pickers opened before the most recent document update, and sends what they were opened
    /// by typing on to where it went: before the front end reads the page's input, as this can add to it.
    pub(crate) fn open_pickers(&mut self, doc: &mut Document) {
        for i in (0..self.pending.len()).rev() {
            let (user, Focus::Edge { popup, last, .. }) = self.pending[i] else {
                continue;
            };
            let within = |doc: &Document, n| combo::Combo::around(doc, n).is_some_and(|c| c.popup == popup);
            if !within(doc, popup) {
                continue;
            }
            self.pending.remove(i);
            let typed = self.typed.iter().position(|(u, _, _)| *u == user);
            let typed = typed.map(|i| self.typed.remove(i));
            // Not once the focus has gone elsewhere.
            if !doc.focused(user).is_some_and(|f| within(doc, f)) {
                continue;
            }
            let Some(mut n) = combo::opened(doc, popup, last) else {
                continue;
            };
            // Shown as the focus is wherever the keyboard moved it, but not where a pointer opened it.
            doc.focus(user, Some(n), FocusFrom::Script);
            if let Some((_, text, time)) = typed {
                if doc.is_text_field(n) {
                    doc.input(user, crate::document::Input::Text(&text));
                } else if let Some(to) = self.option(doc, user, n, &text, time) {
                    n = to;
                    doc.focus(user, Some(n), FocusFrom::Keyboard);
                }
            }
            doc.scroll_into_view(n);
        }
    }

    /// New pointer or focus input supersedes this user's previously queued navigation.
    pub fn cancel(&mut self, user: User) {
        self.reset_search(user);
        self.pending.retain(|(u, _)| *u != user);
        self.typed.retain(|(u, _, _)| *u != user);
    }

    /// Navigation, pointer presses and external focus changes end a user's prefix.
    pub fn reset_search(&mut self, user: User) {
        self.searches.retain(|(u, _, _)| *u != user);
    }

    /// Interpret committed text in the focused menu or menubar, using its current labels.
    pub fn text(&mut self, doc: &Document, user: User, node: NodeId, text: &str, time: f64) -> Option<Command> {
        let head = has_class(doc, node, "ru-menu-head");
        if !head && !has_class(doc, node, "ru-mitem") {
            return self.combo_text(doc, user, node, text, time);
        }
        let menu = head.then(|| parent(doc, node)).flatten();
        let list = parent(doc, menu.unwrap_or(node))?;
        let bar = has_class(doc, list, "ru-menubar");
        if !bar && !has_class(doc, list, "ru-popup") {
            return None;
        }
        let items: Vec<_> = doc.tree().children(list).filter_map(|n| item(doc, n)).collect();
        let to = self.find(doc, user, node, list, &items, text, time)?;
        Some(Command {
            close: menu.filter(|_| to != node),
            open: if bar && to != node && menu.is_some_and(|m| has_class(doc, m, "open")) {
                parent(doc, to)
            } else {
                None
            },
            focus: Focus::Node(to),
        })
    }

    /// Interpret text committed on a picker: on its button it opens it.
    fn combo_text(&mut self, doc: &Document, user: User, node: NodeId, text: &str, time: f64) -> Option<Command> {
        let c = combo::Combo::around(doc, node)?;
        if node != c.button && node != c.node {
            let focus = Focus::Node(self.option(doc, user, node, text, time)?);
            return Some(Command {
                close: None,
                open: None,
                focus,
            });
        }
        // Space is the button's, unless it's within what's being typed.
        let more = self.typed.iter_mut().find(|(u, _, _)| *u == user);
        if text.chars().any(char::is_control) || (more.is_none() && text.trim().is_empty()) {
            return None;
        }
        match more {
            Some((_, typed, _)) => typed.push_str(text),
            None => self.typed.push((user, text.to_owned(), time)),
        }
        Some(Command {
            close: None,
            open: Some(c.node),
            focus: c.enter(false),
        })
    }

    /// The option that text typed on option `node` of a picker goes to.
    fn option(&mut self, doc: &Document, user: User, node: NodeId, text: &str, time: f64) -> Option<NodeId> {
        let popup = combo::Combo::around(doc, node)?.popup;
        let items: Vec<_> = combo::options(doc, popup).collect();
        if !items.contains(&node) {
            return None;
        }
        self.find(doc, user, node, popup, &items, text, time)
    }

    /// The item of `list` that `text`, typed on `node`, goes to by its label.
    #[allow(clippy::too_many_arguments)]
    fn find(
        &mut self,
        doc: &Document,
        user: User,
        node: NodeId,
        list: NodeId,
        items: &[NodeId],
        text: &str,
        time: f64,
    ) -> Option<NodeId> {
        let labels: Vec<String> = items
            .iter()
            .map(|&n| {
                let label = combo::label(doc, n);
                label.trim_start().chars().flat_map(char::to_lowercase).collect()
            })
            .collect();
        let at = self
            .searches
            .iter()
            .position(|(u, _, _)| *u == user)
            .unwrap_or_else(|| {
                self.searches.push((user, crate::document::TypeAhead::default(), node));
                self.searches.len() - 1
            });
        if self.searches[at].2 != node {
            self.searches[at].1 = crate::document::TypeAhead::default();
        }
        self.searches[at].2 = node;
        if !self.searches[at].1.accepts(list, time, text) {
            return None;
        }
        self.keyboard(doc);
        let current = items.iter().position(|&n| n == node);
        let to = items[self.searches[at].1.find(list, time, text, &labels, current)?];
        self.searches[at].2 = to;
        Some(to)
    }

    /// Queue focus for this user without replacing another user's pending operation.
    pub fn defer(&mut self, user: User, focus: Focus) {
        self.pending.retain(|(u, _)| *u != user);
        self.pending.push((user, focus));
    }

    /// Keys logged before one UI frame still advance from the preceding navigation result.
    /// Opening a lazy popup resolves its edge after the document has laid it out.
    pub fn target(&self, doc: &Document, user: User, original: NodeId) -> NodeId {
        self.pending
            .iter()
            .find_map(|(u, focus)| {
                if *u != user {
                    return None;
                }
                match focus {
                    Focus::Node(n) if outer(doc, *n).is_some() => Some(*n),
                    _ => None,
                }
            })
            .unwrap_or(original)
    }

    /// A key takes over from hover until a pointer moves or presses again.
    pub fn keyboard(&mut self, doc: &Document) {
        self.pointers = Some(pointer_positions(doc).collect());
    }

    pub fn pointer(&mut self) {
        self.pointers = None;
    }

    /// Stationary hover must not reopen a menu just closed with a key.
    pub fn allow_hover(&mut self, doc: &Document) -> bool {
        if self
            .pointers
            .as_ref()
            .is_some_and(|p| p.iter().copied().ne(pointer_positions(doc)))
        {
            self.pointer();
        }
        self.pointers.is_none()
    }
}

fn pointer_positions(doc: &Document) -> impl Iterator<Item = Option<(u32, u32)>> + '_ {
    (1..=u8::MAX)
        .map_while(User::new)
        .map(|u| doc.pointer(u).map(|p| (p.x.to_bits(), p.y.to_bits())))
}

/// Whether a node has one of the component's classes.
pub fn has_class(doc: &Document, node: NodeId, class: &str) -> bool {
    doc.atoms()
        .get("class")
        .and_then(|a| doc.tree().element(node)?.attr(a))
        .is_some_and(|a| a.value.split_ascii_whitespace().any(|c| c == class))
}

fn parent(doc: &Document, node: NodeId) -> Option<NodeId> {
    doc.tree().get(node)?.parent()
}

/// The popup belonging to a menu wrapper (or a context popup itself).
pub fn popup(doc: &Document, menu: NodeId) -> Option<NodeId> {
    if has_class(doc, menu, "ru-menu") {
        doc.tree().children(menu).nth(1)
    } else if has_class(doc, menu, "ru-popup") {
        Some(menu)
    } else {
        None
    }
}

/// A menu wrapper's header, if it has one.
pub fn header(doc: &Document, menu: NodeId) -> Option<NodeId> {
    has_class(doc, menu, "ru-menu")
        .then(|| doc.tree().children(menu).next())
        .flatten()
}

fn item(doc: &Document, node: NodeId) -> Option<NodeId> {
    let n = if has_class(doc, node, "ru-mitem") {
        node
    } else {
        header(doc, node)?
    };
    doc.is_focusable(n).then_some(n)
}

fn edge(doc: &Document, container: NodeId, last: bool) -> Option<NodeId> {
    let mut items = doc.tree().children(container).filter_map(|n| item(doc, n));
    if last { items.last() } else { items.next() }
}

fn adjacent(doc: &Document, container: NodeId, node: NodeId, back: bool) -> Option<NodeId> {
    let items: Vec<_> = doc.tree().children(container).filter_map(|n| item(doc, n)).collect();
    let at = items.iter().position(|&n| n == node)?;
    Some(items[(at + if back { items.len() - 1 } else { 1 }) % items.len()])
}

fn owner(doc: &Document, list: NodeId) -> NodeId {
    parent(doc, list)
        .filter(|&n| has_class(doc, n, "ru-menu"))
        .unwrap_or(list)
}

/// The outermost menu containing `node` (not the menubar).
pub fn outer(doc: &Document, node: NodeId) -> Option<NodeId> {
    let mut at = Some(node);
    let mut result = None;
    while let Some(n) = at {
        if has_class(doc, n, "ru-menu") {
            result = Some(n);
        }
        if has_class(doc, n, "ru-popup") && owner(doc, n) == n {
            result = Some(n);
        }
        at = parent(doc, n);
    }
    result
}

fn open(doc: &Document, menu: NodeId, last: bool) -> Option<Command> {
    Some(Command {
        close: None,
        open: Some(menu),
        focus: Focus::Edge {
            popup: popup(doc, menu)?,
            last,
            fallback: header(doc, menu),
        },
    })
}

fn switch(doc: &Document, top: NodeId, back: bool, enter: bool) -> Option<Command> {
    let bar = parent(doc, top).filter(|&n| has_class(doc, n, "ru-menubar"))?;
    let to = adjacent(doc, bar, header(doc, top)?, back)?;
    let menu = parent(doc, to)?;
    let active = has_class(doc, top, "open");
    Some(Command {
        close: Some(top),
        open: active.then_some(menu),
        focus: if enter && active {
            Focus::Edge {
                popup: popup(doc, menu)?,
                last: false,
                fallback: Some(to),
            }
        } else {
            Focus::Node(to)
        },
    })
}

/// Interpret a navigation key on a menu header or item. Separators, disabled and hidden items are skipped.
/// Enter on an item is left to the document's activation event. Space retains the button's release behavior.
pub fn key(doc: &Document, node: NodeId, key: Key, mods: Modifiers) -> Option<Command> {
    let shift = mods.shift;
    let head = has_class(doc, node, "ru-menu-head");
    if !head && !has_class(doc, node, "ru-mitem") {
        return None;
    }
    let menu = head.then(|| parent(doc, node)).flatten();
    let list = if let Some(m) = menu {
        parent(doc, m)?
    } else {
        parent(doc, node)?
    };
    let in_bar = has_class(doc, list, "ru-menubar");
    let in_popup = has_class(doc, list, "ru-popup");
    let top = outer(doc, node)?;
    let focus = |n| {
        Some(Command {
            close: None,
            open: None,
            focus: Focus::Node(n),
        })
    };
    match key {
        Key::Enter if head => open(doc, menu?, false),
        Key::Down | Key::Up if head && !in_popup => open(doc, menu?, key == Key::Up),
        Key::Down | Key::Up if in_popup => focus(adjacent(doc, list, node, key == Key::Up)?),
        Key::Home | Key::End if in_bar => {
            let to = edge(doc, list, key == Key::End)?;
            Some(Command {
                close: menu,
                open: has_class(doc, menu?, "open").then(|| parent(doc, to)).flatten(),
                focus: Focus::Node(to),
            })
        }
        Key::Home | Key::End if in_popup => focus(edge(doc, list, key == Key::End)?),
        Key::Right if head && in_popup => open(doc, menu?, false),
        Key::Left | Key::Right if in_bar => switch(doc, menu?, key == Key::Left, false),
        Key::Right if in_popup => switch(doc, top, false, true),
        Key::Left if in_popup => {
            let current = owner(doc, list);
            if current == top {
                switch(doc, top, true, true)
            } else {
                Some(Command {
                    close: Some(current),
                    open: None,
                    focus: Focus::Node(header(doc, current)?),
                })
            }
        }
        Key::Escape => {
            let current = if head && has_class(doc, menu?, "open") {
                menu?
            } else if in_popup {
                owner(doc, list)
            } else {
                top
            };
            Some(Command {
                close: Some(current),
                open: None,
                focus: Focus::Restore(header(doc, current)),
            })
        }
        Key::Tab => Some(Command {
            close: Some(top),
            open: None,
            focus: Focus::Exit {
                from: header(doc, top),
                back: shift,
            },
        }),
        _ => None,
    }
}

/// One Tab stop per menubar; submenu headers stay out of the Tab sequence.
pub fn tab_stop(doc: &mut Document, menu: NodeId) {
    let Some(head) = header(doc, menu) else { return };
    let Some(p) = parent(doc, menu) else { return };
    let first = if has_class(doc, p, "ru-menubar") {
        doc.tree().children(p).filter_map(|n| header(doc, n)).find(|&n| {
            let disabled = doc
                .atoms()
                .get("disabled")
                .is_some_and(|a| doc.tree().element(n).is_some_and(|e| e.attr(a).is_some()));
            !disabled && (doc.current().is_none() || doc.is_focusable(n))
        }) == Some(head)
    } else {
        !has_class(doc, p, "ru-popup")
    };
    doc.set_attr(head, "tabindex", Some(if first { "0" } else { "-1" }));
}

#[cfg(test)]
mod tests;
