//! Properties: the table of what Ruin supports, the declaration parser, and how declarations apply to a computed
//! style.
mod apply;
mod counters;
mod decl;
mod font_features;
mod identity;
mod image;
mod individual;
mod lists;
mod logical;
mod parse;
mod ruby;
mod snap;
mod table;
mod values;
mod wide;
mod wide_values;

pub(crate) use logical::every_mapping;
pub(crate) use wide::inherits;
#[cfg(feature = "inspect")]
pub(crate) use wide::inspect_longhand;

pub use apply::*;
pub use decl::*;
pub use parse::*;
pub use table::*;
use values::*;
pub(crate) use values::{take_image, take_url};

use std::sync::Arc;

use crate::dom::Status;

use crate::style::animation::{Animations, Direction, Fill};
use crate::style::computed::*;
use crate::style::token::{Tok, Token, lowercase, unescape};
use crate::style::transition::{Animatable, Easing, StepPosition, TransitionBehavior, TransitionProperty, Transitions};
use crate::style::values::*;

#[cfg(test)]
mod tests;
