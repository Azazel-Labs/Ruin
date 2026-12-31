//! What each subgrid was given by the grid it's in, and what was measured of it with that.
use super::*;

/// How many of the things a subgrid was given before it keeps, with what was measured of it then.
const KEPT: usize = 6;

/// What a subgrid has from the grid it's an item of.
#[derive(Debug, Default)]
pub(super) struct Given {
    /// None once it's no item of a grid.
    tracks: Option<std::sync::Arc<InheritedTracks>>,
    /// What it was given before, the latest last, and what was measured of it then. A grid tells its subgrids what their
    /// lines are called, sizes its tracks around what's in them, and then tells them where the tracks are, each time it's
    /// measured, and it's measured with room and without. If a subgrid forgot what it measured whenever it's told something
    /// else, one in another would be measured twice as often with each level.
    before: Vec<(std::sync::Arc<InheritedTracks>, Cache)>,
}

impl Boxes {
    /// What subgrid `n` was last given.
    pub(super) fn given_tracks(&self, n: NodeId) -> Option<&std::sync::Arc<InheritedTracks>> {
        self.inherited_tracks.get(&n)?.tracks.as_ref()
    }

    /// Gives subgrid `n` its tracks. What was measured of it with others is kept for when it has them again, but not how it
    /// was laid out.
    pub(super) fn give_tracks(&mut self, n: NodeId, tracks: InheritedTracks) {
        let i = index(n);
        if self.given_tracks(n).is_some_and(|had| **had == tracks) {
            return;
        }
        self.unstretch(i);
        self.nodes[i].widths = Widths::None;
        let given = self.inherited_tracks.entry(n).or_default();
        let Some(had) = given.tracks.take() else {
            given.tracks = Some(std::sync::Arc::new(tracks));
            self.clear_cache(i);
            return;
        };
        if self.nodes[i].cache == NONE {
            self.nodes[i].cache = self.caches.len() as u32;
            self.caches.push(Cache::new());
        }
        let cache = &mut self.caches[self.nodes[i].cache as usize];
        cache.forget_layout();
        let before = &mut given.before;
        let (tracks, measured) = match before.iter().position(|(before, _)| **before == tracks) {
            Some(at) => before.remove(at),
            None => {
                let mut measured = Cache::new();
                if before.len() == KEPT {
                    // What it's told each time is what isn't placed yet.
                    let oldest = before.iter().position(|(before, _)| before.is_placed());
                    measured = before.remove(oldest.unwrap_or(0)).1;
                    measured.clear(&mut self.spill);
                }
                (std::sync::Arc::new(tracks), measured)
            }
        };
        given.tracks = Some(tracks);
        before.push((had, std::mem::replace(cache, measured)));
    }

    /// Takes back what box `n` was given, and says whether it was given anything.
    pub(super) fn take_tracks(&mut self, n: NodeId) -> bool {
        let given = self.inherited_tracks.get_mut(&n);
        given.is_some_and(|given| given.tracks.take().is_some())
    }

    /// Forgets what was measured of box `i` with tracks it no longer has. The caches stay, for the blocks of the spill they
    /// took.
    pub(super) fn forget_before(&mut self, i: usize) {
        if let Some(given) = self.inherited_tracks.get_mut(&NodeId::from(i)) {
            for (_, measured) in &mut given.before {
                measured.clear(&mut self.spill);
            }
        }
    }
}
