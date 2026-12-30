//! Backdrop filters: a copy of what a pass's target holds under the box, filtered in passes of its own. The
//! reference is `ruin::gpu`'s `backdrop.rs`.

use std::ops::Range;

use godot::prelude::*;
use ruin::render::{GLOBALS_STRIDE, PassItem, RenderCore};

use super::{Gpu, rect};

impl Gpu {
    /// Does [`PassItem::Backdrop`] `backdrop` of pass `pass`, whose target is `t` (no draw list open on it):
    /// copies what it holds under the box into the copy pass's texture, then draws the filter passes after it,
    /// each into its own texture, for the pass to composite the last one when it goes on.
    pub(super) fn draw_backdrop(&mut self, core: &RenderCore, t: usize, pass: usize, backdrop: usize) {
        let passes = core.backdrop_passes(backdrop);
        let Some(copy_pass) = passes.start.checked_sub(1) else {
            return;
        };
        let Some(into) = self.pass_target(core, copy_pass) else {
            return;
        };
        let (into, into_size) = (into.texture, into.size);
        let source = self.target(t);
        let (source, size) = (source.texture, source.size);
        let copy = core.backdrop_copy(pass, backdrop);
        let (w, h) = core.passes()[copy_pass].size();
        let [x, y, cw, ch] = copy.as_ref().map_or([0; 4], |c| c.src);
        let (cw, ch) = (cw.min(size.0.saturating_sub(x)), ch.min(size.1.saturating_sub(y)));
        let [dx, dy] = copy.as_ref().map_or([0; 2], |c| c.dst);
        let (cw, ch) = (
            cw.min(into_size.0.saturating_sub(dx)),
            ch.min(into_size.1.saturating_sub(dy)),
        );
        let offset = core.passes()[copy_pass].offset;
        // What the copy doesn't reach (past the target's edge) is clear.
        if dx > offset[0] || dy > offset[1] || dx + cw < offset[0] + w || dy + ch < offset[1] + h {
            self.rd
                .texture_clear(into, Color::from_rgba(0.0, 0.0, 0.0, 0.0), 0, 1, 0, 1);
        }
        if cw > 0 && ch > 0 {
            self.rd.texture_copy(
                source,
                into,
                Vector3::new(x as f32, y as f32, 0.0),
                Vector3::new(dx as f32, dy as f32, 0.0),
                Vector3::new(cw as f32, ch as f32, 1.0),
                0,
                0,
                0,
                0,
            );
        }
        self.draw_late(core, passes);
    }

    /// Draws `passes`, a backdrop's that come after its copy, each into its own texture.
    pub(super) fn draw_late(&mut self, core: &RenderCore, passes: Range<usize>) {
        for i in passes {
            let Some(target) = self.pass_target(core, i) else {
                continue;
            };
            let framebuffer = target.framebuffer;
            let p = &core.passes()[i];
            let mut pen = self.begin(framebuffer, true);
            pen.globals = i as u64 * GLOBALS_STRIDE;
            let (w, h) = p.size();
            self.rd
                .draw_list_enable_scissor_ex(pen.list)
                .rect(rect(p.offset[0], p.offset[1], w, h))
                .done();
            for item in &p.items {
                match item {
                    PassItem::Instances(range) => self.draw_instances(&mut pen, core, range.clone(), self.empty),
                    PassItem::Layer(child, instance) => {
                        let Some(layer) = self.pass_texture(core, *child) else {
                            continue;
                        };
                        self.draw_layer(&mut pen, core, *instance, (layer, self.empty));
                    }
                    PassItem::Masked(content, mask, instance) => {
                        let Some(layer) = self.pass_texture(core, *content) else {
                            continue;
                        };
                        let mask = mask.and_then(|m| self.pass_texture(core, m)).unwrap_or(self.empty);
                        self.draw_layer(&mut pen, core, *instance, (layer, mask));
                    }
                    // A filter's passes composite the passes before them, and an element's own layers what they hold.
                    _ => {}
                }
            }
            self.rd.draw_list_end();
        }
    }
}
