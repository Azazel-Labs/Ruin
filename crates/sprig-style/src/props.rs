//! Properties: the table of what Sprig supports, the declaration parser, and how declarations apply to a computed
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

use sprig_dom::Status;

use crate::animation::{Animations, Direction, Fill};
use crate::computed::*;
use crate::token::{Tok, Token, lowercase, unescape};
use crate::transition::{Animatable, Easing, StepPosition, TransitionBehavior, TransitionProperty, Transitions};
use crate::values::*;

#[cfg(test)]
mod tests;
