//! Sprig's paint: the display list and the CPU reference renderer.
//!
//! [`build`] walks a [`LayoutResult`] in paint order and emits a flat [`DisplayList`]: rounded-rect fills
//! (solid or gradient), borders, box shadows, glyph runs, clips, opacity layers, and the slots of `canvas`
//! elements, where the host draws its own content between Sprig's. Every renderer draws the same list;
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
pub use splice::{slide, splice};
pub use sprig_dom::NodeId;
pub use sprig_image;

use sprig_hash::FastMap;
use std::ops::Range;
use std::sync::Arc;

use discrete::Running;
use fade::Fades;
use sprig_dom::{Atom, Atoms, Tree};
pub use sprig_layout::RRect;
use sprig_layout::{BoxLayout, Held, InlineSpan, Item, LayoutResult, Rect, TextLayout};
use sprig_style::Styles;
use sprig_style::computed::{
    BlendMode, BorderStyle, ClipPathValue, ComputedStyle, Decoration, DecorationStyle, ImageOrientation,
    ImageRendering, Isolation, MaskValue, ObjectFit, Overflow, ScrollbarWidth, TextOverflow, UserSelect, Visibility,
};
use sprig_style::transition::{Animatable, Track};
use sprig_style::values::{
    BG_ORIGIN, BgImage, BgRepeat, BgSize, Color, Gradient, GradientKind, Length, LengthCtx, RadialSize, TransformFn,
};
use sprig_text::{FontId, Line, Paragraph, ParagraphParams, TextAlign, TextEngine};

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
