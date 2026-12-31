//! Part of [Ruin](https://docs.rs/ruin), a fast UI system for games and apps: its layout, its text and the shapes
//! its effects draw. Use them through `ruin`, which has these modules at the same paths and is the API that's kept
//! stable; what's hidden from these docs is Ruin's own.
//!
//! A crate of its own so that it compiles beside the rest of Ruin, and only when it or `ruin-css` changes.

#[doc(hidden)]
pub mod blend;
#[doc(hidden)]
pub mod flow;
pub mod fx;
pub mod jobs;
pub mod layout;
pub mod text;

// At the paths they have in `ruin`, for the code here and its examples.
#[doc(hidden)]
pub use ruin_css::{atomic, dom, hash, style};
