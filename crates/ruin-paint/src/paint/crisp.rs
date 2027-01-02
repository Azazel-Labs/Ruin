//! `-ruin-box-rendering: crisp-edges`: a box's edges on whole device pixels.
//!
//! Layout has them wherever they come to, and by default they're drawn there: a box that moves does so smoothly, and an
//! edge inside a pixel is soft. With crisp edges each is drawn at the pixel's edge nearest to it, so that two boxes that
//! touch still do. The widths of borders are whole pixels when it's laid out already ([`ComputedStyle::border_px`]).
//!
//! An edge is rounded where it is in the coordinates being drawn in. Those of a group ([`Builder::groups`]) start at a
//! whole CSS pixel, so that it comes to the same there as outside; but where a CSS pixel is one and a half device pixels,
//! two boxes that touch could round apart in groups of their own, so there boxes with crisp edges have none.

use super::*;

/// Moves the edges of a box styled `style`, the border box `rect`, its borders' insides and its content box, to where
/// they're drawn. One that has a size, or a border, has a pixel of it at least.
pub(crate) fn snap(style: &ComputedStyle, rect: &mut Rect, border: &mut [f32; 4], padding: &mut [f32; 4]) {
    if style.crisp_edges <= 0.0 {
        return;
    }
    let was = *rect;
    let (outer, border_was) = (whole(style, was), *border);
    // Top, right, bottom, left: how far in from the edge that's drawn the one that's `inset` in from the one laid out is.
    let edges = |inset: [f32; 4]| {
        [
            style.whole_edge(was.y + inset[0]) - outer.y,
            outer.right() - style.whole_edge(was.right() - inset[1]),
            outer.bottom() - style.whole_edge(was.bottom() - inset[2]),
            style.whole_edge(was.x + inset[3]) - outer.x,
        ]
    };
    let inner = edges(border_was);
    let content = edges(std::array::from_fn(|k| border_was[k] + padding[k]));
    let pixel = style.pixel();
    for k in 0..4 {
        // An edge that isn't there is where the box's is, to the last bit.
        if border_was[k] > 0.0 {
            border[k] = inner[k].max(pixel);
        }
        if padding[k] > 0.0 {
            padding[k] = (content[k] - border[k]).max(0.0);
        }
    }
    *rect = outer;
}

/// `rect`, a part of a box styled `style`, with its edges where they're drawn. One that has a size has a pixel of it at
/// least.
#[inline]
pub(crate) fn whole(style: &ComputedStyle, rect: Rect) -> Rect {
    if style.crisp_edges <= 0.0 {
        return rect;
    }
    let pixel = style.pixel();
    let side = |at: f32, size: f32| {
        let from = style.whole_edge(at);
        let size = match size > 0.0 {
            true => (style.whole_edge(at + size) - from).max(pixel),
            false => size,
        };
        (from, size)
    };
    let ((x, w), (y, h)) = (side(rect.x, rect.w), side(rect.y, rect.h));
    Rect::new(x, y, w, h)
}

/// Whether what a box styled `style` holds may be drawn in coordinates that start at the box, moved with it: a move by
/// whole CSS pixels is one by whole device pixels.
#[inline]
pub(crate) fn may_move(style: &ComputedStyle) -> bool {
    let s = style.crisp_edges;
    s <= 0.0 || s as i32 as f32 == s
}

impl Builder<'_> {
    /// Where the border box of `b`, as [`Builder::local`] has it, is laid out: what's kept by its place in the box is
    /// from there.
    #[inline]
    pub(crate) fn laid_at(&self, b: &BoxLayout, style: &ComputedStyle) -> (f32, f32) {
        if style.crisp_edges > 0.0
            && let Some(laid) = self.layout.box_of(b.node)
        {
            return (laid.rect.x - self.origin.0, laid.rect.y - self.origin.1);
        }
        (b.rect.x, b.rect.y)
    }
}
