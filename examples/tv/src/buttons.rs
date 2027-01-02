//! The remote's buttons where the system says only when one goes down and up, as Apple TV does.

use ruin::document::KeyEvent;
use ruin::{Document, Input, User};

use crate::tv::Tv;

/// How long an arrow is held before it goes on, and how long between its steps then, in seconds.
const HELD: (f64, f64) = (0.45, 0.12);

#[derive(Default)]
pub struct Buttons {
    /// The arrow that's held, and the seconds until it goes on.
    held: Option<(&'static str, f64)>,
    /// Back went to the system as it went down, so it has to as it comes up.
    leaving: bool,
}

impl Buttons {
    /// Takes a button, by the web's name for its key: the app has it first, then the page. Returns `false` when it's the
    /// system's.
    pub fn press(&mut self, doc: &mut Document, tv: &mut Tv, key: &'static str, down: bool) -> bool {
        if key.starts_with("Arrow") {
            self.held = down.then_some((key, HELD.0));
        }
        if down {
            self.leaving = !tv.key(doc, key);
        }
        if self.leaving {
            return false;
        }
        let event = if down {
            KeyEvent::down(key, key)
        } else {
            KeyEvent::up(key, key)
        };
        doc.input(User::FIRST, Input::Key(event));
        true
    }

    /// A frame, `seconds` after the last: an arrow that's held goes on.
    pub fn frame(&mut self, doc: &mut Document, tv: &mut Tv, seconds: f64) {
        let Some((key, left)) = &mut self.held else { return };
        *left -= seconds;
        if *left <= 0.0 {
            *left = HELD.1;
            tv.key(doc, key);
            doc.input(User::FIRST, Input::Key(KeyEvent::down(key, key).repeated(true)));
        }
    }

    /// Lets go of what's held: it may come up while another app is in front.
    pub fn let_go(&mut self) {
        self.held = None;
    }
}
