//! What moves an element now, in words, and what started its transitions.

use std::fmt::{self, Write as _};

use crate::document::inspect::{MotionCapture, MotionReport};
use crate::document::{Document, NodeId};

mod triggers;

/// The motion of one element at a time: its transitions' history is kept from when it's first looked at.
#[derive(Debug, Default)]
pub(crate) struct Motion {
    pub(crate) capture: Option<MotionCapture>,
}

impl Motion {
    /// Looks at `node` of `page` from now on. Returns whether that's another than before.
    pub(crate) fn look_at(&mut self, page: &Document, node: Option<NodeId>) -> bool {
        let is_for = |c: &MotionCapture| node.is_some_and(|n| c.is_for(page, n));
        let another = self.capture.as_ref().is_some_and(|c| !is_for(c));
        if another {
            self.capture = None;
        }
        if self.capture.is_none() {
            self.capture = node.and_then(|n| page.capture_motion(n));
        }
        another
    }

    /// How often its history changed.
    #[cfg(feature = "reflector")]
    pub(crate) fn revision(&self) -> u64 {
        self.capture.as_ref().map_or(0, MotionCapture::revision)
    }

    /// What moves `node`, and what its transitions were started by.
    pub(crate) fn text(&self, page: &Document, node: NodeId) -> String {
        let mut text = page.inspect_motion(node).map_or_else(
            || "Update the page first; the selected element must still exist.".to_owned(),
            |r| describe(page, &r),
        );
        if let Some(history) = self.capture.as_ref().map(MotionCapture::snapshot) {
            triggers::describe(page, &history, &mut text);
        }
        text
    }
}

/// Bound debug output during formatting, not after allocating an entire long easing/shape value.
struct Limited {
    text: String,
    left: usize,
    clipped: bool,
}
impl fmt::Write for Limited {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            if self.left == 0 {
                self.clipped = true;
                return Err(fmt::Error);
            }
            self.left -= 1;
            self.text.push(c);
        }
        Ok(())
    }
}
pub(crate) fn value(v: &impl fmt::Debug) -> String {
    let mut out = Limited {
        text: String::new(),
        left: 180,
        clipped: false,
    };
    let _ = write!(out, "{v:?}");
    if out.clipped {
        out.text.push('…');
    }
    out.text
}

fn describe(page: &Document, report: &MotionReport) -> String {
    let mut out = format!(
        "Clock {:.3}s · {} {:?}\n",
        report.time,
        super::clip(&page.selector(report.owner), 100),
        report.pseudo
    );
    let _ = writeln!(
        out,
        "{} named clocks · {} property tracks · {} effect ramps\n",
        report.animations.len(),
        report.tracks.len(),
        report.effects.len()
    );
    for a in report.animations.iter().take(200) {
        let t = &a.timing;
        let _ = writeln!(
            out,
            "Animation {} · {:?}{}",
            super::clip(&a.name, 100),
            a.phase,
            if t.paused { " · paused" } else { "" }
        );
        let _ = writeln!(
            out,
            "  elapsed {:.3}s · start {:.3}s · duration {:.3}s · delay {:.3}s",
            a.elapsed, a.start, t.duration, t.delay
        );
        let _ = writeln!(
            out,
            "  iterations {} · {:?} · fill {:?} · {}",
            t.iterations,
            t.direction,
            t.fill,
            value(&t.easing)
        );
        if let Some(source) = &a.source {
            let src = page.sources().get(source.source);
            let (line, column) = src.line_col(source.span.start);
            let _ = writeln!(out, "  @keyframes {}:{line}:{column}", super::clip(&src.name, 120));
            let raw = src
                .text
                .get(source.span.start as usize..source.span.end as usize)
                .unwrap_or_default();
            let _ = writeln!(out, "  {}", super::clip(raw, 220));
            let _ = writeln!(out, "  {} authored keyframe entries", source.frames.len());
        }
        if !report
            .tracks
            .iter()
            .any(|t| t.track.animation.as_ref().is_some_and(|track| track.name == a.name))
        {
            out.push_str("  No retained property tracks with this name (inactive, overridden or no applicable resolved values).\n");
        }
        out.push('\n');
    }
    for sample in report.tracks.iter().take(200) {
        let t = &sample.track;
        let _ = writeln!(
            out,
            "{} {} · sample {}",
            if t.animation.is_some() {
                "Keyframes"
            } else {
                "Transition"
            },
            t.property.name(),
            value(&sample.sampled)
        );
        let _ = writeln!(
            out,
            "  start {:.3}s · duration {:.3}s · progress {}",
            t.start,
            t.duration,
            value(&sample.progress)
        );
        if let Some(a) = &t.animation {
            let _ = writeln!(out, "  {} · underlying {}", super::clip(&a.name, 100), value(&t.to));
            for s in a.stops.iter().take(16) {
                let _ = writeln!(
                    out,
                    "  {:.1}% → {} · {}",
                    s.offset * 100.0,
                    value(&s.value),
                    value(&s.easing)
                );
            }
            if a.stops.len() > 16 {
                let _ = writeln!(
                    out,
                    "  Showing 16 of {} stops; the report API returns all.",
                    a.stops.len()
                );
            }
        } else {
            let _ = writeln!(out, "  {} → {} · {}", value(&t.from), value(&t.to), value(&t.easing));
        }
        out.push('\n');
    }
    for e in report.effects.iter().take(200) {
        let r = &e.ramp;
        let _ = writeln!(
            out,
            "Effect {} · sample {}",
            super::clip(&r.property, 100),
            value(&e.sampled)
        );
        let _ = writeln!(
            out,
            "  {} → {} · start {:.3}s · duration {:.3}s · {}",
            value(&r.ramp.from),
            value(&r.to),
            r.ramp.start,
            r.ramp.duration,
            value(&r.ramp.easing)
        );
    }
    if report
        .animations
        .len()
        .max(report.tracks.len())
        .max(report.effects.len())
        > 200
    {
        out.push_str("Showing up to 200 entries of each kind. The report API returns all.\n");
    }
    out.push_str("\nSamples are retained document values. Inherited paint consumers and final transforms/compositing are separate from this view.\n");
    out
}
