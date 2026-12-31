//! CSS Shapes' properties: what lines beside a float wrap around in place of its margin box (`shape-outside`), how
//! far from it they keep (`shape-margin`), and how opaque an image is where it's part of the shape
//! (`shape-image-threshold`). Rare, so kept together in one group that most styles don't have.

use std::sync::{Arc, LazyLock};

use super::{BasicShape, ComputedStyle};
use crate::style::values::{BgImage, Length};

/// `shape-outside`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ShapeOutside {
    /// `none`: the float's margin box.
    #[default]
    None,
    /// A box of the float's, with its rounded corners.
    Box(ShapeBox),
    /// A basic shape in that box.
    Shape(Arc<BasicShape>, ShapeBox),
    /// Where an image over the content box is more opaque than `shape-image-threshold`.
    Image(Arc<BgImage>),
}

/// The box a float's shape is, or is in: `<shape-box>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeBox {
    #[default]
    Margin,
    Border,
    /// Along the middle of the borders.
    HalfBorder,
    Padding,
    Content,
}

/// The shape properties an element has; [`ComputedStyle::float_shape`] has them, initial where unset.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatShape {
    pub outside: ShapeOutside,
    /// `shape-margin`: a percentage is of the containing block's width.
    pub margin: Length,
    /// `shape-image-threshold`, from 0 to 1.
    pub threshold: f32,
}

impl Default for FloatShape {
    fn default() -> FloatShape {
        FloatShape {
            outside: ShapeOutside::None,
            margin: Length::ZERO,
            threshold: 0.0,
        }
    }
}

static INITIAL: LazyLock<FloatShape> = LazyLock::new(FloatShape::default);

impl ComputedStyle {
    /// Its shape properties, initial where unset.
    pub fn float_shape(&self) -> &FloatShape {
        self.shape.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_float_shape(&mut self, change: impl FnOnce(&mut FloatShape)) {
        let mut shape = self.float_shape().clone();
        change(&mut shape);
        self.shape = (shape != *INITIAL).then(|| Arc::new(shape));
    }
}
