use super::*;
use crate::document::{
    CascadeReport, DeclarationSite,
    inspect::{MotionTriggerSnapshot, TransitionSource},
};

pub(super) fn describe(page: &Document, history: &MotionTriggerSnapshot, out: &mut String) {
    out.push_str("\nTransition declaration history (captured while this selection's Motion view is open)\n");
    if !history.baseline_ready {
        out.push_str("Waiting for an applied update to establish the before-style baseline.\n");
    }
    if history.records.is_empty() {
        out.push_str("No new transitions captured. Existing tracks are not backfilled from current declarations.\n");
    }
    for trigger in history.records.iter().rev().take(8) {
        let property = trigger.transition.property();
        let _ = writeln!(out, "{:.3}s · {}", trigger.time, super::super::clip(property, 100));
        let (from, to, start, duration) = match &trigger.transition {
            TransitionSource::Paint(track) => (value(&track.from), value(&track.to), track.start, track.duration),
            TransitionSource::Effect(ramp) => (
                value(&ramp.ramp.from),
                value(&ramp.to),
                ramp.ramp.start,
                ramp.ramp.duration,
            ),
        };
        let _ = writeln!(
            out,
            "  Retained endpoints {from} → {to}; start {start:.3}s, duration {duration:.3}s"
        );
        if let Some(before) = &trigger.before {
            source(page, before, property, "  Before", out);
        } else {
            out.push_str("  Before source was not captured.\n");
        }
        source(page, &trigger.after, property, "  After", out);
        for name in [
            "transition-property",
            "transition-duration",
            "transition-delay",
            "transition-timing-function",
            "transition-behavior",
        ] {
            source(page, &trigger.after, name, "  Timing", out);
        }
    }
    if history.records.len() > 8 || history.discarded != 0 {
        let _ = writeln!(
            out,
            "Showing latest {} of {} retained triggers; {} older records discarded.",
            history.records.len().min(8),
            history.records.len(),
            history.discarded
        );
    }
    out.push_str("These are captured base declarations, not mutation call sites or variable/relative-unit dependency traces. Retained endpoints include interruption sampling.\n");
}

fn source(page: &Document, report: &CascadeReport, name: &str, label: &str, out: &mut String) {
    let Some(path) = report.property(name) else { return };
    let _ = writeln!(
        out,
        "{label} {}{}",
        super::super::clip(name, 100),
        if path.initial { " · initial/default" } else { "" }
    );
    for step in path.steps.iter().take(8) {
        let Some(declaration) = step.declaration.and_then(|i| report.declarations.get(i)) else {
            continue;
        };
        let _ = writeln!(
            out,
            "    {:?} {:?} {:?}{} · {}",
            step.target,
            step.source,
            declaration.origin,
            if declaration.important { " !important" } else { "" },
            value(&declaration.resolved)
        );
        match &declaration.site {
            DeclarationSite::Sheet {
                source, span, layer, ..
            } => {
                let _ = writeln!(
                    out,
                    "    layer {} · specificity {:?}",
                    value(layer),
                    declaration.specificity
                );
                let source = page.sources().get(*source);
                let (line, column) = source.line_col(span.start);
                let raw = source
                    .text
                    .get(span.start as usize..span.end as usize)
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "    {}:{line}:{column} · {}",
                    super::super::clip(&source.name, 120),
                    super::super::clip(raw, 180)
                );
            }
            DeclarationSite::Inline => {
                out.push_str("    Inline value at capture (not original markup).\n");
            }
            DeclarationSite::Set => {
                out.push_str("    Set by the program (Document::set_style).\n");
            }
            DeclarationSite::Presentation => {
                out.push_str("    Presentation hint at capture.\n");
            }
        }
    }
    if path.steps.len() > 8 {
        out.push_str("    Further inheritance steps omitted from this view.\n");
    }
}
