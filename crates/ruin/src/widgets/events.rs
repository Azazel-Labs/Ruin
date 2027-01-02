//! Handlers by the kind of event, for `ui!`'s `on:` attributes, the pointer coming and going, and CSS lengths
//! written as Rust values for `style:` declarations.

use std::fmt;

use crate::document::{Document, ElementState, Event, EventKind, NodeId};

use crate::widgets::{Reply, Ui};

/// Which events an [`Ui::on_event`] handler takes: `ui!` writes them `on:press`, `on:key` and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum On {
    /// [`EventKind::Press`]: `on:press`.
    Press,
    /// [`EventKind::Release`]: `on:release`.
    Release,
    /// [`EventKind::Drag`]: `on:drag`.
    Drag,
    /// [`EventKind::Clicked`]: `on:click`.
    Click,
    /// [`EventKind::Key`]: `on:key`.
    Key,
    /// [`EventKind::Keyboard`]: `on:keyboard`.
    Keyboard,
    /// [`EventKind::Text`]: `on:text`.
    Text,
    /// [`EventKind::Focused`]: `on:focus`.
    Focus,
    /// [`EventKind::Edited`]: `on:edit`.
    Edit,
    /// [`EventKind::Submitted`]: `on:submit`.
    Submit,
    /// [`EventKind::ContextMenu`]: `on:contextmenu`.
    ContextMenu,
    /// [`EventKind::Wheel`]: `on:wheel`.
    Wheel,
    /// [`EventKind::DragStart`]: `on:dragstart`.
    DragStart,
    /// [`EventKind::DragEnter`]: `on:dragenter`.
    DragEnter,
    /// [`EventKind::DragLeave`]: `on:dragleave`.
    DragLeave,
    /// [`EventKind::Drop`]: `on:drop`.
    Drop,
    /// [`EventKind::DragEnd`]: `on:dragend`.
    DragEnd,
    /// [`EventKind::Custom`] with this name, raised by [`Document::emit`]: `on:knob-change`.
    Custom(&'static str),
}

impl On {
    /// Whether `kind` is one of these events.
    pub fn takes(self, kind: &EventKind) -> bool {
        matches!(
            (self, kind),
            (On::Press, EventKind::Press { .. })
                | (On::Release, EventKind::Release)
                | (On::Drag, EventKind::Drag { .. })
                | (On::Click, EventKind::Clicked { .. })
                | (On::Keyboard, EventKind::Keyboard { .. })
                | (On::Key, EventKind::Key { .. })
                | (On::Text, EventKind::Text { .. })
                | (On::Focus, EventKind::Focused)
                | (On::Edit, EventKind::Edited)
                | (On::Submit, EventKind::Submitted)
                | (On::ContextMenu, EventKind::ContextMenu { .. })
                | (On::Wheel, EventKind::Wheel { .. })
                | (On::DragStart, EventKind::DragStart)
                | (On::DragEnter, EventKind::DragEnter)
                | (On::DragLeave, EventKind::DragLeave)
                | (On::Drop, EventKind::Drop { .. })
                | (On::DragEnd, EventKind::DragEnd { .. })
        ) || matches!((self, kind), (On::Custom(want), EventKind::Custom { name, .. }) if **name == *want)
    }
}

impl Ui {
    /// Runs `handler` for each event of kind `on` that comes to element `node`, or up to it from an element in
    /// it, and stops the event there.
    pub fn on_event(&mut self, node: NodeId, on: On, mut handler: impl FnMut(&mut Document, &Event) + 'static) {
        self.on(node, move |doc, e| {
            if on.takes(&e.kind) {
                handler(doc, e);
                Reply::Handled
            } else {
                Reply::Unhandled
            }
        });
    }

    /// Runs `hover` with `true` when a pointer comes onto element `node` (or onto an element in it) and with
    /// `false` when the last one leaves, as `:hover` comes and goes, at the update after it did.
    pub fn on_hover(&mut self, doc: &Document, node: NodeId, mut hover: impl FnMut(&mut Document, bool) + 'static) {
        let mut over = hovered(doc, node);
        self.tick(move |doc| {
            let now = hovered(doc, node);
            if now != over {
                over = now;
                hover(doc, now);
            }
        });
    }
}

fn hovered(doc: &Document, node: NodeId) -> bool {
    doc.tree()
        .get(node)
        .is_some_and(|n| n.state.contains(ElementState::HOVER))
}

/// A CSS length or angle, written as Rust: `px(12.0)` shows as `12px`, for a `style:` declaration of `ui!`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length {
    pub value: f32,
    pub unit: &'static str,
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.value, self.unit)
    }
}

/// `value` pixels: `12px`.
pub fn px(value: f32) -> Length {
    Length { value, unit: "px" }
}

/// `value` percent: `50%`.
pub fn percent(value: f32) -> Length {
    Length { value, unit: "%" }
}

/// `value` times the font's size: `1.5em`.
pub fn em(value: f32) -> Length {
    Length { value, unit: "em" }
}

/// `value` times the root's font size: `2rem`.
pub fn rem(value: f32) -> Length {
    Length { value, unit: "rem" }
}

/// `value` hundredths of the viewport's width: `10vw`.
pub fn vw(value: f32) -> Length {
    Length { value, unit: "vw" }
}

/// `value` hundredths of the viewport's height: `10vh`.
pub fn vh(value: f32) -> Length {
    Length { value, unit: "vh" }
}

/// `value` degrees: `45deg`.
pub fn deg(value: f32) -> Length {
    Length { value, unit: "deg" }
}
