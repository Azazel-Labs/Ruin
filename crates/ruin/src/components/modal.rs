//! Modal windows: what every front end does the same way with the `dialog` element one is.

use crate::Change;
use crate::document::{Document, NodeId, User};

/// Names modal window `node` by its `title`, for a screen reader: a `dialog` isn't named by what's in it.
#[track_caller]
pub(crate) fn name_modal(doc: &mut Document, node: NodeId, title: &str) {
    doc.set_attr(node, "aria-label", Some(title).filter(|t| !t.is_empty()));
}

/// Opens modal window `node` for `user`, or closes it, once what's in it is built: the first thing in it that can
/// takes the focus. Escape closes it, unless something nearer is there to: a popup open in it (`popup`), or a drag
/// under way, whose value it puts back.
#[track_caller]
pub(crate) fn show_modal(doc: &mut Document, user: User, node: NodeId, open: bool, popup: bool) -> Change {
    if !open {
        return if doc.is_modal(node) {
            doc.close_dialog(user, node, None)
        } else {
            Change::Unchanged
        };
    }
    let nearer = popup || doc.press_held();
    doc.set_attr(node, "closedby", nearer.then_some("none"));
    doc.show_modal(user, node)
}
