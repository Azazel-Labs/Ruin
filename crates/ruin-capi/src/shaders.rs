//! ## Shaders
//!
//! The paint and effect shaders, for a backend to compile. Each is its math and its bindings:
//!
//! - The math reads records only through `ruin_*` functions (`ruin_clip(i)`, `ruin_atlas(p)`, ...) that it
//!   declares and the bindings define, and is entered through `ruin_vertex` and `ruin_fragment`
//!   (`ruin_fx_vertex`, `ruin_fx_fragment`). It comes in WGSL, and in HLSL that naga translates from the WGSL
//!   (so the two can't drift), which compiles with dxc (HLSL 2018 and 2021, DXIL and SPIR-V) and with Slang.
//! - The bindings define those functions from buffers and textures, and hold the entry points. The ones given
//!   here bind as the wgpu renderer does; an engine with its own way to fetch records (bindless, buffer addresses)
//!   writes its own and keeps the math. Compile the math and then the bindings as one source.
//! - The vertex math's position has +y up, as Direct3D, Metal and wgpu want. Vulkan's clip space has +y down:
//!   the HLSL bindings negate it when `RUIN_CLIP_Y_DOWN` is defined; an engine's own negates it in its entry
//!   point, or flips the viewport.
//! - Don't compile them for WARP ("Microsoft Basic Render Driver"), the CPU that stands in for a GPU on a Windows PC
//!   without a graphics driver: its shader compiler crashes on the paint shader, which ends the program. Its
//!   `DXGI_ADAPTER_DESC1` has `DXGI_ADAPTER_FLAG_SOFTWARE`. Draw with `ruin_document_render_cpu` there.
//!
//! A core that keeps colors past white (`ruin_core_set_keeps_light`) is drawn with shaders of its own, into float targets: the
//! WGSL that ends with `_hdr`, or the HLSL compiled with `RUIN_HDR` defined as 1.
//!
//! Every string here is valid for as long as the library is loaded, and NUL-terminated.

use std::sync::LazyLock;

use ruin::packed::{Packed, joined};
use ruin::render::parts;
use ruin::render::shaders::{Blend, Pictures, hdr, hdr_fx};

use crate::ffi::{RuinStr, guard};

/// What a string for C ends with.
pub(crate) const END: Packed = Packed::plain("\0");

/// Paint shader sources, each with a NUL byte after it.
static SHADER: LazyLock<String> = LazyLock::new(|| {
    joined(&[
        parts::PAINT,
        parts::PATHS,
        parts::PAINT_WGPU,
        parts::ONE,
        parts::IN_SRGB,
        END,
    ])
});
static SHADER_HDR: LazyLock<String> = LazyLock::new(|| format!("{}\0", hdr(Blend::Srgb, Pictures::One)));
static SHADER_CORE: LazyLock<String> = LazyLock::new(|| joined(&[parts::PAINT, parts::PATHS, END]));
static SHADER_HLSL: LazyLock<String> = LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_paint.hlsl"), END]));
static SHADER_HLSL_BINDINGS: LazyLock<String> =
    LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_paint_bindings.hlsl"), END]));

/// Effect shader sources, each with a NUL byte after it.
static FX_SHADER: LazyLock<String> = LazyLock::new(|| format!("{}\0", ruin::fx::SHADER));
static FX_SHADER_HDR: LazyLock<String> = LazyLock::new(|| format!("{}\0", hdr_fx(Blend::Srgb)));
static FX_SHADER_CORE: LazyLock<String> = LazyLock::new(|| format!("{}\0", ruin::fx::SHADER_CORE));
static FX_SHADER_HLSL: LazyLock<String> = LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_fx.hlsl"), END]));
static FX_SHADER_HLSL_BINDINGS: LazyLock<String> =
    LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_fx_bindings.hlsl"), END]));

fn source(s: &'static str) -> RuinStr {
    guard(RuinStr::EMPTY, || Ok(RuinStr::of_terminated(s)))
}

/// The paint shader in WGSL, whole: its math and the wgpu renderer's bindings and entry points (`vs`, `fs`), as
/// [`records`](crate::records) describes them.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_shader_wgsl() -> RuinStr {
    source(SHADER.as_str())
}

/// [`ruin_shader_wgsl`] for a core that keeps colors past white ([`ruin_core_set_keeps_light`](crate::lights::ruin_core_set_keeps_light)),
/// into a float target: with the palette of them at [`RUIN_BINDING_LIGHTS`](crate::records::RUIN_BINDING_LIGHTS).
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_shader_wgsl_hdr() -> RuinStr {
    source(SHADER_HDR.as_str())
}

/// The paint shader's math in WGSL, without bindings or entry points.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_shader_wgsl_core() -> RuinStr {
    source(SHADER_CORE.as_str())
}

/// The paint shader's math in HLSL (`ruin_paint.hlsl`), without bindings or entry points.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_shader_hlsl() -> RuinStr {
    source(SHADER_HLSL.as_str())
}

/// HLSL bindings for [`ruin_shader_hlsl`] (`ruin_paint_bindings.hlsl`): the records bound as the wgpu renderer
/// binds them, a register's number the binding and its space the group, and the entry points `vs` and `fs`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_shader_hlsl_bindings() -> RuinStr {
    source(SHADER_HLSL_BINDINGS.as_str())
}

/// The effect shader in WGSL, whole, for [`RUIN_ITEM_EFFECT`](crate::records::RUIN_ITEM_EFFECT).
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_fx_shader_wgsl() -> RuinStr {
    source(FX_SHADER.as_str())
}

/// [`ruin_fx_shader_wgsl`] for a core that keeps colors past white
/// ([`ruin_core_set_keeps_light`](crate::lights::ruin_core_set_keeps_light)), into a float target.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_fx_shader_wgsl_hdr() -> RuinStr {
    source(FX_SHADER_HDR.as_str())
}

/// The effect shader's math in WGSL, without its binding or entry points.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_fx_shader_wgsl_core() -> RuinStr {
    source(FX_SHADER_CORE.as_str())
}

/// The effect shader's math in HLSL (`ruin_fx.hlsl`), without its binding or entry points.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_fx_shader_hlsl() -> RuinStr {
    source(FX_SHADER_HLSL.as_str())
}

/// HLSL binding for [`ruin_fx_shader_hlsl`] (`ruin_fx_bindings.hlsl`): its uniform at register b0, and the
/// entry points `vs` and `fs`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_fx_shader_hlsl_bindings() -> RuinStr {
    source(FX_SHADER_HLSL_BINDINGS.as_str())
}
