//! A page as a panel in the app's 3D scene: whether it's drawn straight into it, and `-ruin-host-bend`, how far the panel goes
//! around its reader, which the page can say, and animate. The app bends its panel; Ruin lays the page out flat.

use super::*;
use crate::paint::root_element;
use crate::style::Bend;
use crate::style::transition::{Animatable, AnimatedValue};
use crate::text::TextFields;
use crate::{Change, SetError};

impl Document {
    /// Says whether the app draws the page straight into its 3D scene, with the world shaders
    /// ([`crate::render::WORLD_CORE`]) and no texture of the page between (docs/world.md). What a transform lifts off the
    /// page then stands off it, head-on too, and text and paths are drawn to be sharp from anywhere. It isn't to begin
    /// with; the next update draws all of the page again when this changes.
    pub fn set_in_world(&mut self, in_world: bool) -> Change {
        let change = Change::set(&mut self.media.in_world, in_world);
        if change.changed() {
            self.current = None;
        }
        change
    }

    /// Whether the app draws the page straight into its 3D scene ([`Document::set_in_world`]).
    pub fn in_world(&self) -> bool {
        self.media.in_world
    }

    /// Says which text is drawn from its letters' distance fields rather than from masks, and how fine the fields are:
    /// from [`FIELD_FROM`](crate::text::FIELD_FROM) device pixels to the em, or
    /// [`ZOOMED_FIELD_FROM`](crate::text::ZOOMED_FIELD_FROM) where it's scaled or turned, and
    /// [`FIELD_EM`](crate::text::FIELD_EM) texels, to begin with. It's for every renderer that draws the page, on the GPU
    /// or not. The next update draws all of the page again when this changes.
    ///
    /// ```
    /// use ruin::{Change, Document, text::TextFields};
    ///
    /// let mut doc = Document::from_html("page.html", "<p>Hello</p>");
    /// // All text of 20 device pixels and up from fields, not only what's scaled or turned.
    /// let fields = TextFields { from: 20.0, ..TextFields::default() };
    /// assert_eq!(doc.set_text_fields(fields), Change::Changed);
    /// assert_eq!(doc.set_text_fields(fields), Change::Unchanged);
    /// ```
    pub fn set_text_fields(&mut self, fields: TextFields) -> Change {
        if !fields.is_valid() {
            return Change::Failed(SetError::Invalid);
        }
        if self.media.text_fields == fields {
            return Change::Unchanged;
        }
        self.media.text_fields = fields;
        self.current = None;
        Change::Changed
    }

    /// Which text is drawn from distance fields ([`Document::set_text_fields`]).
    pub fn text_fields(&self) -> TextFields {
        self.media.text_fields
    }

    /// How the page wants the panel it's on to go around its reader: its root element's `-ruin-host-bend`, as of the last
    /// update, where a running transition or animation of it is now. `None` for `auto`: as the app would have it. For an
    /// app that shows the page in its own world, which reads it each frame; a page in a window is flat.
    pub fn host_bend(&self) -> Option<Bend> {
        let (frame, _) = self.current.as_ref()?;
        let root = root_element(&self.tree)?;
        if let Some(k) = self.media.track(root, Animatable::HostBend)
            && let AnimatedValue::HostBend(now) = self.media.tracks[k].at(self.media.time)
        {
            return now;
        }
        frame.styles.get(root)?.host_bend
    }
}
