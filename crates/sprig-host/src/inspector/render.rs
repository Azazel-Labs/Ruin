use sprig_document::Mirror;
use sprig_wgpu::{Renderer, wgpu};

use super::InspectorFrame;
use crate::gfx::Gfx;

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
        format: wgpu::TextureFormat,
    ) {
        if !frame.visible {
            *slot = None;
            return;
        }
        if frame.fresh || slot.is_none() {
            *slot = Some(InspectorGpu {
                mirror: Mirror::new(),
                renderer: Renderer::new(device, format),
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

impl Gfx {
    pub(crate) fn prepare_inspector(&mut self, frame: &InspectorFrame) {
        InspectorGpu::prepare(&mut self.inspector, frame, &self.device, &self.queue, self.view_format);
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
