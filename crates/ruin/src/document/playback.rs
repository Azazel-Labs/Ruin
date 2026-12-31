//! Playing `lottie` elements one by one: pausing, seeking, speed, and stretches of frames or markers.

use super::*;
use crate::Change;
use crate::paint::lottie::{Playback, Repeat};

impl Document {
    /// Changes how `node` plays its animation to what `f` makes of it, from the animation, how it plays now, the
    /// clock's time and whether it loops; repaints it when its frame moves. Returns false, changing nothing, when
    /// `node` isn't a `lottie` element playing a loaded animation.
    fn replay(&mut self, node: NodeId, f: impl FnOnce(&Animation, Playback, f64, Repeat) -> Playback) -> bool {
        let time = self.media.time;
        let Some(p) = self.media.playing.get_mut(&node) else {
            return false;
        };
        let was = p.playback.frame(&p.animation, time, p.repeat);
        p.playback = f(&p.animation, p.playback, time, p.repeat);
        if p.playback.frame(&p.animation, time, p.repeat) != was {
            self.svgs_changed.push(node);
        }
        true
    }

    /// Pauses `node`'s animation on the frame it shows. Returns false when `node` plays no animation (a `lottie`
    /// element whose animation isn't loaded, or another element).
    pub fn pause_lottie(&mut self, node: NodeId) -> bool {
        self.replay(node, |a, p, t, repeat| Playback {
            paused: true,
            ..p.from_now(a, t, repeat)
        })
    }

    /// Plays `node`'s animation on from the frame it shows, or from the start of what it plays when it has
    /// finished (the end, playing backwards).
    pub fn play_lottie(&mut self, node: NodeId) -> bool {
        self.replay(node, |a, p, t, repeat| {
            let mut p = Playback {
                paused: false,
                ..p.from_now(a, t, repeat)
            };
            if !p.moving(a, t, repeat) {
                p.at = if p.speed < 0.0 { p.range(a).1 } else { 0.0 };
            }
            p
        })
    }

    /// Shows frame `frame` of `node`'s animation (in the file's frames), playing on from it unless paused.
    pub fn seek_lottie(&mut self, node: NodeId, frame: f32) -> bool {
        self.replay(node, |a, p, t, _| Playback {
            at: f64::from(frame - p.range(a).0),
            since: t,
            ..p
        })
    }

    /// Plays `node`'s animation `speed` times as fast as its file says, from the frame it shows: 0 holds it, and
    /// a negative speed plays it backwards. Fails when `node` plays no animation.
    pub fn set_lottie_speed(&mut self, node: NodeId, speed: f64) -> Change {
        let speed = if speed.is_finite() { speed } else { 0.0 };
        let Some(before) = self.media.playing.get(&node).map(|p| p.playback.speed) else {
            return Change::Failed(self.why_not(node));
        };
        self.replay(node, |a, p, t, repeat| Playback {
            speed,
            ..p.from_now(a, t, repeat)
        });
        Change::when(before != speed)
    }

    /// Plays frames `from` up to `to` of `node`'s animation (in the file's frames), from the first (from the last,
    /// playing backwards), looping or holding the last as the element says; `None` plays the whole timeline
    /// again.
    pub fn play_lottie_segment(&mut self, node: NodeId, segment: Option<[f32; 2]>) -> bool {
        let segment = segment.map(|[a, b]| [a.min(b), a.max(b)]);
        self.replay(node, |a, p, t, _| {
            let mut p = Playback {
                segment,
                since: t,
                paused: false,
                ..p
            };
            p.at = if p.speed < 0.0 { p.range(a).1 } else { 0.0 };
            p
        })
    }

    /// Plays the stretch of `node`'s animation its marker `name` marks, as [`Document::play_lottie_segment`] does.
    /// Returns false when the animation has no such marker.
    pub fn play_lottie_marker(&mut self, node: NodeId, name: &str) -> bool {
        let Some(m) = self.media.playing.get(&node).and_then(|p| p.animation.marker(name)) else {
            return false;
        };
        let segment = [m.start, m.start + m.duration];
        self.play_lottie_segment(node, Some(segment))
    }

    /// How `node` plays its animation, and the frame it shows, when it plays one.
    pub fn lottie_playback(&self, node: NodeId) -> Option<(Playback, f32)> {
        let p = self.media.playing.get(&node)?;
        Some((p.playback, p.playback.frame(&p.animation, self.media.time, p.repeat)))
    }
}
