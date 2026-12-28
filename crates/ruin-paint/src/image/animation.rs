//! Animated files: when each frame shows, and the frames themselves, made one at a time.

use std::fmt;
use std::sync::Arc;

use pixelsmelt::Loader;

use super::{Error, Image};

/// An animated file (a GIF, WebP or PNG of several frames), kept as it came: when each of its frames shows.
/// [`Reel`] makes them.
pub struct Animation {
    file: Arc<[u8]>,
    /// When each frame ends, in seconds from the start of a round.
    ends: Box<[f64]>,
    /// How many rounds it plays, or `None` for ones without end.
    plays: Option<u32>,
    orientation: u8,
}

/// The most pixels a file may have to be played, 4096 by 2048. A small file can say that it's any size, and each of its
/// frames, however little it draws, is a whole picture to copy and to send to the GPU: past this, only the first shows.
pub(super) const MOST_PIXELS: u64 = 1 << 23;

/// How far short of a frame's time counts as there, in seconds: sums of times that aren't quite exact get there.
const SLACK: f64 = 1e-6;

impl Animation {
    /// How many frames it has.
    pub fn frames(&self) -> u32 {
        self.ends.len() as u32
    }

    /// How long one round of it takes, in seconds.
    pub fn duration(&self) -> f64 {
        self.ends.last().copied().unwrap_or(0.0)
    }

    /// How many times it plays before it stays on its last frame, or `None` when it goes on forever.
    pub fn plays(&self) -> Option<u32> {
        self.plays
    }

    /// The frame (from 0) that shows `t` seconds after it started, and when the next one does, on the same clock:
    /// infinity once it has ended.
    pub fn at(&self, t: f64) -> (u32, f64) {
        let round = self.duration();
        if round.is_nan() || round <= 0.0 {
            return (0, f64::INFINITY);
        }
        let last = self.frames() - 1;
        let t = t.max(0.0) + SLACK;
        let rounds = (t / round).floor();
        if self.plays.is_some_and(|n| rounds >= f64::from(n)) {
            return (last, f64::INFINITY);
        }
        let into = t - rounds * round;
        let frame = (self.ends.partition_point(|&end| end <= into) as u32).min(last);
        let ends = self.plays.is_some_and(|n| rounds + 1.0 >= f64::from(n)) && frame == last;
        let next = rounds * round + self.ends[frame as usize];
        (frame, if ends { f64::INFINITY } else { next })
    }

    /// When frame `frame` starts to show in the first round, in seconds.
    pub fn starts(&self, frame: u32) -> f64 {
        match frame.min(self.frames() - 1) {
            0 => 0.0,
            n => self.ends[n as usize - 1],
        }
    }
}

impl fmt::Debug for Animation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Animation")
            .field("frames", &self.frames())
            .field("duration", &self.duration())
            .field("plays", &self.plays)
            .finish_non_exhaustive()
    }
}

/// An [`Animation`]'s frames, made one at a time: it holds the picture it's drawing, never all of them.
#[derive(Debug)]
pub struct Reel {
    animation: Arc<Animation>,
    frames: pixelsmelt::Frames,
}

impl Reel {
    /// The frames of `animation`, from its first.
    pub fn new(animation: &Arc<Animation>) -> Result<Reel, Error> {
        let frames = Loader::new().frames(Arc::clone(&animation.file), "");
        Ok(Reel {
            animation: Arc::clone(animation),
            frames: frames.map_err(super::decode::error)?,
        })
    }

    /// The picture of frame `n`. Each is drawn over the one before, so the frame after the last asked for is quick, and
    /// any other takes drawing those between, or those from the start.
    pub fn frame(&mut self, n: u32) -> Result<Image, Error> {
        profiling::scope!("ruin decode frame");
        self.frames.seek(n);
        let one = match self.frames.next_frame() {
            Some(one) => one.map_err(super::decode::error)?.clone(),
            None => return Err(Error::Malformed("an animation has no such frame".into())),
        };
        let (info, pixels) = one.to_rgba8().into_parts();
        let image = Image::from_rgba8(info.shape.width, info.shape.height, pixels)?;
        Ok(image
            .with_orientation(self.animation.orientation)
            .with_animation(Arc::clone(&self.animation)))
    }

    /// How many frames it draws to give frame `n`, at most.
    pub fn work(&self, n: u32) -> u32 {
        let at = self.frames.position();
        if n >= at { n - at + 1 } else { n + 1 }
    }
}

/// The first frame of an animated file and what plays it, or `None` for a file that isn't one.
pub(super) fn open(bytes: &[u8]) -> Result<Option<Image>, Error> {
    let frames = Loader::new().frames(bytes, "").map_err(super::decode::error)?;
    let info = frames.info();
    let Some(times) = info.animation.as_ref().filter(|a| a.delays.len() > 1) else {
        return Ok(None);
    };
    let mut end = 0.0;
    let ends = times.delays.iter().map(|d| {
        end += d.as_secs_f64();
        end
    });
    let animation = Arc::new(Animation {
        ends: ends.collect(),
        plays: times.plays.map(|n| n.get()),
        orientation: info.orientation.clamp(1, 8),
        file: Arc::from(bytes),
    });
    Reel { animation, frames }.frame(0).map(Some)
}
