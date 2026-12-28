//! Drawing a `border-image`: its image cut in nine, the corners drawn in the corners of the border image area,
//! the sides along its sides and the middle (with `fill`) inside, as CSS Backgrounds draws it.

use super::*;
use crate::style::border_image::{BorderImage, ImageRepeat, ImageWidth, Outset, Slice};
use crate::style::transition::AnimatedValue;
use crate::style::transition::image::{ImageValue, SoleImage};
use std::borrow::Cow;

/// One piece of a border image: the part of its image (x, y, width, height in the sprite's pixels), where it's
/// drawn, and the sides of that (top, right, bottom, left) another piece meets edge to edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Piece {
    pub part: [f32; 4],
    pub tile: Tile,
    pub shape: Rect,
    pub joins: [bool; 4],
}

/// An element's `image-tint` as an image command's tint: white for none.
pub(crate) fn tint(style: &ComputedStyle) -> [u8; 4] {
    match style.image_tint {
        Some(c) => Rgba8::pack(c.resolve(style.color)).0.to_le_bytes(),
        None => [255; 4],
    }
}

/// How far a border image reaches past `border_box` on each side (top, right, bottom, left), its border widths
/// `border`.
pub(crate) fn outsets(bi: &BorderImage, border: [f32; 4], ctx: &LengthCtx) -> [f32; 4] {
    map4([0, 1, 2, 3], |k| match bi.outset[k] {
        Outset::Number(n) => n * border[k],
        Outset::Length(l) => px(l, ctx),
    })
    .map(|v| v.max(0.0))
}

/// The pieces a border image draws around `border_box` from an image `size` big with `density` of its own pixels for
/// each CSS pixel, which slices are in, `border` its border widths, each given to `emit`.
pub(crate) fn pieces(
    bi: &BorderImage,
    size: (u32, u32),
    density: f32,
    border_box: Rect,
    border: [f32; 4],
    ctx: &LengthCtx,
    mut emit: impl FnMut(Piece),
) {
    let size = [size.0 as f32 / density, size.1 as f32 / density];
    split(bi, size, Some(density), border_box, border, ctx, |p| {
        emit(Piece {
            part: p.part.map(|v| (v * density).round()),
            ..p
        });
    });
}

/// The pieces of an image `size` CSS pixels big, cut between its pixels, `density` of them for each. Procedural sources
/// have none, and keep fractional slices.
fn split(
    bi: &BorderImage,
    size: [f32; 2],
    density: Option<f32>,
    border_box: Rect,
    border: [f32; 4],
    ctx: &LengthCtx,
    mut emit: impl FnMut(Piece),
) {
    let o = outsets(bi, border, ctx);
    let area = Rect::new(
        border_box.x - o[3],
        border_box.y - o[0],
        border_box.w + o[1] + o[3],
        border_box.h + o[0] + o[2],
    );
    let [iw, ih] = size;
    // The cuts, in CSS pixels of the image: a side's past the image is all of it.
    let cut = map4([0, 1, 2, 3], |k| {
        let len = if k % 2 == 0 { ih } else { iw };
        let v = match bi.slice[k] {
            Slice::Number(n) => n,
            Slice::Percent(p) => p * len / 100.0,
        };
        let v = v.clamp(0.0, len);
        density.map_or(v, |d| (v * d).round() / d)
    });
    let mut width = map4([0, 1, 2, 3], |k| match bi.width[k] {
        ImageWidth::Number(n) => n * border[k],
        ImageWidth::Length(l) => l.resolve(if k % 2 == 0 { area.h } else { area.w }, ctx),
        ImageWidth::Auto => cut[k],
    })
    .map(|v| v.max(0.0));
    // Sides too wide for the area are all narrowed by the same factor.
    let f = (area.w / (width[1] + width[3])).min(area.h / (width[0] + width[2]));
    if f < 1.0 {
        width = width.map(|v| v * f);
    }
    let [ct, cr, cb, cl] = cut;
    let [wt, wr, wb, wl] = width;
    // The image's columns and rows (start, length), and the area's.
    let src_x = [(0.0, cl), (cl, iw - cl - cr), (iw - cr, cr)];
    let src_y = [(0.0, ct), (ct, ih - ct - cb), (ih - cb, cb)];
    let dst_x = [(area.x, wl), (area.x + wl, area.w - wl - wr), (area.right() - wr, wr)];
    let dst_y = [(area.y, wt), (area.y + wt, area.h - wt - wb), (area.bottom() - wb, wb)];
    // How much a side scales its slice: by its width over its cut.
    let scale = |w: f32, c: f32| (c > 0.0 && w > 0.0).then_some(w / c);
    // The middle column (top and bottom pieces and the middle) scales across as the top does (or the bottom),
    // the middle row down as the left side does (or the right).
    let across = scale(wt, ct).or(scale(wb, cb));
    let down = scale(wl, cl).or(scale(wr, cr));
    // Every side scales by its own width. Only the center borrows the top/left scale (or
    // bottom/right fallback); unequal borders must not reuse that scale on opposite edges.
    let axes: [[(Axis, Axis); 3]; 3] = std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            let ((dx, dw), (dy, dh)) = (dst_x[col], dst_y[row]);
            let x = if col == 1 {
                let factor = match row {
                    0 => scale(wt, ct),
                    2 => scale(wb, cb),
                    _ => across,
                };
                let sw = src_x[col].1;
                Axis::new(bi.repeat[0], dx, dw, factor.map_or(sw, |s| sw * s))
            } else {
                Axis::stretch(dx, dw)
            };
            let y = if row == 1 {
                let factor = match col {
                    0 => scale(wl, cl),
                    2 => scale(wr, cr),
                    _ => down,
                };
                let sh = src_y[row].1;
                Axis::new(bi.repeat[1], dy, dh, factor.map_or(sh, |s| sh * s))
            } else {
                Axis::stretch(dy, dh)
            };
            (x, y)
        })
    });
    let drawn = |row: usize, col: usize| {
        let (sw, sh, dw, dh) = (src_x[col].1, src_y[row].1, dst_x[col].1, dst_y[row].1);
        let (x, y) = axes[row][col];
        !(row == 1 && col == 1 && !bi.fill) && sw > 0.0 && sh > 0.0 && dw > 0.0 && dh > 0.0 && x.draw && y.draw
    };
    for (row, &(sy, sh)) in src_y.iter().enumerate() {
        for (col, &(sx, sw)) in src_x.iter().enumerate() {
            if !drawn(row, col) {
                continue;
            }
            let ((dx, dw), (dy, dh)) = (dst_x[col], dst_y[row]);
            let (x, y) = axes[row][col];
            // Only edges reached on both sides share coverage. A spaced region leaves a gap
            // before and after its tiles; an empty region is never a joining neighbor.
            let joins = [
                y.reaches() && row > 0 && drawn(row - 1, col) && axes[row - 1][col].1.reaches(),
                x.reaches() && col < 2 && drawn(row, col + 1) && axes[row][col + 1].0.reaches(),
                y.reaches() && row < 2 && drawn(row + 1, col) && axes[row + 1][col].1.reaches(),
                x.reaches() && col > 0 && drawn(row, col - 1) && axes[row][col - 1].0.reaches(),
            ];
            emit(Piece {
                part: [sx, sy, sw, sh],
                tile: Tile {
                    origin: [x.start, y.start],
                    size: [x.len, y.len],
                    repeat: [x.repeat, y.repeat],
                    gap: [x.gap, y.gap],
                },
                shape: Rect::new(dx, dy, dw, dh),
                joins,
            });
        }
    }
}

/// One axis of a piece. Space uses the shared periodic gap mask, so its command count
/// does not depend on the number of copies. `draw` is false when no whole tile fits.
#[derive(Clone, Copy, Debug)]
struct Axis {
    start: f32,
    len: f32,
    gap: f32,
    repeat: bool,
    draw: bool,
}

impl Axis {
    fn stretch(start: f32, len: f32) -> Axis {
        Axis {
            start,
            len,
            gap: 0.0,
            repeat: false,
            draw: true,
        }
    }

    fn reaches(self) -> bool {
        self.draw && self.gap == 0.0
    }

    /// A piece starting at `start`, `len` long, with tiles `tile` long.
    fn new(repeat: ImageRepeat, start: f32, len: f32, tile: f32) -> Axis {
        let repeated = Axis {
            start: start + (len - tile) / 2.0,
            len: tile,
            gap: 0.0,
            repeat: true,
            draw: true,
        };
        match repeat {
            _ if tile.is_nan() || tile <= 0.0 => Axis::stretch(start, len),
            ImageRepeat::Stretch => Axis::stretch(start, len),
            ImageRepeat::Repeat => repeated,
            ImageRepeat::Round => {
                let n = (len / tile).round().max(1.0);
                Axis {
                    start,
                    len: len / n,
                    ..repeated
                }
            }
            ImageRepeat::Space => {
                let n = (len / tile).floor();
                let gap = ((len - n * tile) / (n + 1.0)).max(0.0);
                Axis {
                    start: start + gap,
                    gap,
                    draw: n >= 1.0,
                    ..repeated
                }
            }
        }
    }
}

impl Builder<'_> {
    /// Element `node`'s border image around `border_box`, if it has one whose image is loaded: `true` when it's drawn
    /// (and its border isn't).
    pub(crate) fn border_image(
        &mut self,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        border_box: Rect,
        border: [f32; 4],
    ) -> bool {
        if let Some(now) = self.border_source_now(node) {
            // Its source alone animates: how it's cut and placed is the style's.
            let initial;
            let bi = match style.border_image.as_deref() {
                Some(bi) => bi,
                None => {
                    initial = BorderImage::initial();
                    &initial
                }
            };
            let images = now.images();
            // Pictures that aren't loaded draw nothing; with none that is, the border's own style shows.
            let drawn = images.iter().any(|i| match &i.image {
                ImageValue::Gradient(_) => true,
                ImageValue::Url(src, _) => self.border_sprite(src, style).is_some(),
            });
            if !drawn {
                return false;
            }
            let o = outsets(bi, border, ctx);
            let bounds = Rect::new(
                border_box.x - o[3],
                border_box.y - o[0],
                border_box.w + o[1] + o[3],
                border_box.h + o[0] + o[2],
            );
            self.faded(images, bounds, |b, image, share| match image {
                ImageValue::Gradient(g) => {
                    let of = |[w, h]: [f32; 2]| Cow::Owned(g.resolve(w, h, share));
                    b.gradient_border(bi, of, style, ctx, border_box, border);
                }
                ImageValue::Url(src, density) if share >= 1.0 => {
                    b.picture_border(bi, (src, *density), style, ctx, border_box, border);
                }
                ImageValue::Url(src, density) => {
                    b.cmds.push(Cmd::PushOpacity { opacity: share });
                    b.picture_border(bi, (src, *density), style, ctx, border_box, border);
                    b.cmds.push(Cmd::PopOpacity);
                }
            });
            return true;
        }
        let Some(bi) = style.border_image.as_deref().filter(|b| b.shows()) else {
            return false;
        };
        match &bi.source {
            Some(BgImage::Gradient(g)) => {
                self.gradient_border(bi, |_| Cow::Borrowed(g), style, ctx, border_box, border);
                true
            }
            source => match source.as_ref().and_then(BgImage::picture) {
                Some(picture) => self.picture_border(bi, picture, style, ctx, border_box, border),
                None => false,
            },
        }
    }

    /// Element `node`'s `border-image-source` at the clock's time, when it animates.
    fn border_source_now(&self, node: NodeId) -> Option<Arc<SoleImage>> {
        let k = self.track(node, Animatable::BorderImageSource)?;
        match self.media.tracks[k].at(self.media.time) {
            AnimatedValue::SoleImage(v) => Some(v),
            _ => None,
        }
    }

    /// The picture `src` names, if it's loaded. A vector image isn't cut into a border's pieces (yet): the box draws as if
    /// it weren't loaded.
    fn border_sprite(&self, src: &str, style: &ComputedStyle) -> Option<Sprite> {
        self.media
            .sprite(src, style.image_orientation)
            .filter(|s| s.picture.is_none())
    }

    /// Draws the picture `src` names, with `density` of its own pixels for each CSS pixel. `false` when it isn't loaded.
    fn picture_border(
        &mut self,
        bi: &BorderImage,
        (src, density): (&str, f32),
        style: &ComputedStyle,
        ctx: &LengthCtx,
        border_box: Rect,
        border: [f32; 4],
    ) -> bool {
        let Some(sprite) = self.border_sprite(src, style) else {
            return false;
        };
        let (tint, filter) = (tint(style), ImageFilter::of(style.image_rendering));
        let cmds = &mut self.cmds;
        pieces(bi, sprite.size(), density, border_box, border, ctx, |p| {
            if let Some(part) = sprite.part(p.part.map(|v| v as u32)) {
                cmds.push(Cmd::Image {
                    image: part.image,
                    region: part.region,
                    tint,
                    tile: p.tile,
                    shape: RRect::new(p.shape, [0.0; 4]),
                    filter,
                    joins: p.joins,
                });
            }
        });
        true
    }
}

impl Builder<'_> {
    /// Draws the gradient that `of` gives for the border image area's size.
    fn gradient_border<'g>(
        &mut self,
        bi: &BorderImage,
        of: impl FnOnce([f32; 2]) -> Cow<'g, Gradient>,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        border_box: Rect,
        border: [f32; 4],
    ) {
        let o = outsets(bi, border, ctx);
        let size = [border_box.w + o[1] + o[3], border_box.h + o[0] + o[2]];
        if size.iter().any(|v| *v <= 0.0 || !v.is_finite()) {
            return;
        }
        let source_tile = Tile {
            origin: [0.0; 2],
            size,
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        // Resolve in source coordinates, then map gradient parameters into each destination slice.
        // Shape coverage stays in a common coordinate system so shared edges agree exactly.
        let mut source = gradient(
            &of(size),
            Rect::new(0.0, 0.0, size[0], size[1]),
            style.color,
            ctx,
            Some(source_tile),
        );
        let tint = tint(style).map(|v| f32::from(v) / 255.0);
        let color = |c: &mut Color| {
            c.r *= tint[0];
            c.g *= tint[1];
            c.b *= tint[2];
            c.a *= tint[3];
        };
        match &mut source {
            Paint::Solid(c) => color(c),
            Paint::Linear { stops, .. } | Paint::Radial { stops, .. } | Paint::Conic { stops, .. } => {
                for stop in Arc::make_mut(stops) {
                    color(&mut stop.color);
                }
            }
        }
        split(bi, size, None, border_box, border, ctx, |p| {
            let [sx, sy, sw, sh] = p.part;
            let scale = [p.tile.size[0] / sw, p.tile.size[1] / sh];
            let offset = [p.tile.origin[0] - sx * scale[0], p.tile.origin[1] - sy * scale[1]];
            let point = |p: [f32; 2]| [p[0] * scale[0] + offset[0], p[1] * scale[1] + offset[1]];
            let mut paint = source.clone();
            match &mut paint {
                Paint::Solid(_) => {}
                Paint::Linear { start, end, tile, .. } => {
                    // The gradient's projection transforms as an inverse-scaled vector, not
                    // as two geometrically scaled endpoints when the axes scale differently.
                    let d = [end[0] - start[0], end[1] - start[1]];
                    let q = [d[0] / scale[0], d[1] / scale[1]];
                    let n = q[0] * q[0] + q[1] * q[1];
                    let factor = if n > 0.0 { (d[0] * d[0] + d[1] * d[1]) / n } else { 0.0 };
                    *start = point(*start);
                    *end = [start[0] + q[0] * factor, start[1] + q[1] * factor];
                    *tile = Some(Arc::new(p.tile));
                }
                Paint::Radial {
                    center, radius, tile, ..
                } => {
                    *center = point(*center);
                    *radius = [radius[0] * scale[0], radius[1] * scale[1]];
                    *tile = Some(Arc::new(p.tile));
                }
                Paint::Conic {
                    center, aspect, tile, ..
                } => {
                    *center = point(*center);
                    *aspect *= scale[0] / scale[1];
                    *tile = Some(Arc::new(p.tile));
                }
            }
            self.cmds.push(Cmd::Fill {
                shape: RRect::new(p.shape, [0.0; 4]),
                paint,
                joins: p.joins,
            });
        });
    }
}
