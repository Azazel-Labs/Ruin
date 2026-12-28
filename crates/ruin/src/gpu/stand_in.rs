//! A CPU standing in for a GPU: telling that an adapter is one, and the one that Ruin's shaders crash.

use std::sync::Once;

/// Whether an adapter is a CPU standing in for a GPU, as a PC without a graphics driver has: WARP on Windows (named
/// "Microsoft Basic Render Driver") or lavapipe on Linux. Ask it of `adapter.get_info()`, or of `device.adapter_info()`.
///
/// Draw with Ruin's CPU renderer there, [`ruin::paint::cpu::Renderer`](crate::paint::cpu::Renderer), as a window of
/// `ruin::window` does by itself. A stand-in takes seconds to minutes to get the paint shader ready, and
/// WARP's own shader compiler crashes on it, which ends the program.
pub fn is_cpu_adapter(info: &wgpu::AdapterInfo) -> bool {
    info.device_type == wgpu::DeviceType::Cpu
}

/// Whether it's WARP, Direct3D's stand-in.
// DEBT(until a d3d10warp.dll newer than 10.0.26100.10248 draws every page): WARP is told apart, as its shader compiler
// writes past the end of a table with room for about 8,190 values, and the paint shader needs 18,887 as FXC compiles it.
// DXC's code fits, but WARP then takes over five minutes for one shader.
pub(crate) fn is_warp(info: &wgpu::AdapterInfo) -> bool {
    is_cpu_adapter(info) && info.backend == wgpu::Backend::Dx12
}

/// Says once that a renderer was made on WARP. It isn't refused: what needs none of the bigger shaders draws there.
pub(crate) fn warn_of_warp(device: &wgpu::Device) {
    static SAID: Once = Once::new();
    let info = device.adapter_info();
    if is_warp(&info) {
        SAID.call_once(|| {
            eprintln!(
                "ruin: {} is the CPU standing in for a GPU, and its shader compiler crashes on most pages: draw them with \
                 ruin::paint::cpu::Renderer there (ruin::gpu::is_cpu_adapter tells)",
                info.name
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{AdapterInfo, Backend, DeviceType};

    #[test]
    fn only_direct3ds_stand_in_is_warp() {
        let told = |kind, backend| {
            let info = AdapterInfo::new(kind, backend);
            (is_cpu_adapter(&info), is_warp(&info))
        };
        assert_eq!(told(DeviceType::Cpu, Backend::Dx12), (true, true));
        // lavapipe, which draws every page.
        assert_eq!(told(DeviceType::Cpu, Backend::Vulkan), (true, false));
        assert_eq!(told(DeviceType::DiscreteGpu, Backend::Dx12), (false, false));
        assert_eq!(told(DeviceType::IntegratedGpu, Backend::Vulkan), (false, false));
    }

    /// Every Windows has WARP, with a graphics card or without.
    #[cfg(windows)]
    #[test]
    fn windows_own_stand_in_is_told() {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::DX12;
        let options = wgpu::RequestAdapterOptions {
            force_fallback_adapter: true,
            ..Default::default()
        };
        let found = crate::gpu::block_on(wgpu::Instance::new(desc).request_adapter(&options));
        let info = found.expect("WARP").get_info();
        assert!(is_warp(&info), "{info:?}");
    }
}
