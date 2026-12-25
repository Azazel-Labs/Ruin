//! A keyboard context request belongs to focus, never to a stale pointer location.
use crate::document::{Document, Event, EventKind, KeyOutcome, User};
impl Document {
    pub(crate) fn keyboard_context_menu(&mut self, user: User) -> KeyOutcome {
        self.sync_focus_domain();
        let Some(node) = self.focused(user).filter(|&n| self.is_focusable(n)) else {
            return KeyOutcome::Ignored;
        };
        self.scroll_into_view(node);
        let Some(rect) = self.drawn_rect(node) else {
            return KeyOutcome::Ignored;
        };
        let Some(frame) = self.current() else {
            return KeyOutcome::Ignored;
        };
        let (x, y) = (rect.x, rect.bottom());
        if !x.is_finite() || !y.is_finite() {
            return KeyOutcome::Ignored;
        }
        // In the part of the page the window shows.
        let (sx, sy) = self.page_scroll();
        let (x, y) = (
            x.clamp(sx, sx + frame.viewport.width.max(0.0)),
            y.clamp(sy, sy + frame.viewport.height.max(0.0)),
        );
        if self.events.enabled() {
            self.emit_event(Event {
                user,
                node,
                kind: EventKind::ContextMenu { x, y, keyboard: true },
            });
        }
        self.key_edit_menu(user);
        KeyOutcome::Pressed
    }
}
#[cfg(test)]
mod tests;
