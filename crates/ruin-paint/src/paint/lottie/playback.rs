//! Markers, and how an element plays an animation by a clock: paused or not, at a speed, through a stretch of
//! frames.

use super::*;

/// A named stretch of an animation's timeline (`markers`), as a designer marks the parts a player picks from.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub name: String,
    /// Its first frame, and how many frames it lasts.
    pub start: f32,
    pub duration: f32,
}

/// How one element plays its animation by the document's clock: from where it was at a moment, at a speed,
/// paused or not, through a stretch of frames or the whole timeline. The default plays the whole timeline from
/// clock time zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playback {
    /// Where it was at clock time `since`, in frames from the stretch's start.
    pub at: f64,
    pub since: f64,
    /// How fast it plays: 1 at the file's frame rate; negative plays backwards.
    pub speed: f64,
    pub paused: bool,
    /// The stretch it plays: its first frame, and the frame after its last. The whole timeline when none.
    pub segment: Option<[f32; 2]>,
}

impl Default for Playback {
    fn default() -> Playback {
        Playback {
            at: 0.0,
            since: 0.0,
            speed: 1.0,
            paused: false,
            segment: None,
        }
    }
}

impl Playback {
    /// The stretch's first frame, and how many frames it lasts.
    pub fn range(&self, a: &Animation) -> (f32, f64) {
        let [from, to] = self.segment.unwrap_or([a.in_point, a.out_point]);
        (from, f64::from((to - from).max(0.0)))
    }

    /// How many frames into the stretch it is at clock time `time`, before looping or holding.
    fn position(&self, a: &Animation, time: f64) -> f64 {
        if self.paused {
            self.at
        } else {
            self.at + (time - self.since) * self.speed * f64::from(a.fps)
        }
    }

    /// Frames into the stretch at `time`, gone round for [`Repeat::Loop`], else held within it.
    fn kept(&self, a: &Animation, time: f64, repeat: Repeat) -> f64 {
        let (_, len) = self.range(a);
        let p = self.position(a, time);
        if repeat == Repeat::Loop && len > 0.0 {
            p.rem_euclid(len)
        } else {
            // Just before the end, so what ends there is still drawn.
            p.clamp(0.0, (len - 1e-3).max(0.0))
        }
    }

    /// The frame shown at clock time `time`.
    pub fn frame(&self, a: &Animation, time: f64, repeat: Repeat) -> f32 {
        if *self == Playback::default() {
            return a.frame_at(time, repeat);
        }
        self.range(a).0 + self.kept(a, time, repeat) as f32
    }

    /// Whether the frame shown still changes after `time`.
    pub fn moving(&self, a: &Animation, time: f64, repeat: Repeat) -> bool {
        let looping = repeat == Repeat::Loop;
        if *self == Playback::default() {
            return looping || time < a.duration();
        }
        if self.paused || self.speed == 0.0 {
            return false;
        }
        let (_, len) = self.range(a);
        let p = self.position(a, time);
        match (looping, self.speed > 0.0) {
            (true, _) => len > 0.0,
            (false, true) => p < len,
            (false, false) => p > 0.0,
        }
    }

    /// The same, playing on from where it is at `time`.
    pub fn from_now(&self, a: &Animation, time: f64, repeat: Repeat) -> Playback {
        Playback {
            at: self.kept(a, time, repeat),
            since: time,
            ..*self
        }
    }
}
