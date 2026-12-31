//! Part of [Ruin](https://docs.rs/ruin), a fast UI system for games and apps: its markup and CSS readers and the
//! cascade. Use them through `ruin`, which has these modules at the same paths and is the API that's kept stable;
//! what's hidden from these docs is Ruin's own.
//!
//! A crate of its own so that they compile once, beside the rest of Ruin and for `ruin-macros`, which checks what
//! it's given with them.

#[doc(hidden)]
pub mod atomic;
mod change;
pub mod cook;
pub mod dom;
#[doc(hidden)]
pub mod grapheme;
#[doc(hidden)]
pub mod hash;
#[doc(hidden)]
pub mod packed;
#[doc(hidden)]
pub mod sort;
pub mod style;
mod when;

pub use change::{Change, SetError};
