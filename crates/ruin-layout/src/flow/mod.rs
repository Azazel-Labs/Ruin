//! Ruin's box layout: CSS block, flexbox and grid, computed over a tree the caller owns.
//!
//! It began as a copy of [Taffy](https://github.com/DioxusLabs/taffy) 0.16 (MIT, see `LICENSE`) and is
//! Ruin's own from there: cut to the algorithms Ruin lays out with, without pointers in its lengths, and
//! changed to fit how Ruin builds and caches its boxes.
//!
//! The caller implements the traits in [`tree::traits`] (notably [`LayoutPartialTree`]) over its own
//! nodes and calls [a set of functions](crate::flow::compute) such as [`compute_flexbox_layout`] and
//! [`compute_grid_layout`], one node at a time, dispatching and caching as it likes.
#![warn(missing_docs)]
#![warn(clippy::missing_docs_in_private_items)]

pub mod compute;
pub mod geometry;
pub mod prelude;
pub mod style;
pub mod style_helpers;
pub mod tree;
#[macro_use]
pub mod util;

#[doc(inline)]
pub use crate::flow::compute::compute_flexbox_layout;
pub use crate::flow::compute::detailed_info::*;
#[doc(inline)]
pub use crate::flow::compute::{
    OofLayoutResult, compute_cached_layout, compute_hidden_layout, compute_leaf_layout, compute_oof_layout,
    compute_oof_layout_for_area, compute_root_layout, resolve_static_offset, round_layout,
};
#[doc(inline)]
pub use crate::flow::compute::{compute_block_align_content_offset, compute_block_layout};
#[doc(inline)]
pub use crate::flow::compute::{compute_grid_lanes_layout, compute_grid_layout};
#[doc(inline)]
pub use crate::flow::style::Style;
#[doc(inline)]
pub use crate::flow::tree::traits::*;

pub use crate::flow::compute::*;
pub use crate::flow::geometry::*;
pub use crate::flow::style::*;
pub use crate::flow::tree::*;
pub use crate::flow::util::*;
