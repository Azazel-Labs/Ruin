//! Clocks are document state, not rendering tracks: a fully overridden animation still runs.
use super::Phase;
use super::scroll::{Driven, Source};
use super::trigger::Triggered;
use crate::dom::NodeId;
use crate::style::animation::Timing;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct Timeline {
    pub node: NodeId,
    pub name: Arc<str>,
    /// How many more its element has of the same name after it: styles that change match them up from the last.
    pub nth: u32,
    pub start: f64,
    pub held: Option<f32>,
    /// Its timing as its tracks play it: for one that follows scrolling, as [`super::scroll::timing`] makes it.
    pub timing: Timing,
    /// What it follows, if it follows scrolling rather than the clock. Its hold is where that's at.
    pub driven: Option<Driven>,
    /// How it plays, if triggers start and stop it.
    pub triggered: Option<Box<Triggered>>,
    #[cfg(feature = "inspect")]
    pub source: Option<crate::style::animation::KeyframeSource>,
}

impl Timeline {
    pub fn updated(old: Option<&Self>, node: NodeId, name: Arc<str>, timing: Timing, time: f64) -> Self {
        let mut new = Self {
            node,
            name,
            nth: 0,
            start: time + f64::from(timing.delay),
            held: timing.paused.then_some(-timing.delay),
            timing,
            driven: None,
            triggered: None,
            #[cfg(feature = "inspect")]
            source: None,
        };
        if let Some(old) = old.filter(|o| o.driven.is_none() && o.triggered.is_none()) {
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

    /// A scroll-driven animation's timeline: `raw` as the style times it, following `source`, and `at`, its
    /// timing and hold there (`None` while it's inactive). Paused, it stays where it was.
    pub fn driven(
        old: Option<&Self>,
        node: NodeId,
        name: Arc<str>,
        raw: Timing,
        source: Option<Source>,
        at: Option<(Timing, f32)>,
    ) -> Self {
        let source = source.filter(|_| at.is_some());
        let (timing, mut held) = at.unwrap_or((raw.clone(), 0.0));
        if raw.paused
            && let Some(old) = old.filter(|o| o.driven.as_ref().is_some_and(|d| d.source.is_some()))
        {
            held = old.held.unwrap_or(held);
        }
        Self {
            node,
            name,
            nth: 0,
            start: 0.0,
            held: Some(held),
            timing,
            driven: Some(Driven { raw, source }),
            triggered: None,
            #[cfg(feature = "inspect")]
            source: None,
        }
    }

    /// Whether it's the one an element has `nth` from the last of those called `name`.
    pub fn is(&self, name: &str, nth: u32) -> bool {
        self.nth == nth && &*self.name == name
    }

    /// A triggered animation's timeline, `raw` as the style times it: waiting for its trigger, or as that has it.
    pub fn triggered(old: Option<&Self>, node: NodeId, name: Arc<str>, raw: Timing, time: f64) -> Self {
        let was = old.and_then(|o| o.triggered.as_deref());
        let mut new = Self {
            node,
            name,
            nth: 0,
            start: 0.0,
            held: None,
            timing: raw.clone(),
            driven: None,
            triggered: Some(Box::new(Triggered::new(was, raw, time))),
            #[cfg(feature = "inspect")]
            source: None,
        };
        new.play_triggered();
        new
    }

    /// Takes how it plays again, once a trigger changed that.
    pub fn play_triggered(&mut self) {
        if let Some(t) = &self.triggered {
            (self.timing, self.start, self.held) = t.played();
        }
    }

    /// The seconds of it played when its tracks are `elapsed` from their start: they start at its end while it's played
    /// backwards.
    pub fn active(&self, elapsed: f64) -> f64 {
        self.triggered.as_ref().map_or(elapsed, |t| t.active(elapsed))
    }

    /// Whether it follows a timeline that can't be followed, and so has no effect.
    pub fn inactive(&self) -> bool {
        self.driven.as_ref().is_some_and(|d| d.source.is_none())
    }

    pub fn restart(&mut self, time: f64) {
        if let Some(t) = &mut self.triggered {
            t.restart(time);
            self.play_triggered();
            return;
        }
        self.start = time + f64::from(self.timing.delay);
        self.held = self.timing.paused.then_some(-self.timing.delay);
    }

    pub fn phase(&self, time: f64) -> (Phase, f64) {
        if self.inactive() {
            return (Phase::Waiting, 0.0);
        }
        let elapsed = self.held.map_or(time - self.start, f64::from);
        let length = self.length();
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

    /// How long it plays, in seconds: infinity for one that doesn't end.
    fn length(&self) -> f64 {
        if self.timing.duration > 0.0 {
            f64::from(self.timing.duration) * f64::from(self.timing.iterations)
        } else {
            0.0
        }
    }

    /// When it has an effect, from and until: its fills reach back and on forever, and one that's held (paused, or
    /// following scrolling) always has one or never has, as it's in where it's held at `time`.
    pub fn span(&self, time: f64) -> (f64, f64) {
        let fill = self.timing.fill;
        if self.held.is_some() {
            let effect = match self.phase(time).0 {
                Phase::Waiting => fill.backwards(),
                Phase::Playing(_) => true,
                Phase::Ended => fill.forwards(),
            };
            return if effect {
                (f64::NEG_INFINITY, f64::INFINITY)
            } else {
                (f64::INFINITY, f64::INFINITY)
            };
        }
        (
            if fill.backwards() {
                f64::NEG_INFINITY
            } else {
                self.start
            },
            if fill.forwards() {
                f64::INFINITY
            } else {
                self.start + self.length()
            },
        )
    }

    pub fn user_agent(&self) -> bool {
        self.name.starts_with("ruin-")
    }
}
