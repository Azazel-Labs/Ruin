//! The start on the CPU: a browser takes seconds to minutes to compile Ruin's shaders the first time, so the CPU draws
//! the page meanwhile, and the GPU takes over once they're compiled.

use crate::protocol::{Message, PointerPhase};

/// The pointers held down on the page. The GPU draws into a canvas of its own, and a browser lets go of a pointer
/// whose canvas is taken away, so the GPU takes over between presses.
#[derive(Default)]
pub struct Held(Vec<(u8, i64)>);

impl Held {
    /// Takes in what a message says of a pointer.
    pub fn note(&mut self, m: &Message) {
        let Message::Pointer { user, event } = m else { return };
        let pointer = (*user, event.id);
        match event.phase {
            PointerPhase::Down if !self.0.contains(&pointer) => self.0.push(pointer),
            PointerPhase::Up | PointerPhase::Cancel => self.0.retain(|p| *p != pointer),
            _ => {}
        }
    }

    /// Whether any pointer is down.
    pub fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::PointerEvent;
    use ruin::document::PointerKind;

    fn pointer(user: u8, id: i64, phase: PointerPhase) -> Message {
        let event = PointerEvent {
            phase,
            kind: PointerKind::Touch,
            id,
            x: 0.0,
            y: 0.0,
            button: ruin::document::Button::Primary,
            pressure: 0.5,
            tilt: (0.0, 0.0),
            twist: 0.0,
            size: (1.0, 1.0),
            seconds: 0.0,
        };
        Message::Pointer { user, event }
    }

    #[test]
    fn pointers_are_held_from_down_to_up_or_cancel() {
        let mut held = Held::default();
        held.note(&pointer(1, 1, PointerPhase::Move));
        assert!(!held.any(), "a mouse passing over holds nothing");
        // Two fingers, numbered as an iPhone does, and one that's told of twice.
        for id in [-781901684, -781901683, -781901683] {
            held.note(&pointer(1, id, PointerPhase::Down));
        }
        held.note(&pointer(1, -781901684, PointerPhase::Up));
        held.note(&pointer(1, -781901683, PointerPhase::Move));
        held.note(&pointer(2, -781901683, PointerPhase::Up));
        assert!(held.any(), "one is still down");
        held.note(&pointer(1, -781901683, PointerPhase::Cancel));
        assert!(!held.any());
    }
}
