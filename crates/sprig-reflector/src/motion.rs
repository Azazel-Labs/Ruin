//! Live motion is separate from base-cascade replay and inactive while the panel is collapsed.
use sprig_document::{
    Document, NodeId,
    inspect::{MotionCapture, MotionReport},
};
use sprig_widgets::{Ui, Var, ui};
use std::fmt::{self, Write as _};

#[derive(Debug)]
pub(crate) struct MotionView {
    open: Var<bool>,
    refresh: Var<u64>,
    selected: Var<Option<NodeId>>,
    text: Var<String>,
    last: Option<(Option<NodeId>, u64, u64, u64)>,
    capture: Option<MotionCapture>,
}

impl MotionView {
    pub(crate) fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId, selected: Var<Option<NodeId>>) -> Self {
        let open = ui.var(false);
        let refresh = ui.var(0u64);
        let text = ui.var(String::new());
        ui! { ui, panel, root; [open, refresh, text]
            div.rf-motion {
                collapse("Motion", open) {
                    text("Live tracks at the page clock, from the last applied styles. Pending edits appear after update.")
                    button("Refresh motion") => refresh.update(|n| *n = n.wrapping_add(1))
                    pre.rf-props { text("{}", text.get()) }
                }
            }
        }
        Self {
            open,
            refresh,
            selected,
            text,
            last: None,
            capture: None,
        }
    }

    pub(crate) fn sync(&mut self, page: &Document, changed: bool) -> bool {
        if !self.open.peek() {
            self.last = None;
            self.capture = None;
            return false;
        }
        let selected = self.selected.peek();
        if self
            .capture
            .as_ref()
            .is_some_and(|capture| selected.is_none_or(|node| !capture.is_for(page, node)))
        {
            self.capture = None;
            self.last = None;
        }
        if self.capture.is_none() {
            self.capture = selected.and_then(|node| page.capture_motion(node));
        }
        let request = (
            selected,
            page.time().to_bits(),
            self.refresh.peek(),
            self.capture.as_ref().map_or(0, MotionCapture::revision),
        );
        if !changed && self.last == Some(request) {
            return false;
        }
        let mut text = match request.0 {
            None => "Select an element to inspect its motion.".to_owned(),
            Some(node) => page
                .inspect_motion(node)
                .map(|r| describe(page, &r))
                .unwrap_or_else(|| "Update the page first; the selected element must still exist.".to_owned()),
        };
        if let Some(history) = self.capture.as_ref().map(MotionCapture::snapshot) {
            triggers::describe(page, &history, &mut text);
        }
        self.text.set(text);
        self.last = Some(request);
        true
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
fn value(v: &impl fmt::Debug) -> String {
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

#[cfg(test)]
mod tests;
mod triggers;
