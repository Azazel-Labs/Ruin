//! What happened in a page, in words: input's outcomes, and animations and transitions.

use crate::document::{EventKind, TraceEvent, TraceRecord};

/// What `record` says happened: its frame and time, what it was, and the element as it was called then.
pub(crate) fn text(record: &TraceRecord) -> String {
    let what = match &record.event {
        TraceEvent::Input(e) => format!("user {} {}", e.user.number(), describe(&e.kind)),
        TraceEvent::Animation(e) => format!("animation {:?} {} {:?} ({:.3}s)", e.kind, e.name, e.pseudo, e.elapsed),
        TraceEvent::Transition(e) => {
            format!(
                "transition {:?} {} {:?} ({:.3}s)",
                e.kind, e.property, e.pseudo, e.elapsed
            )
        }
    };
    let shortened = if record.truncated { " [shortened]" } else { "" };
    format!(
        "frame {} @ {:.3}s {what} \u{2014} {}{shortened}",
        record.frame, record.time, record.selector
    )
}

fn describe(kind: &EventKind) -> String {
    match kind {
        EventKind::Text { text, .. } => format!("Text {text:?}"),
        EventKind::TouchAdjusted { x, y } => format!("TouchAdjusted from ({x:.1}, {y:.1})"),
        other => format!("{other:?}"),
    }
}
