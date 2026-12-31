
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
