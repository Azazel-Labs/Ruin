//! What transforms a box besides `transform`: `translate`, `rotate` and `scale`, and CSS Motion Path's `offset-*`
//! properties, which place it along a path; and `transform-box`, the box its transform is resolved against.

use std::sync::{Arc, LazyLock};

use super::{BasicShape, ComputedStyle};
use crate::style::values::{Length, TransformFn};

/// `translate`, `rotate` and `scale`, each as the transform functions it stands for (empty for `none`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndividualTransforms {
    pub translate: Arc<[TransformFn]>,
    pub rotate: Arc<[TransformFn]>,
    pub scale: Arc<[TransformFn]>,
}

/// The `offset-*` properties and `transform-box`, all initial by default.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionPath {
    /// `offset-path`'s path.
    pub path: OffsetPath,
    /// `offset-path`'s `<coord-box>`: the box of the containing block a ray or a shape is in.
    pub coord_box: CoordBox,
    /// `offset-distance`: how far along the path the box is; a percentage is of the path's length.
    pub distance: Length,
    pub rotate: OffsetRotate,
    /// `offset-anchor`: the point of the box put on the path, over its border box; `None` for `auto` (its
    /// `transform-origin`).
    pub anchor: Option<(Length, Length)>,
    pub position: OffsetPosition,
    /// `transform-box`, kept here as it's as rare.
    pub transform_box: TransformBox,
}

impl Default for MotionPath {
    fn default() -> Self {
        MotionPath {
            path: OffsetPath::None,
            coord_box: CoordBox::BorderBox,
            distance: Length::ZERO,
            rotate: OffsetRotate::default(),
            anchor: None,
            position: OffsetPosition::Normal,
            transform_box: TransformBox::ViewBox,
        }
    }
}

/// `offset-path`'s path.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum OffsetPath {
    #[default]
    None,
    /// `path()`: svg path data in pixels from the box's own top left corner, where it's laid out (as browsers
    /// place it).
    Path(Arc<str>),
    Ray(Ray),
    /// `circle()`, `ellipse()`, `inset()` or `polygon()`, in the containing block's [`CoordBox`]; `at` says whether
    /// a circle or an ellipse named its center (else `offset-position` gives it, if it gives one).
    Shape {
        shape: Arc<BasicShape>,
        at: bool,
    },
    /// A `<coord-box>` alone: that box of the containing block, its corners rounded as the containing block's are.
    Box,
}

/// `ray()`: a line from a point, at an angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Degrees clockwise from straight up.
    pub angle: f32,
    pub size: RaySize,
    /// `contain`: short enough that the box stays inside the containing block (by half its larger side).
    pub contain: bool,
    /// `at <position>` in the containing block; `None` for `offset-position`'s, or the center without one.
    pub at: Option<(Length, Length)>,
}

/// How long a `ray()` is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RaySize {
    #[default]
    ClosestSide,
    ClosestCorner,
    FarthestSide,
    FarthestCorner,
    /// To where it leaves the containing block.
    Sides,
}

/// A `<coord-box>`. In CSS layout, `fill-box` is the content box and `stroke-box` and `view-box` the border box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoordBox {
    ContentBox,
    PaddingBox,
    #[default]
    BorderBox,
    FillBox,
    StrokeBox,
    ViewBox,
}

/// `offset-rotate`: `auto` or `reverse` turn the box with the path's direction (`reverse` half a turn more),
/// then by `angle` degrees; without either it's turned by `angle` alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetRotate {
    pub follow: RotateFollow,
    pub angle: f32,
}

impl OffsetRotate {
    /// Whether it turns with the path's direction (`auto` or `reverse`).
    pub fn follows(&self) -> bool {
        self.follow != RotateFollow::Fixed
    }

    /// Whether `self` and `to` interpolate: both follow the path, or neither does. Others switch halfway, as
    /// CSS's discrete animation does.
    pub fn interpolates(&self, to: &OffsetRotate) -> bool {
        self.follows() == to.follows()
    }

    /// `e` of the way from `self` to `to`: their angles mix (`reverse` as `auto` half a turn more) when they
    /// [interpolate](OffsetRotate::interpolates).
    pub fn mix(&self, to: &OffsetRotate, e: f32) -> OffsetRotate {
        if !self.interpolates(to) {
            return if e < 0.5 { *self } else { *to };
        }
        let angle = |r: &OffsetRotate| r.angle + if r.follow == RotateFollow::Reverse { 180.0 } else { 0.0 };
        if self.follow == to.follow {
            return OffsetRotate {
                follow: self.follow,
                angle: self.angle + (to.angle - self.angle) * e,
            };
        }
        OffsetRotate {
            follow: RotateFollow::Auto,
            angle: angle(self) + (angle(to) - angle(self)) * e,
        }
    }
}

impl Default for OffsetRotate {
    fn default() -> Self {
        OffsetRotate {
            follow: RotateFollow::Auto,
            angle: 0.0,
        }
    }
}

/// Whether `offset-rotate` follows the path's direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RotateFollow {
    #[default]
    Auto,
    Reverse,
    /// An angle alone.
    Fixed,
}

/// `offset-position`: where a ray starts, and a circle's or ellipse's center, when they don't say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum OffsetPosition {
    #[default]
    Normal,
    /// The box's own top left corner.
    Auto,
    /// A point in the containing block's [`CoordBox`].
    At(Length, Length),
}

/// `transform-box`: what `transform-origin` and a transform's percentages are of. In CSS layout, `fill-box` is the
/// content box and `stroke-box` and `view-box` the border box; an svg element's `content-box` is its `fill-box`
/// and `border-box` its `stroke-box`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransformBox {
    ContentBox,
    BorderBox,
    FillBox,
    StrokeBox,
    #[default]
    ViewBox,
}

impl ComputedStyle {
    /// Whether the box is transformed: by `transform`, by `translate`, `rotate` or `scale`, or along an
    /// `offset-path`.
    pub fn has_transform(&self) -> bool {
        !self.transform.is_empty() || self.individual_transforms.is_some() || self.has_motion_path()
    }

    /// Whether it's placed along an `offset-path`.
    #[inline]
    pub fn has_motion_path(&self) -> bool {
        self.motion.as_deref().is_some_and(|m| m.path != OffsetPath::None)
    }

    /// The box's whole transform but for its motion path: `translate`, then `rotate`, then `scale`, then
    /// `transform`'s functions, as CSS composes them (the motion path goes after the first three, see
    /// [`ComputedStyle::motion_at`]). Borrowed unless one of the first three is set.
    pub fn transforms(&self) -> std::borrow::Cow<'_, [TransformFn]> {
        match &self.individual_transforms {
            None => std::borrow::Cow::Borrowed(&self.transform),
            Some(i) => std::borrow::Cow::Owned(
                i.translate
                    .iter()
                    .chain(i.rotate.iter())
                    .chain(i.scale.iter())
                    .chain(self.transform.iter())
                    .cloned()
                    .collect(),
            ),
        }
    }

    /// Where in [`ComputedStyle::transforms`] the motion path's transform goes: after `translate`, `rotate` and
    /// `scale`, before `transform`.
    pub fn motion_at(&self) -> usize {
        self.individual_transforms
            .as_deref()
            .map_or(0, |i| i.translate.len() + i.rotate.len() + i.scale.len())
    }

    /// The `offset-*` properties and `transform-box`.
    pub fn motion(&self) -> &MotionPath {
        static INITIAL: LazyLock<MotionPath> = LazyLock::new(MotionPath::default);
        self.motion.as_deref().unwrap_or(&INITIAL)
    }

    /// Its `transform-box`.
    #[inline]
    pub fn transform_box(&self) -> TransformBox {
        self.motion
            .as_deref()
            .map_or(TransformBox::ViewBox, |m| m.transform_box)
    }

    pub(crate) fn set_motion(&mut self, change: impl FnOnce(&mut MotionPath)) {
        let mut m = self.motion.as_deref().cloned().unwrap_or_default();
        change(&mut m);
        self.motion = (m != MotionPath::default()).then(|| Arc::new(m));
    }

    /// Sets one of `translate`, `rotate` and `scale` (by `part`), dropping the three when all are `none`.
    pub(crate) fn set_individual_transform(
        &mut self,
        part: fn(&mut IndividualTransforms) -> &mut Arc<[TransformFn]>,
        value: Arc<[TransformFn]>,
    ) {
        let mut parts = self.individual_transforms.as_deref().cloned().unwrap_or_default();
        *part(&mut parts) = value;
        self.individual_transforms = (parts != IndividualTransforms::default()).then(|| Arc::new(parts));
    }
}
