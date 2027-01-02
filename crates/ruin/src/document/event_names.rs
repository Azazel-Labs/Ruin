//! What the kinds of [`Event`](super::Event) are called: in markup, in scripts, and wherever else an event is named.

use super::EventKind;

/// The names of events, one for each kind of [`Event`](super::Event) that Ruin raises itself.
pub const EVENTS: &[&str] = &[
    "activated",
    "edited",
    "submitted",
    "focused",
    "press",
    "touch-adjusted",
    "drag",
    "release",
    "clicked",
    "drag-start",
    "drag-enter",
    "drag-leave",
    "drop",
    "drag-end",
    "key",
    "keyboard",
    "text",
    "context-menu",
    "wheel",
    "gesture",
    "scene",
    "nav-blocked",
    "toggle",
    "cancel",
    "close",
];

/// Whether an event can be called `name`: one of [`EVENTS`], or the name of an event of the app's own
/// ([`Document::emit`](super::Document::emit)): one with a hyphen in it and no whitespace.
pub fn is_event_name(name: &str) -> bool {
    EVENTS.contains(&name) || (name.contains('-') && !name.chars().any(char::is_whitespace))
}

/// An event's name: one of [`EVENTS`], or the name an event of the app's own was raised with.
pub fn event_name(kind: &EventKind) -> &str {
    match kind {
        EventKind::Custom { name, .. } => name,
        EventKind::Activated => "activated",
        EventKind::Edited => "edited",
        EventKind::Submitted => "submitted",
        EventKind::Focused => "focused",
        EventKind::Press { .. } => "press",
        EventKind::TouchAdjusted { .. } => "touch-adjusted",
        EventKind::Drag { .. } => "drag",
        EventKind::Release => "release",
        EventKind::Clicked { .. } => "clicked",
        EventKind::DragStart => "drag-start",
        EventKind::DragEnter => "drag-enter",
        EventKind::DragLeave => "drag-leave",
        EventKind::Drop { .. } => "drop",
        EventKind::DragEnd { .. } => "drag-end",
        EventKind::Key { .. } => "key",
        EventKind::Keyboard { .. } => "keyboard",
        EventKind::Text { .. } => "text",
        EventKind::ContextMenu { .. } => "context-menu",
        EventKind::Wheel { .. } => "wheel",
        EventKind::Gesture(_) => "gesture",
        EventKind::Scene { .. } => "scene",
        EventKind::NavBlocked { .. } => "nav-blocked",
        EventKind::Toggle { .. } => "toggle",
        EventKind::Cancel => "cancel",
        EventKind::Close => "close",
    }
}
