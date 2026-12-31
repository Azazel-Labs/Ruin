//! Keeping a render core in step with a document: each update's damage becomes the smallest change to the core
//! that's right (a time step, a patch, a splice, or a whole new build), as [`ScaledList`] works it out.

use ruin::render::RenderCore;
use ruin::{Damage, Document, ListChange, ScaledList};

/// A render core and the display list it was built from, in device pixels.
pub struct Synced {
    pub core: RenderCore,
    list: ScaledList,
}

impl Synced {
    /// A core whose textures may be `max_texture` texels on a side, and of blocks (BC1 to BC7) if the graphics card reads
    /// them.
    pub fn new(max_texture: u32, blocks: bool) -> Synced {
        let mut core = RenderCore::new(max_texture);
        core.set_reads_blocks(blocks);
        Synced {
            core,
            list: ScaledList::new(),
        }
    }

    /// Brings the core up to date with `doc`'s frame, after the update that returned `damage`: every update must
    /// come here once, in order, or the patches go astray. `size` is the root target's in device pixels, and
    /// `scale` the device pixels per CSS pixel the document was laid out at. When the page doesn't change with the
    /// clock (`moves` is false), its time isn't written: a page at rest leaves the core nothing to copy.
    pub fn sync(&mut self, doc: &mut Document, damage: &Damage, scale: f32, size: (u32, u32), moves: bool) {
        if self.core.view() != Some((size, (0.0, 0.0))) {
            self.core.set_view(size, (0.0, 0.0));
        }
        let Some((frame, engine)) = doc.current_with_engine() else {
            return;
        };
        // A core a budget change emptied is built again whole.
        if !self.core.is_prepared() {
            self.list.forget();
        }
        match self.list.update(&frame.display_list, damage, scale) {
            ListChange::Time(t) if moves => {
                self.core.set_time(t);
            }
            ListChange::Time(_) => {}
            ListChange::Patch(list, ranges) => {
                self.core.patch(list, ranges, engine);
            }
            ListChange::Splice(list, edit) => {
                self.core.splice(list, edit, engine);
            }
            ListChange::Full(list) => self.core.prepare(list, engine),
        }
        doc.note_render(self.core.last_update().note());
    }

    /// The display list the core has, in device pixels.
    #[cfg(feature = "inspector")]
    pub fn list(&self) -> Option<&ruin::DisplayList> {
        self.list.get().map(|(list, _)| list)
    }
}
