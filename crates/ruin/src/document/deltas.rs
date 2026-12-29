//! What an update changed, for a renderer on another thread.

use super::*;

impl Document {
    /// Records into `delta` what the update that returned `damage` changed in the live frame's display list,
    /// [`scaled`](DisplayList::scaled) by `scale`, with the fonts the text engine gained: for a renderer on
    /// another thread, which applies it to its [`Mirror`] and patches (or prepares) from that. Record every
    /// update's delta, in order, and apply them all; [`Damage::None`] records the clock alone. When `scale`
    /// differs from the last delta's, pass [`Damage::Full`]: every command is scaled anew.
    ///
    /// # Panics
    ///
    /// Before the first [`Document::update`].
    pub fn record_delta(&mut self, damage: &Damage, scale: f32, delta: &mut FrameDelta) {
        profiling::scope!("ruin record delta");
        let frame = &self.current.as_ref().expect("a frame: record after an update").0;
        let changed = match damage {
            Damage::None => Some(&[][..]),
            Damage::Paint(ranges) => Some(&ranges[..]),
            Damage::Splice(splice) => {
                delta.record_splice(
                    &frame.display_list,
                    splice,
                    scale,
                    self.engine.glyph_fonts(),
                    &mut self.fonts_sent,
                );
                return;
            }
            Damage::Full => None,
        };
        delta.record(
            &frame.display_list,
            changed,
            scale,
            self.engine.glyph_fonts(),
            &mut self.fonts_sent,
        );
    }
}
