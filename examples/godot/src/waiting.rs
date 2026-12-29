//! `RuinView`'s methods for a player who can't press quickly, steadily or with more than one switch, and for one who needs
//! a gamepad's buttons elsewhere. The view keeps what they set for every page it opens.

use godot::global::JoyButton;
use godot::obj::EngineEnum;
use godot::prelude::*;
use ruin::{Document, InputTime, InputTimes, PadButton, User};

use crate::input::pad_button;
use crate::view::RuinView;

/// What the player set.
#[derive(Default)]
pub struct Waiting {
    times: InputTimes,
    /// Buttons that do another's job, by that button.
    buttons: Vec<(PadButton, PadButton)>,
}

impl Waiting {
    /// Tells a page that just opened.
    pub fn tell(&self, doc: &mut Document) {
        doc.set_input_times(User::FIRST, self.times);
        for &(button, does) in &self.buttons {
            doc.set_pad_button(User::FIRST, button, does);
        }
    }
}

#[godot_api(secondary)]
impl RuinView {
    /// Sets how long, in seconds, input waits before it means something: `first-repeat` and `repeat` for a gamepad's
    /// direction that's held, `hold` for a finger, `multi-click` for the second click of two, `again` for a press right
    /// after another, which a shaking hand makes and is ignored, `rest` for a pointer that presses what it rests on, and
    /// `scan` for the focus that goes round by itself, for playing with one switch. 0 turns it off, and a negative time goes
    /// back to the usual one. It stays for the pages opened after this one. Returns whether there's a time of that name.
    #[func]
    pub fn set_input_time(&mut self, name: GString, seconds: f64) -> bool {
        let Some(time) = InputTime::from_name(&name.to_string()) else {
            godot_warn!("Ruin: there's no input time called {name}");
            return false;
        };
        self.waiting.times = self.waiting.times.with(time, seconds);
        let times = self.waiting.times;
        if let Some(page) = self.open.as_mut() {
            page.doc.set_input_times(User::FIRST, times);
        }
        true
    }

    /// How long, in seconds, input waits: a name `set_input_time` takes. 0 for another.
    #[func]
    pub fn get_input_time(&self, name: GString) -> f64 {
        InputTime::from_name(&name.to_string()).map_or(0.0, |t| self.waiting.times.get(t))
    }

    /// Has a gamepad's button do another's job on the page: with `JOY_BUTTON_Y` and `JOY_BUTTON_A`, Y confirms. A still does
    /// too, until it's given a job of its own; a button that does its own is as it was. The page's pictures of buttons follow,
    /// and it stays for the pages opened after this one. The game's own actions are in Godot's InputMap. Returns whether
    /// both are buttons a page hears.
    #[func]
    pub fn set_pad_button(&mut self, button: JoyButton, does: JoyButton) -> bool {
        let (Some(button), Some(does)) = (pad_button(button), pad_button(does)) else {
            godot_warn!(
                "Ruin: a page hears nothing of button {} or {}",
                button.ord(),
                does.ord()
            );
            return false;
        };
        self.waiting.buttons.retain(|(b, _)| *b != button);
        self.waiting.buttons.push((button, does));
        if let Some(page) = self.open.as_mut() {
            page.doc.set_pad_button(User::FIRST, button, does);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_page_opened_is_told_what_the_player_set() {
        let waiting = Waiting {
            times: InputTimes::default().with(InputTime::Scan, 1.5),
            buttons: vec![(PadButton::North, PadButton::South)],
        };
        let mut doc = Document::from_html("page.html", "<button>Play</button>");
        waiting.tell(&mut doc);
        assert_eq!(doc.input_times(User::FIRST).scan, 1.5);
        assert_eq!(doc.pad_button_does(User::FIRST, PadButton::North), PadButton::South);
        assert_eq!(doc.pad_button_does(User::FIRST, PadButton::East), PadButton::East);
    }
}
