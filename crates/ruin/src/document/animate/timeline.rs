//! Clocks are document state, not rendering tracks: a fully overridden animation still runs.
use super::Phase;
use crate::dom::NodeId;
use crate::style::animation::Timing;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct Timeline {
    pub node: NodeId,
    pub name: Arc<str>,
    pub start: f64,
    pub held: Option<f32>,
    pub timing: Timing,
    #[cfg(feature = "inspect")]
    pub source: Option<crate::style::animation::KeyframeSource>,
}

impl Timeline {
    pub fn updated(old: Option<&Self>, node: NodeId, name: Arc<str>, timing: Timing, time: f64) -> Self {
        let mut new = Self {
            node,
            name,
            start: time + f64::from(timing.delay),
            held: timing.paused.then_some(-timing.delay),
            timing,
            #[cfg(feature = "inspect")]
            source: None,
        };
        if let Some(old) = old {
            let delay_change = f64::from(new.timing.delay - old.timing.delay);
            new.start = old.start + delay_change;
            new.held = match (old.held, new.timing.paused) {
                (None, true) => Some((time - new.start) as f32),
                (Some(elapsed), true) => Some(elapsed - delay_change as f32),
                (Some(elapsed), false) => {
                    new.start = time - f64::from(elapsed) + delay_change;
                    None
                }
                (None, false) => None,
            };
        }
        new
    }

    pub fn restart(&mut self, time: f64) {
        self.start = time + f64::from(self.timing.delay);
        self.held = self.timing.paused.then_some(-self.timing.delay);
    }

    pub fn phase(&self, time: f64) -> (Phase, f64) {
        let elapsed = self.held.map_or(time - self.start, f64::from);
        let length = if self.timing.duration > 0.0 {
            f64::from(self.timing.duration) * f64::from(self.timing.iterations)
        } else {
            0.0
        };
        if elapsed < 0.0 {
            (Phase::Waiting, 0.0)
        } else if elapsed >= length {
            (Phase::Ended, length)
        } else {
            (
                Phase::Playing((elapsed / f64::from(self.timing.duration)) as u64),
                elapsed,
            )
        }
    }

    pub fn user_agent(&self) -> bool {
        self.name.starts_with("ruin-")
    }
}
