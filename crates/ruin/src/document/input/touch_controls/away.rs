//! The touch controls put away: a player who picks up a gamepad or a keyboard has no use for them, until they touch the
//! screen again.

use crate::document::input::Input;
use crate::document::{Document, NodeId, User};

/// The state of the page's root (`:root:state(touch-away)`) meanwhile.
const AWAY: &str = "touch-away";
/// How far out a touch stick is for a gamepad's stick to be it.
const ECHO: f32 = 0.4;

impl Document {
    /// Whether the players left the touch controls for a gamepad or the keyboard: the page's root matches
    /// `:state(touch-away)`, and the controls of [`TOUCH_STYLE`](crate::document::TOUCH_STYLE) don't show, though a
    /// finger still works them and brings them back. By the input the document gets, or what the host says
    /// ([`Document::set_playing`]). While anyone plays by touch it's false.
    pub fn touch_away(&self) -> bool {
        let last = || self.input.playing.iter().map(|p| p.touching());
        last().any(|t| t == Some(false)) && last().all(|t| t != Some(true))
    }

    /// Shows on the page whether the controls are put away.
    pub(crate) fn show_touch_away(&mut self) {
        let away = self.touch_away();
        if let Some(root) = self.root_element() {
            self.set_custom_state(root, AWAY, away);
        }
        if away {
            // Nobody sees what's still held on, to let go of it.
            self.input.touch.toggled.clear();
            while let Some(i) = self.input.touch.fingers.iter().position(|f| f.locked) {
                self.touch_control_up(i, false);
            }
            self.settle_touch_controls();
        }
    }

    fn root_element(&self) -> Option<NodeId> {
        let mut top = self.tree.children(self.tree.root());
        top.find(|&n| self.tree.element(n).is_some())
    }

    /// Whether `user` has a finger on a touch control now.
    pub(crate) fn touches_controls(&self, user: User) -> bool {
        let fingers = &self.input.touch.fingers;
        fingers.iter().any(|f| (f.by == user || f.user == user) && !f.locked)
    }

    /// Whether `input` is a gamepad's button or stick that `user`'s touch controls hold: a host's own gamepad with them
    /// in it.
    pub(crate) fn echoes_touch_pad(&self, user: User, input: &Input<'_>) -> bool {
        let pad = self.touch_pad(user);
        match *input {
            Input::Pad { button, down: true } => pad.is_down(button),
            Input::Axis { axis, value } => {
                let held = pad.axis(axis);
                held.abs() >= ECHO && held * value > 0.0
            }
            _ => false,
        }
    }
}
