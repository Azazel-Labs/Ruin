//! Shapes for effects: glowing lines, discs, arcs and rectangles, and the effects a page names in CSS
//! ([`effect`], [`lightning`]).
//!
//! Build a frame's shapes in an [`Fx`], then draw it: on the GPU with `gpu::FxRenderer` (feature `wgpu`), on the CPU
//! with [`cpu::render`], or with a renderer of your own and [`SHADER`].

#[cfg(any(feature = "wgpu", feature = "wgpu-30"))]
pub mod gpu;

#[doc(inline)]
pub use ruin_layout::fx::*;
