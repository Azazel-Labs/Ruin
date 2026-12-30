//! Paddings and margins of inline elements that are a part of their block's width, which is known only when its text is laid
//! out.

use super::*;
use crate::text::TextRun;

/// How wide an edge is: its pixels, and a part of the width of the block it's in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OfWidth {
    pub px: f32,
    /// A fraction of the width.
    pub of: f32,
}

impl OfWidth {
    pub(crate) const ZERO: OfWidth = OfWidth { px: 0.0, of: 0.0 };
    /// An edge whose margin takes back what its border and padding are wide. It moves nothing, but it's there: its line is
    /// one with something on it (CSS 2.2 9.4.2), and its border is drawn.
    pub(crate) const CANCELLED: OfWidth = OfWidth {
        px: f32::MIN_POSITIVE,
        of: 0.0,
    };

    /// `resolve`'s length, which it says for a width: only its pixels unless it's a `part` of one.
    pub(crate) fn new(part: bool, resolve: impl Fn(f32) -> f32) -> OfWidth {
        let px = resolve(0.0);
        // Pixels and a fraction of the width: no other math with a percentage is taken.
        let of = if part { (resolve(100.0) - px) / 100.0 } else { 0.0 };
        OfWidth { px, of }
    }

    /// How wide it is in a block `width` wide.
    pub fn at(self, width: f32) -> f32 {
        if self.of == 0.0 {
            return self.px;
        }
        self.px + in_64ths(self.of * width)
    }
}

/// `px` to the nearest 64th of a pixel: layout asks for a little more than a width, which isn't counted.
pub(crate) fn in_64ths(px: f32) -> f32 {
    (px * 64.0).round() / 64.0
}

/// The padding of inline element `node`, styled `style`, on side `i`: top, right, bottom or left.
pub fn inline_padding(
    node: NodeId,
    style: &ComputedStyle,
    i: usize,
    ctx: &LengthCtx,
    samples: &LayoutSamples,
) -> OfWidth {
    let padding = style.padding[i];
    let part = padding.has_percent() || samples.get(node, PADDINGS[i]).is_some();
    OfWidth::new(part, |basis| {
        let own = padding.resolve(basis, ctx);
        samples.px(node, PADDINGS[i], Some(own), basis, ctx).unwrap_or(0.0)
    })
}

/// The margin, border and padding of inline element `node`, styled `style`, on side `i`.
pub fn inline_side(node: NodeId, style: &ComputedStyle, i: usize, ctx: &LengthCtx, samples: &LayoutSamples) -> OfWidth {
    let (own, padding) = (style.margin[i], inline_padding(node, style, i, ctx, samples));
    let part = matches!(own, LengthAuto::Length(l) if l.has_percent()) || samples.get(node, MARGINS[i]).is_some();
    let margin = OfWidth::new(part, |basis| {
        let own = match own {
            LengthAuto::Length(l) => l.resolve(basis, ctx),
            LengthAuto::Auto => 0.0,
        };
        samples.px(node, MARGINS[i], Some(own), basis, ctx).unwrap_or(0.0)
    });
    let border = style.border_px(i, ctx);
    let side = OfWidth {
        px: margin.px + border + padding.px,
        of: margin.of + padding.of,
    };
    if side == OfWidth::ZERO && (margin != side || border != 0.0) {
        return OfWidth::CANCELLED;
    }
    side
}

/// An edge of an inline element in a text ([`TextRun::edges`]) that's a part of its block's width, beside its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WideEdge {
    /// The byte where the run with it starts or, for an `end` edge, ends.
    pub(crate) at: usize,
    pub(crate) end: bool,
    /// How much of the width: a fraction.
    pub(crate) of: f32,
}

/// Makes the edges of `runs` as much wider as `wide` says in a block `width` wide.
pub(crate) fn widen(runs: &mut [TextRun], wide: &[WideEdge], width: f32) {
    for w in wide {
        let has = |r: &&mut TextRun| w.at == if w.end { r.range.end } else { r.range.start };
        if let Some(r) = runs.iter_mut().find(has) {
            r.edges[usize::from(w.end)] += in_64ths(w.of * width);
        }
    }
}
