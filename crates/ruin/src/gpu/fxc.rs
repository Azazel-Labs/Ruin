//! FXC, the shader compiler Windows has, which takes minutes for Ruin's shaders: telling that wgpu will use it, and
//! saying so.

use std::path::{Path, PathBuf};
use std::sync::Once;

use crate::paint::Blend;

/// What a Direct3D 12 device only has with DXC, Microsoft's newer compiler, which takes seconds.
const NEEDS_DXC: wgpu::Features = wgpu::Features::SUBGROUP
    .union(wgpu::Features::SHADER_INT64)
    .union(wgpu::Features::SHADER_F16);

/// Says once that whoever makes a renderer on `device` is about to wait for FXC, and what to do about it.
pub(crate) fn warn_of_wait(device: &wgpu::Device, blend: Blend) {
    static SAID: Once = Once::new();
    if compiles_with_fxc(device.adapter_info().backend, device.features(), dxc_is_near) {
        SAID.call_once(|| eprintln!("{}", warning(blend)));
    }
}

/// Whether wgpu compiles with FXC on a device of `backend` with `features`, where `dxc` says whether DXC is there to
/// load.
// DEBT(until wgpu says which compiler a device has): this is worked out from what the device can do and from where
// wgpu looks for DXC by default, so an app that builds DXC in, or keeps it elsewhere, and asks for none of
// `NEEDS_DXC` is warned for nothing.
fn compiles_with_fxc(backend: wgpu::Backend, features: wgpu::Features, dxc: impl FnOnce() -> bool) -> bool {
    backend == wgpu::Backend::Dx12 && !features.intersects(NEEDS_DXC) && !dxc()
}

/// Whether `dxcompiler.dll` is where Windows looks for a program's libraries, which is where wgpu takes it from.
fn dxc_is_near() -> bool {
    let program = std::env::current_exe().ok();
    let beside = program.as_deref().and_then(Path::parent).map(Path::to_owned);
    let system = std::env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("System32"));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders = beside
        .into_iter()
        .chain(system)
        .chain(std::env::current_dir().ok())
        .chain(std::env::split_paths(&path));
    has_dxc(folders)
}

fn has_dxc(folders: impl IntoIterator<Item = PathBuf>) -> bool {
    folders.into_iter().any(|f| f.join("dxcompiler.dll").is_file())
}

fn warning(blend: Blend) -> String {
    let (feature, make) = match blend {
        Blend::Srgb => ("precompiled", "new_in_background"),
        Blend::Linear => ("precompiled-linear", "with_blend_in_background"),
    };
    format!(
        "ruin: compiling the shaders for Direct3D 12 with FXC, the old compiler Windows has, which can take minutes, and \
         this call waits for it. Turn on ruin's feature `{feature}`, which compiles them as your program builds, and make \
         the device with ruin::gpu::wanted_features, or make the renderer with Renderer::{make} and show something else \
         until it's ready"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{Backend, Features};

    #[test]
    fn only_direct3d_12_without_dxc_waits_for_fxc() {
        assert!(compiles_with_fxc(Backend::Dx12, Features::empty(), || false));
        assert!(!compiles_with_fxc(Backend::Dx12, Features::empty(), || true));
        assert!(!compiles_with_fxc(Backend::Dx12, Features::SUBGROUP, || false));
        assert!(!compiles_with_fxc(Backend::Vulkan, Features::empty(), || false));
    }

    #[test]
    fn dxc_is_found_in_any_folder() {
        let dir = std::env::temp_dir().join(format!("ruin-dxc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let folders = || [PathBuf::from("no such folder"), dir.clone()];
        let before = has_dxc(folders());
        std::fs::write(dir.join("dxcompiler.dll"), "").unwrap();
        let after = has_dxc(folders());
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!((before, after), (false, true));
    }

    #[test]
    fn the_warning_names_what_helps() {
        let srgb = warning(Blend::Srgb);
        assert!(srgb.contains("`precompiled`") && srgb.contains("::new_in_background"));
        let linear = warning(Blend::Linear);
        assert!(linear.contains("`precompiled-linear`") && linear.contains("::with_blend_in_background"));
    }
}
