//! What a viewer changes in a page on the device: an element outlined there, and classes, attributes and declarations
//! tried on it, which can be undone.

use crate::document::{Document, NodeId, SourceId};
use crate::outline;
use crate::style::parse_inline;

/// A change to try on an element of a page ([`super::Viewer::change`]). It's of the page as it runs, not of its files:
/// loaded anew, the page is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Declarations on the element itself, over its `style`: `opacity: 0.5; color: red`.
    Style(String),
    /// Puts a class on it, or takes it off.
    Class { name: String, on: bool },
    /// Sets an attribute, or takes it off with `None`.
    Attr { name: String, value: Option<String> },
}

/// The sheet and the attribute that outline an element.
const MARK: &str = "ruin-remote-mark";
const MARK_CSS: &str = "[ruin-remote-mark] { outline: 3px solid #48bdff !important; outline-offset: -1px !important }";

/// The changes made to a page.
#[derive(Default)]
pub(super) struct Changes {
    /// What each attribute changed was before, first changed first.
    before: Vec<Before>,
    marked: Option<NodeId>,
}

struct Before {
    node: NodeId,
    name: String,
    was: Option<String>,
    /// What it was changed to: something else there now is the app's own doing, which stays.
    now: Option<String>,
}

impl Changes {
    /// Changes `node`, or says why it can't.
    pub(super) fn make(&mut self, page: &mut Document, node: NodeId, change: &Change) -> Result<(), String> {
        if page.tree().element(node).is_none() {
            return Err("the element is gone".to_owned());
        }
        let (name, value) = match change {
            Change::Style(declarations) => {
                let mut problems = Vec::new();
                let read = parse_inline(declarations, SourceId(0), 0, &mut problems);
                if let Some(problem) = problems.first() {
                    return Err(problem.message.clone());
                }
                if read.is_empty() {
                    return Err("there's no declaration in it, such as `opacity: 0.5`".to_owned());
                }
                // The later of two declarations of a property wins.
                let style = match attr(page, node, "style") {
                    Some(old) if !old.trim().is_empty() => {
                        format!("{}; {declarations}", old.trim_end().trim_end_matches(';'))
                    }
                    _ => declarations.clone(),
                };
                ("style".to_owned(), Some(style))
            }
            Change::Class { name, on } => {
                if name.is_empty() || name.contains(|c: char| c.is_whitespace()) {
                    return Err(format!("\"{name}\" isn't a class"));
                }
                let old = attr(page, node, "class").unwrap_or_default();
                let mut classes: Vec<&str> = old.split_ascii_whitespace().filter(|c| c != name).collect();
                classes.extend(on.then_some(name.as_str()));
                ("class".to_owned(), Some(classes.join(" ")).filter(|c| !c.is_empty()))
            }
            Change::Attr { name, value } => {
                let fits = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.');
                if name.is_empty() || !name.chars().all(fits) {
                    return Err(format!("\"{name}\" isn't an attribute"));
                }
                (name.to_ascii_lowercase(), value.clone())
            }
        };
        let was = attr(page, node, &name);
        page.set_attr(node, &name, value.as_deref());
        match self.before.iter_mut().find(|b| b.node == node && b.name == name) {
            // The app set it since: that's what it goes back to.
            Some(b) if b.now != was => (b.was, b.now) = (was, value),
            Some(b) => b.now = value,
            None => self.before.push(Before {
                node,
                name,
                was,
                now: value,
            }),
        }
        Ok(())
    }

    /// Puts back what was changed, but for what the app changed since.
    pub(super) fn undo(&mut self, page: &mut Document) {
        for b in self.before.drain(..) {
            if attr(page, b.node, &b.name) == b.now {
                page.set_attr(b.node, &b.name, b.was.as_deref());
            }
        }
    }

    /// Outlines `node` in the page, or nothing. Returns whether that's another than was.
    pub(super) fn mark(&mut self, page: &mut Document, node: Option<NodeId>) -> bool {
        if self.marked.is_some() && !page.has_stylesheet(MARK) {
            // The page was loaded anew: nothing changed is in it.
            *self = Changes::default();
        }
        let node = node.filter(|&n| page.tree().element(n).is_some());
        if node == self.marked {
            return false;
        }
        if let Some(old) = self.marked.take() {
            page.set_attr(old, MARK, None);
        }
        if let Some(node) = node {
            // It stays once it's there: without the attribute it does nothing.
            if !page.has_stylesheet(MARK) {
                page.set_stylesheet(MARK, MARK_CSS);
            }
            page.set_attr(node, MARK, Some(""));
        }
        self.marked = node;
        true
    }

    /// Whether an element is outlined.
    pub(super) fn is_marked(&self) -> bool {
        self.marked.is_some()
    }
}

/// The details of an element without the mark on it.
pub(super) fn details(page: &Document, node: NodeId) -> outline::Details {
    let mut details = outline::details(page, node);
    details.attrs.retain(|(name, _)| name != MARK);
    details
}

fn attr(page: &Document, node: NodeId, name: &str) -> Option<String> {
    let atom = page.atoms().get(name)?;
    let value = &page.tree().element(node)?.attr(atom)?.value;
    Some(value.to_string())
}

#[cfg(test)]
mod tests;
