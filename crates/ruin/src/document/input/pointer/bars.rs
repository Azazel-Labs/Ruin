//! Scrollbars under a mouse or pen: where they are, a press on one, and a drag of its thumb.

use super::{BUTTON, Drag, PAGE};
use crate::document::input::Response;
use crate::document::{Document, NodeId};
use crate::style::computed::BarBox;

impl Document {
    /// Scroll container `node`'s scrollbars where they are on the page, as [`ruin::paint::scrollbars`] has them.
    pub(crate) fn scrollbars_of(&self, node: NodeId) -> [Option<crate::paint::Scrollbar>; 2] {
        let Some(&range) = self.media.scroll_range.get(&node) else {
            return [None, None];
        };
        let Some((frame, _)) = self.current.as_ref() else {
            return [None, None];
        };
        let (Some(style), Some(b), Some(rect)) = (
            frame.styles.get(node),
            frame.layout.box_of(node),
            self.element_rect(node),
        ) else {
            return [None, None];
        };
        if style.visibility != crate::style::computed::Visibility::Visible {
            return [None, None];
        }
        let mut padding = b.padding_box();
        padding.x += rect.x - b.rect.x;
        padding.y += rect.y - b.rect.y;
        crate::paint::scrollbars(padding, self.media.scroll_offset(node), range, style)
    }

    /// A mouse or pen pressing on a scrollbar at `at`: on its thumb, it drags it (track `i`); on its lane, it
    /// pages toward where it's pressed.
    pub(super) fn press_scrollbar(
        &mut self,
        i: usize,
        node: NodeId,
        bar: crate::paint::Scrollbar,
        at: (f32, f32),
    ) -> Response {
        let (p, start, len) = if bar.vertical {
            (at.1, bar.thumb.y, bar.thumb.h)
        } else {
            (at.0, bar.thumb.x, bar.thumb.w)
        };
        if let Some(part) = self.web_bar_part(node, &bar, at) {
            let user = self.input.pointers.tracks[i].user;
            let pressed = crate::paint::WebBarUse {
                node,
                vertical: bar.vertical,
                part,
                pressed: true,
            };
            self.use_web_bar(user, Some(pressed));
            let by = match part {
                BarBox::StartButton => -BUTTON,
                BarBox::EndButton => BUTTON,
                _ => 0.0,
            };
            if by != 0.0 {
                self.scroll_by(node, if bar.vertical { (0.0, by) } else { (by, 0.0) });
                self.input.pointers.tracks[i].drag = Drag::Done;
                return Response::over(true);
            }
        }
        if (start..start + len).contains(&p) {
            let t = &mut self.input.pointers.tracks[i];
            t.drag = Drag::Thumb(node, bar.vertical);
            t.grab = p - start;
            self.use_bar(node);
        } else if self.is_page(node) {
            self.input.pointers.tracks[i].drag = Drag::Done;
            let page = PAGE * bar.lane.h * if p < start { -1.0 } else { 1.0 };
            return Response {
                unscrolled: (0.0, page),
                ..Response::over(true)
            };
        } else if let Some((frame, _)) = self.current.as_ref()
            && let Some(b) = frame.layout.box_of(node)
        {
            let pad = b.padding_box();
            let page = PAGE * if bar.vertical { pad.h } else { pad.w } * if p < start { -1.0 } else { 1.0 };
            self.scroll_by(node, if bar.vertical { (0.0, page) } else { (page, 0.0) });
            self.input.pointers.tracks[i].drag = Drag::Done;
        }
        Response::over(true)
    }

    /// Drags scroll container `node`'s thumb so the point it was taken at is under `at`.
    pub(super) fn drag_thumb(&mut self, node: NodeId, vertical: bool, at: (f32, f32), grab: f32) {
        let Some(bar) = self
            .scrollbars_of(node)
            .into_iter()
            .flatten()
            .find(|b| b.vertical == vertical)
        else {
            return;
        };
        let Some(&(rx, ry)) = self.media.scroll_range.get(&node) else {
            return;
        };
        let (p, start, range) = if vertical {
            (at.1, bar.thumb.y, ry)
        } else {
            (at.0, bar.thumb.x, rx)
        };
        let style = self.current.as_ref().and_then(|(frame, _)| frame.styles.get(node));
        let travel = style.map_or(0.0, |s| crate::paint::scrollbar_travel(s, &bar));
        if travel <= 0.0 {
            return;
        }
        let by = (p - grab - start) * range / travel;
        let (x, y) = self.media.scroll_offset(node);
        self.stop_snapping(node);
        self.scroll_set(node, if vertical { (x, y + by) } else { (x + by, y) });
        self.note_scrolled(node, (x, y));
    }
}
