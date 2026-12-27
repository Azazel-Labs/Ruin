//! The gamepad on the map: `<island-map>` takes its sticks, triggers and buttons while it has the focus, and keeps how
//! they are for the frame to read.

use std::sync::{Arc, Mutex, PoisonError};

use ruin::document::{Behavior, Document, ElementDef, Handled, PadButton, Stick, User};
use ruin::dom::NodeId;

/// How far a stick goes before it counts.
const DEAD: f32 = 0.16;

/// The gamepad as it was last left.
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub left: [f32; 2],
    pub right: [f32; 2],
    /// The triggers: how much they zoom out and in.
    pub zoom: [bool; 2],
    /// The buttons pressed since they were last read.
    pub pressed: Vec<PadButton>,
    /// Whether it's been touched since it was last read.
    pub used: bool,
}

/// What the element writes and the app reads.
#[derive(Clone, Debug, Default)]
pub struct Hand(Arc<Mutex<Held>>);

impl Hand {
    /// Defines `<island-map>` on the page.
    pub fn define(&self, doc: &mut Document) {
        let _ = doc.define_element("island-map", ElementDef::new().behavior(self.clone()));
    }

    /// The gamepad now. What was pressed is given once.
    pub fn take(&self) -> Held {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = held.clone();
        held.pressed.clear();
        held.used = false;
        now
    }

    fn change(&self, f: impl FnOnce(&mut Held)) -> Handled {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.used = true;
        f(&mut held);
        Handled::Taken
    }
}

impl Behavior for Hand {
    fn pad(&self, _: &mut Document, _: User, _: NodeId, button: PadButton, down: bool) -> Handled {
        match button {
            PadButton::LeftTrigger => self.change(|h| h.zoom[0] = down),
            PadButton::RightTrigger => self.change(|h| h.zoom[1] = down),
            PadButton::South
            | PadButton::East
            | PadButton::West
            | PadButton::North
            | PadButton::LeftStick
            | PadButton::RightStick => self.change(|h| {
                if down {
                    h.pressed.push(button);
                }
            }),
            // The d-pad and the bumpers move the focus to the legend and the tabs, as on any page.
            _ => Handled::No,
        }
    }

    fn stick(&self, _: &mut Document, _: User, _: NodeId, stick: Stick, x: f32, y: f32) -> Handled {
        let l = x.hypot(y);
        let at = if l < DEAD {
            [0.0; 2]
        } else {
            // From nothing at the edge of the dead zone, and gently at first.
            let k = ((l.min(1.0) - DEAD) / (1.0 - DEAD)).powf(1.5) / l;
            [x * k, y * k]
        };
        self.change(|h| match stick {
            Stick::Left => h.left = at,
            _ => h.right = at,
        })
    }
}
