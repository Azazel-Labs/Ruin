//! The touch controls of the pages (`touch-control`, docs/touch-controls.md) as gamepads of Bevy's, for the game's own
//! systems to read as they read any other.

use bevy::input::ButtonState;
use bevy::input::gamepad::{
    Gamepad, GamepadAxis, GamepadAxisChangedEvent, GamepadButton, GamepadButtonChangedEvent,
    GamepadButtonStateChangedEvent, GamepadEvent, GamepadInput,
};
use bevy::prelude::*;
use ruin::{TouchPad, User};

use super::{RuinPlayer, names};
use crate::page::RuinPage;

/// On the entity of a [`Gamepad`] that a player's touch controls are, from their first touch on one. What the thumbs
/// hold is in it by the systems of the same frame's `Update`, and in the messages Bevy sends of a gamepad. Pages don't
/// hear of it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct RuinTouchPad {
    pad: TouchPad,
}

/// Bevy's messages of what changed on a gamepad.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct PadNews<'w> {
    all: MessageWriter<'w, GamepadEvent>,
    states: MessageWriter<'w, GamepadButtonStateChangedEvent>,
    buttons: MessageWriter<'w, GamepadButtonChangedEvent>,
    axes: MessageWriter<'w, GamepadAxisChangedEvent>,
}

/// Puts what fingers hold on the pages' controls into each player's [`Gamepad`]. It runs after Bevy has cleared what was
/// just pressed, and the pages have had this frame's touches.
pub(crate) fn update_touch_pads(
    mut pages: Query<&mut RuinPage>,
    mut pads: Query<(Entity, &RuinPlayer, &mut RuinTouchPad, &mut Gamepad)>,
    mut commands: Commands,
    mut news: PadNews,
) {
    for user in User::ALL {
        // Of several pages, the controls touched: a HUD's and a pause button's are one gamepad.
        let mut now = TouchPad::default();
        for mut page in &mut pages {
            if let Some(live) = page.bypass_change_detection().live_mut() {
                now = now.with(&live.doc.touch_pad(user));
            }
        }
        let player = RuinPlayer(user.number());
        if let Some((entity, _, mut touch, mut pad)) = pads.iter_mut().find(|p| *p.1 == player) {
            if touch.pad != now {
                hold(entity, &mut pad, &touch.pad, &now, &mut news);
                touch.pad = now;
            }
        } else if now != TouchPad::default() {
            let entity = commands.spawn_empty().id();
            let mut pad = Gamepad::default();
            hold(entity, &mut pad, &TouchPad::default(), &now, &mut news);
            let name = Name::new("Touch controls");
            commands
                .entity(entity)
                .insert((pad, RuinTouchPad { pad: now }, player, name));
        }
    }
}

/// Takes `pad` from `was` to `now`, and says what changed.
fn hold(entity: Entity, pad: &mut Gamepad, was: &TouchPad, now: &TouchPad, news: &mut PadNews) {
    for button in GamepadButton::all() {
        let Some(is) = names::pad_button(button) else { continue };
        let down = now.is_down(is);
        if down == was.is_down(is) {
            continue;
        }
        let (state, value) = if down {
            pad.digital_mut().press(button);
            (ButtonState::Pressed, 1.0)
        } else {
            pad.digital_mut().release(button);
            (ButtonState::Released, 0.0)
        };
        pad.analog_mut().set(GamepadInput::Button(button), value);
        news.states
            .write(GamepadButtonStateChangedEvent::new(entity, button, state));
        let event = GamepadButtonChangedEvent::new(entity, button, state, value);
        news.buttons.write(event);
        news.all.write(GamepadEvent::Button(event));
    }
    for axis in GamepadAxis::all() {
        let Some((is, sign)) = names::pad_axis(axis) else {
            continue;
        };
        if now.axis(is) == was.axis(is) {
            continue;
        }
        // No -0.0, which prints oddly.
        let value = now.axis(is) * sign + 0.0;
        pad.analog_mut().set(GamepadInput::Axis(axis), value);
        let event = GamepadAxisChangedEvent::new(entity, axis, value);
        news.axes.write(event);
        news.all.write(GamepadEvent::Axis(event));
    }
}
