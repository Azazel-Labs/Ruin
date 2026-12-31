//! A page on one of the two screens, and which parts of it to draw again. Each screen's module has a copy of this, as each
//! has a page and a painter of its own.
use super::page::{NODES, Ui};
use super::paint::{SCREEN, strips};
use alloc::string::String;
use alloc::vec::Vec;
use ruin_small::{Area, NONE, Page};

pub struct Screen {
    pub page: Page<Ui>,
    /// The parts to draw again.
    stale: Vec<Area>,
}

impl Screen {
    pub fn new() -> Screen {
        let mut page = Page::new();
        page.layout();
        let mut stale = Vec::with_capacity(16);
        stale.push(SCREEN);
        Screen { page, stale }
    }

    fn redraw(&mut self, mut area: Area) {
        // Areas that overlap become one, so nothing is drawn twice. So do those with little between them, as each has a
        // cost of its own.
        let size = |Area([l, t, r, b]): Area| (r - l) * (b - t);
        let joins = |s: &Area, area| !s.and(area).is_empty() || size(s.with(area)) * 4 <= (size(*s) + size(area)) * 5;
        while let Some(i) = self.stale.iter().position(|s| joins(s, area)) {
            area = area.with(self.stale.swap_remove(i));
        }
        self.stale.push(area);
    }

    /// Gives an element its second set of classes, or takes them away.
    pub fn set_alt(&mut self, node: usize, on: bool) {
        if core::mem::replace(&mut self.page.alt[node], on) != on {
            self.redraw(self.page.area(node));
        }
    }

    /// Moves the focus, or takes it away with [`NONE`].
    pub fn focus(&mut self, node: usize) {
        let before = core::mem::replace(&mut self.page.focus, node);
        for n in [before, node] {
            if before != node && n != NONE as usize {
                self.redraw(self.page.area(n));
            }
        }
    }

    /// Changes the words in a box whose size they can't change.
    pub fn set_text(&mut self, node: usize, text: String) {
        if self.page.text(NODES[node].first as usize) != text {
            self.page.set_text(node, text);
            self.page.layout();
            self.redraw(self.page.area(node));
        }
    }

    /// Draws what changed, giving each strip of it to `show`. `pixels` holds one strip.
    pub fn draw(&mut self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        while let Some(area) = self.stale.pop() {
            strips(&self.page, area, pixels, &mut show);
        }
    }

    pub fn is_stale(&self) -> bool {
        !self.stale.is_empty()
    }

    /// Draws all of it: for tests.
    pub fn draw_all(&self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        strips(&self.page, SCREEN, pixels, &mut show);
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }
}

impl Default for Screen {
    fn default() -> Screen {
        Screen::new()
    }
}
