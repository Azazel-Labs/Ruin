//! What a [`SLIDER`](crate::components::SLIDER)'s keys do, and what it says to a screen reader: the same whichever
//! way it was written. They follow the ARIA patterns' slider.

use std::fmt::Write as _;

use crate::document::focus::NavKeys;
use crate::document::{Document, Key, NodeId, User};

/// How many steps an arrow key's range is cut in.
const STEPS: f64 = 100.0;
/// The steps Page Up and Page Down take.
const PAGE: f64 = 10.0;

/// What `key` sets a slider at `value` to, in the range `lo` to `hi`: Right and Up a hundredth of the range more,
/// Left and Down one less (Left and Right the other way round where it's written right to left, with `rtl`), Page Up
/// and Page Down a tenth, Home and End its ends. From between two steps it goes to the next one, so it's at round
/// amounts whatever a drag left it at. `None` for another key, or a range with nothing in it.
fn step(key: Key, value: f32, (lo, hi): (f32, f32), rtl: bool) -> Option<f32> {
    if !(hi > lo && (hi - lo).is_finite()) {
        return None;
    }
    let by = match key {
        Key::Up => 1.0,
        Key::Down => -1.0,
        Key::Right | Key::Left if (key == Key::Right) != rtl => 1.0,
        Key::Right | Key::Left => -1.0,
        Key::PageUp => PAGE,
        Key::PageDown => -PAGE,
        Key::Home => return Some(lo),
        Key::End => return Some(hi),
        _ => return None,
    };
    let (from, span) = (f64::from(lo), f64::from(hi) - f64::from(lo));
    let at = if value.is_finite() {
        (f64::from(value) - from) / span * STEPS
    } else {
        0.0
    };
    // An f32 is a little off the step it was set to.
    let at = if (at - at.round()).abs() < 1e-3 {
        at.round()
    } else if by > 0.0 {
        at.floor()
    } else {
        at.ceil()
    };
    let to = (at + by).clamp(0.0, STEPS);
    Some(((from + span * to / STEPS) as f32).clamp(lo, hi))
}

/// `user`'s `key` on the focused `track` of a slider at `value`: what it sets it to, if anything. Where the page
/// around it is a pad's (`navkeys="dpad"`), Up and Down move the focus on, as they do off a range input.
pub(crate) fn key(
    doc: &mut Document,
    user: User,
    track: NodeId,
    key: Key,
    value: f32,
    range: (f32, f32),
) -> Option<f32> {
    if matches!(key, Key::Up | Key::Down) && passes(doc, track) {
        doc.focus_toward(user, key);
        return None;
    }
    let rtl = doc.reads_rtl(track);
    step(key, value, range, rtl).filter(|v| *v != value)
}

/// Whether what `node` is in, over its own `navkeys="app"`, has a pad's Up and Down move the focus.
pub(crate) fn passes(doc: &Document, node: NodeId) -> bool {
    let around = doc.tree().get(node).and_then(|n| n.parent());
    around.is_some_and(|n| doc.nav_keys(n) == NavKeys::Dpad)
}

/// Has slider `track` say its range, and that it's at `value`, written as `shown`.
pub(crate) fn describe(doc: &mut Document, track: NodeId, value: f32, (lo, hi): (f32, f32), shown: &str) {
    let mut buf = String::new();
    for (name, v) in [("aria-valuemin", lo), ("aria-valuemax", hi), ("aria-valuenow", value)] {
        buf.clear();
        _ = write!(buf, "{v}");
        doc.set_attr(track, name, Some(&buf));
    }
    doc.set_attr(track, "aria-valuetext", Some(shown));
}

/// Names control `node` by the text of the label beside it: not at all when that's left out.
pub(crate) fn name(doc: &mut Document, node: NodeId, label: &str) {
    doc.set_attr(node, "aria-label", (!label.is_empty()).then_some(label));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_step_through_the_range() {
        let r = (0.0, 1.0);
        assert_eq!(step(Key::Right, 0.5, r, false), Some(0.51));
        assert_eq!(step(Key::Up, 0.5, r, false), Some(0.51));
        assert_eq!(step(Key::Left, 0.5, r, false), Some(0.49));
        assert_eq!(step(Key::Down, 0.5, r, false), Some(0.49));
        assert_eq!(step(Key::PageUp, 0.5, r, false), Some(0.6));
        assert_eq!(step(Key::PageDown, 0.05, r, false), Some(0.0));
        assert_eq!(step(Key::Home, 0.5, (-3.0, 9.0), false), Some(-3.0));
        assert_eq!(step(Key::End, 0.5, (-3.0, 9.0), false), Some(9.0));
        assert_eq!(step(Key::Right, 1.0, r, false), Some(1.0));
        assert_eq!(step(Key::Tab, 0.5, r, false), None);
        // From between two steps, to the next either way.
        assert_eq!(step(Key::Right, 0.503, r, false), Some(0.51));
        assert_eq!(step(Key::Left, 0.503, r, false), Some(0.5));
        // Out of the range, or not a number.
        assert_eq!(step(Key::Right, 7.0, r, false), Some(1.0));
        assert_eq!(step(Key::Right, f32::NAN, r, false), Some(0.01));
        assert_eq!(step(Key::Right, 1.0, (1.0, 1.0), false), None);
        assert_eq!(step(Key::Right, 1.0, (2.0, 1.0), false), None);
    }

    #[test]
    fn a_hundred_steps_cross_it() {
        let mut v = -0.3;
        for i in 1..=100 {
            v = step(Key::Right, v, (-0.3, 0.7), false).unwrap();
            assert!((v - (i as f32 / 100.0 - 0.3)).abs() < 1e-6, "{i}: {v}");
        }
        assert_eq!(v, 0.7);
    }

    #[test]
    fn left_and_right_turn_round_right_to_left() {
        let r = (0.0, 100.0);
        assert_eq!(step(Key::Right, 50.0, r, true), Some(49.0));
        assert_eq!(step(Key::Left, 50.0, r, true), Some(51.0));
        assert_eq!(step(Key::Up, 50.0, r, true), Some(51.0));
        assert_eq!(step(Key::Home, 50.0, r, true), Some(0.0));
    }
}
