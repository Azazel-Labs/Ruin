//! Backdrop filters: a copy of what a pass's target holds under the box, filtered in passes of its own.

use std::ops::Range;

use crate::render::{GLOBALS_STRIDE, PassItem, Shading};

use crate::gpu::Renderer;

impl Renderer {
    /// Does [`PassItem::Backdrop`] `backdrop` of pass `pass`, whose target is `source` (no render pass open on
    /// it): copies what it holds under the box into the copy pass's texture, then draws the filter passes after
    /// it, each into its own texture, for the pass to composite the last one when it goes on. `runs` and `name`
    /// are scratch.
    pub(crate) fn draw_backdrop(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        bind0: &wgpu::BindGroup,
        source: &wgpu::Texture,
        pass: usize,
        backdrop: usize,
        (runs, name): (&mut Vec<(Range<u32>, Shading)>, &mut String),
    ) {
        let passes = self.core.backdrop_passes(backdrop);
        let Some(copy_pass) = passes.start.checked_sub(1) else {
            return;
        };
        let Some(c) = self.pass_textures.get(copy_pass).copied().flatten() else {
            return;
        };
        let copy = self.core.backdrop_copy(pass, backdrop);
        // A target the host made without copies out shows nothing under the glass.
        let copy = copy.filter(|_| source.usage().contains(wgpu::TextureUsages::COPY_SRC));
        let into = &self.pool[c];
        let (w, h) = self.core.passes()[copy_pass].size();
        let [x, y, cw, ch] = copy.as_ref().map_or([0; 4], |c| c.src);
        let size = source.size();
        let (cw, ch) = (
            cw.min(size.width.saturating_sub(x)),
            ch.min(size.height.saturating_sub(y)),
        );
        let [dx, dy] = copy.as_ref().map_or([0; 2], |c| c.dst);
        let (cw, ch) = (
            cw.min(into.size.0.saturating_sub(dx)),
            ch.min(into.size.1.saturating_sub(dy)),
        );
        let offset = self.core.passes()[copy_pass].offset;
        encoder.push_debug_group(crate::gpu::marks::name(
            name,
            format_args!(
                "backdrop {backdrop} of pass {pass}: passes {}..{}",
                copy_pass, passes.end
            ),
        ));
        // What the copy doesn't reach (past the target's edge) is clear.
        if dx > offset[0] || dy > offset[1] || dx + cw < offset[0] + w || dy + ch < offset[1] + h {
            drop(self.begin_late(
                encoder,
                &into.view,
                wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                copy_pass,
                name,
            ));
        }
        if cw > 0 && ch > 0 {
            let label = crate::gpu::marks::name(name, format_args!("backdrop {backdrop} copy ({cw}x{ch})"));
            encoder.push_debug_group(label);
            let span = (self.timer.as_ref())
                .and_then(|tm| tm.begin_span(encoder, crate::gpu::GpuPass::BackdropCopy(backdrop), label));
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: source,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x, y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &into.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: dx, y: dy, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d {
                    width: cw,
                    height: ch,
                    depth_or_array_layers: 1,
                },
            );
            if let Some(tm) = &self.timer {
                tm.end_span(encoder, span);
            }
            encoder.pop_debug_group();
        }
        self.draw_late(encoder, bind0, passes, (runs, name));
        encoder.pop_debug_group();
    }

    /// Draws the filter passes `passes` of a backdrop, whose copy pass is drawn, each into its own texture.
    pub(crate) fn draw_late(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        bind0: &wgpu::BindGroup,
        passes: Range<usize>,
        (runs, name): (&mut Vec<(Range<u32>, Shading)>, &mut String),
    ) {
        for i in passes {
            let Some(t) = self.pass_textures.get(i).copied().flatten() else {
                continue;
            };
            let p = &self.core.passes()[i];
            let target = self.core.targets()[p.target - 1];
            let mut rp = self.begin_late(
                encoder,
                &self.pool[t].view,
                wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                i,
                name,
            );
            rp.set_viewport(0.0, 0.0, target.0.max(1) as f32, target.1.max(1) as f32, 0.0, 1.0);
            let (w, h) = p.size();
            rp.set_scissor_rect(p.offset[0], p.offset[1], w, h);
            rp.set_bind_group(0, bind0, &[(i as u64 * GLOBALS_STRIDE) as u32]);
            // begin_late binds the page pipeline.
            let mut bound = Shading::Page;
            for item in self.core.draw_items(i) {
                match &item {
                    PassItem::Instances(range) => {
                        self.core.runs(range.clone(), runs);
                        self.shared.draw_runs(&mut rp, &mut bound, runs.drain(..));
                    }
                    PassItem::Trimmed(instance, [x, y, w, h]) => {
                        rp.set_scissor_rect(*x, *y, *w, *h);
                        self.core.runs(*instance..*instance + 1, runs);
                        self.shared.draw_runs(&mut rp, &mut bound, runs.drain(..));
                        rp.set_scissor_rect(p.offset[0], p.offset[1], p.size().0, p.size().1);
                    }
                    PassItem::Layer(child, instance) => {
                        let Some(c) = self.pass_textures[*child] else { continue };
                        self.shared.bind_for(&mut rp, &mut bound, &self.core, *instance);
                        rp.set_bind_group(1, &self.pool[c].bind_group, &[]);
                        rp.draw(0..4, *instance..*instance + 1);
                        rp.set_bind_group(1, &self.no_layer, &[]);
                    }
                    PassItem::Masked(content, Some(mask), instance) => {
                        let (Some(c), Some(m)) = (self.pass_textures[*content], self.pass_textures[*mask]) else {
                            continue;
                        };
                        let id = self.pool[m].id;
                        let Some((_, bind)) = self.pool[c].masked.iter().find(|(was, _)| *was == id) else {
                            continue;
                        };
                        self.shared.bind_for(&mut rp, &mut bound, &self.core, *instance);
                        rp.set_bind_group(1, bind, &[]);
                        rp.draw(0..4, *instance..*instance + 1);
                        rp.set_bind_group(1, &self.no_layer, &[]);
                    }
                    // A filter's passes composite the passes before them, and an element's own layers what they hold.
                    _ => {}
                }
            }
        }
    }

    /// A render pass into `view` for backdrop pass `pass`, named for it in `name`.
    pub(crate) fn begin_late(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        pass: usize,
        name: &mut String,
    ) -> wgpu::RenderPass<'static> {
        let name = crate::gpu::marks::pass_name(name, &self.core, pass, None);
        let mut rp = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(name),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: self
                    .timer
                    .as_ref()
                    .and_then(|timer| timer.pass_writes(crate::gpu::GpuPass::Backdrop(pass), name)),
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        rp.set_pipeline(self.shared.of(Shading::Page));
        rp.set_bind_group(1, &self.no_layer, &[]);
        rp.set_bind_group(2, &self.no_picture, &[]);
        rp.set_vertex_buffer(
            0,
            self.buffers[crate::render::Buffer::Instances as usize].buffer.slice(..),
        );
        rp.set_vertex_buffer(1, self.buffers[crate::render::Buffer::Colors as usize].buffer.slice(..));
        rp
    }
}
