//! Controls that show a value and can't write it.

use crate::document::{Document, NodeId};

use super::expr::{Expr, Place};
use super::{Model, Op, Scope};

/// Handlers that say the program takes what's done to a control itself.
const HEARD: [&str; 3] = ["on:edited", "on:submitted", "on:activated"];

/// What says that nobody types there, or not always.
const FIXED: [&str; 2] = ["disabled", "readonly"];

impl Model {
    /// Tells of a control that shows a field, `settings.volume`, or something of a list's item. It looks as though what's
    /// typed there were written back, which is only done for a name by itself. `volume * 2` clearly can't be.
    pub(super) fn tell_one_way(&self, doc: &Document, node: NodeId, op: &Op, src: &str, scope: Option<&Scope>) {
        let (Op::Value(Expr::Name(name, field)) | Op::Checked(Expr::Name(name, field))) = op else {
            return;
        };
        if field.is_none() && matches!(name.place.get(), Place::Own(..)) {
            return;
        }
        let has = |at: NodeId, attrs: &[&str]| attrs.iter().any(|a| doc.attr(at, a).is_some());
        let finding_uses = self.shared.late.get() && self.shared.uses.borrow().is_some();
        if name.binding.is_some() || finding_uses || !is_control(doc, node) || has(node, &FIXED) {
            return;
        }
        let mut at = Some(node);
        while let Some(n) = at {
            if has(n, &HEARD) {
                return;
            }
            at = doc.tree().node(n).parent();
        }
        let of_list = scope.is_some_and(|s| **name == *s.item || s.index.as_deref() == Some(&**name));
        let attr = if matches!(op, Op::Value(_)) { "value" } else { "checked" };
        let why = match field {
            _ if of_list => "in a list, a control only shows the value".to_owned(),
            Some(field) => {
                let own = field.rsplit('.').next().unwrap_or(field);
                format!("only a name by itself is, as `{attr}=\"{{{own}}}\"`")
            }
            None => return,
        };
        let src = src.trim();
        self.shared.problem(
            node,
            format!("`{attr}=\"{src}\"`: what's typed or picked here isn't written back: {why}"),
        );
    }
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
        _ => doc.is_code_editor(node),
    }
}
