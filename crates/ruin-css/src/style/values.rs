//! Value types and their parsers.
mod color_fns;
mod color_spaces;
mod colors;
mod image;
mod input;
mod parse;

pub use color_fns::{Hue, Mixing};
pub(crate) use color_fns::{contrast_color, older_form};
pub use color_spaces::Space;
// For the pictures of ruin-paint.
#[doc(hidden)]
pub use color_spaces::{convert, hlg_scene, hlg_shown, pq_to_linear};
pub use colors::*;
pub use image::{BgImage, ImageOption};
pub use input::*;
pub use parse::*;

use std::sync::Arc;

use crate::style::calc::{self, Value};
pub use crate::style::calc::{Calc, SizeLimit};
use crate::style::token::{Tok, Token, lowercase};

/// A length as written. Computed styles keep lengths in this form: relative units resolve against the element's own
/// font size and line height, the root's, or the viewport at layout and paint, through [`LengthCtx`].
///
/// Absolute units (`cm`, `mm`, `Q`, `in`, `pt`, `pc`) are pixels once parsed, at 96 to the inch. The small, large
/// and dynamic viewport units (`svh`, `lvw`, `dvmin` and so on) are the viewport's, which doesn't change with
/// browser chrome here, and so are the logical ones (`vi`, `vb`) in horizontal writing. Container units are of
/// the nearest query container's content box (`cqi` is `cqw` and `cqb` is `cqh` in horizontal writing), and of
/// the viewport on an axis with none, as in CSS. `ex`, `ch`, `cap` and `ic` are of the element's font, as
/// [`FontUnits`] has it, and their root forms (`rex` and so on) of the root's.
// A byte for the unit lets Size carry either a Length or a SizeLimit in eight bytes.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Px(f32),
    Percent(f32),
    Em(f32),
    Rem(f32),
    Vw(f32),
    Vh(f32),
    Vmin(f32),
    Vmax(f32),
    /// Of the element's line height.
    Lh(f32),
    /// Of the root's line height.
    Rlh(f32),
    /// Of the query container's width (`cqw`, `cqi`).
    Cqw(f32),
    /// Of the query container's height (`cqh`, `cqb`).
    Cqh(f32),
    Cqmin(f32),
    Cqmax(f32),
    /// Of the height of the font's `x`.
    Ex(f32),
    /// Of the advance of the font's `0`.
    Ch(f32),
    /// Of the height of the font's capitals.
    Cap(f32),
    /// Of the advance of the font's `水`.
    Ic(f32),
    /// `ex`, `ch`, `cap` and `ic` of the root.
    Rex(f32),
    Rch(f32),
    Rcap(f32),
    Ric(f32),
    /// `calc()`, `min()`, `max()` or `clamp()` of more than one unit.
    Calc(Calc),
}

impl Length {
    pub const ZERO: Length = Length::Px(0.0);

    /// Pixels, or `None` for a percentage (which only the caller can resolve), or a calc with one.
    #[inline]
    pub fn to_px(self, ctx: &LengthCtx) -> Option<f32> {
        Some(match self {
            Length::Px(v) => v,
            Length::Percent(_) => return None,
            Length::Em(v) => v * ctx.font_size,
            Length::Rem(v) => v * ctx.root_font_size,
            Length::Vw(v) => v * ctx.viewport.0 / 100.0,
            Length::Vh(v) => v * ctx.viewport.1 / 100.0,
            Length::Vmin(v) => v * ctx.viewport.0.min(ctx.viewport.1) / 100.0,
            Length::Vmax(v) => v * ctx.viewport.0.max(ctx.viewport.1) / 100.0,
            Length::Lh(v) => v * ctx.line_height,
            Length::Rlh(v) => v * ctx.root_line_height,
            Length::Cqw(v) => v * ctx.container.0 / 100.0,
            Length::Cqh(v) => v * ctx.container.1 / 100.0,
            Length::Cqmin(v) => v * ctx.container.0.min(ctx.container.1) / 100.0,
            Length::Cqmax(v) => v * ctx.container.0.max(ctx.container.1) / 100.0,
            Length::Ex(v) => v * ctx.units.ex * ctx.font_size,
            Length::Ch(v) => v * ctx.units.ch * ctx.font_size,
            Length::Cap(v) => v * ctx.units.cap * ctx.font_size,
            Length::Ic(v) => v * ctx.units.ic * ctx.font_size,
            Length::Rex(v) => v * ctx.root_units.ex * ctx.root_font_size,
            Length::Rch(v) => v * ctx.root_units.ch * ctx.root_font_size,
            Length::Rcap(v) => v * ctx.root_units.cap * ctx.root_font_size,
            Length::Ric(v) => v * ctx.root_units.ic * ctx.root_font_size,
            Length::Calc(c) => return c.to_px(ctx),
        })
    }

    /// Pixels, with percentages of `basis`.
    #[inline]
    pub fn resolve(self, basis: f32, ctx: &LengthCtx) -> f32 {
        match self {
            Length::Percent(p) => p * basis / 100.0,
            Length::Calc(c) => c.resolve(basis, ctx),
            l => l.to_px(ctx).unwrap_or(0.0),
        }
    }

    /// It when it isn't below 0, which a math function's result (`math`) is raised to.
    pub(crate) fn at_least_zero(self, math: bool) -> Option<Length> {
        let v = match self {
            Length::Calc(c) => return c.at_least_zero(),
            Length::Px(v)
            | Length::Percent(v)
            | Length::Em(v)
            | Length::Rem(v)
            | Length::Vw(v)
            | Length::Vh(v)
            | Length::Vmin(v)
            | Length::Vmax(v)
            | Length::Lh(v)
            | Length::Rlh(v)
            | Length::Cqw(v)
            | Length::Cqh(v)
            | Length::Cqmin(v)
            | Length::Cqmax(v)
            | Length::Ex(v)
            | Length::Ch(v)
            | Length::Cap(v)
            | Length::Ic(v)
            | Length::Rex(v)
            | Length::Rch(v)
            | Length::Rcap(v)
            | Length::Ric(v) => v,
        };
        match v >= 0.0 {
            true => Some(self),
            false => math.then_some(Length::ZERO),
        }
    }

    /// Whether it's a percentage, or a calc with one.
    pub fn has_percent(self) -> bool {
        match self {
            Length::Percent(_) => true,
            Length::Calc(c) => c.has_percent(),
            _ => false,
        }
    }

    /// Whether it depends on the viewport's size: container units do too, on an axis with no container.
    pub fn uses_viewport(self) -> bool {
        match self {
            Length::Vw(_) | Length::Vh(_) | Length::Vmin(_) | Length::Vmax(_) => true,
            Length::Cqw(_) | Length::Cqh(_) | Length::Cqmin(_) | Length::Cqmax(_) => true,
            Length::Calc(c) => c.uses_viewport(),
            _ => false,
        }
    }
}

/// What relative lengths resolve against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LengthCtx {
    pub font_size: f32,
    /// The element's line height in pixels, for `lh`.
    pub line_height: f32,
    pub root_font_size: f32,
    /// The root's line height in pixels, for `rlh`.
    pub root_line_height: f32,
    pub viewport: (f32, f32),
    /// The size container units are of: the nearest query container's content box, or the viewport's size on an
    /// axis with none.
    pub container: (f32, f32),
    /// What `ex`, `ch`, `cap` and `ic` are of the element's font.
    pub units: FontUnits,
    /// What `rex`, `rch`, `rcap` and `ric` are of the root's.
    pub root_units: FontUnits,
}

/// What a font's own units are, in em. The default is what CSS has for a font that doesn't say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontUnits {
    /// The height of its `x`.
    pub ex: f32,
    /// The advance of its `0`.
    pub ch: f32,
    /// The height of its capitals.
    pub cap: f32,
    /// The advance of its `水`.
    pub ic: f32,
    /// How tall its lines are with `line-height: normal`, for `lh`.
    pub line: f32,
}

impl FontUnits {
    /// See [`FontUnits`].
    pub const DEFAULT: FontUnits = FontUnits {
        ex: 0.5,
        ch: 0.5,
        cap: 0.7,
        ic: 1.0,
        line: crate::style::computed::NORMAL_LINE_HEIGHT,
    };
}

impl Default for FontUnits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The root element's sizes, which root-relative lengths (`rem`, `rlh`, `rch`) are of, and the screen's density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root {
    /// Output pixels per CSS pixel, which an `image-set()` picks by.
    pub density: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub units: FontUnits,
}

impl Default for Root {
    fn default() -> Self {
        Root {
            density: 1.0,
            font_size: 16.0,
            line_height: 16.0 * crate::style::computed::NORMAL_LINE_HEIGHT,
            units: FontUnits::DEFAULT,
        }
    }
}

/// Whether `unit` is a container unit's (`cqw`, `cqh`, `cqi`, `cqb`, `cqmin`, `cqmax`), ASCII case-insensitive.
pub(crate) fn container_unit(unit: &str) -> bool {
    let unit = crate::style::token::name_value(unit);
    ["cqw", "cqh", "cqi", "cqb", "cqmin", "cqmax"]
        .iter()
        .any(|u| unit.eq_ignore_ascii_case(u))
}

/// Whether `toks` have a length in a container unit.
pub(crate) fn has_container_units(toks: &[Token<'_>]) -> bool {
    toks.iter()
        // Each starts with `c`, or an escape of one.
        .any(|t| matches!(t.tok, Tok::Dimension(_, u) if matches!(u.as_bytes().first(), Some(b'c' | b'C' | b'\\')) && container_unit(u)))
}

/// Every unit Ruin reads, as `ruin spec` lists them: lengths, which `dimension` converts, then the rest, some with
/// a note in parentheses on where they go. `ruin-conform` checks the list against its audit of CSS's units.
pub const UNITS: &[&str] = &[
    "px",
    "%",
    "em",
    "rem",
    "ex",
    "rex",
    "ch",
    "rch",
    "cap",
    "rcap",
    "ic",
    "ric",
    "lh",
    "rlh",
    "vw",
    "vh",
    "vi",
    "vb",
    "vmin",
    "vmax",
    "svw",
    "svh",
    "svi",
    "svb",
    "svmin",
    "svmax",
    "lvw",
    "lvh",
    "lvi",
    "lvb",
    "lvmin",
    "lvmax",
    "dvw",
    "dvh",
    "dvi",
    "dvb",
    "dvmin",
    "dvmax",
    "cqw",
    "cqh",
    "cqi",
    "cqb",
    "cqmin",
    "cqmax",
    "in",
    "cm",
    "mm",
    "q",
    "pt",
    "pc",
    "fr (grid tracks)",
    "deg",
    "grad",
    "rad",
    "turn",
    "s",
    "ms",
    "dppx (resolutions)",
    "x (resolutions)",
    "dpi (resolutions)",
    "dpcm (resolutions)",
];

/// The length `v` `unit`s is (ASCII case-insensitive), or `None` for a unit that isn't a length's.
pub(crate) fn dimension(v: f32, unit: &str) -> Option<Length> {
    let unit = crate::style::token::name_value(unit);
    let mut buf = [0u8; 6];
    let bytes = unit.as_bytes();
    if bytes.len() > buf.len() {
        return None;
    }
    let buf = &mut buf[..bytes.len()];
    buf.copy_from_slice(bytes);
    buf.make_ascii_lowercase();
    Some(match &*buf {
        b"px" => Length::Px(v),
        b"em" => Length::Em(v),
        b"rem" => Length::Rem(v),
        b"ex" => Length::Ex(v),
        b"ch" => Length::Ch(v),
        b"cap" => Length::Cap(v),
        b"ic" => Length::Ic(v),
        b"rex" => Length::Rex(v),
        b"rch" => Length::Rch(v),
        b"rcap" => Length::Rcap(v),
        b"ric" => Length::Ric(v),
        b"lh" => Length::Lh(v),
        b"rlh" => Length::Rlh(v),
        b"vw" | b"svw" | b"lvw" | b"dvw" | b"vi" | b"svi" | b"lvi" | b"dvi" => Length::Vw(v),
        b"vh" | b"svh" | b"lvh" | b"dvh" | b"vb" | b"svb" | b"lvb" | b"dvb" => Length::Vh(v),
        b"vmin" | b"svmin" | b"lvmin" | b"dvmin" => Length::Vmin(v),
        b"vmax" | b"svmax" | b"lvmax" | b"dvmax" => Length::Vmax(v),
        b"cqw" | b"cqi" => Length::Cqw(v),
        b"cqh" | b"cqb" => Length::Cqh(v),
        b"cqmin" => Length::Cqmin(v),
        b"cqmax" => Length::Cqmax(v),
        b"in" => Length::Px(v * 96.0),
        b"cm" => Length::Px(v * 96.0 / 2.54),
        b"mm" => Length::Px(v * 96.0 / 25.4),
        b"q" => Length::Px(v * 96.0 / 101.6),
        b"pt" => Length::Px(v * 4.0 / 3.0),
        b"pc" => Length::Px(v * 16.0),
        _ => return None,
    })
}

/// A width, height, min or max size, or flex basis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Auto,
    /// `none`, for max sizes.
    None,
    Length(Length),
    MinContent,
    MaxContent,
    FitContent,
    /// As wide or high as the space it's in, less its margins.
    Stretch,
    /// `content`, for flex bases only: the item's content size, ignoring its width or height.
    Content,
    /// The height of a `textarea` that's given none, which only Ruin's own style sheet sets: two rows of text, or
    /// as many as there are with `field-sizing: content`.
    TwoRows,
    /// `fit-content(<length-percentage>)`, using the argument as the available space.
    FitContentLimit(SizeLimit),
}

impl Size {
    /// [`Size::TwoRows`], as Ruin's own style sheet has a row.
    pub const TWO_ROWS: Length = Length::Em(2.4);
}

/// A margin or inset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LengthAuto {
    Auto,
    Length(Length),
}

/// A color in sRGB, components 0 to 1, alpha not premultiplied. One brighter than white
/// (`color(srgb-linear 4 2 1)`) has components past 1, on along sRGB's curve, which only an HDR renderer draws as
/// they are: any other clips them to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
        Color { r, g, b, a }
    }

    pub fn from_hex(rgb: u32) -> Color {
        let c = |s: u32| ((rgb >> s) & 0xff) as f32 / 255.0;
        Color::rgba(c(16), c(8), c(0), 1.0)
    }

    #[inline]
    pub fn is_transparent(self) -> bool {
        self.a <= 0.0
    }

    /// Whether it's brighter than white in a channel, which takes an HDR renderer to draw.
    #[inline]
    pub fn is_past_white(self) -> bool {
        self.r.max(self.g).max(self.b) > 1.0
    }

    /// `#rrggbb` or `#rrggbbaa`.
    pub fn to_hex(self) -> String {
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.a >= 1.0 {
            format!("#{:02x}{:02x}{:02x}", b(self.r), b(self.g), b(self.b))
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", b(self.r), b(self.g), b(self.b), b(self.a))
        }
    }

    #[inline]
    pub fn with_alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }
}

/// One function of a `transform` list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransformFn {
    /// Percentages are of the element's border box.
    Translate(Length, Length),
    Scale(f32, f32),
    /// Degrees, clockwise.
    Rotate(f32),
    /// Degrees.
    Skew(f32, f32),
    /// `[a, b, c, d, e, f]`: x' = a x + c y + e, y' = b x + d y + f.
    Matrix([f32; 6]),
    /// A move toward the viewer (`translateZ()`, and `translate3d()`'s third length, after its
    /// [`TransformFn::Translate`]). No percentages.
    TranslateZ(Length),
    /// `scaleZ()`, and `scale3d()`'s third factor, after its [`TransformFn::Scale`].
    ScaleZ(f32),
    /// A turn of the last value's degrees about the axis of the first three (`rotate3d()`, `rotateX()`,
    /// `rotateY()`), clockwise looking toward the origin along it.
    Rotate3d(f32, f32, f32, f32),
    /// `perspective()`: the eye this far in front of the plane; `None` for `perspective(none)`.
    Perspective(Option<Length>),
    /// `matrix3d()`, column by column ([`crate::style::transform3d::M4`]).
    Matrix3d([f32; 16]),
}

impl TransformFn {
    /// Whether it moves anything off the plane or looks at it from a point: a list without one is a 2D matrix.
    pub fn is_3d(&self) -> bool {
        match self {
            TransformFn::TranslateZ(_) | TransformFn::ScaleZ(_) | TransformFn::Perspective(_) => true,
            TransformFn::Rotate3d(x, y, ..) => *x != 0.0 || *y != 0.0,
            TransformFn::Matrix3d(_) => true,
            _ => false,
        }
    }
}

/// A `transform` value: `none`, or functions applied left to right as written (the first is outermost).
pub fn transform_list<'t, 'a>(i: &mut Input<'t, 'a>) -> Option<Arc<[TransformFn]>> {
    if i.eat_ident("none") {
        return Some(Arc::new([]));
    }
    // Most lists are a few functions long: they're gathered here, and only a longer one spills into `more`.
    let mut few = [TransformFn::Scale(1.0, 1.0); 8];
    let mut n = 0;
    let mut more = Vec::new();
    while let Some(Tok::Function(name)) = i.peek() {
        i.next();
        let mut a = i.args()?;
        // No function takes more than sixteen arguments (`matrix3d()`).
        let mut all = [const { Input::new(&[]) }; 16];
        let mut count = 0;
        while !a.at_end() {
            *all.get_mut(count)? = a.until_comma();
            count += 1;
        }
        let args = &all[..count];
        // Each argument is one whole value.
        fn whole<'t, 'a, T>(mut i: Input<'t, 'a>, f: impl FnOnce(&mut Input<'t, 'a>) -> Option<T>) -> Option<T> {
            let v = f(&mut i)?;
            i.at_end().then_some(v)
        }
        let num = |i: &Input<'t, 'a>| whole(i.clone(), Input::number);
        let len = |i: &Input<'t, 'a>| whole(i.clone(), Input::length);
        let angle = |i: &Input<'t, 'a>| whole(i.clone(), Input::angle);
        // A length along z, which has no box to be a percentage of.
        let z_len = |i: &Input<'t, 'a>| len(i).filter(|l| !matches!(l, Length::Percent(_)));
        let mut push = |f: TransformFn| {
            match few.get_mut(n) {
                Some(slot) => *slot = f,
                None => more.push(f),
            }
            n += 1;
        };
        let scale = |i: &Input<'t, 'a>| {
            whole(i.clone(), |i| match i.peek()? {
                Tok::Percentage(p) => {
                    i.next();
                    Some(p / 100.0)
                }
                _ => i.number(),
            })
        };
        let f = match (lowercase(name).as_str(), args) {
            ("translate", [x]) => TransformFn::Translate(len(x)?, Length::ZERO),
            ("translate", [x, y]) => TransformFn::Translate(len(x)?, len(y)?),
            ("translatex", [x]) => TransformFn::Translate(len(x)?, Length::ZERO),
            ("translatey", [y]) => TransformFn::Translate(Length::ZERO, len(y)?),
            ("scale", [s]) => TransformFn::Scale(scale(s)?, scale(s)?),
            ("scale", [x, y]) => TransformFn::Scale(scale(x)?, scale(y)?),
            ("scalex", [x]) => TransformFn::Scale(scale(x)?, 1.0),
            ("scaley", [y]) => TransformFn::Scale(1.0, scale(y)?),
            ("rotate", [a]) => TransformFn::Rotate(angle(a)?),
            ("skew", [x]) => TransformFn::Skew(angle(x)?, 0.0),
            ("skew", [x, y]) => TransformFn::Skew(angle(x)?, angle(y)?),
            ("skewx", [x]) => TransformFn::Skew(angle(x)?, 0.0),
            ("skewy", [y]) => TransformFn::Skew(0.0, angle(y)?),
            ("matrix", [a, b, c, d, e, f]) => {
                TransformFn::Matrix([num(a)?, num(b)?, num(c)?, num(d)?, num(e)?, num(f)?])
            }
            ("translatez", [z]) => TransformFn::TranslateZ(z_len(z)?),
            ("translate3d", [x, y, z]) => {
                push(TransformFn::Translate(len(x)?, len(y)?));
                TransformFn::TranslateZ(z_len(z)?)
            }
            ("scalez", [z]) => TransformFn::ScaleZ(scale(z)?),
            ("scale3d", [x, y, z]) => {
                push(TransformFn::Scale(scale(x)?, scale(y)?));
                TransformFn::ScaleZ(scale(z)?)
            }
            ("rotatex", [a]) => TransformFn::Rotate3d(1.0, 0.0, 0.0, angle(a)?),
            ("rotatey", [a]) => TransformFn::Rotate3d(0.0, 1.0, 0.0, angle(a)?),
            ("rotatez", [a]) => TransformFn::Rotate(angle(a)?),
            ("rotate3d", [x, y, z, a]) => match (num(x)?, num(y)?, num(z)?, angle(a)?) {
                // About z alone, it's a turn in the plane.
                (0.0, 0.0, z, a) if z != 0.0 => TransformFn::Rotate(if z > 0.0 { a } else { -a }),
                (x, y, z, a) => TransformFn::Rotate3d(x, y, z, a),
            },
            ("perspective", [d]) => {
                if whole(d.clone(), |i| i.eat_ident("none").then_some(())).is_some() {
                    TransformFn::Perspective(None)
                } else {
                    let d = z_len(d)?;
                    if matches!(d, Length::Px(v) if v < 0.0) {
                        return None;
                    }
                    TransformFn::Perspective(Some(d))
                }
            }
            ("matrix3d", m) if m.len() == 16 => {
                let mut v = [0.0; 16];
                for (k, a) in m.iter().enumerate() {
                    v[k] = num(a)?;
                }
                TransformFn::Matrix3d(v)
            }
            _ => return None,
        };
        push(f);
    }
    match n {
        0 => None,
        n if n <= few.len() => Some(Arc::from(&few[..n])),
        _ => Some(few.iter().copied().chain(more).collect()),
    }
}

/// A color as written: `currentColor` resolves to the element's `color` when used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorValue {
    Color(Color),
    CurrentColor,
}

impl ColorValue {
    #[inline]
    pub fn resolve(self, current: Color) -> Color {
        match self {
            ColorValue::Color(c) => c,
            ColorValue::CurrentColor => current,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GradientStop {
    pub color: ColorValue,
    /// Position along the gradient line; `None` spreads stops evenly between their neighbors.
    pub position: Option<Length>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RadialSize {
    ClosestSide,
    ClosestCorner,
    FarthestSide,
    FarthestCorner,
    /// Radii as written, horizontal and vertical: a circle's one length twice, or an ellipse's two lengths or
    /// percentages (of the gradient box's width and height).
    Radii(Length, Length),
}

impl RadialSize {
    /// The radii, across and down, of a gradient of this size in a box `w` by `h`, centered at `(x, y)` in it.
    /// Written ones are resolved with `ctx`.
    pub fn radii(self, circle: bool, (x, y): (f32, f32), (w, h): (f32, f32), ctx: &LengthCtx) -> [f32; 2] {
        let (l, r, t, b) = (x, w - x, y, h - y);
        let [sx, sy] = match self {
            RadialSize::ClosestSide | RadialSize::ClosestCorner => [l.min(r), t.min(b)],
            RadialSize::FarthestSide | RadialSize::FarthestCorner => [l.max(r), t.max(b)],
            RadialSize::Radii(x, y) => return [x.resolve(w, ctx).max(0.0), y.resolve(h, ctx).max(0.0)],
        };
        let corner = matches!(self, RadialSize::ClosestCorner | RadialSize::FarthestCorner);
        match (circle, corner) {
            (true, true) => [sx.hypot(sy); 2],
            (true, false) if self == RadialSize::ClosestSide => [sx.min(sy); 2],
            (true, false) => [sx.max(sy); 2],
            // An ellipse through the corner with the side ratio kept.
            (false, true) => [sx * std::f32::consts::SQRT_2, sy * std::f32::consts::SQRT_2],
            (false, false) => [sx, sy],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GradientKind {
    /// Direction in degrees, CSS style: 0 points up, 90 right. With `to_corner` (45, 135, 225 or 315 then), it's
    /// toward that corner: turned with the box's shape, so the color halfway runs through the two corners beside it.
    /// `keyword` when it was written as a side or a corner (`to left`): on its way to another such, it turns the
    /// short way, where two angles turn from the one to the other.
    Linear { angle: f32, to_corner: bool, keyword: bool },
    Radial {
        circle: bool,
        size: RadialSize,
        center: (Length, Length),
    },
    /// Around `center`, from `from` degrees, CSS style: 0 points up, 90 right. Its stops are at percentages of a
    /// turn, angles made percentages.
    Conic { from: f32, center: (Length, Length) },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub kind: GradientKind,
    pub stops: Vec<GradientStop>,
    /// The `repeating-` form: the stops, from the first to the last, repeat along the gradient both ways.
    pub repeating: bool,
    /// The space colors mix in between stops: `None` for sRGB.
    pub mixing: Option<Mixing>,
}

/// One axis of a background layer's `background-repeat`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BgRepeat {
    #[default]
    Repeat,
    NoRepeat,
    /// Whole copies separated by equal gaps, with the first and last touching the positioning area.
    Space,
    /// Repeated, the tile scaled so a whole number of them fit.
    Round,
}

/// A background layer's `background-size`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BgSize {
    /// Width and height, `None` for `auto`.
    Size(Option<Length>, Option<Length>),
    Cover,
    Contain,
}

impl BgSize {
    pub const AUTO: BgSize = BgSize::Size(None, None);
}

/// The initial `background-position`: the top left corner.
pub const BG_ORIGIN: (Length, Length) = (Length::Percent(0.0), Length::Percent(0.0));

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub inset: bool,
    pub x: Length,
    pub y: Length,
    pub blur: Length,
    pub spread: Length,
    pub color: ColorValue,
}

/// One `filter` function. Amounts are as written, percentages as fractions; those the syntax caps at 1 are
/// capped when parsed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FilterFn {
    /// A Gaussian blur, of this standard deviation.
    Blur(Length),
    Brightness(f32),
    Contrast(f32),
    Grayscale(f32),
    /// Degrees.
    HueRotate(f32),
    Invert(f32),
    Opacity(f32),
    Saturate(f32),
    Sepia(f32),
    /// A shadow of the element's shape (`inset` and spread unused), drawn under it.
    DropShadow(Shadow),
}

/// One end of a grid track's size range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Breadth {
    Length(Length),
    Fr(f32),
    Auto,
    MinContent,
    MaxContent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrackSize {
    MinMax(Breadth, Breadth),
    FitContent(Length),
}

impl TrackSize {
    /// A track given by one breadth: `1fr` means `minmax(auto, 1fr)`, anything else is both ends.
    pub fn single(b: Breadth) -> TrackSize {
        match b {
            Breadth::Fr(_) => TrackSize::MinMax(Breadth::Auto, b),
            b => TrackSize::MinMax(b, b),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repeat {
    Count(u16),
    AutoFill,
    AutoFit,
}

/// One entry of a track list: a track, tracks repeated, or the names of the line between two tracks.
#[derive(Clone, Debug, PartialEq)]
pub enum Track {
    Single(TrackSize),
    /// `repeat()`: its entries are [`Track::Single`] and [`Track::Names`] only (after [`Track::Subgrid`], names alone).
    Repeat(Repeat, Vec<Track>),
    /// `[a b]`: names for the line here.
    Names(Arc<[Arc<str>]>),
    /// `subgrid`: the tracks are the parent grid's. It's the list's first entry, and what follows it is
    /// [`Track::Names`], one for each line, and [`Track::Repeat`] of those.
    Subgrid,
}

/// A grid line: `auto`, a line number, `span n`, or one found by name.
#[derive(Clone, Debug, PartialEq)]
pub enum GridLine {
    Auto,
    Line(i16),
    Span(u16),
    Named(Arc<NamedLine>),
}

impl GridLine {
    /// The line a bare `<custom-ident>` names, if it's one: what the other half of `grid-row`, `grid-column` and
    /// `grid-area` copies when left out.
    pub fn ident(&self) -> Option<&GridLine> {
        match self {
            GridLine::Named(n) if n.index == 0 && !n.span => Some(self),
            _ => None,
        }
    }
}

/// A grid line found by name: the `index`th line named `name` (the first when 0, counting back from the end when
/// negative), or with `span`, the `index`th such line from the item's other edge.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedLine {
    pub name: Arc<str>,
    pub index: i16,
    pub span: bool,
}

/// `grid-template-areas`: its size in cells, and each named area's lines, numbered from 1, each end the line past
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct GridAreas {
    pub rows: u16,
    pub columns: u16,
    pub areas: Vec<GridArea>,
}

/// A named area of [`GridAreas`].
#[derive(Clone, Debug, PartialEq)]
pub struct GridArea {
    pub name: Arc<str>,
    pub row_start: u16,
    pub row_end: u16,
    pub column_start: u16,
    pub column_end: u16,
}

impl<'a> Iterator for Input<'_, 'a> {
    type Item = Tok<'a>;

    fn next(&mut self) -> Option<Tok<'a>> {
        let t = self.peek()?;
        self.pos += 1;
        Some(t)
    }
}

#[cfg(test)]
mod tests;
