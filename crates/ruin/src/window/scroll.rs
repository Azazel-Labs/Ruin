//! How far the page is scrolled in the window, which scrolls it as a browser does: the page is laid out as tall as it
//! is, and the window shows part of it.

use winit::event::MouseScrollDelta;

use crate::document::{Input as PageInput, User};
use crate::window::gfx::View;
use crate::window::{AppInput, LINE, Page};

impl Page {
    /// The renderer's view: the target's size, and the page pixel at its top-left corner.
    pub(super) fn view(&self) -> View {
        (self.size, (0.0, (self.scroll * self.scale).round()))
    }

    /// How far the page is drawn scrolled, in CSS pixels: a whole number of the window's.
    pub(super) fn shown_scroll(&self) -> f32 {
        (self.scroll * self.scale).round() / self.scale
    }

    /// The page scrolled (or may have): it's kept in bounds, and the mouse is over whatever scrolled under it.
    pub(super) fn scrolled(&mut self) {
        self.clamp_scroll();
        self.redraw = true;
        self.doc.set_page_scroll(0.0, self.shown_scroll());
        if self.touch_scroll.is_none()
            && let Some(p) = self.mouse()
        {
            self.doc.input(User::FIRST, PageInput::PointerMove(p));
        }
    }

    pub(super) fn wheel(&mut self, delta: MouseScrollDelta) {
        let scale = self.scale;
        // The system's deltas are positive up; the page's, down.
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
            MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
        };
        // The innermost scroll container under the pointer that can move takes the wheel, or else the page does.
        let r = self.doc.input(User::FIRST, PageInput::Wheel { dx, dy });
        let (scroll, unscrolled) = (self.scroll, r.unscrolled);
        self.respond(r);
        if self.app.on {
            let over = self.mouse().is_some_and(|p| self.ui_at(p.x, p.y).1);
            let taken = over || unscrolled != (dx, dy) || self.scroll != scroll;
            self.app.push(AppInput::Wheel { dx, dy, taken });
        }
    }

    /// A dial, such as a watch's crown, turned to scroll by `dy` CSS pixels. No pointer says what by: it's the scroll
    /// container in the middle of the screen that can move, or else the page.
    pub(super) fn dial(&mut self, dy: f32) {
        let middle = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
        let (x, y) = self.on_page(middle);
        let was = self.scroll;
        let taken = if let Some(node) = self.doc.scroller_at(x, y, (0.0, dy)) {
            self.doc.scroll_by(node, (0.0, dy))
        } else {
            self.scroll += dy;
            self.scrolled();
            self.scroll != was
        };
        self.app.push(AppInput::Wheel { dx: 0.0, dy, taken });
    }

    pub(super) fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0.0, (self.page_height - self.height()).max(0.0));
    }
}
