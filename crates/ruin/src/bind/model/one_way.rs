//! Whether what's typed and picked in a control is written back to what it shows.

use crate::document::{Document, NodeId};

use super::expr::{Expr, Name, Place};
use super::{Model, Op, Value};

/// Handlers that say the program takes what's done to a control itself.
const HEARD: [&str; 3] = ["on:edited", "on:submitted", "on:activated"];

/// What says that nobody types there, or not always.
const FIXED: [&str; 2] = ["disabled", "readonly"];

impl Op {
    /// Whether the control already has the number `now` in other words: `1.` and `1.50` stay as they're typed.
    pub(super) fn is_half_typed(&self, doc: &Document, node: NodeId, now: &Value) -> bool {
        matches!(now, Value::Num(_))
            && self.written().is_some()
            && self.held(doc, node).is_some_and(|held| held.num() == now.num())
    }
}

impl Model {
    /// Has what's done to the control written back to `name`, or to a field of it. A handler for that, on the control or
    /// around it, says itself what happens to a field and to an item of a list.
    pub(super) fn write_back(&self, doc: &Document, node: NodeId, name: &Name, field: bool) {
        let whole = !field && !matches!(name.place.get(), Place::Item(_));
        let written = match name.place.get() {
            Place::Index(_) | Place::Nowhere => false,
            _ => name.binding.is_some() || whole || is_control(doc, node) && !self.is_heard(doc, node),
        };
        name.written.set(written);
    }

    /// Whether a handler takes what's done to the control: in the component it's in, or where that's used.
    fn is_heard(&self, doc: &Document, node: NodeId) -> bool {
        let around = std::iter::once(node).chain(doc.tree().ancestors(node));
        around.into_iter().any(|n| has(doc, n, &HEARD))
            || self
                .component
                .as_ref()
                .is_some_and(|c| c.caller().is_heard(doc, c.call()))
    }

    /// Tells of a control that shows the number of a row, which looks as though what's typed there were written back.
    /// `i + 1` clearly can't be.
    pub(super) fn tell_one_way(&self, doc: &Document, node: NodeId, op: &Op, src: &str) {
        let (Op::Value(Expr::Name(name, _)) | Op::Checked(Expr::Name(name, _))) = op else {
            return;
        };
        if !matches!(name.place.get(), Place::Index(_))
            || !is_control(doc, node)
            || has(doc, node, &FIXED)
            || self.is_heard(doc, node)
        {
            return;
        }
        let attr = if matches!(op, Op::Value(_)) { "value" } else { "checked" };
        let src = src.trim();
        self.shared.problem(
            node,
            format!("`{attr}=\"{src}\"`: what's typed or picked here isn't written back: it's the number of the row"),
        );
    }
}

fn has(doc: &Document, node: NodeId, attrs: &[&str]) -> bool {
    attrs.iter().any(|a| doc.attr(node, a).is_some())
}

/// Whether someone can change what the element holds.
fn is_control(doc: &Document, node: NodeId) -> bool {
    let Some(e) = doc.tree().element(node) else {
        return false;
    };
    match doc.atoms().name(e.tag) {
        "select" | "textarea" => true,
        "input" => !matches!(
            doc.attr(node, "type"),
            Some("button" | "submit" | "reset" | "hidden" | "image")
        ),
        _ => false,
    }
}
