//! Part of [Ruin](https://docs.rs/ruin), a fast UI system for games and apps: its display lists, its CPU renderer,
//! 3D views, Lottie, images and electronic paper. Use them through `ruin`, which has these modules at the same paths and is the API
//! that's kept stable; what's hidden from these docs is Ruin's own.
//!
//! A crate of its own so that it compiles beside the rest of Ruin, and only when it or what it's built on changes.

pub mod epaper;
pub mod image;
pub mod paint;

// At the paths they have in `ruin`, for the code here and its examples.
#[doc(hidden)]
pub use ruin_css::{atomic, dom, hash, style};
#[doc(hidden)]
pub use ruin_layout::{fx, jobs, layout, text};
