//! The narrator: what is said when. `../voice/lines.txt` lists the lines.

include!(concat!(env!("OUT_DIR"), "/voice.rs"));

use crate::film::{SCENES, start};
use crate::store::Source;

/// What the film's other sounds are turned down to while the narrator speaks: 9 dB less.
pub const UNDER: f32 = 0.355;

/// Bytes of a line's MP3 for each second of it: they're all 64 kbit/s.
const RATE: f64 = 8000.0;

/// One line, from `at` seconds into the film.
pub struct Line {
    pub at: f64,
    pub seconds: f64,
    pub mp3: Source,
}

impl Line {
    /// Whether `time` is in the line, or up to `after` seconds past its end.
    pub fn covers(&self, time: f64, after: f64) -> bool {
        (self.at..self.at + self.seconds + after).contains(&time)
    }
}

/// Every line, in the order they're said.
pub fn lines() -> Vec<Line> {
    let line = |&(scene, at, size, mp3): &(&str, f64, usize, Source)| {
        let scene = SCENES
            .iter()
            .position(|s| s.0 == scene)
            .expect("a line's scene is in the film");
        Line {
            at: start(scene) + at,
            seconds: size as f64 / RATE,
            mp3,
        }
    };
    LINES.iter().map(line).collect()
}

/// The line said at `time` that isn't here yet.
pub fn missing(lines: &[Line], time: f64) -> bool {
    let line = lines.get(from(lines, time));
    line.is_some_and(|l| l.at <= time && l.mp3.missing().is_some())
}

/// The line that's said at `time`, or else the next one: past the last, how many there are.
pub fn from(lines: &[Line], time: f64) -> usize {
    lines.partition_point(|l| l.at + l.seconds <= time)
}

/// Whether the other sounds are turned down at `time`: from a moment before a line until its end, and on through a short
/// gap to the next.
pub fn under(lines: &[Line], time: f64) -> bool {
    let next = from(lines, time);
    let Some(line) = lines.get(next) else { return false };
    let since = next
        .checked_sub(1)
        .map_or(0.0, |last| lines[last].at + lines[last].seconds);
    line.at - time < 0.15 || (next > 0 && line.at - since < 0.6)
}
