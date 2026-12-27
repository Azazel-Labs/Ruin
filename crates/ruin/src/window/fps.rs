use std::time::{Duration, Instant};
use winit::window::Window;

/// A frame's time on the GPU, read back a frame or a few after it was drawn: which frame it was, its
/// milliseconds, and its spans as a table when they're printed.
pub(crate) struct GpuSample {
    pub(crate) frame: u64,
    pub(crate) ms: f64,
    pub(crate) table: Option<String>,
}

/// Counts frames presented, for the window's title: frames a second, the mean and longest frame time, and the
/// mean time on the GPU where it's timed, twice a second; and prints the newest GPU frame's spans then too, when
/// asked to.
pub(super) struct Fps {
    title: String,
    /// Whether the title shows the counts, and whether the GPU's spans are printed.
    show: bool,
    passes: bool,
    frames: u32,
    since: Instant,
    last: Instant,
    worst: Duration,
    /// The GPU frames read back since the title was last set: their total milliseconds and count, the newest
    /// frame counted, and its table.
    gpu_ms: f64,
    gpu_frames: u32,
    gpu_last: Option<u64>,
    table: Option<String>,
}

impl Fps {
    pub(super) fn new(title: String, show: bool, passes: bool) -> Fps {
        let now = Instant::now();
        Fps {
            title,
            show,
            passes,
            frames: 0,
            since: now,
            last: now,
            worst: Duration::ZERO,
            gpu_ms: 0.0,
            gpu_frames: 0,
            gpu_last: None,
            table: None,
        }
    }

    /// Whether the GPU's spans are printed, so a sample needs its table.
    #[cfg(feature = "window")]
    pub(super) fn wants_table(&self) -> bool {
        self.passes
    }

    /// A frame was presented, and `gpu` is the newest frame the GPU timed, if any.
    pub(super) fn tick(&mut self, window: &Window, gpu: Option<GpuSample>) {
        if let Some(g) = gpu
            && self.gpu_last.is_none_or(|last| g.frame > last)
        {
            self.gpu_last = Some(g.frame);
            self.gpu_ms += g.ms;
            self.gpu_frames += 1;
            if g.table.is_some() {
                self.table = g.table;
            }
        }
        let now = Instant::now();
        self.worst = self.worst.max(now - self.last);
        self.last = now;
        self.frames += 1;
        let spent = now - self.since;
        if spent >= Duration::from_millis(500) {
            if self.show {
                let fps = f64::from(self.frames) / spent.as_secs_f64();
                let mean = spent.as_secs_f64() * 1000.0 / f64::from(self.frames);
                let worst = self.worst.as_secs_f64() * 1000.0;
                let gpu = match self.gpu_frames {
                    0 => String::new(),
                    n => format!(", GPU {:.2} ms", self.gpu_ms / f64::from(n)),
                };
                window.set_title(&format!(
                    "{} - {fps:.0} fps, {mean:.2} ms a frame, longest {worst:.2}{gpu}",
                    self.title
                ));
            }
            if let Some(table) = self.table.take()
                && self.passes
            {
                eprintln!("{table}");
            }
            self.frames = 0;
            self.since = now;
            self.worst = Duration::ZERO;
            self.gpu_ms = 0.0;
            self.gpu_frames = 0;
        }
    }
}
