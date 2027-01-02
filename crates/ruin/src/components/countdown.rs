//! What goes away by itself, such as a toast or a caption: how long each has left.

use crate::document::Document;

/// This little left, in seconds, is none: what's subtracted at each frame adds up to a hair less than the time that a host
/// was asked to wake at, and it would be asked for the same time again.
const OVER: f64 = 1e-6;

/// The time that each thing drawn in one place has left, by its id.
#[derive(Debug, Default)]
pub(crate) struct Countdown {
    at: f64,
    held: bool,
    left: Vec<(u64, f64)>,
}

impl Countdown {
    /// Brings the countdown to the page's time and returns those of `things` (an id, and the seconds it shows) whose
    /// time is up. While it's `held` no time passes, from this call to the next. The page is asked for a frame when
    /// the next one's time is up ([`Document::wake_at`]).
    pub(crate) fn step(
        &mut self,
        doc: &mut Document,
        held: bool,
        things: impl Iterator<Item = (u64, f64)> + Clone,
    ) -> Vec<u64> {
        let now = doc.time();
        let past = if self.held { 0.0 } else { (now - self.at).max(0.0) };
        self.at = now;
        self.held = held;
        for (_, left) in &mut self.left {
            *left -= past;
        }
        self.left.retain(|(id, _)| things.clone().any(|(i, _)| i == *id));
        for (id, seconds) in things {
            if !self.left.iter().any(|(i, _)| *i == id) {
                self.left.push((id, seconds));
            }
        }
        if held {
            return Vec::new();
        }
        let next = self.left.iter().map(|&(_, l)| l).filter(|&l| l > OVER);
        doc.wake_at(now + next.fold(f64::INFINITY, f64::min));
        self.left
            .iter()
            .filter(|&&(_, l)| l <= OVER)
            .map(|&(id, _)| id)
            .collect()
    }
}
