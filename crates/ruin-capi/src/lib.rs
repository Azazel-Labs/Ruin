//! Ruin's C API: a page, its input and its draw data behind a C ABI, for an engine or app in C, C++ or any
//! language that calls C, drawn with its own GPU code.
//!
//! A program links this crate's static or dynamic library, includes `include/ruin.h` (generated from these
//! sources by `ruin-capi-gen`, and checked against them in CI), and makes two handles:
//!
//! - a [`RuinDocument`](document::RuinDocument): a page from HTML and CSS, brought up to date for a target's
//!   size with [`ruin_document_update`](document::ruin_document_update), which takes pointer, wheel, key and
//!   text input along the way;
//! - a [`RuinCore`](render::RuinCore): the render core, which [`ruin_core_update`](render::ruin_core_update)
//!   brings up to the document doing only the work its last update's damage needs, and which hands the program
//!   what its backend uploads and draws: byte ranges of nine buffers, rectangles of an R8 atlas, layer target
//!   sizes, passes and their items, and one shader, in WGSL ([`ruin_shader_wgsl`](shaders::ruin_shader_wgsl)) or as
//!   HLSL math that an engine binds its own way ([`shaders`]).
//!
//! ```c
//! RuinDocument *doc = ruin_document_from_html(html, RUIN_NUL);
//! RuinCore *core = ruin_core_new(8192);
//! for (;;) {
//!     ruin_document_pointer_move(doc, mouse_x, mouse_y);
//!     ruin_document_update(doc, width, height, scale);
//!     ruin_core_update(core, doc);
//!     my_backend_draw(core); // uploads the writes, draws the passes
//! }
//! ```
//!
//! [`records`] is the backend's half of the contract, written out field by field: the records the buffers hold,
//! the shader's bindings, and the numbers it reads. The header has it all as C structs and macros, with static
//! assertions of the records' sizes on both sides. `examples/c/main.c` is a backend in plain C that draws on the
//! CPU, checked against Ruin's own CPU renderer.
//!
//! No call unwinds into C: a panic comes back as [`RUIN_ERROR_PANIC`](ffi::RUIN_ERROR_PANIC), and leaves the
//! handle it happened in unusable. Strings are UTF-8, passed as a pointer and a length in bytes
//! ([`RUIN_NUL`](ffi::RUIN_NUL) for one that ends at a NUL byte). Each handle is freed by its own function, and
//! used by one thread at a time.

#![allow(unsafe_code)]

// The header has the modules in this order, each after those it uses: keep them apart so rustfmt doesn't sort them.
pub mod ffi;

pub mod records;

pub mod document;
pub mod textures;

pub mod input;

pub mod inspector;

pub mod drag;

pub mod density;

pub mod timing;

pub mod capture;

pub mod perf;

pub mod preferences;

pub mod media;

pub mod environment;

pub mod lottie;

pub mod jobs;

pub mod tree;

pub mod classes;

pub mod controls;

pub mod access;
pub mod dialogs;

pub mod domain;

pub mod events;

pub mod forms;

pub mod cues;

pub mod input_hints;

pub mod pads;

pub mod players;

pub mod touch;

pub mod text;

pub mod marks;

pub mod window;

pub mod strings;

pub mod immediate;

pub mod immediate_props;
pub mod immediate_spin;
pub mod immediate_widgets;

pub mod immediate_layout;

pub mod immediate_collections;

pub mod immediate_dock;

pub mod site;

pub mod markup;

pub mod custom;

#[cfg(feature = "browser")]
pub mod browser;

pub mod model;

pub mod model_calls;
pub mod model_lists;

pub mod translation;

pub mod effect_shapes;

pub mod effects;

pub mod layouts;

pub mod looks;

pub mod view_transition;

pub mod views3d;

pub mod scenes3d;

pub mod models3d;

pub mod voxels3d;

pub mod render;

pub mod lights;

pub mod frames;

pub mod passes3d;

pub mod shaders;

/// The version of the C API: it changes whenever a function, a struct, a constant or the renderer's shader
/// contract changes incompatibly. Compare it with [`ruin_abi_version`](ffi::ruin_abi_version).
pub const RUIN_ABI_VERSION: u32 = 25;
