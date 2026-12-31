//! Pages read aloud: what a screen reader would say of them, as Bevy's events, for a voice of the game's own.

use bevy::ecs::event::EntityEvent;
use bevy::prelude::*;
use ruin::Spoken;

use crate::page::RuinPage;

/// A line for a voice to say, from a page whose [`RuinPage::read_aloud`] is on.
///
/// As a [`crate::RuinEvent`] does, it comes as a message, and as an event on the page's entity.
#[derive(Message, EntityEvent, Clone, Debug, PartialEq)]
pub struct RuinSpoken {
    /// The [`RuinPage`]'s entity.
    #[event_target]
    pub page: Entity,
    /// What to say, whether it cuts off what's being said, and in which language.
    pub said: Spoken,
}

/// Sends what there is to say of each page after its update.
pub(crate) fn read_pages(
    mut pages: Query<(Entity, &mut RuinPage)>,
    mut messages: MessageWriter<RuinSpoken>,
    mut commands: Commands,
) {
    for (page, mut ruin) in &mut pages {
        for said in ruin.take_lines() {
            let said = RuinSpoken { page, said };
            messages.write(said.clone());
            commands.trigger(said);
        }
    }
}
