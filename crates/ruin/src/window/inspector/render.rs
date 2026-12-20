use crate::document::Mirror;
use crate::gpu::{Renderer, wgpu};

use super::InspectorFrame;
use crate::window::gpu::Gpu;

pub(crate) struct InspectorGpu {
    mirror: Mirror,
    pub(crate) renderer: Renderer,
}

impl InspectorGpu {
    pub(crate) fn prepare(
        slot: &mut Option<Self>,
        frame: &InspectorFrame,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        page: &Renderer,
    ) {
        if !frame.visible {
            *slot = None;
            return;
        }
        if frame.fresh || slot.is_none() {
            // The page's compiled pipelines: opening the panel compiles no shader.
            let mut renderer = page.sibling();
            renderer.set_debug_name("ruin inspector");
            *slot = Some(InspectorGpu {
                mirror: Mirror::new(),
                renderer,
            });
        }
        let inspector = slot.as_mut().unwrap();
        inspector.mirror.apply(&frame.delta);
        let Mirror { list, glyphs, .. } = &mut inspector.mirror;
        let r = &mut inspector.renderer;
        if frame.delta.is_full() {
            r.prepare(device, queue, list, glyphs);
        } else if let Some(edit) = frame.delta.splice() {
            r.splice(device, queue, list, edit, glyphs);
        } else if !frame.delta.ranges().is_empty() {
            r.patch(device, queue, list, frame.delta.ranges(), glyphs);
        }
        r.set_time(frame.delta.time());
    }
}

impl Gpu {
    pub(crate) fn prepare_inspector(&mut self, frame: &InspectorFrame) {
        InspectorGpu::prepare(&mut self.inspector, frame, &self.device, &self.queue, &self.renderer);
    }

    pub(crate) fn render_inspector(
        &mut self,
        size: (u32, u32),
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
    ) {
        if let Some(inspector) = &mut self.inspector {
            inspector.renderer.set_view(size, (0.0, 0.0));
            inspector.renderer.render(encoder, target);
        }
    }
}
