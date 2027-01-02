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
//! RuinDocument *doc = ruin_document_from_html(ruin_str(html));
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
//! assertions of the records' sizes on both sides. `examples/c/backend.h` is a backend in plain C that draws on the
//! CPU, checked against Ruin's own CPU renderer.
//!
//! No call unwinds into C: a panic comes back as [`RUIN_ERROR_PANIC`](ffi::RUIN_ERROR_PANIC), and leaves the
//! handle it happened in unusable. Strings are UTF-8, each a pointer and a length in bytes
//! ([`RuinStr`](ffi::RuinStr)). Each handle is freed by its own function, and
//! used by one thread at a time.

#![allow(unsafe_code)]

// The header has the modules in this order, each after those it uses: keep them apart so rustfmt doesn't sort them.
pub mod ffi;

#[cfg(feature = "gpu")]
pub mod records;

pub mod document;
pub mod files;

pub mod cook;

pub mod problems;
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

pub mod dialogs;

pub mod access;

pub mod narrator;

pub mod domain;

pub mod events;

pub mod cues;

pub mod input_hints;

pub mod pads;

pub mod players;

pub mod touch;

pub mod text;

pub mod marks;

pub mod window;

#[cfg(feature = "im")]
pub mod strings;

#[cfg(feature = "im")]
pub mod immediate;

#[cfg(feature = "im")]
pub mod immediate_props;
#[cfg(feature = "im")]
pub mod immediate_spin;
#[cfg(feature = "im")]
pub mod immediate_widgets;

#[cfg(feature = "im")]
pub mod immediate_list;

#[cfg(feature = "im")]
pub mod immediate_layout;

#[cfg(feature = "im")]
pub mod immediate_collections;

#[cfg(feature = "im")]
pub mod immediate_dock;

#[cfg(feature = "im")]
pub mod immediate_toasts;

pub mod site;

pub mod reconciler;

#[cfg(feature = "im")]
pub mod immediate_site;

pub mod markup;

#[cfg(feature = "components")]
pub mod theme;

pub mod custom;

#[cfg(feature = "browser")]
pub mod browser;

#[cfg(feature = "code-editor")]
pub mod code_suggestions; // before the editor, whose options have its settings: the header is in this order

#[cfg(feature = "code-editor")]
pub mod code_answers; // after the suggestions, whose ranges and edits it has

#[cfg(feature = "code-editor")]
pub mod code_editor;

#[cfg(feature = "bind")]
pub mod model;

#[cfg(feature = "bind")]
pub mod model_calls;
#[cfg(feature = "bind")]
pub mod model_lists;
#[cfg(feature = "bind")]
pub mod model_uses;

#[cfg(feature = "bind")]
pub mod translation;

pub mod effect_shapes;

pub mod effects;

pub mod layouts;

pub mod looks;

pub mod view_transition;
#[cfg(feature = "views3d")]
pub mod views3d;

#[cfg(feature = "views3d")]
pub mod scenes3d;

#[cfg(feature = "views3d")]
pub mod models3d;

#[cfg(feature = "views3d")]
pub mod voxels3d;

#[cfg(feature = "views3d")]
pub mod gizmos3d;

#[cfg(feature = "views3d")]
pub mod cut3d;
#[cfg(feature = "views3d")]
pub mod show3d;
#[cfg(feature = "views3d")]
pub mod solids3d;
#[cfg(feature = "views3d")]
pub mod splines3d;

#[cfg(feature = "views3d")]
pub mod charts3d;

#[cfg(feature = "views3d")]
pub mod handles3d;

#[cfg(feature = "views3d")]
pub mod volumes3d;

#[cfg(feature = "views3d")]
pub mod orbit3d;

#[cfg(feature = "gpu")]
pub mod render;

#[cfg(feature = "gpu")]
pub mod frames;

#[cfg(feature = "gpu")]
pub mod passes3d;

#[cfg(feature = "gpu")]
pub mod world;

pub mod shapes;

#[cfg(feature = "gpu")]
pub mod compare;

#[cfg(feature = "gpu")]
pub mod shaders;

#[cfg(all(test, feature = "im"))]
mod parity;

/// The version of the C API: it changes whenever a function, a struct, a constant or the renderer's shader
/// contract changes incompatibly. Compare it with [`ruin_abi_version`](ffi::ruin_abi_version).
pub const RUIN_ABI_VERSION: u32 = 27;
