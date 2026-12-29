//! How large the film is drawn, where it can't keep up at its full size: a little less smooth before much less sharp, as
//! letters stretched over the screen are what a viewer sees first.

/// Shares of the film's full size to draw it at.
const SIZES: [f32; 4] = [1.0, 0.75, 0.55, 0.4];

/// Who draws the film.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Painter {
    /// The CPU, for the few seconds until the GPU's shaders are compiled.
    ForNow,
    /// The CPU, in a browser that has no GPU for it.
    Cpu,
    Gpu,
}

impl Painter {
    /// A frame longer than this is worth a smaller picture, in milliseconds: one that still has half the screen's pixels
    /// each way, and one that has fewer.
    fn slow(self) -> [f64; 2] {
        match self {
            Painter::ForNow => [50.0, 80.0],
            Painter::Cpu => [33.0, 50.0],
            // What the GPU takes shows only in how far apart the frames are. A phone saving power draws 30 a second.
            Painter::Gpu => [42.0, 42.0],
        }
    }
}

/// Milliseconds at one size before a larger one is tried.
const STEADY: f64 = 1500.0;

/// The same for the GPU, whose frames don't say how much larger it could draw: it can only try, and each time that was
/// too much it waits twice as long.
const TRIED: f64 = 8000.0;

pub struct Pace {
    painter: Painter,
    /// Which of [`SIZES`] the film is drawn at.
    size: usize,
    /// What its frames took of late, in milliseconds.
    took: f64,
    /// Milliseconds since the size last changed.
    steady: f64,
    /// How long the GPU waits before it tries a larger size.
    patience: f64,
    /// The size last changed to a larger one.
    grew: bool,
}

impl Pace {
    pub fn new(painter: Painter) -> Pace {
        Pace {
            painter,
            size: 0,
            took: 0.0,
            steady: 0.0,
            patience: TRIED,
            grew: false,
        }
    }

    pub fn painter(&self) -> Painter {
        self.painter
    }

    /// The share of its full size to draw the film at.
    pub fn share(&self) -> f32 {
        SIZES[self.size]
    }

    pub fn took(&self) -> f64 {
        self.took
    }

    /// Takes in a frame that took `took` milliseconds to draw, `passed` after the one before. At its full size the film
    /// has `sharp` pixels for each of the screen's, each way.
    pub fn frame(&mut self, took: f64, passed: f64, sharp: f32) {
        let took = if self.painter == Painter::Gpu { passed } else { took };
        // One slow frame, such as a scene's first, says little. Few long ones say as much as many short ones.
        let most = 2.0 * self.slow(self.size + 1, sharp);
        self.took += (took.min(most) - self.took) * (passed / 500.0).clamp(0.05, 0.3);
        self.steady += passed;
        if self.size + 1 < SIZES.len() && self.took > self.slow(self.size + 1, sharp) {
            if self.grew && self.steady < TRIED {
                self.patience *= 2.0;
            }
            self.turn_to(self.size + 1);
            self.grew = false;
        } else if self.size > 0 && self.can_grow(sharp) {
            self.turn_to(self.size - 1);
            self.grew = true;
        }
    }

    /// Whether it could draw at the next larger size.
    fn can_grow(&self, sharp: f32) -> bool {
        match self.painter {
            Painter::Gpu => self.steady > self.patience && self.took < 0.6 * self.slow(self.size, sharp),
            _ => self.steady > STEADY && self.took * self.pixels(self.size - 1) < 0.6 * self.slow(self.size, sharp),
        }
    }

    /// How long a frame may take before the film is drawn at `size` instead of the next larger one.
    fn slow(&self, size: usize, sharp: f32) -> f64 {
        let half = SIZES[size.min(SIZES.len() - 1)] * sharp >= 0.5;
        self.painter.slow()[usize::from(!half)]
    }

    /// How many times as many pixels `size` has.
    fn pixels(&self, size: usize) -> f64 {
        f64::from((SIZES[size] / SIZES[self.size]).powi(2))
    }

    fn turn_to(&mut self, size: usize) {
        // What the CPU takes goes with the pixels.
        self.took = match self.painter {
            Painter::Gpu => 0.0,
            _ => self.took * self.pixels(size),
        };
        self.size = size;
        self.steady = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays `seconds` of film whose frames take `cost` milliseconds at the full size, less in proportion to the pixels, or
    /// the same at every size on the GPU.
    fn play(pace: &mut Pace, seconds: f64, cost: f64, sharp: f32) {
        let mut time = 0.0;
        while time < seconds * 1e3 {
            let took = match pace.painter {
                Painter::Gpu => cost,
                _ => cost * f64::from(pace.share()).powi(2),
            };
            let passed = took.max(1000.0 / 60.0);
            pace.frame(took, passed, sharp);
            time += passed;
        }
    }

    #[test]
    fn frames_go_before_pixels_until_the_gpu_draws() {
        // On a screen with two pixels to each of the film's, at 13 frames a second.
        let mut pace = Pace::new(Painter::ForNow);
        play(&mut pace, 10.0, 75.0, 0.5);
        assert_eq!(pace.share(), 1.0);
        // On a busy computer it still has more than half of them.
        let mut busy = Pace::new(Painter::ForNow);
        play(&mut busy, 10.0, 200.0, 0.5);
        assert_eq!(busy.share(), 0.55);
        // One that can't draw it at all well does what it can.
        let mut worst = Pace::new(Painter::ForNow);
        play(&mut worst, 20.0, 2000.0, 0.5);
        assert_eq!(worst.share(), 0.4);
    }

    #[test]
    fn a_browser_without_a_gpu_draws_smoothly_too() {
        let mut pace = Pace::new(Painter::Cpu);
        play(&mut pace, 10.0, 70.0, 1.0);
        assert_eq!(pace.share(), 0.55);
        play(&mut pace, 10.0, 10.0, 1.0);
        assert_eq!(pace.share(), 1.0, "and at its full size again once it can");
    }

    #[test]
    fn one_slow_frame_changes_nothing() {
        for painter in [Painter::ForNow, Painter::Cpu, Painter::Gpu] {
            let mut pace = Pace::new(painter);
            play(&mut pace, 1.0, 5.0, 1.0);
            pace.frame(900.0, 900.0, 1.0);
            assert_eq!(pace.share(), 1.0, "{painter:?}");
        }
    }

    #[test]
    fn the_gpus_picture_grows_back() {
        let mut pace = Pace::new(Painter::Gpu);
        // The computer was busy for a while.
        play(&mut pace, 5.0, 70.0, 1.0);
        assert!(pace.share() < 1.0);
        play(&mut pace, 120.0, 16.0, 1.0);
        assert_eq!(pace.share(), 1.0);
    }

    #[test]
    fn a_gpu_that_cant_tries_ever_less_often() {
        let mut pace = Pace::new(Painter::Gpu);
        let (mut time, mut tries, mut last) = (0.0, Vec::new(), 1.0);
        while time < 600e3 {
            // Too much at the full size alone.
            let passed = if pace.share() == 1.0 { 60.0 } else { 17.0 };
            pace.frame(passed, passed, 1.0);
            time += passed;
            if pace.share() == 1.0 && last < 1.0 {
                tries.push(time);
            }
            last = pace.share();
        }
        assert!((3..=8).contains(&tries.len()), "{tries:?}");
        assert!(tries.windows(3).all(|t| t[2] - t[1] > 1.5 * (t[1] - t[0])), "{tries:?}");
    }
}
