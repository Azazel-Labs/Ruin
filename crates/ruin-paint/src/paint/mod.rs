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
mod background;
mod border_image;
mod builder;
pub mod capture;
#[cfg(feature = "terminal")]
pub mod cells;
mod changes;
mod clip;
mod corners;
pub mod cpu;
mod crisp;
mod decor;
mod delta;
mod discrete;
mod draw;
pub mod edges;
mod fade;
mod fallback;
mod filter;
mod filter_animation;
#[doc(hidden)]
pub mod heat;
mod hit;
mod index;
mod inline_boxes;
mod list;
pub mod lottie;
mod mask;
#[cfg(feature = "math")]
mod math;
mod media;
mod motion;
mod page_canvas;
mod picture;
mod plain;
mod raised;
pub mod ramp;
mod recolor;
mod redraw;
mod repaint;
mod resize;
mod rules;
mod scene;
mod scrollbar;
mod seam;
mod shadow;
mod splice;
mod svg;
mod tables;
mod text;
mod text_decor;
mod text_highlight;
mod text_order;
mod text_shadow;
mod tile;
mod tiling;
mod transform;
pub mod vector;
pub mod view3d;
mod view_transition;
pub mod vision;
mod web_bars;
mod windows;

pub use crate::dom::NodeId;
pub use crate::image;
pub use delta::{FrameDelta, Mirror};
pub use splice::{slide, splice};

use crate::hash::{FastMap, SlimMap};
use std::ops::Range;
use std::sync::Arc;

use crate::dom::{Atom, Atoms, Tree};
pub use crate::layout::RRect;
use crate::layout::{BoxLayout, Held, Item, LayoutResult, Rect, TextLayout};
use crate::style::NaturalSize;
use crate::style::Styles;
use crate::style::computed::{
    BlendMode, BorderStyle, ClipPathValue, ComputedStyle, Decoration, DecorationStyle, ImageOrientation,
    ImageRendering, Isolation, ObjectFit, Overflow, ScrollbarWidth, TextOverflow, Visibility,
};
use crate::style::corner;
use crate::style::transition::{Animatable, Track};
use crate::style::values::{
    BG_ORIGIN, BgImage, BgRepeat, BgSize, Color, Gradient, GradientKind, Hue, Length, LengthCtx, Mixing, TransformFn,
};
use crate::text::{FontId, Line, Paragraph, ParagraphParams, TextAlign, TextEngine, TextFields};
use discrete::{Running, kind, kinds};
use fade::Fades;

pub use animation::{animated, animated_tracks};
use background::*;
pub use builder::*;
use changes::*;
use corners::{Shaped, constrain};
pub use corners::{Shapes, samples_corners};
pub use decor::*;
pub use fallback::Fallback;
use fallback::index_mismatch;
pub use filter::*;
pub use filter_animation::*;
pub use hit::path_contains;
pub use index::*;
use inline_boxes::*;
pub use list::*;
pub use media::*;
pub use motion::{motion_transform, transform_rect};
use page_canvas::{DrawnBy, PageCanvas, canvas_rect, with_canvas};
pub use picture::{MAX_PICTURE_TILES, Picture};
use plain::Plain;
use recolor::*;
pub use repaint::*;
#[doc(inline)]
pub use ruin_layout::blend::Blend;
use rules::rules_scroll;
pub use scene::*;
pub use scrollbar::*;
pub use seam::SeamUnderlay;
pub use shadow::AnimatedShadow;
use text::*;
pub use tile::Tile;
pub use tiling::{DECOR_IMAGES, MASK};
use tiling::{Moved, Tiling};
pub use transform::*;
#[doc(hidden)]
pub use view_transition::{Fading, Snapshot, ViewPicture, ViewTransition};
pub use web_bars::{WebBarUse, scrollbar_travel, web_bar_part};
pub use windows::*;

#[cfg(test)]
mod tests;
