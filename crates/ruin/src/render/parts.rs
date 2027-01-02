//! The shaders' WGSL in its parts, packed: what draws puts the text together from these. Each constant in
//! [`crate::render`] has all of it, 200 KB, and with those a program would carry it six times over.

use crate::packed::Packed;

pub const PAINT: Packed = crate::__packed!("paint.wgsl");
pub const PATHS: Packed = crate::__packed!("paths.wgsl");
pub const PAINT_WGPU: Packed = crate::__packed!("paint_wgpu.wgsl");
pub const WORLD: Packed = crate::__packed!("world.wgsl");
pub const WORLD_WGPU: Packed = crate::__packed!("world_wgpu.wgsl");
pub const VIEW3D: Packed = crate::__packed!("view3d.wgsl");
pub const VIEW3D_SCENE: Packed = crate::__packed!("view3d_scene.wgsl");
pub const ENABLE: Packed = Packed::plain("enable wgpu_binding_array;\n");
pub const ONE: Packed = Packed::plain(include_str!("picture_one.wgsl"));
pub const MANY: Packed = Packed::plain(include_str!("picture_many.wgsl"));
pub const IN_SRGB: Packed = Packed::plain(include_str!("blend_srgb.wgsl"));
pub const IN_LINEAR: Packed = Packed::plain(include_str!("blend_linear.wgsl"));
