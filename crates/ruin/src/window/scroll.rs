//! How far the page is scrolled in the window, which scrolls it as a browser does: the page is laid out as tall as it
//! is, and the window shows part of it.

use crate::document::{Input as PageInput, User};

use crate::window::Page;
use crate::window::gfx::View;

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

    pub(super) fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0.0, (self.page_height - self.height()).max(0.0));
    }
}
