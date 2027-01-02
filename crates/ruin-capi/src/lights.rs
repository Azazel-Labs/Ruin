//! ## Colors brighter than white
//!
//! A core draws them clipped to white, or, asked to, keeps them for a float target
//! ([HDR and glow](https://github.com/Azazel-Labs/Ruin/blob/main/docs/hdr.md)).

use crate::ffi::{RuinChange, put, with, with_change};
use crate::render::RuinCore;
use ruin::Change;

/// A color of the palette a core that keeps light past white has ([`ruin_core_lights`]): straight alpha, sRGB-encoded, on
/// past 1 along its curve.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinLight {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

const _: () = assert!(size_of::<RuinLight>() == 16);

/// Keeps colors brighter than white (`color(srgb-linear 4 2 1)`) as they are, for a float target, rather than clip them
/// to it, which it does at first. The page is then drawn with the HDR shaders
/// ([`ruin_shader_wgsl_hdr`](crate::shaders::ruin_shader_wgsl_hdr), or the HLSL with `RUIN_HDR` defined as 1), and
/// [`ruin_core_lights`] in a texture at [`RUIN_BINDING_LIGHTS`](crate::records::RUIN_BINDING_LIGHTS). What the target holds is
/// for the host to bloom, tone map and show. The next [`ruin_core_update`](crate::render::ruin_core_update) builds the frame again. It doesn't change what
/// `@media (dynamic-range: high)` answers: [`ruin_document_set_high_dynamic_range`](crate::environment::ruin_document_set_high_dynamic_range) does.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_keeps_light(core: *mut RuinCore, on: bool) -> RuinChange {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_change(core, |c| {
            let change = c.core.set_keeps_light(on);
            if change == Change::Changed {
                c.start_again();
            }
            Ok(change)
        })
    }
}

/// Whether anything drawn is brighter than white, so there's something to bloom: only a core that keeps light says so
/// ([`ruin_core_set_keeps_light`]). A host's own canvases and textures may be all the same.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_has_light(core: *mut RuinCore) -> bool {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, false, |c| Ok(c.core.has_light())) }
}

/// The colors brighter than white, their count at `count`, and at `changed` the first that changed since
/// [`ruin_core_clear_writes`](crate::render::ruin_core_clear_writes): copy it and those after it to the texture at
/// [`RUIN_BINDING_LIGHTS`](crate::records::RUIN_BINDING_LIGHTS), color `i` to texel (`i % 256`, `i / 256`); it's `count` when none did.
/// There are at most 65536, so a texture 256 texels square holds all there can be. One that's replaced for a bigger is
/// written whole. They're valid until the core changes, or it's cleared.
///
/// # Safety
///
/// `core` is null or a live core; `count` and `changed` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(changed))]
pub unsafe extern "C" fn ruin_core_lights(
    core: *mut RuinCore,
    count: *mut usize,
    changed: *mut usize,
) -> *const RuinLight {
    // SAFETY: the caller promises `core` is null or live, and `count` and `changed` null or writable.
    unsafe {
        put(count, 0);
        put(changed, 0);
        with(core, std::ptr::null(), |c| {
            let lights = c.core.lights();
            put(count, lights.len());
            put(changed, c.core.lights_changed().unwrap_or(lights.len()));
            // A color is four floats, as a `RuinLight` is.
            Ok(lights.as_ptr().cast::<RuinLight>())
        })
    }
}
