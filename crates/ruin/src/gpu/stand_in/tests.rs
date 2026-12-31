
use super::*;
use wgpu::{AdapterInfo, Backend, DeviceType};

fn told(kind: DeviceType, backend: Backend, driver: &str) -> (bool, bool) {
    let mut info = AdapterInfo::new(kind, backend);
    info.driver = driver.into();
    (is_cpu_adapter(&info), crashes(&info))
}

#[test]
fn only_a_warp_with_the_fault_crashes() {
    let warp = |driver| told(DeviceType::Cpu, Backend::Dx12, driver);
    for windows_own in ["10.0.26100.10248", "10.0.19041.1", "11.0.1.0"] {
        assert_eq!(warp(windows_own), (true, true), "{windows_own}");
    }
    for before in ["1.0.22.0", "1.0.9.0", "1.0", "0.9.99.0"] {
        assert_eq!(warp(before), (true, true), "{before}");
    }
    for unknown in ["", "?", "1.0.x"] {
        assert_eq!(warp(unknown), (true, true), "{unknown}");
    }
    for good in ["1.0.23.0", "1.0.23", "1.0.100.0", "1.1.0.0", "2.0.0.0"] {
        assert_eq!(warp(good), (true, false), "{good}");
    }
    // lavapipe, which draws every page.
    assert_eq!(told(DeviceType::Cpu, Backend::Vulkan, "llvmpipe"), (true, false));
    let real = "10.0.26100.10248";
    assert_eq!(told(DeviceType::DiscreteGpu, Backend::Dx12, real), (false, false));
    assert_eq!(told(DeviceType::IntegratedGpu, Backend::Vulkan, real), (false, false));
}

/// Every Windows has WARP, with a graphics card or without. The adapter says the version of the one loaded:
/// Windows' own, unless `RUIN_WARP` names another.
#[cfg(windows)]
#[test]
fn the_warp_that_is_loaded_is_told() {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::DX12;
    load_shipped_warp();
    let options = wgpu::RequestAdapterOptions {
        force_fallback_adapter: true,
        ..Default::default()
    };
    let found = crate::gpu::block_on(wgpu::Instance::new(desc).request_adapter(&options));
    let info = found.expect("WARP").get_info();
    let shipped = std::env::var_os("RUIN_WARP").is_some_and(|path| std::path::Path::new(&path).is_file());
    assert!(is_cpu_adapter(&info), "{info:?}");
    assert_eq!(crashes(&info), !shipped, "{info:?}");
}
