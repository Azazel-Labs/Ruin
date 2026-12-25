//! Paths' programs ([`edges::program`]) kept from one full build to the next: a list built again whole for what
//! didn't move (a marker's layer that came or went, stops compacted) cuts again only the paths it draws otherwise.

use std::sync::Arc;

use crate::hash::FastMap;
use crate::paint::edges::{self, PathProgram};
use crate::paint::vector::{Path, PathStyle, Transform};

/// A path's key, its transform, its style's key and its unit: all a program is made from.
type Key = (u64, [u32; 6], u64, u32);

/// The programs the last full build made or kept, and those this one did so far (`None` for a path that can't be
/// covered from its edges). Outside a full build (a patch's) it keeps nothing.
#[derive(Default)]
pub(crate) struct Programs {
    now: FastMap<Key, Option<Arc<PathProgram>>>,
    last: FastMap<Key, Option<Arc<PathProgram>>>,
    building: bool,
    /// How many the build kept from the one before.
    #[cfg(test)]
    pub(crate) kept: usize,
}

impl Programs {
    /// Starts a full build: what the one before kept and this one doesn't draw is let go of after it.
    pub(crate) fn begin(&mut self) {
        std::mem::swap(&mut self.now, &mut self.last);
        self.now.clear();
        self.building = true;
        #[cfg(test)]
        {
            self.kept = 0;
        }
    }

    /// `path`'s program through `t` with `style` for pixels `unit` across: the one kept for them, or one made.
    pub(crate) fn get(&mut self, path: &Path, t: &Transform, style: &PathStyle, unit: f32) -> Option<Arc<PathProgram>> {
        if !self.building {
            return edges::program(path, t, style, unit).map(Arc::new);
        }
        let key = (path.key(), t.map(f32::to_bits), style.key(), unit.to_bits());
        if let Some(p) = self.now.get(&key) {
            return p.clone();
        }
        let p = match self.last.remove(&key) {
            Some(p) => {
                #[cfg(test)]
                {
                    self.kept += 1;
                }
                p
            }
            None => edges::program(path, t, style, unit).map(Arc::new),
        };
        self.now.insert(key, p.clone());
        p
    }
}
