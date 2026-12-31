//! Ruin's inspector over pages (feature `inspector`): what a page is made of, what it costs and what a frame draws.
//!
//! Its panel is a document of its own over its page, drawn as pages are and above all of the camera's. Input is
//! offered to it before any page, whatever input its page takes.

use bevy::clipboard::Clipboard;
use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use ruin::document::KeyEvent;
use ruin::reflector::{PageFrame, PageInspector, full_site, open_in_editor};
use ruin::{Document, Input, MediaResolution, Pointer, Viewport};
use std::sync::{Arc, Mutex, PoisonError};

use crate::page::{Drawn, Live, Place};

/// Pages' inspectors. The panel's widgets stay on one thread, so they're apart from the pages, which don't.
#[derive(Default)]
pub(crate) struct Inspectors(EntityHashMap<Inspector>);

#[derive(Default)]
struct Inspector {
    over: PageInspector,
    /// The document it watches, and the opening of it that `clipboard` is on.
    page: u64,
    opened: u64,
    clipboard: Board,
    /// Whether the mouse is on it.
    pointed: bool,
}

/// Bevy's clipboard is a resource, which a document can't reach: this has its text while a key is pressed.
#[derive(Clone, Default)]
struct Board(Arc<Mutex<Held>>);

#[derive(Default)]
struct Held {
    text: Option<String>,
    copied: bool,
}

impl ruin::Clipboard for Board {
    fn get_text(&mut self) -> Option<String> {
        self.held().text.clone()
    }

    fn set_text(&mut self, text: &str) {
        *self.held() = Held {
            text: Some(text.to_owned()),
            copied: true,
        };
    }
}

impl Board {
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `press` with what's on the clipboard, and puts what it copied there.
    fn with<R>(&self, clipboard: Option<&mut Clipboard>, press: impl FnOnce() -> R) -> R {
        let Some(clipboard) = clipboard else { return press() };
        self.held().text = clipboard.fetch_text().poll_result().and_then(Result::ok);
        let result = press();
        let mut held = self.held();
        if std::mem::take(&mut held.copied)
            && let Some(text) = held.text.take()
            && let Err(e) = clipboard.set_text(text)
        {
            warn!("can't copy to the clipboard: {e:?}");
        }
        result
    }
}

impl Inspectors {
    /// Keeps those of pages there are.
    pub fn retain(&mut self, there: impl Fn(Entity) -> bool) {
        self.0.retain(|page, _| there(*page));
    }

    /// `new` took the place of `old`, `page`'s document: its files changed.
    pub fn replaced(&mut self, page: Entity, old: &Document, new: &mut Live) {
        if let Some(i) = self.0.get_mut(&page) {
            i.over.replace_page(Some(old), &mut new.doc);
            i.page = new.drawn.generation;
        }
    }

    /// Tells `page`'s inspector what the renderer did with an earlier update, before the page's next one.
    pub fn noted(&mut self, page: Entity, live: &mut Live) {
        if let Some((frame, note)) = live.drawn.noted.take()
            && let Some(i) = self.0.get_mut(&page)
        {
            i.over.note_render(&mut live.doc, frame, note);
        }
    }

    /// After `page`'s update: brings its panel up to date with it, and records the panel's change for the renderer when
    /// it's `drawing`.
    pub fn follow(
        &mut self,
        page: Entity,
        live: &mut Live,
        changed: bool,
        place: Place,
        view: Viewport,
        drawing: bool,
    ) {
        let i = self.0.entry(page).or_default();
        if i.page != live.drawn.generation {
            // Another page was put on the entity.
            i.page = live.drawn.generation;
            i.over.replace_page(None, &mut live.doc);
        }
        if let Some(open) = live.inspect.take() {
            i.over.set_open(&mut live.doc, open);
        }
        i.over
            .follow(&mut live.doc, PageFrame::new(place.scale).with_changed(changed));
        if let Some(site) = i.over.panel_mut().and_then(|p| p.take_open_request())
            && let Err(e) = open_in_editor(&site)
        {
            warn!("can't open {} in an editor (set RUIN_EDITOR): {e}", full_site(&site));
        }
        let opened = i.over.generation();
        let Some(doc) = i.over.document_mut() else {
            live.panel = None;
            i.pointed = false;
            return;
        };
        // The renderer says what it did with this update.
        live.drawn.frame = live.doc.frame_history().last().map(|r| r.frame);
        if i.opened != opened {
            i.opened = opened;
            live.panel = None;
            doc.set_clipboard(Some(Box::new(i.clipboard.clone())));
        }
        if let Some(resolution) = MediaResolution::dppx(place.scale) {
            doc.set_media_resolution(resolution);
        }
        let damage = doc.update(view);
        live.panel
            .get_or_insert_with(Drawn::new)
            .record(doc, damage, place.scale, drawing);
    }

    /// Offers `page`'s inspector input at `at` in the window: `make` is given it in the page's CSS pixels, and the
    /// page's scale. Returns whether it took it.
    pub fn at(
        &mut self,
        page: Entity,
        live: &mut Live,
        at: Vec2,
        make: impl FnOnce(Vec2, f32) -> Input<'static>,
    ) -> bool {
        let Some(place) = live.place else { return false };
        let i = self.0.entry(page).or_default();
        if place.contains(at) || i.over.holds_pointer() {
            i.pointed = true;
            return i.over.input(&mut live.doc, make(place.on_page(at), place.scale));
        }
        i.leave(&mut live.doc);
        false
    }

    /// The mouse left `page`, or something over it has it.
    pub fn leave(&mut self, page: Entity, live: &mut Live) {
        if let Some(i) = self.0.get_mut(&page)
            && !i.over.holds_pointer()
        {
            i.leave(&mut live.doc);
        }
    }

    /// Whether `page`'s takes keys now: it's open, or one that closed it is still down.
    pub fn wants_keys(&self, page: Entity) -> bool {
        self.0.get(&page).is_some_and(|i| i.over.wants_input())
    }

    pub fn is_open(&self, page: Entity) -> bool {
        self.0.get(&page).is_some_and(|i| i.over.is_open())
    }

    /// Whether `key` opens or closes an inspector.
    pub fn is_shortcut(key: &KeyEvent<'_>) -> bool {
        key.down && PageInspector::is_shortcut(key)
    }

    /// Gives `page`'s a key, text or an input method's composition. Returns whether it took it.
    pub fn typed(
        &mut self,
        page: Entity,
        live: &mut Live,
        input: Input<'_>,
        clipboard: Option<&mut Clipboard>,
    ) -> bool {
        let i = self.0.entry(page).or_default();
        let shortcut = matches!(input, Input::Key(e) if e.down && e.mods.shortcut());
        let over = &mut i.over;
        let mut press = || over.input(&mut live.doc, input);
        if shortcut {
            i.clipboard.with(clipboard, press)
        } else {
            press()
        }
    }

    /// The window lost the keyboard.
    pub fn blur(&mut self, page: Entity, live: &mut Live) {
        if let Some(i) = self.0.get_mut(&page) {
            i.over.input(&mut live.doc, Input::Blur);
        }
    }

    /// Whether `page`'s has the mouse.
    pub fn has_pointer(&self, page: Entity) -> bool {
        self.0
            .get(&page)
            .is_some_and(|i| i.over.has_pointer() && (i.pointed || i.over.holds_pointer()))
    }

    /// Whether what's typed goes to `page`'s.
    pub fn has_keyboard(&self, page: Entity) -> bool {
        self.0.get(&page).is_some_and(|i| i.over.has_keyboard())
    }

    /// The mouse cursor over `page`'s panel, as CSS names it.
    pub fn cursor(&self, page: Entity) -> Option<&str> {
        self.0.get(&page)?.over.cursor()
    }

    /// The document `page`'s panel is.
    pub fn document(&self, page: Entity) -> Option<&Document> {
        self.0.get(&page)?.over.document()
    }

    #[cfg(test)]
    pub fn of(&mut self, page: Entity) -> &mut PageInspector {
        &mut self.0.entry(page).or_default().over
    }
}

impl Inspector {
    fn leave(&mut self, page: &mut Document) {
        if std::mem::take(&mut self.pointed) {
            self.over.input(page, Input::PointerLeave(Pointer::mouse(0.0, 0.0)));
        }
    }
}
