//! Properties: the table of what Ruin supports, the declaration parser, and how declarations apply to a computed
//! style.
mod appearance;
mod apply;
mod backgrounds;
mod color_adjust;
mod counters;
mod decl;
mod decor;
mod font_controls;
mod font_features;
mod form_box;
mod gaps;
mod identity;
mod image;
mod individual;
mod lists;
mod logical;
mod mask;
mod math;
mod motion;
mod multicol;
mod parse;
mod ruby;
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

pub(crate) use lists::display_named;
pub(crate) use logical::every_mapping;
pub(crate) use wide::inherits;
#[cfg(feature = "inspect")]
pub(crate) use wide::inspect_longhand;

pub use apply::*;
pub(crate) use color_adjust::user_agent;
pub use color_adjust::{AccentTarget, ColorAdjustDecl};
pub use decl::*;
pub use font_controls::FontControl;
pub(crate) use font_controls::{language as font_language, variations, width_keyword};
pub(crate) use font_features::feature_settings;
pub use form_box::FormBoxDecl;
pub(crate) use gaps::instead;
pub use gaps::{NOT_YET, not_yet};
pub use math::MathDepth;
pub use multicol::ColumnDecl;
pub use parse::*;
pub use shapes::ShapeDecl;
use shapes::basic_shape;
pub use table::*;
pub use text_spacing::{Spacing, TabSizeValue};
use values::*;
pub(crate) use values::{take_image, take_url};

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
