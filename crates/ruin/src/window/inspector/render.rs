use crate::window::gpu::{Gpu, OverlayGpu};

use super::InspectorFrame;

impl Gpu {
    pub(crate) fn prepare_inspector(&mut self, frame: &InspectorFrame) {
        let gpu = (&self.device, &self.queue, &self.renderer);
        OverlayGpu::prepare(
            &mut self.inspector,
            (&frame.delta, frame.visible, frame.fresh),
            gpu,
            "ruin inspector",
        );
    }
}
