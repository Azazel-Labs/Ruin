//! Properties: the table of what Ruin supports, the declaration parser, and how declarations apply to a computed
//! style.
mod appearance;
mod apply;
mod backgrounds;
mod clamp;
mod color_adjust;
mod content;
mod counters;
mod decl;
mod decor;
pub(crate) mod font_details;
pub(crate) mod font_features;
mod gaps;
mod identity;
mod image;
mod image_set;
mod individual;
mod lists;
mod logical;
mod mask;
mod math;
mod motion;
mod multicol;
mod overlay;
mod parse;
mod ruby;
mod rules;
mod shapes;
mod skipping;
mod snap;
mod table;
mod tables;
mod text_box;
mod text_spacing;
mod timeline;
mod trigger;
mod values;
mod wide;
mod wide_values;
mod writing;

pub(crate) use lists::display_named;
pub(crate) use logical::every_mapping;
#[cfg(feature = "inspect")]
pub(crate) use wide::inspect_longhand;
pub(crate) use wide::{inherits, longhands, may_overlap};

pub use apply::*;
pub use clamp::ClampDecl;
pub(crate) use color_adjust::user_agent;
pub use color_adjust::{AccentTarget, ColorAdjustDecl};
pub use decl::*;
pub use font_details::FontDetailDecl;
pub(crate) use gaps::INSTEAD;
pub use gaps::{NOT_YET, not_yet};
pub(crate) use image_set::{take_image, uses_density};
pub use math::MathDepth;
pub use multicol::ColumnDecl;
pub use parse::*;
pub use rules::RuleDecl;
pub use shapes::ShapeDecl;
use shapes::basic_shape;
pub use table::*;
pub use text_spacing::{Spacing, TabSizeValue};
pub(crate) use values::take_url;
use values::*;

use std::sync::Arc;

use crate::dom::Status;

use crate::style::animation::{Animations, Direction, Fill};
use crate::style::computed::*;
use crate::style::corner::CornerShape;
use crate::style::token::{Tok, Token, lowercase, unescape};
use crate::style::transition::{Animatable, Easing, StepPosition, TransitionBehavior, TransitionProperty, Transitions};
use crate::style::values::*;

#[cfg(test)]
mod tests;
