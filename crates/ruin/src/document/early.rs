//! A layout before the next update, for code that changed the page and then asks where something is.

use super::{Damage, Document, Viewport};
use crate::Change;

/// What a layout before the next update did, for that update to tell.
#[derive(Debug, Default)]
pub(crate) struct Early {
    /// What the last update laid the page out for, or what the next one will.
    pub viewport: Option<Viewport>,
    /// What it changed in the display list.
    pub damage: Option<Damage>,
    /// How many of the last update's animation events were there before it. Those after are the next update's.
    pub told: usize,
}

impl Document {
    /// Lays out every change since the last [`Document::update`] now, so that where things are
    /// ([`Document::drawn_rect`], [`Document::scroll_range`]) and where they can be scrolled to is as those changes have it:
    /// for code that adds something and measures it at once, as reading `offsetWidth` does in a browser. With nothing changed
    /// it costs next to nothing, and otherwise about what the update would have.
    ///
    /// It starts no frame. [`Document::events`] stay, and what it changed in the display list is in what the next update
    /// returns. Returns whether the page has a layout, which it doesn't before its first update, unless
    /// [`Document::set_viewport`] said how big it will be.
    ///
    /// ```
    /// use ruin::Document;
    /// use ruin::document::Viewport;
    ///
    /// let mut doc = Document::from_html("notes.html", "<body><div id=list style='width: 50px'></div></body>");
    /// assert!(!doc.lay_out_now());
    /// doc.update(Viewport { width: 320.0, height: 200.0, auto_height: false });
    ///
    /// let list = doc.element_by_id("list").unwrap();
    /// let note = doc.create_element(list, None, "p", &[("style", "height: 30px; margin: 0")]).unwrap();
    /// assert!(doc.drawn_rect(note).is_none());
    /// assert!(doc.lay_out_now());
    /// assert_eq!(doc.drawn_rect(note).unwrap().h, 30.0);
    /// ```
    pub fn lay_out_now(&mut self) -> bool {
        let Some(viewport) = self.early.viewport else {
            return false;
        };
        profiling::scope!("ruin early layout");
        if self.early.damage.is_none() {
            self.early.told = self.animating.events.len();
        }
        self.follow_color_scheme();
        self.sync_selects();
        self.sync_areas();
        self.sync_skips(viewport, true);
        let before = self.early.damage.take().unwrap_or(Damage::None);
        let mut damage = self.joined(before, Self::update_pass, viewport);
        self.settle_containers(&mut damage, viewport);
        self.early.damage = Some(damage);
        true
    }

    /// Says how big the page will be in the next [`Document::update`], which [`Document::lay_out_now`] goes by until then. A
    /// program whose window changed size, or which has just opened the page, calls it before its own code measures anything.
    /// The window does ([`ruin::window`](crate::window)).
    ///
    /// ```
    /// use ruin::Document;
    /// use ruin::document::Viewport;
    ///
    /// let mut doc = Document::from_html("bar.html", "<body style='margin: 0'><div id=bar>Saved</div></body>");
    /// doc.set_viewport(Viewport { width: 320.0, height: 200.0, auto_height: false });
    /// assert!(doc.lay_out_now());
    /// assert_eq!(doc.drawn_rect(doc.element_by_id("bar").unwrap()).unwrap().w, 320.0);
    /// ```
    pub fn set_viewport(&mut self, viewport: Viewport) -> Change {
        if self.early.viewport == Some(viewport) {
            return Change::Unchanged;
        }
        self.early.viewport = Some(viewport);
        Change::Changed
    }

    /// Whether anything has said how big the page is, as [`Document::lay_out_now`] has to know.
    #[cfg(feature = "rnx")]
    pub(crate) fn has_viewport(&self) -> bool {
        self.early.viewport.is_some()
    }

    /// The first pass of an update, with what was laid out before it.
    pub(crate) fn first_pass(&mut self, viewport: Viewport) -> Damage {
        self.early.viewport = Some(viewport);
        match self.early.damage.take() {
            Some(before) => self.joined(before, Self::update_pass, viewport),
            None => self.update_pass(viewport),
        }
    }

    /// Lets go of the last frame's animation events, but for those of a layout since.
    pub(crate) fn next_motion_events(&mut self) {
        match self.early.damage {
            Some(_) => drop(self.animating.events.drain(..self.early.told)),
            None => self.animating.events.clear(),
        }
    }
}
