//! A background's images, each layer in its tile: as the style has them, or on their way from one to another
//! ([`crate::style::transition::image`]).
//!
//! While a layer fades from one image to another, each is drawn as much as it counts and the two are added. When all of
//! them but one hide what's under them, drawing them over each other comes to the same: the one that doesn't first, whole,
//! then each as much as it counts among those drawn so far. Otherwise they're added in a layer of their own.

use super::*;
use crate::paint::mask::LayerDrawn;
use crate::style::transition::AnimatedValue;
use crate::style::transition::image::{ImageValue, ImagesValue, LayerImage};
use ruin_css::sort::Sort as _;
use std::borrow::Cow;

/// Where a background's layer is drawn.
struct Place<'a> {
    style: &'a ComputedStyle,
    ctx: &'a LengthCtx,
    /// The area it's placed in, and how it's tiled there.
    area: Rect,
    tiling: Tiling<'a>,
    /// Where it shows, when that isn't the border box.
    clip: Option<RRect>,
    /// The border box, and what a fill of it covers.
    shape: RRect,
    fill: RRect,
    /// Placed and shown as most are ([`BgPlan::plain`]).
    plain: bool,
    /// Placed in a box other than the one it's drawn in ([`BgEdges::placed`]).
    elsewhere: bool,
    /// Its pictures' tint ([`border_image::tint`]).
    tint: [u8; 4],
    /// See [`MaskPlace::endless`].
    endless: bool,
}

/// Where a mask's layer is drawn.
pub(crate) struct MaskPlace<'a> {
    pub(crate) style: &'a ComputedStyle,
    pub(crate) ctx: &'a LengthCtx,
    /// The area it's placed in, and how it's tiled there.
    pub(crate) area: Rect,
    pub(crate) tiling: Tiling<'a>,
    /// Where it shows.
    pub(crate) cut: Rect,
    /// It shows everywhere (`mask-clip: no-clip`), and `cut` is only as far as that goes.
    pub(crate) endless: bool,
}

impl Builder<'_> {
    /// Box `node`'s background images at the clock's time, when they animate.
    pub(crate) fn images_now(&self, node: NodeId) -> Option<Arc<ImagesValue>> {
        let k = self.track(node, Animatable::BackgroundImage)?;
        match self.media.tracks[k].at(self.media.time) {
            AnimatedValue::Images(v) => Some(v),
            _ => None,
        }
    }

    /// The image layers, the last at the bottom, each in its tile: the style's, or `now` where they animate.
    pub(crate) fn bg_images(
        &mut self,
        plan: &mut BgPlan<'_>,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        [shape, fill]: [RRect; 2],
        now: Option<&ImagesValue>,
    ) {
        let moved = self.background_moved(node);
        let place = |plan: &BgPlan<'_>, k: usize| Place {
            style,
            ctx,
            area: plan.area(k),
            tiling: Tiling::of_layer(style, k, &moved, plan.area(k)),
            clip: plan.clip(k),
            shape,
            fill,
            plain: plan.plain(k),
            elsewhere: plan.placed.is_some(),
            tint: border_image::tint(style),
            endless: false,
        };
        if let Some(now) = now {
            for (k, images) in now.layers().iter().enumerate().rev() {
                self.bg_layer(plan, node, Some(k));
                let place = place(plan, k);
                self.bg_faded(&place, images);
            }
            return;
        }
        for (k, layer) in style
            .background_image
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .enumerate()
            .rev()
        {
            self.bg_layer(plan, node, Some(k));
            let place = place(plan, k);
            self.bg_still(&place, layer);
        }
    }

    /// A layer that doesn't animate.
    fn bg_still(&mut self, place: &Place<'_>, layer: &BgImage) {
        match layer {
            BgImage::Gradient(g) => self.bg_gradient(place, None, |_| Cow::Borrowed(g)),
            BgImage::Url(_) | BgImage::Set(_) => {
                if let Some(picture) = layer.picture() {
                    self.bg_url(place, picture, None);
                }
            }
        }
    }

    /// A mask's layer, as a background's is drawn, but never tinted.
    pub(crate) fn mask_image(&mut self, place: MaskPlace<'_>, drawn: LayerDrawn<'_>) {
        let cut = RRect::new(place.cut, [0.0; 4]);
        let place = Place {
            style: place.style,
            ctx: place.ctx,
            area: place.area,
            tiling: place.tiling,
            clip: Some(cut),
            shape: cut,
            fill: cut,
            plain: false,
            elsewhere: false,
            tint: [255; 4],
            endless: place.endless,
        };
        match drawn {
            LayerDrawn::Still(image) => self.bg_still(&place, image),
            LayerDrawn::Moving(images) => self.bg_faded(&place, images),
            LayerDrawn::Nothing | LayerDrawn::Element(_) => {}
        }
    }

    /// A layer that animates: one image, or several faded across.
    fn bg_faded(&mut self, place: &Place<'_>, images: &[LayerImage]) {
        // Between two pictures, a tile is a size between theirs.
        let natural = match images {
            [] | [_] => None,
            images => self.natural_between(place, images),
        };
        self.faded(images, place.shape.rect, |b, image, share| {
            b.bg_image(place, image, share, natural)
        });
    }

    /// One image, or several faded across in `bounds`: `draw` draws one, as opaque as it's told.
    pub(crate) fn faded(
        &mut self,
        images: &[LayerImage],
        bounds: Rect,
        mut draw: impl FnMut(&mut Self, &ImageValue, f32),
    ) {
        let mut images: Vec<&LayerImage> = images.iter().collect();
        // Those that may let what's under them through first; the others keep their order.
        images.order_by_key(|i| i.image.opaque());
        let clear = images.iter().filter(|i| !i.image.opaque()).count();
        let whole = images.iter().map(|i| i.weight).sum::<f32>() > 1.0 - 1e-4;
        match images[..] {
            [] => {}
            [one] => draw(self, &one.image, one.weight),
            _ if whole && clear <= 1 => {
                let mut drawn = 0.0;
                for i in &images {
                    drawn += i.weight;
                    let share = if drawn > 0.0 { i.weight / drawn } else { 0.0 };
                    draw(self, &i.image, share);
                }
            }
            _ => {
                // A pixel more all round for its antialiased edge.
                self.cmds.push(Cmd::PushClip(RRect::new(bounds, [0.0; 4]).outset(1.0)));
                let blend = |blend| Cmd::PushLayer { opacity: 1.0, blend };
                self.cmds.push(blend(BlendMode::Normal));
                for (n, i) in images.iter().enumerate() {
                    if n > 0 {
                        self.cmds.push(blend(BlendMode::PlusLighter));
                    }
                    draw(self, &i.image, i.weight);
                    if n > 0 {
                        self.cmds.push(Cmd::PopLayer);
                    }
                }
                self.cmds.extend([Cmd::PopLayer, Cmd::PopClip]);
            }
        }
    }

    /// The natural size of what's between `images`: the average of the sizes of those that have one.
    fn natural_between(&self, place: &Place<'_>, images: &[LayerImage]) -> Option<NaturalSize> {
        let (mut w, mut h, mut total) = (0.0, 0.0, 0.0);
        for i in images {
            if let ImageValue::Url(src, density) = &i.image
                && let Some(sprite) = self.media.sprite(src, place.style.image_orientation)
                && let Some(size) = sprite.size_at(*density, (place.area.w, place.area.h))
            {
                (w, h) = (w + size.0 * i.weight, h + size.1 * i.weight);
                total += i.weight;
            }
        }
        (total > 0.0).then(|| NaturalSize::of(w / total, h / total))
    }

    /// `image` in its layer's tile, `opacity` as opaque.
    fn bg_image(&mut self, place: &Place<'_>, image: &ImageValue, opacity: f32, natural: Option<NaturalSize>) {
        match image {
            // Its colors are as see-through as it is, so it's one fill however faint.
            ImageValue::Gradient(g) => {
                self.bg_gradient(place, natural, |rect| Cow::Owned(g.resolve(rect.w, rect.h, opacity)));
            }
            ImageValue::Url(src, density) if opacity >= 1.0 => self.bg_url(place, (src, *density), natural),
            ImageValue::Url(src, density) => {
                self.cmds.push(Cmd::PushOpacity { opacity });
                self.bg_url(place, (src, *density), natural);
                self.cmds.push(Cmd::PopOpacity);
            }
        }
    }

    /// The gradient that `of` gives for its tile's rectangle, whose natural size is `natural` when it's between
    /// pictures that have one.
    fn bg_gradient<'g>(
        &mut self,
        place: &Place<'_>,
        natural: Option<NaturalSize>,
        of: impl FnOnce(Rect) -> Cow<'g, Gradient>,
    ) {
        let &Place {
            style,
            ctx,
            area,
            ref tiling,
            clip,
            shape,
            fill,
            plain,
            elsewhere,
            ..
        } = place;
        let Some((rect, tile)) = tiling.place(area, ctx, natural.unwrap_or_default()) else {
            return;
        };
        // Under a border that hides what's under it, the fill stops inside it ([`Builder::hidden_insets`]). A double
        // border has a gap that a tile taken on would show in.
        let ring = fill.rect != shape.rect && !style.border_style.contains(&BorderStyle::Double);
        // A gradient that fills the area it shows in is drawn without a tile.
        let tile = (rect != area || (!plain || elsewhere) && !contains(area, clip.map_or(shape.rect, |c| c.rect)))
            .then(|| {
                if ring && plain {
                    under_ring(tile, area, shape.rect)
                } else {
                    tile
                }
            });
        self.cmds.push(Cmd::Fill {
            joins: [false; 4],
            shape: clip.unwrap_or(fill),
            paint: gradient(&of(rect), rect, style.color, ctx, tile),
        });
    }

    /// The image `src` names, with `density` of its own pixels for each CSS pixel, if it's loaded; `natural` is the size
    /// it's drawn at instead of its own while another takes its place.
    fn bg_url(&mut self, place: &Place<'_>, (src, density): (&str, f32), natural: Option<NaturalSize>) {
        let &Place {
            style, ctx, area, tint, ..
        } = place;
        let Some(sprite) = self.media.sprite(src, style.image_orientation) else {
            return;
        };
        let natural = natural.unwrap_or_else(|| sprite.natural().at(density));
        let Some((_, tile)) = place.tiling.place(area, ctx, natural) else {
            return;
        };
        let shape = place.clip.unwrap_or(place.fill);
        let bounds = tile.bounds(shape.rect);
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }
        if let Some(picture) = &sprite.picture {
            if place.endless {
                // Each copy is drawn by itself: as many as there may be, around the box.
                let near = RRect::new(near(tile, area, shape.rect), [0.0; 4]);
                picture.draw(tile, near, &mut self.cmds);
            } else {
                picture.draw(tile, shape, &mut self.cmds);
            }
            return;
        }
        let (image, region) = (sprite.image, sprite.region);
        let filter = ImageFilter::of(style.image_rendering);
        self.cmds.push(Cmd::Image {
            image,
            region,
            tint,
            tile,
            shape,
            filter,
            joins: [false; 4],
        });
    }
}

/// The part of `all` around `area` that no more copies of `tile` than a picture may have meet.
fn near(tile: Tile, area: Rect, all: Rect) -> Rect {
    // A copy is left out at each end, as they needn't start where this does.
    let most = match tile.repeat {
        [true, true] => (MAX_PICTURE_TILES as f32).sqrt(),
        _ => MAX_PICTURE_TILES as f32,
    } - 2.0;
    let side = |k: usize, at: f32, size: f32, (lo, hi): (f32, f32)| {
        let reach = (tile.size[k] + tile.gap[k].max(0.0)) * most / 2.0;
        let mid = at + size / 2.0;
        ((mid - reach).max(lo), (mid + reach).min(hi))
    };
    let (x0, x1) = side(0, area.x, area.w, (all.x, all.right()));
    let (y0, y1) = side(1, area.y, area.h, (all.y, all.bottom()));
    Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
}

/// Whether `outer` holds all of `inner`.
fn contains(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x && inner.y >= outer.y && inner.right() <= outer.right() && inner.bottom() <= outer.bottom()
}

/// Tile `tile` of a layer positioned in `area` (the padding box), taken on under an opaque border out to `outer`
/// (the border box) on the axes it doesn't repeat on, where it ends at the area's edge: the border hides what's
/// there, and the tile's own edge, on the border's inner edge, would each half cover the pixels there with it
/// (what's under both showing through between).
fn under_ring(mut tile: Tile, area: Rect, outer: Rect) -> Tile {
    const ON: f32 = 1e-3;
    let (lo, hi) = ([area.x, area.y], [area.right(), area.bottom()]);
    let (out_lo, out_hi) = ([outer.x, outer.y], [outer.right(), outer.bottom()]);
    for k in 0..2 {
        if tile.repeat[k] {
            continue;
        }
        if (tile.origin[k] + tile.size[k] - hi[k]).abs() < ON {
            tile.size[k] += out_hi[k] - hi[k];
        }
        if (tile.origin[k] - lo[k]).abs() < ON {
            tile.size[k] += lo[k] - out_lo[k];
            tile.origin[k] = out_lo[k];
        }
    }
    tile
}
