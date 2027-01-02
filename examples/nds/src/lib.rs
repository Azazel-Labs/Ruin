//! A toy xylophone in HTML and CSS on the Nintendo DS: a page for each screen, compiled ahead of time (`build.rs`), laid
//! out by `ruin-small`, and drawn in 16-bit colors. `game` puts them on the console.
#![no_std]
// Each page has a painter made for it, of the same files. The painter is shared with displays whose colors are another type.
#![allow(clippy::duplicate_mod, clippy::unnecessary_cast)]
extern crate alloc;

pub mod app;
pub mod sound;
pub mod top;
pub mod touch;

/// Either screen, in pixels.
pub const WIDE: usize = 256;
pub const HIGH: usize = 192;
