//! Children against their parent's border: a progress bar's fill inside its track, a slider's.
//!
//! Each shape is antialiased by itself, so where a child's opaque fill meets its parent's opaque border edge to
//! edge, the two cover the pixels along the seam only partly between them, and the parent's background shows
//! through there, a light line on a turned card. Under such a border (see [`Builder::ring_hides_fill`]), the
//! parent lays the border's color under the edges of each child that touches it, in the band from a pixel inside
//! the padding edge to a pixel under the border: the child's soft edge pixels then mix with the border alone.
//! It's drawn in the parent's decor, before its clip, so a child its overflow cuts gets it too.

use super::*;
use crate::style::computed::Position;

/// An opaque border's fill under a touching child's antialiased edge. The child's
/// grown shape stays independent of the parent's animated corner radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeamUnderlay {
    /// The child's grown shape, before constraining its corners to `bound`.
    pub child: RRect,
    /// The parent's border box inset by one CSS pixel.
    pub bound: RRect,
    /// The parent's padding box inset by one CSS pixel; nothing is drawn inside it.
    pub hole: RRect,
    pub color: Color,
}

impl SeamUnderlay {
    /// Constrain the child's corners to the parent. Geometry stays in the same local
    /// units, including the one-pixel seam band, when the display list is scaled.
    pub fn shape(&self) -> RRect {
        let c = self.child.rect;
        let b = self.bound.rect;
        let inward = [
            (c.x - b.x, c.y - b.y),
            (b.right() - c.right(), c.y - b.y),
            (b.right() - c.right(), b.bottom() - c.bottom()),
            (c.x - b.x, b.bottom() - c.bottom()),
        ];
        // A child may be shorter than the parent's corners are long.
        let half = c.w.min(c.h) * 0.5;
        let radii = std::array::from_fn(|k| {
            let (dx, dy) = (inward[k].0.max(0.0), inward[k].1.max(0.0));
            let (own, bound) = (self.child.radii[k], self.bound.radii[k]);
            if own < 0.0 || bound < 0.0 {
                // An ellipse's corner lies inside a longer one's about the same center.
                let (own, bound) = (corner::radii(own), corner::radii(bound));
                return corner::within([own[0].max(bound[0] - dx), own[1].max(bound[1] - dy)], half);
            }
            // A corner r at (dx, dy) lies inside R when R-r <= dx+dy+sqrt(2dxdy).
            let r = own.max(bound - (dx + dy + (2.0 * dx * dy).sqrt())).max(0.0);
            corner::within([r; 2], half)
        });
        RRect::new(c, radii)
    }
}

impl Builder<'_> {
    /// Under box `b`'s border, the border's color under the edges of the children that touch it (see the module).
    /// Returns whether its border is one that does this, children or not: a patch of one of its children patches
    /// it too.
    pub(crate) fn seam_underlays(&mut self, b: &BoxLayout, style: &ComputedStyle, shape: RRect) -> bool {
        let (colors, _) = self.border_colors(b.node, style);
        if style.border_image.is_some()
            || self.track(b.node, Animatable::BorderImageSource).is_some()
            || scrolls(style)
            || colors.iter().any(|c| *c != colors[0])
            || !self.ring_hides_fill(b.node, style, b.border)
        {
            return false;
        }
        let pad = shape.inset(b.border);
        let clips = style.clip_axes() == [true; 2] && self.clips(b, style);
        let hole = pad.outset(-1.0);
        let bound = shape.outset(-1.0);
        let layout = self.layout;
        for &item in layout.children(b) {
            let Item::Box(c) = item else { continue };
            let child = &layout.boxes[c];
            if self.tree.get(child.node).and_then(|n| n.parent()) != Some(b.node) {
                continue;
            }
            let Some(cs) = self.styles.get(child.node) else {
                continue;
            };
            if !self.opaque_box(child, cs) {
                continue;
            }
            let ctx = self.ctx(cs);
            let rect = self.local(child, cs).rect;
            let Some(child) = grown_child(RRect::new(rect, radii(cs, rect, &ctx)), pad, clips) else {
                continue;
            };
            self.cmds.push(Cmd::SeamUnderlay(Arc::new(SeamUnderlay {
                child,
                bound,
                hole,
                color: colors[0],
            })));
        }
        true
    }

    /// Whether box `b`, styled `style`, covers its whole border box with paint that hides what's under it, drawn
    /// where it's laid out: an opaque background color or gradient, or a border that hides its background, with
    /// nothing that moves it, fades it or draws it elsewhere, and nothing running that may.
    fn opaque_box(&self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        if style.visibility != Visibility::Visible
            || self.box_fade(b.node, style) != (1.0, false)
            || !style.filter.is_empty()
            || style.effect.is_some()
            || !matches!(style.clip_path, ClipPathValue::None)
            || style.mask_image.is_some()
            || style.position == Position::Fixed
            || style.has_transform()
            || self.has_tracks(b.node)
            || self.media.translated(b.node)
            || self.canvas.from == Some(b.node)
        {
            return false;
        }
        let current = style.color;
        if self.ring_hides_fill(b.node, style, b.border) {
            return true;
        }
        // A background clipped, placed or blended otherwise than in its border box may not cover it.
        if style.background_layers.is_some() {
            return false;
        }
        if style.background_color.resolve(current).a >= 1.0 {
            return true;
        }
        // A gradient over the whole box, every color of it opaque.
        let Some(layers) = &style.background_image else {
            return false;
        };
        let ctx = self.ctx(style);
        let area = b.padding_box();
        layers.iter().enumerate().any(|(k, layer)| match layer {
            BgImage::Gradient(g) => {
                g.stops.iter().all(|s| s.color.resolve(current).a >= 1.0)
                    && Tiling::of_layer(style, k, &Moved::default(), area)
                        .place(area, &ctx, NaturalSize::default())
                        .is_some_and(|(rect, tile)| !tile.has_gaps() && (rect == area || tile.repeat == [true; 2]))
            }
            BgImage::Url(_) | BgImage::Set(_) => false,
        })
    }
}

/// The underlay under child `child` (its border box) of a box whose padding box is `pad`, if the child touches
/// the padding edge: the child, a pixel bigger on the sides it touches (and, when the box clips its overflow,
/// those it passes), held a pixel out from the padding box. `SeamUnderlay::shape`
/// subsequently constrains its corners to the parent's current border shape.
fn grown_child(child: RRect, pad: RRect, clips: bool) -> Option<RRect> {
    const ON: f32 = 1e-3;
    let c = child.rect;
    let p = pad.rect;
    // Sides top, right, bottom, left: the child's edge against the padding edge, outward positive.
    let past = [p.y - c.y, c.right() - p.right(), c.bottom() - p.bottom(), p.x - c.x];
    let touch = past.map(|d| d.abs() < ON || (clips && d > 0.0));
    if !touch.iter().any(|&t| t) {
        return None;
    }
    let grow = touch.map(|t| if t { 1.0 } else { 0.0 });
    let x0 = (c.x - grow[3]).max(p.x - 1.0);
    let y0 = (c.y - grow[0]).max(p.y - 1.0);
    let x1 = (c.right() + grow[1]).min(p.right() + 1.0);
    let y1 = (c.bottom() + grow[2]).min(p.bottom() + 1.0);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    // Corners top-left, top-right, bottom-right, bottom-left: the sides each is between.
    let sides = [(3, 0), (1, 0), (1, 2), (3, 2)];
    let radii = std::array::from_fn(|k| {
        let (a, s) = sides[k];
        let own = child.radii[k];
        if touch[a] || touch[s] {
            corner::grow(own, [1.0; 2])
        } else {
            own
        }
    });
    Some(RRect::new(Rect::new(x0, y0, x1 - x0, y1 - y0), radii))
}

#[cfg(test)]
mod tests;
