//! A page as a panel in the app's 3D scene: whether it's drawn straight into it, and `-ruin-host-bend`, how far the panel goes
//! around its reader, which the page can say, and animate. The app bends its panel; Ruin lays the page out flat.

use super::*;
use crate::Change;
use crate::paint::root_element;
use crate::style::transition::{Animatable, AnimatedValue};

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

    /// How far around its reader the page wants the panel it's on to go, in degrees: its root element's `-ruin-host-bend`, as
    /// of the last update, where a running transition or animation of it is now. 0 is flat, and less than 0 bulges
    /// toward the reader. `None` for `auto`: as the app would have it. For an app that shows the page in its own world,
    /// which reads it each frame; a page in a window is flat.
    pub fn curve(&self) -> Option<f32> {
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
