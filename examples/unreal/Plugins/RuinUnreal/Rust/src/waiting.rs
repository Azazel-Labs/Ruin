//! How long the player has input wait, and which gamepad button does what: `URuinViewBase::SetInputTime` and
//! `SetPadButton`. The view keeps them for every page it opens.

use ruin::{Change, Document, InputTime, InputTimes, PadButton, User};

#[derive(Default)]
pub struct Waiting {
    times: InputTimes,
    /// Buttons that do another's job, by that button.
    buttons: Vec<(PadButton, PadButton)>,
}

/// `ERuinChange`'s number.
fn number(change: bool) -> i32 {
    if change { 1 } else { 2 }
}

const FAILED: i32 = 0;

impl Waiting {
    /// Tells a page that just opened.
    pub fn tell(&self, doc: &mut Document) {
        doc.set_input_times(User::FIRST, self.times);
        for &(button, does) in &self.buttons {
            doc.set_pad_button(User::FIRST, button, does);
        }
    }

    pub fn time(&self, time: i32) -> f64 {
        input_time(time).map_or(0.0, |t| self.times.get(t))
    }

    pub fn set_time(&mut self, doc: Option<&mut Document>, time: i32, seconds: f64) -> i32 {
        let Some(time) = input_time(time) else { return FAILED };
        let times = self.times.with(time, seconds);
        let was = std::mem::replace(&mut self.times, times);
        if let Some(doc) = doc {
            doc.set_input_times(User::FIRST, times);
        }
        number(was != times)
    }

    pub fn set_button(&mut self, doc: Option<&mut Document>, button: i32, does: i32) -> i32 {
        let named = |b: i32| usize::try_from(b).ok().and_then(PadButton::standard);
        let (Some(button), Some(does)) = (named(button), named(does)) else {
            return FAILED;
        };
        let was = self.buttons.iter().position(|(b, _)| *b == button);
        let was = was.map_or(button, |at| self.buttons.swap_remove(at).1);
        if button != does {
            self.buttons.push((button, does));
        }
        if let Some(doc) = doc {
            let set: Change = doc.set_pad_button(User::FIRST, button, does);
            debug_assert_eq!(set.changed(), was != does);
        }
        number(was != does)
    }
}

fn input_time(time: i32) -> Option<InputTime> {
    usize::try_from(time).ok().and_then(|t| InputTime::ALL.get(t).copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ERuinInputTime` and `ERuinChange` have the same order as the C++ has them in.
    #[test]
    fn a_page_opened_later_is_told_what_the_player_set() {
        let mut waiting = Waiting::default();
        assert_eq!(waiting.set_time(None, 6, 1.5), 1);
        assert_eq!(waiting.set_time(None, 6, 1.5), 2);
        assert_eq!(waiting.set_time(None, 7, 1.5), 0);
        assert_eq!(waiting.set_time(None, 2, -1.0), 2, "the usual one");
        assert_eq!(waiting.time(2), 0.5);
        assert_eq!(waiting.set_button(None, 3, 0), 1);
        assert_eq!(waiting.set_button(None, 3, 0), 2);
        assert_eq!(waiting.set_button(None, 3, -1), 0);
        let mut doc = Document::from_html("page.html", "<button>Play</button>");
        waiting.tell(&mut doc);
        assert_eq!(doc.input_times(User::FIRST).scan, 1.5);
        assert_eq!(doc.pad_button_does(User::FIRST, PadButton::North), PadButton::South);
        assert_eq!(waiting.set_button(Some(&mut doc), 3, 3), 1);
        assert_eq!(doc.pad_button_does(User::FIRST, PadButton::North), PadButton::North);
        assert_eq!(waiting.set_time(Some(&mut doc), 6, 0.0), 1);
        assert_eq!(doc.input_times(User::FIRST), InputTimes::default());
    }
}
