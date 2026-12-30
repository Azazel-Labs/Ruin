//! How long an update spends in each stage, when the host asks (see [`Document::set_update_timing`]).

use crate::Change;
use std::time::Duration;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
use std::time::Instant;

/// How long the last [`Document::update`](crate::document::Document::update) spent in each stage of its pipeline, measured
/// when [`Document::set_update_timing`](crate::document::Document::set_update_timing) turned timing on, and zero when it's
/// off.
///
/// Every stage runs on the thread that calls `update`: in a threaded host (`ruin::window`'s window, page and render
/// threads), the page thread. What comes after it, [`Document::record_delta`](crate::document::Document::record_delta) on
/// that thread and a renderer's upload and draw on the render thread, the host times itself. Laid out side by side,
/// they show where a frame's time goes and what moving work to another thread could save: a pipelined frame costs
/// about the slowest thread's time, not the sum.
///
/// On `wasm32-unknown-unknown`, which has no clock in `std`, every time stays zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateTimings {
    /// Matching selectors and computing styles (only those a change touched, or every one in a full run), with
    /// generated content (`::before` and `::after`) following them.
    pub style: Duration,
    /// Keyframe animations and transitions starting, changing, stopping and moving on with the clock.
    pub animate: Duration,
    /// Laying out boxes and text again where they changed, and how far scroll containers reach.
    pub layout: Duration,
    /// Turning what changed into display-list commands: patched in place, spliced, scrolled, or built again.
    pub paint: Duration,
    /// The whole update, those stages and the rest: input and focus bookkeeping, events, the second pass placing
    /// carets and open lists.
    pub total: Duration,
}

impl UpdateTimings {
    /// What the update spent outside the four stages: [`UpdateTimings::total`] less the others.
    pub fn other(&self) -> Duration {
        self.total
            .saturating_sub(self.style + self.animate + self.layout + self.paint)
    }
}

impl crate::document::Document {
    /// Turns timing each [`Document::update`](crate::document::Document::update)'s stages on or off; it's off until turned
    /// on. On, an update reads the clock a few times per pass (tens of nanoseconds each) and allocates nothing;
    /// off, it reads none. See [`Document::update_timings`](crate::document::Document::update_timings).
    pub fn set_update_timing(&mut self, on: bool) -> Change {
        if !on {
            self.timing.last = UpdateTimings::default();
        }
        Change::set(&mut self.timing.on, on)
    }

    /// Whether updates time their stages: see [`Document::set_update_timing`](crate::document::Document::set_update_timing).
    pub fn update_timing(&self) -> bool {
        self.timing.on
    }

    /// How long the last update spent in each stage, if timing was on for it; zero otherwise.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    ///
    /// let mut doc = Document::from_html("page.html", r#"<body><p style="color: teal">Hello</p></body>"#);
    /// doc.set_update_timing(true);
    /// doc.update(Viewport { width: 320.0, height: 200.0, auto_height: false });
    /// let t = doc.update_timings();
    /// assert!(t.style + t.animate + t.layout + t.paint <= t.total);
    /// ```
    pub fn update_timings(&self) -> UpdateTimings {
        self.timing.last
    }
}

/// The stages a [`Stopwatch`] lap is charged to.
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    Style,
    Animate,
    Layout,
    Paint,
}

/// Times an update's stages, lap by lap, when it's started on: off, it reads no clock and every lap is a branch.
pub(crate) struct Stopwatch {
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    last: Option<Instant>,
    pub(crate) times: UpdateTimings,
}

impl Stopwatch {
    /// A stopwatch that times if `on`.
    #[cfg_attr(all(target_arch = "wasm32", target_os = "unknown"), allow(unused_variables))]
    pub(crate) fn start(on: bool) -> Self {
        Self {
            #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
            last: on.then(Instant::now),
            times: UpdateTimings::default(),
        }
    }

    /// Charges the time since the last lap (or the start) to `stage`.
    #[inline]
    #[cfg_attr(all(target_arch = "wasm32", target_os = "unknown"), allow(unused_variables))]
    pub(crate) fn lap(&mut self, stage: Stage) {
        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        if let Some(last) = &mut self.last {
            let now = Instant::now();
            let time = now - *last;
            *last = now;
            let t = &mut self.times;
            match stage {
                Stage::Style => t.style += time,
                Stage::Animate => t.animate += time,
                Stage::Layout => t.layout += time,
                Stage::Paint => t.paint += time,
            }
        }
    }

    /// Adds this stopwatch's stages into `into`.
    pub(crate) fn add_to(&self, into: &mut UpdateTimings) {
        into.style += self.times.style;
        into.animate += self.times.animate;
        into.layout += self.times.layout;
        into.paint += self.times.paint;
    }
}

/// The document's timing state: whether it's on, and the last update's times.
#[derive(Default)]
pub(crate) struct Timing {
    pub(crate) on: bool,
    pub(crate) last: UpdateTimings,
}

/// Times a whole update when timing is on.
pub(crate) struct Total {
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    start: Option<Instant>,
}

impl Total {
    #[cfg_attr(all(target_arch = "wasm32", target_os = "unknown"), allow(unused_variables))]
    pub(crate) fn start(on: bool) -> Self {
        Self {
            #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
            start: on.then(Instant::now),
        }
    }

    /// The time since the start, or zero when off.
    pub(crate) fn elapsed(&self) -> Duration {
        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        if let Some(start) = self.start {
            return start.elapsed();
        }
        Duration::ZERO
    }
}
