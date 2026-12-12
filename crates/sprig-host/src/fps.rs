use std::time::{Duration, Instant};
use winit::window::Window;

/// Counts frames presented, for the window's title: frames a second, and the mean and longest frame time, twice
/// a second.
pub(super) struct Fps {
    title: String,
    frames: u32,
    since: Instant,
    last: Instant,
    worst: Duration,
}

impl Fps {
    pub(super) fn new(title: String) -> Fps {
        let now = Instant::now();
        Fps {
            title,
            frames: 0,
            since: now,
            last: now,
            worst: Duration::ZERO,
        }
    }

    /// A frame was presented.
    pub(super) fn tick(&mut self, window: &Window) {
        let now = Instant::now();
        self.worst = self.worst.max(now - self.last);
        self.last = now;
        self.frames += 1;
        let spent = now - self.since;
        if spent >= Duration::from_millis(500) {
            let fps = f64::from(self.frames) / spent.as_secs_f64();
            let mean = spent.as_secs_f64() * 1000.0 / f64::from(self.frames);
            let worst = self.worst.as_secs_f64() * 1000.0;
            window.set_title(&format!(
                "{} - {fps:.0} fps, {mean:.2} ms a frame, longest {worst:.2} ms",
                self.title
            ));
            self.frames = 0;
            self.since = now;
            self.worst = Duration::ZERO;
        }
    }
}
