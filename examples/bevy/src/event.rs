//! What players do to pages, as Bevy's events.

use bevy::ecs::event::EntityEvent;
use bevy::prelude::*;
use ruin::{EventKind, NodeId, User};

use crate::page::RuinPage;

/// Something that happened to an element of a page: a click, an edit, a press, an event the page's own code raised
/// with [`ruin::Document::emit`].
///
/// It comes both ways Bevy has them: as a message, read in `Update` with a `MessageReader<RuinEvent>`, and as an event
/// on the page's entity, for observers (`commands.spawn(page).observe(|e: On<RuinEvent>| ...)`).
#[derive(Message, EntityEvent, Clone, Debug, PartialEq)]
pub struct RuinEvent {
    /// The [`RuinPage`]'s entity.
    #[event_target]
    pub page: Entity,
    /// Whose input it was: [`User::FIRST`] unless gamepads have a [`crate::RuinPlayer`].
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

    /// The `id` of the button or link that was activated, by a click, a key or a gamepad.
    pub fn activated(&self) -> Option<&str> {
        (self.kind == EventKind::Activated).then_some(&*self.id)
    }
}

/// Sends the events each page logged since the last call.
pub(crate) fn send_events(
    mut pages: Query<(Entity, &mut RuinPage)>,
    mut messages: MessageWriter<RuinEvent>,
    mut commands: Commands,
) {
    for (entity, mut page) in &mut pages {
        let Some(live) = page.live_mut() else { continue };
        let doc = &live.doc;
        for e in live.cursor.read(doc) {
            let event = RuinEvent {
                page: entity,
                user: e.user,
                node: e.node,
                id: doc.attr(e.node, "id").unwrap_or_default().to_owned(),
                kind: e.kind.clone(),
            };
            messages.write(event.clone());
            commands.trigger(event);
        }
    }
}
