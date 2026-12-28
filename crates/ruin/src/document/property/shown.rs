//! Transitions of `display` and `visibility`, which run as `font-size`'s does: sampled into the cascade, so what's
//! leaving is styled, laid out and hit as what it was until it's gone (see [`crate::style::shown`]).

use super::*;
use crate::style::computed::Display;
use crate::style::shown::{DISPLAY, VISIBILITY};
use crate::style::transition::Timing;

/// The value track `t` gives its element at `time`; `None` once that's its own.
pub(super) fn at(t: &PropertyTrack, time: f64) -> Option<Value> {
    let is = |v: &Value, s: &str| matches!(v, Value::Raw(r) if **r == *s);
    let stays = match &*t.name {
        // Anything wins over `none`; of two others, each has half the way.
        DISPLAY => is(&t.to, "none") || t.progress(time) < 0.5,
        // `visible` wins over the others, whose own delay is still waited for.
        _ => is(&t.from, "visible") || time < t.start,
    };
    stays.then(|| t.from.clone())
}

/// Whether `name` is one of the two.
pub(super) fn is(name: &str) -> bool {
    matches!(name, DISPLAY | VISIBILITY)
}

/// Starts, turns or stops element `node`'s transitions of `display` and `visibility`, which was `was`.
pub(super) fn start(media: &mut Media, node: NodeId, was: &AnimatedValues, style: &ComputedStyle) {
    let was = &was.shown;
    let transitions = style.transitions.as_ref();
    let to = style.display_base().unwrap_or(style.display);
    set(
        media,
        node,
        DISPLAY,
        was.display_base.unwrap_or(was.display) != to,
        transitions.is_some_and(|t| t.covers_display()),
        // What wasn't drawn is at once.
        (was.display != to && was.display != Display::None)
            .then(|| Some((transitions?.of_display()?, was.display_text(), to.text())))
            .flatten(),
    );
    let to = style.visibility_base().unwrap_or(style.visibility);
    set(
        media,
        node,
        VISIBILITY,
        was.visibility_base.unwrap_or(was.visibility) != to,
        transitions.is_some_and(|t| t.covers_visibility()),
        (was.visibility != to)
            .then(|| Some((transitions?.of_visibility()?, was.visibility.text().into(), to.text())))
            .flatten(),
    );
}

/// Property `name`'s track of `node`: where its own value `changed`, the one to `run` (its timing, from what's drawn
/// and to what) or none; where it didn't, the one it had, while its transition still `covers` it.
fn set(
    media: &mut Media,
    node: NodeId,
    name: &str,
    changed: bool,
    covers: bool,
    run: Option<(Timing, Arc<str>, &'static str)>,
) {
    let at = media
        .properties
        .binary_search_by(|t| (t.node, &*t.name).cmp(&(node, name)));
    if !changed && covers {
        return;
    }
    let track = run.filter(|_| changed).map(|(tm, from, to)| PropertyTrack {
        node,
        name: Arc::from(name),
        from: Value::Raw(from),
        to: Value::Raw(Arc::from(to)),
        start: media.time + f64::from(tm.delay),
        duration: tm.duration,
        easing: tm.easing,
        told: None,
    });
    match (at, track) {
        (Ok(k), Some(t)) => media.properties[k] = t,
        (Err(k), Some(t)) => media.properties.insert(k, t),
        (Ok(k), None) => {
            media.properties.remove(k);
        }
        (Err(_), None) => {}
    }
}
