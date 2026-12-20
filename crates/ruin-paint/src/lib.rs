//! Ruin's paint: the display list and the CPU reference renderer.
//!
//! [`build`] walks a [`LayoutResult`] in paint order and emits a flat [`DisplayList`]: rounded-rect fills
//! (solid or gradient), borders, box shadows, glyph runs, clips, opacity layers, and the slots of `canvas`
//! elements, where the host draws its own content between Ruin's. Every renderer draws the same list;
//! [`cpu::render`] is the reference the GPU renderer is checked against.
//!
//! What a page draws from outside its markup (the Lottie animations of its `lottie` elements, and the clock they
//! play by) comes in as [`Media`].

mod animation;
mod border_image;
mod builder;
pub mod capture;
mod clip;
pub mod cpu;
mod decor;
mod delta;
mod discrete;
mod draw;
pub mod edges;
mod fade;
mod fallback;
mod filter;
mod filter_animation;
mod hit;
mod index;
mod list;
pub mod lottie;
mod media;
mod picture;
mod recolor;
mod redraw;
mod repaint;
mod resize;
mod scene;
mod seam;
mod shadow;
mod splice;
mod svg;
mod text;
mod text_shadow;
mod tile;
mod transform;
pub mod vector;
pub mod view3d;
mod windows;

pub use delta::{FrameDelta, Mirror};
pub use ruin_dom::NodeId;
pub use ruin_image;
pub use splice::{slide, splice};

use ruin_hash::FastMap;
use std::ops::Range;
use std::sync::Arc;

use discrete::Running;
use fade::Fades;
use ruin_dom::{Atom, Atoms, Tree};
pub use ruin_layout::RRect;
use ruin_layout::{BoxLayout, Held, InlineSpan, Item, LayoutResult, Rect, TextLayout};
use ruin_style::Styles;
use ruin_style::computed::{
    BlendMode, BorderStyle, ClipPathValue, ComputedStyle, Decoration, DecorationStyle, ImageOrientation,
    ImageRendering, Isolation, MaskValue, ObjectFit, Overflow, ScrollbarWidth, TextOverflow, UserSelect, Visibility,
};
use ruin_style::transition::{Animatable, Track};
use ruin_style::values::{
    BG_ORIGIN, BgImage, BgRepeat, BgSize, Color, Gradient, GradientKind, Length, LengthCtx, RadialSize, TransformFn,
};
use ruin_text::{FontId, Line, Paragraph, ParagraphParams, TextAlign, TextEngine};

pub use animation::{animated, animated_tracks};
pub use builder::*;
pub use decor::*;
pub use fallback::Fallback;
use fallback::index_mismatch;
pub use filter::*;
pub use filter_animation::*;
pub use hit::path_contains;
pub use index::*;
pub use list::*;
pub use media::*;
pub use picture::{MAX_PICTURE_TILES, Picture};
use recolor::*;
pub use repaint::*;
pub use scene::*;
pub use seam::SeamUnderlay;
pub use shadow::AnimatedShadow;
use text::*;
pub use tile::Tile;
pub use transform::*;
pub use windows::*;

#[cfg(test)]
mod tests;
