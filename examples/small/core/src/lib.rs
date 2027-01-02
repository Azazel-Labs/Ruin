//! A page on a device with no room for the whole of Ruin. `ruin-small-bake` compiles the page ahead of time, on the
//! computer that builds the program, and [`Page`] lays it out here with Ruin's own flexbox layout, keeps the focus and
//! the list that scrolls, and says where everything is. Drawing it is the device's part, as each has its own kind of
//! screen.
#![no_std]
extern crate alloc;
// A computer has `f32::floor` and the rest of `std`; a small device has neither.
#[cfg(not(target_os = "none"))]
extern crate std as host;
// What the layout code finds by the name `std`.
#[macro_use]
extern crate ruin_small_std as std;
// And by the name `ruin_css`: how it sorts short lists.
extern crate self as ruin_css;

mod area;
/// Draws a page in 16-bit colors, for the many screens that take those.
pub mod color16;
/// What electronic paper needs of Ruin: `ruin::epaper`.
#[path = "../../../../crates/ruin-paint/src/epaper/mod.rs"]
#[allow(rustdoc::broken_intra_doc_links)]
pub mod epaper;
#[path = "../../../../crates/ruin-layout/src/flow/mod.rs"]
#[allow(dead_code, unused_imports, unused_macros, clippy::all)]
mod flow;
/// What `ruin-small-inspect` on a computer asks of the page, for builds that aren't shipped.
#[cfg(feature = "inspect")]
pub mod inspect;
#[doc(hidden)]
#[path = "../../../../crates/ruin-css/src/sort.rs"]
pub mod sort;
mod tree;

pub use area::Area;
pub use flow::{AlignContent, AlignItems};
pub use tree::{AUTO, Face, NONE, Node, PARTS, Page, Picture, St, lines};

/// A page, as the page compiler writes it: `Ui` in the file it makes.
pub trait Compiled: 'static {
    /// The screen's own kind of color.
    type Color: Copy + 'static;
    /// The screen, in pixels.
    const WIDTH: i32;
    const HEIGHT: i32;
    /// The element that scrolls, or `NONE`.
    const LIST: usize;
    /// Parents come before their children.
    const NODES: &'static [Node];
    const STYLES: &'static [St<Self::Color>];
    const TEXTS: &'static [&'static str];
    const FACES: &'static [Face];
    /// The letters' pictures, as the screen's kind of color has them.
    const GLYPHS: &'static [u8];
    /// How much of each pixel of a rounded corner is covered, of 15, by its radius.
    const CORNERS: &'static [&'static [u8]];
    /// The color that's none.
    const CLEAR: Self::Color;
}
