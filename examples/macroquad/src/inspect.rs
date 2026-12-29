//! Ruin's inspector over a page (feature `inspector`): what it's made of, what it costs and what a frame draws. Its panel
//! is a document of its own, drawn over the page as the page is.
//!
//! macroquad gives each page all of the input, so the pages of a game tell each other here which has an inspector open.

use macroquad::math::Vec2;
use macroquad::texture::Texture2D;
use ruin::{Document, Input};

use crate::page::Place;

#[cfg(not(feature = "inspector"))]
pub(crate) use off::Inspector;
#[cfg(feature = "inspector")]
pub(crate) use on::Inspector;

/// What another page's inspector has of the player's input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Elsewhere {
    pub pointer: bool,
    pub keyboard: bool,
}

#[cfg(feature = "inspector")]
mod on {
    use std::cell::Cell;

    use macroquad::logging::warn;
    use ruin::reflector::{PageFrame, PageInspector, full_site, open_in_editor};
    use ruin::{Damage, MediaResolution, Pointer, Viewport};

    use super::*;
    use crate::paint::{Gpu, Painter};
    use crate::window::SystemClipboard;

    thread_local! {
        /// The inspector that's open, and what it has of the input.
        static OPEN: Cell<Option<(u64, Elsewhere)>> = const { Cell::new(None) };
        /// The one that took the last press of the shortcut, until its page's next update: the other pages hear of
        /// that press too.
        static CLAIMED: Cell<Option<u64>> = const { Cell::new(None) };
        static MADE: Cell<u64> = const { Cell::new(0) };
    }

    /// A page's inspector, closed until the player or the game opens it.
    pub(crate) struct Inspector {
        id: u64,
        pub over: PageInspector,
        painter: Painter<Gpu>,
        /// The opening of it that's painted.
        opened: u64,
        /// Whether the mouse is on it.
        pointed: bool,
        /// Whether the page was drawn over the screen since its last update: one the game draws somewhere else has no
        /// place for a panel.
        pub shown: bool,
        /// Whether the page changed since the panel last heard.
        pub changed: bool,
    }

    impl Default for Inspector {
        fn default() -> Inspector {
            MADE.set(MADE.get() + 1);
            Inspector {
                id: MADE.get(),
                over: PageInspector::default(),
                painter: Painter::new(Gpu::default()),
                opened: 0,
                pointed: false,
                shown: false,
                changed: false,
            }
        }
    }

    impl Drop for Inspector {
        fn drop(&mut self) {
            // Quitting drops thread locals too, in an order of its own.
            let _ = OPEN.try_with(|open| {
                if open.get().is_some_and(|o| o.0 == self.id) {
                    open.set(None);
                }
            });
            let _ = CLAIMED.try_with(|claimed| {
                if claimed.get() == Some(self.id) {
                    claimed.set(None);
                }
            });
        }
    }

    impl Inspector {
        /// The page's update begins. Returns what another page's inspector has of the input.
        pub fn begin(&mut self) -> Elsewhere {
            if CLAIMED.get() == Some(self.id) {
                CLAIMED.set(None);
            }
            let other = OPEN.get().filter(|o| o.0 != self.id);
            other.map(|o| o.1).unwrap_or_default()
        }

        /// The page's update, or its drawing, is done.
        pub fn end(&mut self) {
            if self.over.is_open() {
                let has = Elsewhere {
                    pointer: self.has_pointer(),
                    keyboard: self.has_keyboard(),
                };
                OPEN.set(Some((self.id, has)));
            } else if OPEN.get().is_some_and(|o| o.0 == self.id) {
                OPEN.set(None);
            }
        }

        /// Gives it input at `at` in the window: `make` is given that in the page's CSS pixels. Returns whether it took
        /// it.
        pub fn at(
            &mut self,
            (doc, place): (&mut Document, Place),
            at: Vec2,
            make: impl FnOnce(Vec2) -> Input<'static>,
        ) -> bool {
            if place.contains(at) || self.over.holds_pointer() {
                self.pointed = true;
                return self.over.input(doc, make(place.on_page(at)));
            }
            self.leave(doc);
            false
        }

        /// The mouse left the page.
        pub fn leave(&mut self, doc: &mut Document) {
            if std::mem::take(&mut self.pointed) {
                self.over.input(doc, Input::PointerLeave(Pointer::mouse(0.0, 0.0)));
            }
        }

        /// Gives it a key or text. The key that opens it is this page's when the mouse, which is at `mouse`, is on the
        /// page and no other page has one open. Returns whether it took it.
        pub fn typed(&mut self, doc: &mut Document, input: Input<'_>, place: Place, mouse: Option<Vec2>) -> bool {
            if let Input::Key(key) = input
                && key.down
                && !key.repeat
                && PageInspector::is_shortcut(&key)
            {
                let others = CLAIMED.get().is_some() || OPEN.get().is_some_and(|o| o.0 != self.id);
                let here = self.shown && mouse.is_none_or(|at| place.contains(at));
                if others || !(self.over.is_open() || here) {
                    return false;
                }
                CLAIMED.set(Some(self.id));
            } else if !self.over.wants_input() {
                return false;
            }
            self.over.input(doc, input)
        }

        /// The page lost the keyboard, or is hidden.
        pub fn blur(&mut self, doc: &mut Document) {
            self.over.input(doc, Input::Blur);
            self.pointed = false;
        }

        /// Whether it's open, so the page's pointer input is offered to it whatever the page takes.
        pub fn is_open(&self) -> bool {
            self.over.is_open() || self.over.holds_pointer()
        }

        pub fn has_pointer(&self) -> bool {
            self.over.has_pointer() && (self.pointed || self.over.holds_pointer())
        }

        pub fn has_keyboard(&self) -> bool {
            self.over.has_keyboard()
        }

        /// The panel's cursor, while the mouse is on it.
        pub fn cursor(&self) -> Option<&str> {
            self.over.cursor()
        }

        /// The panel's document.
        pub fn document(&self) -> Option<&Document> {
            self.over.document()
        }

        /// The page is made again from its files.
        pub fn replace_page(&mut self, old: &Document, new: &mut Document) {
            self.over.replace_page(Some(old), new);
        }

        /// The panel as it is after the page's update, in a texture as big as the page's: `None` while it's closed.
        pub fn texture(&mut self, page: &mut Document, place: Place) -> Option<Texture2D> {
            self.follow(page, place)?;
            self.painter.target.texture()
        }

        fn follow(&mut self, page: &mut Document, place: Place) -> Option<()> {
            let changed = std::mem::take(&mut self.changed);
            self.over
                .follow(page, PageFrame::new(place.scale).with_changed(changed));
            if let Some(site) = self.over.panel_mut().and_then(|p| p.take_open_request())
                && let Err(e) = open_in_editor(&site)
            {
                warn!("can't open {} in an editor (set RUIN_EDITOR): {}", full_site(&site), e);
            }
            let opened = self.over.generation();
            let doc = self.over.document_mut()?;
            if std::mem::replace(&mut self.opened, opened) != opened {
                self.painter.forget();
                doc.set_clipboard(Some(Box::new(SystemClipboard)));
            }
            if let Some(resolution) = MediaResolution::dppx(place.scale) {
                doc.set_media_resolution(resolution);
            }
            let damage: Damage = doc.update(Viewport {
                width: place.size.0 as f32 / place.scale,
                height: place.size.1 as f32 / place.scale,
                auto_height: false,
            });
            self.painter.paint(doc, damage, place.scale, place.size);
            Some(())
        }
    }
}

#[cfg(not(feature = "inspector"))]
mod off {
    use super::*;

    /// Without the feature, nothing.
    #[derive(Default)]
    pub(crate) struct Inspector {}

    impl Inspector {
        pub fn begin(&mut self) -> Elsewhere {
            Elsewhere::default()
        }

        pub fn end(&mut self) {}

        pub fn at(&mut self, _: (&mut Document, Place), _: Vec2, _: impl FnOnce(Vec2) -> Input<'static>) -> bool {
            false
        }

        pub fn typed(&mut self, _: &mut Document, _: Input<'_>, _: Place, _: Option<Vec2>) -> bool {
            false
        }

        pub fn blur(&mut self, _: &mut Document) {}

        pub fn is_open(&self) -> bool {
            false
        }

        pub fn has_pointer(&self) -> bool {
            false
        }

        pub fn has_keyboard(&self) -> bool {
            false
        }

        pub fn cursor(&self) -> Option<&str> {
            None
        }

        pub fn document(&self) -> Option<&Document> {
            None
        }

        pub fn replace_page(&mut self, _: &Document, _: &mut Document) {}

        pub fn texture(&mut self, _: &mut Document, _: Place) -> Option<Texture2D> {
            None
        }
    }
}
