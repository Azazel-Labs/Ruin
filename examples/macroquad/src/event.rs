//! What players do to pages.

use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// Something that happened to an element of a page: a click, an edit, a press, an event the game raised with
/// [`ruin::Document::emit`].
#[derive(Clone, Debug, PartialEq)]
pub struct RuinEvent {
    /// Whose input it was: [`User::FIRST`], unless the game gives the document other users' input itself.
    pub user: User,
    /// The element. It may have been removed since.
    pub node: NodeId,
    /// The element's `id`, or empty when it has none.
    pub id: String,
    pub kind: EventKind,
}

impl RuinEvent {
    /// Whether it happened to the element with this `id`.
    pub fn is(&self, id: &str) -> bool {
        !id.is_empty() && self.id == id
    }

    /// The `id` of the button or link that was activated, by a click, a tap or a key.
    pub fn activated(&self) -> Option<&str> {
        (self.kind == EventKind::Activated).then_some(&*self.id)
    }
}

/// Adds the events `doc` logged since `cursor` last read to `events`.
pub(crate) fn read(doc: &Document, cursor: &mut EventCursor, events: &mut Vec<RuinEvent>) {
    events.extend(cursor.read(doc).iter().map(|e| RuinEvent {
        user: e.user,
        node: e.node,
        id: doc.attr(e.node, "id").unwrap_or_default().to_owned(),
        kind: e.kind.clone(),
    }));
}
