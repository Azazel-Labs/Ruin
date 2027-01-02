//! Several animations of one property on an element: the last named of those with an effect is drawn, so which it is
//! changes as they start and end. A property has one track, the drawn one's, and [`Overlap`] says how long that holds.
//! So it does for an animation that ended and has no track since: until the clock is set back to before its end.

use crate::dom::NodeId;
use crate::style::transition::{Animatable, Track};

/// The clock's times between which an element's tracks are of the right animations.
#[derive(Clone, Copy, Debug)]
pub(super) struct Overlap {
    pub node: NodeId,
    from: f64,
    until: f64,
}

impl Overlap {
    /// Whether the tracks chosen are still the right ones at `time` (which may have been set back).
    pub fn holds(&self, time: f64) -> bool {
        self.from <= time && time < self.until
    }

    /// Whether an animation starts or ends after `time`.
    pub fn pending(&self, time: f64) -> bool {
        self.until.is_finite() && time < self.until
    }

    /// Takes in an animation that has an effect during `span`, as seen from `time`.
    fn note(&mut self, span: (f64, f64), time: f64) {
        for at in [span.0, span.1].into_iter().filter(|t| t.is_finite()) {
            if at <= time {
                self.from = self.from.max(at);
            } else {
                self.until = self.until.min(at);
            }
        }
    }
}

/// Where `node`'s is in `overlaps`, or would go.
pub(super) fn find(overlaps: &[Overlap], node: NodeId) -> Result<usize, usize> {
    overlaps.binary_search_by(|o| o.node.cmp(&node))
}

/// Notes that a track of `node`'s went as its animation ended, `at` this time.
pub(super) fn ended(overlaps: &mut Vec<Overlap>, node: NodeId, at: f64) {
    match find(overlaps, node) {
        Ok(k) => overlaps[k].from = overlaps[k].from.max(at),
        Err(k) => overlaps.insert(
            k,
            Overlap {
                node,
                from: at,
                until: f64::INFINITY,
            },
        ),
    }
}

/// The tracks an element's style asks for, one a property, as its animations are gone through in order.
pub(super) struct Wanted {
    time: f64,
    tracks: Vec<Track>,
    /// When each track's animation has an effect.
    spans: Vec<(f64, f64)>,
    overlap: Overlap,
    overlaps: bool,
}

impl Wanted {
    pub fn new(node: NodeId, time: f64) -> Self {
        Self {
            time,
            tracks: Vec::new(),
            spans: Vec::new(),
            overlap: Overlap {
                node,
                from: f64::NEG_INFINITY,
                until: f64::INFINITY,
            },
            overlaps: false,
        }
    }

    fn effective(&self, span: (f64, f64)) -> bool {
        span.0 <= self.time && self.time < span.1
    }

    /// Whether the next animation, of `property` among others and with an effect during `span`, is drawn rather than
    /// the one before it, if there is one.
    pub fn takes(&mut self, property: Animatable, span: (f64, f64)) -> bool {
        let Some(k) = self.tracks.iter().position(|t| t.property == property) else {
            return true;
        };
        let before = self.spans[k];
        self.overlaps = true;
        self.overlap.note(before, self.time);
        self.overlap.note(span, self.time);
        self.effective(span) || !self.effective(before)
    }

    /// Puts `track` in, in place of an earlier animation's of its property.
    pub fn put(&mut self, track: Track, span: (f64, f64)) {
        match self.tracks.iter().position(|t| t.property == track.property) {
            Some(k) => (self.tracks[k], self.spans[k]) = (track, span),
            None => {
                self.tracks.push(track);
                self.spans.push(span);
            }
        }
    }

    /// Leaves out an animation that ended `at` this time and has no effect since.
    pub fn ended(&mut self, at: f64) {
        self.overlaps = true;
        self.overlap.from = self.overlap.from.max(at);
    }

    /// The tracks, and how long they hold where animations overlapped.
    pub fn done(self) -> (Vec<Track>, Option<Overlap>) {
        (self.tracks, self.overlaps.then_some(self.overlap))
    }
}
