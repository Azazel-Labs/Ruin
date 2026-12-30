//! Layout properties as transitions and keyframes animate them: sizes, insets, margins, paddings, gaps and flex
//! values. They can't be renderer tracks, as what they move is laid out: each update samples their tracks at the
//! document's clock into [`LayoutSamples`], which layout reads in place of the element's style for those
//! properties (see `docs/design.md`, Animation). The computed style keeps the value the transition ends at.

use crate::dom::NodeId;

use super::{Animatable, AnimatedValue, Track};
use crate::style::computed::ComputedStyle;
use crate::style::values::{Length, LengthAuto, LengthCtx, Size};

/// A layout property's computed value, as it interpolates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutValue {
    /// `px` CSS pixels plus `fraction` of the percentage basis: a length (relative units resolved at the change,
    /// as CSS computes them), a percentage, or a linear `calc()` of both. Two of these mix part by part, as CSS
    /// mixes a length and a percentage into a `calc()`.
    Length { px: f32, fraction: f32 },
    /// `flex-grow` and `flex-shrink`.
    Number(f32),
    /// A value that doesn't interpolate: `auto`, `none`, a content keyword, or a math function with a percentage
    /// that isn't linear (`min()`, `max()`, `clamp()`). It switches halfway, as CSS's discrete animation does.
    Size(Size),
}

impl LayoutValue {
    /// Whether `self` and `to` interpolate: two lengths, or two numbers. Others switch discretely, which a
    /// transition does only with `transition-behavior: allow-discrete`.
    pub fn interpolates(&self, to: &LayoutValue) -> bool {
        matches!(
            (self, to),
            (Self::Length { .. }, Self::Length { .. }) | (Self::Number(_), Self::Number(_))
        )
    }

    /// `e` of the way from `self` to `to`; `e` may pass 0 or 1, as an overshooting curve does.
    pub fn mix(&self, to: &LayoutValue, e: f32) -> LayoutValue {
        match (*self, *to) {
            (Self::Length { px: a, fraction: f }, Self::Length { px: b, fraction: g }) => Self::Length {
                px: a + (b - a) * e,
                fraction: f + (g - f) * e,
            },
            (Self::Number(a), Self::Number(b)) => Self::Number(a + (b - a) * e),
            _ => {
                if e < 0.5 {
                    *self
                } else {
                    *to
                }
            }
        }
    }

    /// The value of a length that can't be negative: each part kept at zero or more (an overshooting curve can
    /// take them past it; CSS clamps at use).
    pub fn at_least_zero(self) -> LayoutValue {
        match self {
            Self::Length { px, fraction } => Self::Length {
                px: px.max(0.0),
                fraction: fraction.max(0.0),
            },
            Self::Number(n) => Self::Number(n.max(0.0)),
            v => v,
        }
    }

    /// Pixels, with percentages of `basis`; `None` for `auto` and the content keywords.
    pub fn resolve(self, basis: f32, ctx: &LengthCtx) -> Option<f32> {
        match self {
            Self::Length { px, fraction } => Some(px + fraction * basis),
            Self::Number(n) => Some(n),
            Self::Size(Size::Length(l)) => Some(l.resolve(basis, ctx)),
            Self::Size(_) => None,
        }
    }

    /// A length's value, relative units resolved through `ctx` and percentages kept.
    pub fn of_length(l: Length, ctx: &LengthCtx) -> LayoutValue {
        match l {
            Length::Percent(p) => Self::Length {
                px: 0.0,
                fraction: p / 100.0,
            },
            // Pixels plus a fraction of the basis, worked out as layout works out a linear one.
            Length::Calc(c) if c.has_percent() && c.is_linear() => {
                let px = c.resolve(0.0, ctx);
                Self::Length {
                    px,
                    fraction: (c.resolve(100.0, ctx) - px) / 100.0,
                }
            }
            Length::Calc(c) if c.has_percent() => Self::Size(Size::Length(l)),
            l => Self::Length {
                px: l.to_px(ctx).unwrap_or(0.0),
                fraction: 0.0,
            },
        }
    }

    pub fn of_size(s: Size, ctx: &LengthCtx) -> LayoutValue {
        match s {
            Size::Length(l) => Self::of_length(l, ctx),
            Size::TwoRows => Self::of_length(Size::TWO_ROWS, ctx),
            s => Self::Size(s),
        }
    }

    pub fn of_length_auto(l: LengthAuto, ctx: &LengthCtx) -> LayoutValue {
        match l {
            LengthAuto::Length(l) => Self::of_length(l, ctx),
            LengthAuto::Auto => Self::Size(Size::Auto),
        }
    }
}

/// An element's layout properties, as written in its computed style: what a transition starts from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutValues {
    pub width: Size,
    pub height: Size,
    pub min_width: Size,
    pub min_height: Size,
    pub max_width: Size,
    pub max_height: Size,
    pub inset: [LengthAuto; 4],
    pub margin: [LengthAuto; 4],
    pub padding: [Length; 4],
    pub row_gap: Option<Length>,
    pub column_gap: Option<Length>,
    pub flex_basis: Size,
    pub flex_grow: f32,
    pub flex_shrink: f32,
}

/// One of [`LayoutValues`], before relative units are resolved.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Raw {
    Size(Size),
    Auto(LengthAuto),
    Length(Length),
    Number(f32),
}

impl LayoutValues {
    pub fn of(s: &ComputedStyle) -> LayoutValues {
        LayoutValues {
            width: s.width,
            height: s.height,
            min_width: s.min_width,
            min_height: s.min_height,
            max_width: s.max_width,
            max_height: s.max_height,
            inset: s.inset,
            margin: s.margin,
            padding: s.padding,
            row_gap: s.row_gap,
            column_gap: s.column_gap,
            flex_basis: s.flex_basis,
            flex_grow: s.flex_grow,
            flex_shrink: s.flex_shrink,
        }
    }

    fn raw(&self, p: Animatable) -> Raw {
        use Animatable as A;
        match p {
            A::Width => Raw::Size(self.width),
            A::Height => Raw::Size(self.height),
            A::MinWidth => Raw::Size(self.min_width),
            A::MinHeight => Raw::Size(self.min_height),
            A::MaxWidth => Raw::Size(self.max_width),
            A::MaxHeight => Raw::Size(self.max_height),
            A::Top | A::Right | A::Bottom | A::Left => Raw::Auto(self.inset[side(&INSETS, p)]),
            A::MarginTop | A::MarginRight | A::MarginBottom | A::MarginLeft => {
                Raw::Auto(self.margin[side(&MARGINS, p)])
            }
            A::PaddingTop | A::PaddingRight | A::PaddingBottom | A::PaddingLeft => {
                Raw::Length(self.padding[side(&PADDINGS, p)])
            }
            // `normal` doesn't interpolate: it switches, as `auto` does.
            A::RowGap => Raw::Auto(self.row_gap.map_or(LengthAuto::Auto, LengthAuto::Length)),
            A::ColumnGap => Raw::Auto(self.column_gap.map_or(LengthAuto::Auto, LengthAuto::Length)),
            A::FlexBasis => Raw::Size(self.flex_basis),
            A::FlexGrow => Raw::Number(self.flex_grow),
            A::FlexShrink => Raw::Number(self.flex_shrink),
            _ => unreachable!("{p:?} isn't a layout property"),
        }
    }

    /// Whether layout property `p` is written the same in both: then it computes the same with one context.
    pub fn unchanged(&self, to: &LayoutValues, p: Animatable) -> bool {
        self.raw(p) == to.raw(p)
    }

    /// Layout property `p`'s computed value, relative units resolved through `ctx`.
    pub fn resolved(&self, p: Animatable, ctx: &LengthCtx) -> LayoutValue {
        match self.raw(p) {
            Raw::Size(s) => LayoutValue::of_size(s, ctx),
            Raw::Auto(l) => LayoutValue::of_length_auto(l, ctx),
            Raw::Length(l) => LayoutValue::of_length(l, ctx),
            Raw::Number(n) => LayoutValue::Number(n),
        }
    }
}

fn side(sides: &[Animatable; 4], p: Animatable) -> usize {
    sides.iter().position(|s| *s == p).expect("a side")
}

/// `top`, `right`, `bottom` and `left`, as [`ComputedStyle::inset`] orders them.
pub const INSETS: [Animatable; 4] = [Animatable::Top, Animatable::Right, Animatable::Bottom, Animatable::Left];
pub const MARGINS: [Animatable; 4] = [
    Animatable::MarginTop,
    Animatable::MarginRight,
    Animatable::MarginBottom,
    Animatable::MarginLeft,
];
pub const PADDINGS: [Animatable; 4] = [
    Animatable::PaddingTop,
    Animatable::PaddingRight,
    Animatable::PaddingBottom,
    Animatable::PaddingLeft,
];
const GAPS: [Animatable; 2] = [Animatable::RowGap, Animatable::ColumnGap];
const FLEX: [Animatable; 3] = [Animatable::FlexGrow, Animatable::FlexShrink, Animatable::FlexBasis];
const INSET_BLOCK: [Animatable; 2] = [Animatable::Top, Animatable::Bottom];
const INSET_INLINE: [Animatable; 2] = [Animatable::Left, Animatable::Right];
const MARGIN_BLOCK: [Animatable; 2] = [Animatable::MarginTop, Animatable::MarginBottom];
const MARGIN_INLINE: [Animatable; 2] = [Animatable::MarginLeft, Animatable::MarginRight];
const PADDING_BLOCK: [Animatable; 2] = [Animatable::PaddingTop, Animatable::PaddingBottom];
const PADDING_INLINE: [Animatable; 2] = [Animatable::PaddingLeft, Animatable::PaddingRight];

/// The layout longhands a shorthand (or an inline-side logical longhand, whose side the box's direction picks)
/// selects in one timing-list slot.
pub(super) fn shorthand(name: &str) -> &'static [Animatable] {
    match name {
        "inset" => &INSETS,
        "margin" => &MARGINS,
        "padding" => &PADDINGS,
        "gap" | "grid-gap" => &GAPS,
        "flex" => &FLEX,
        "inset-block" => &INSET_BLOCK,
        "margin-block" => &MARGIN_BLOCK,
        "padding-block" => &PADDING_BLOCK,
        // Either side: which one is the start depends on each box's direction.
        "inset-inline" | "inset-inline-start" | "inset-inline-end" => &INSET_INLINE,
        "margin-inline" | "margin-inline-start" | "margin-inline-end" => &MARGIN_INLINE,
        "padding-inline" | "padding-inline-start" | "padding-inline-end" => &PADDING_INLINE,
        _ => &[],
    }
}

/// The layout longhand `name` is, physical or a logical alias of one.
pub(super) fn from_name(name: &str) -> Option<Animatable> {
    use Animatable as A;
    Some(match name {
        "width" | "inline-size" => A::Width,
        "height" | "block-size" => A::Height,
        "min-width" | "min-inline-size" => A::MinWidth,
        "min-height" | "min-block-size" => A::MinHeight,
        "max-width" | "max-inline-size" => A::MaxWidth,
        "max-height" | "max-block-size" => A::MaxHeight,
        "top" | "inset-block-start" => A::Top,
        "right" => A::Right,
        "bottom" | "inset-block-end" => A::Bottom,
        "left" => A::Left,
        "margin-top" | "margin-block-start" => A::MarginTop,
        "margin-right" => A::MarginRight,
        "margin-bottom" | "margin-block-end" => A::MarginBottom,
        "margin-left" => A::MarginLeft,
        "padding-top" | "padding-block-start" => A::PaddingTop,
        "padding-right" => A::PaddingRight,
        "padding-bottom" | "padding-block-end" => A::PaddingBottom,
        "padding-left" => A::PaddingLeft,
        "row-gap" | "grid-row-gap" => A::RowGap,
        "column-gap" | "grid-column-gap" => A::ColumnGap,
        "flex-basis" => A::FlexBasis,
        "flex-grow" => A::FlexGrow,
        "flex-shrink" => A::FlexShrink,
        _ => return None,
    })
}

pub(super) fn name(p: Animatable) -> &'static str {
    use Animatable as A;
    match p {
        A::Width => "width",
        A::Height => "height",
        A::MinWidth => "min-width",
        A::MinHeight => "min-height",
        A::MaxWidth => "max-width",
        A::MaxHeight => "max-height",
        A::Top => "top",
        A::Right => "right",
        A::Bottom => "bottom",
        A::Left => "left",
        A::MarginTop => "margin-top",
        A::MarginRight => "margin-right",
        A::MarginBottom => "margin-bottom",
        A::MarginLeft => "margin-left",
        A::PaddingTop => "padding-top",
        A::PaddingRight => "padding-right",
        A::PaddingBottom => "padding-bottom",
        A::PaddingLeft => "padding-left",
        A::RowGap => "row-gap",
        A::ColumnGap => "column-gap",
        A::FlexBasis => "flex-basis",
        A::FlexGrow => "flex-grow",
        A::FlexShrink => "flex-shrink",
        _ => unreachable!("{p:?} isn't a layout property"),
    }
}

/// The layout property a declaration sets, if it sets one.
pub(super) fn of_decl(d: &crate::style::props::Decl) -> Option<Animatable> {
    use crate::style::props::Decl;
    Some(match d {
        Decl::Width(_) => Animatable::Width,
        Decl::Height(_) => Animatable::Height,
        Decl::MinWidth(_) => Animatable::MinWidth,
        Decl::MinHeight(_) => Animatable::MinHeight,
        Decl::MaxWidth(_) => Animatable::MaxWidth,
        Decl::MaxHeight(_) => Animatable::MaxHeight,
        Decl::Inset(side, _) => *INSETS.get(*side)?,
        Decl::Margin(side, _) => *MARGINS.get(*side)?,
        Decl::Padding(side, _) => *PADDINGS.get(*side)?,
        Decl::RowGap(_) => Animatable::RowGap,
        Decl::ColumnGap(_) => Animatable::ColumnGap,
        Decl::FlexBasis(_) => Animatable::FlexBasis,
        Decl::FlexGrow(_) => Animatable::FlexGrow,
        Decl::FlexShrink(_) => Animatable::FlexShrink,
        _ => return None,
    })
}

/// Whether a property can't be negative, so a sampled value is kept at zero or more.
pub fn non_negative(p: Animatable) -> bool {
    !matches!(
        p,
        Animatable::Top
            | Animatable::Right
            | Animatable::Bottom
            | Animatable::Left
            | Animatable::MarginTop
            | Animatable::MarginRight
            | Animatable::MarginBottom
            | Animatable::MarginLeft
    )
}

/// One element's layout property, sampled.
pub type LayoutSample = (NodeId, Animatable, LayoutValue);

/// The values the running layout tracks have at one time, sorted by element and property: what layout reads in
/// place of each element's style for those properties. A fresh frame samples the same tracks at the same time, so
/// it lays out what an updated one does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutSamples(Vec<LayoutSample>);

impl LayoutSamples {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &LayoutSample> {
        self.0.iter()
    }

    /// `node`'s sampled properties, in order.
    #[inline]
    pub fn of(&self, node: NodeId) -> &[LayoutSample] {
        if self.0.is_empty() {
            return &[];
        }
        let from = self.0.partition_point(|s| s.0 < node);
        let to = from + self.0[from..].partition_point(|s| s.0 == node);
        &self.0[from..to]
    }

    /// `node`'s sampled value of `p`, if a track of it runs.
    #[inline]
    pub fn get(&self, node: NodeId, p: Animatable) -> Option<LayoutValue> {
        self.of(node).iter().find(|s| s.1 == p).map(|s| s.2)
    }

    /// The pixels of `node`'s length property `p`, with percentages of `basis`: its sampled value while a track of
    /// it runs, else `style` (its value in the element's style, with `ctx`).
    pub fn px(&self, node: NodeId, p: Animatable, style: Option<f32>, basis: f32, ctx: &LengthCtx) -> Option<f32> {
        match self.get(node, p) {
            Some(v) => {
                let v = if non_negative(p) { v.at_least_zero() } else { v };
                v.resolve(basis, ctx)
            }
            None => style,
        }
    }

    /// Samples `tracks` at `time`, pushing to `changed` each element whose sampled values differ from those
    /// before (one that had some, or has some now). Tracks are sorted by element and property, and so are these.
    pub fn resample(&mut self, tracks: &[Track], time: f64, changed: &mut Vec<NodeId>) {
        if self.0.is_empty() && !tracks.iter().any(|t| t.property.is_layout()) {
            return;
        }
        let now: Vec<LayoutSample> = tracks
            .iter()
            .filter(|t| t.property.is_layout())
            .filter_map(|t| match t.at(time) {
                AnimatedValue::Layout(v) => Some((t.node, t.property, v)),
                _ => None,
            })
            .collect();
        let mut nodes: Vec<NodeId> = self.0.iter().chain(&now).map(|s| s.0).collect();
        nodes.sort_unstable();
        nodes.dedup();
        let now = LayoutSamples(now);
        changed.extend(nodes.into_iter().filter(|&n| self.of(n) != now.of(n)));
        *self = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> LengthCtx {
        LengthCtx {
            font_size: 10.0,
            line_height: 12.0,
            root_font_size: 16.0,
            root_line_height: 20.0,
            viewport: (800.0, 600.0),
            container: (800.0, 600.0),
            units: crate::style::values::FontUnits::DEFAULT,
            root_units: crate::style::values::FontUnits::DEFAULT,
        }
    }

    /// Lengths and percentages mix part by part, as a `calc()` of both; relative units are pixels by then.
    #[test]
    fn lengths_mix_as_linear_calcs() {
        let px = LayoutValue::of_length(Length::Em(2.0), &ctx());
        let pct = LayoutValue::of_length(Length::Percent(50.0), &ctx());
        assert_eq!(
            px,
            LayoutValue::Length {
                px: 20.0,
                fraction: 0.0
            }
        );
        let mid = px.mix(&pct, 0.5);
        assert_eq!(
            mid,
            LayoutValue::Length {
                px: 10.0,
                fraction: 0.25
            }
        );
        assert_eq!(mid.resolve(200.0, &ctx()), Some(60.0));
        assert!(px.interpolates(&pct));
    }

    /// `auto` and a length don't interpolate: the value switches halfway.
    #[test]
    fn auto_switches_halfway() {
        let auto = LayoutValue::of_size(Size::Auto, &ctx());
        let px = LayoutValue::of_size(Size::Length(Length::Px(40.0)), &ctx());
        assert!(!auto.interpolates(&px));
        assert_eq!(auto.mix(&px, 0.49), auto);
        assert_eq!(auto.mix(&px, 0.5), px);
        assert_eq!(auto.resolve(100.0, &ctx()), None);
    }

    #[test]
    fn overshoot_stays_non_negative() {
        let a = LayoutValue::Length {
            px: 10.0,
            fraction: 0.0,
        };
        let b = LayoutValue::Length { px: 0.0, fraction: 0.0 };
        assert_eq!(a.mix(&b, 1.5).at_least_zero(), b);
        assert_eq!(
            LayoutValue::Number(1.0).mix(&LayoutValue::Number(3.0), 0.25),
            LayoutValue::Number(1.5)
        );
    }
}
