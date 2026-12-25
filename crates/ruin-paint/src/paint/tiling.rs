//! Where a background's and a mask's images are drawn: the rectangle of the first tile, and how it repeats, from their
//! position, size and repeat, as the style has them or on their way from one to another
//! ([`crate::style::transition::tiles`]).

use super::*;
use crate::style::computed::MaskLayer;
use crate::style::transition::AnimatedValue;
use crate::style::transition::clip::ClipLength;
use crate::style::transition::tiles::TileSize;

/// The animations of a box's mask, which paint draws at its value now.
#[doc(hidden)]
pub const MASK: [Animatable; 3] = [Animatable::MaskImage, Animatable::MaskPosition, Animatable::MaskSize];

/// The animations of the images a box's decoration draws, as [`MASK`].
#[doc(hidden)]
pub const DECOR_IMAGES: [Animatable; 5] = [
    Animatable::BackgroundImage,
    Animatable::BackgroundPositionX,
    Animatable::BackgroundPositionY,
    Animatable::BackgroundSize,
    Animatable::BorderImageSource,
];

/// Where a box's background images or its mask are at the clock's time, for what of that animates.
#[derive(Clone, Debug, Default)]
pub(crate) struct Moved {
    /// Across and down, a place for each layer.
    at: [Option<Arc<[ClipLength]>>; 2],
    size: Option<Arc<[TileSize]>>,
}

/// A place on one axis: as written, or on its way from one to another.
enum Place<'a> {
    Still(Length),
    Moving(&'a ClipLength),
}

impl Place<'_> {
    fn resolve(&self, basis: f32, ctx: &LengthCtx) -> f32 {
        match self {
            Place::Still(l) => l.resolve(basis, ctx),
            Place::Moving(l) => l.resolve(basis),
        }
    }
}

/// How one image is tiled in its positioning area.
pub(crate) struct Tiling<'a> {
    size: BgSize,
    repeat: [BgRepeat; 2],
    at: [Place<'a>; 2],
}

impl Builder<'_> {
    fn placed(&self, node: NodeId, p: Animatable) -> Option<AnimatedValue> {
        let k = self.track(node, p)?;
        Some(self.media.tracks[k].at(self.media.time))
    }

    fn sizes_now(&self, node: NodeId, p: Animatable) -> Option<Arc<[TileSize]>> {
        match self.placed(node, p)? {
            AnimatedValue::Sizes(v) => Some(v),
            _ => None,
        }
    }

    fn positions_now(&self, node: NodeId, p: Animatable) -> Option<Arc<[ClipLength]>> {
        match self.placed(node, p)? {
            AnimatedValue::Positions(v) => Some(v),
            _ => None,
        }
    }

    /// Where box `node`'s background images are now, of what of that animates.
    pub(crate) fn background_moved(&self, node: NodeId) -> Moved {
        if !self.has_tracks(node) {
            return Moved::default();
        }
        Moved {
            at: [Animatable::BackgroundPositionX, Animatable::BackgroundPositionY].map(|p| self.positions_now(node, p)),
            size: self.sizes_now(node, Animatable::BackgroundSize),
        }
    }

    /// As [`Self::background_moved`], for its mask.
    pub(crate) fn mask_moved(&self, node: NodeId) -> Moved {
        if !self.has_tracks(node) {
            return Moved::default();
        }
        let at = self.positions_now(node, Animatable::MaskPosition);
        let axis = |k: usize| at.as_ref().and_then(|at| at.get(k)).map(|l| Arc::from([l.clone()]));
        Moved {
            at: [axis(0), axis(1)],
            size: self.sizes_now(node, Animatable::MaskSize),
        }
    }
}

/// Entry `k` of a layer's list, which repeats.
fn nth<T>(list: &Option<Arc<[T]>>, k: usize) -> Option<&T> {
    list.as_ref().filter(|l| !l.is_empty()).map(|l| &l[k % l.len()])
}

impl<'a> Tiling<'a> {
    /// `size` and `at`, but for what `moved` has of layer `k`'s, in positioning area `area`.
    fn moved(
        size: BgSize,
        repeat: [BgRepeat; 2],
        (x, y): (Length, Length),
        moved: &'a Moved,
        k: usize,
        area: Rect,
    ) -> Tiling<'a> {
        let place = |axis: usize, still| nth(&moved.at[axis], k).map_or(Place::Still(still), Place::Moving);
        Tiling {
            size: nth(&moved.size, k).map_or(size, |s| s.resolve((area.w, area.h))),
            repeat,
            at: [place(0, x), place(1, y)],
        }
    }

    /// Background layer `k`'s, in positioning area `area`.
    pub(crate) fn of_layer(style: &ComputedStyle, k: usize, moved: &'a Moved, area: Rect) -> Tiling<'a> {
        let size = nth(&style.background_size, k).copied().unwrap_or(BgSize::AUTO);
        let repeat = nth(&style.background_repeat, k).copied();
        let at = nth(&style.background_position, k).copied().unwrap_or(BG_ORIGIN);
        Tiling::moved(size, repeat.unwrap_or([BgRepeat::Repeat; 2]), at, moved, k, area)
    }

    /// A mask's, in positioning area `area`.
    pub(crate) fn of_mask(mask: &MaskLayer, moved: &'a Moved, area: Rect) -> Tiling<'a> {
        Tiling::moved(mask.size, mask.repeat, mask.position, moved, 0, area)
    }

    /// Where the image is drawn: the rect of its first tile, and on which axes it repeats; `None` when it's empty.
    /// `natural` is an image's size, `None` for a gradient's.
    pub(crate) fn place(&self, area: Rect, ctx: &LengthCtx, natural: Option<(f32, f32)>) -> Option<(Rect, Tile)> {
        let (size, repeat) = (self.size, self.repeat);
        // A gradient has no size of its own: auto, cover and contain are the area's. An image's auto is its natural
        // size, or its shape when the other side is set, and cover and contain scale it to the area.
        let (w0, h0) = match (size, natural.filter(|&(w, h)| w > 0.0 && h > 0.0)) {
            (BgSize::Size(w, h), natural) => {
                let w = w.map(|l| l.resolve(area.w, ctx));
                let h = h.map(|l| l.resolve(area.h, ctx));
                match (w, h, natural) {
                    (Some(w), Some(h), _) => (w, h),
                    (Some(w), None, Some((nw, nh))) => (w, w * nh / nw),
                    (None, Some(h), Some((nw, nh))) => (h * nw / nh, h),
                    (None, None, Some(n)) => n,
                    (w, h, None) => (w.unwrap_or(area.w), h.unwrap_or(area.h)),
                }
            }
            (BgSize::Cover | BgSize::Contain, Some((nw, nh))) => {
                let (sx, sy) = (area.w / nw, area.h / nh);
                let s = if size == BgSize::Cover { sx.max(sy) } else { sx.min(sy) };
                (nw * s, nh * s)
            }
            (BgSize::Cover | BgSize::Contain, None) => (area.w, area.h),
        };
        // `round` fits a whole number of tiles; when it's on one axis, an auto size on the other keeps the shape.
        let round = repeat.map(|r| r == BgRepeat::Round);
        let fit = |len: f32, tile: f32| len / (len / tile).round().max(1.0);
        let (mut w, mut h) = (w0, h0);
        if round[0] && w0 > 0.0 {
            w = fit(area.w, w0);
        }
        if round[1] && h0 > 0.0 {
            h = fit(area.h, h0);
        }
        match (size, round) {
            (BgSize::Size(_, None), [true, false]) if w0 > 0.0 => h = h0 * w / w0,
            (BgSize::Size(None, _), [false, true]) if h0 > 0.0 => w = w0 * h / h0,
            _ => {}
        }
        if !(w > 0.0 && h > 0.0) {
            return None;
        }
        // A percentage places that point of the tile at that point of the area.
        let mut rect = Rect::new(
            area.x + self.at[0].resolve(area.w - w, ctx),
            area.y + self.at[1].resolve(area.h - h, ctx),
            w,
            h,
        );
        let mut tile = Tile {
            origin: [rect.x, rect.y],
            size: [w, h],
            repeat: repeat.map(|r| r != BgRepeat::NoRepeat),
            gap: [0.0; 2],
        };
        for axis in 0..2 {
            if repeat[axis] != BgRepeat::Space {
                continue;
            }
            let length = [area.w, area.h][axis];
            let count = (length / tile.size[axis]).floor();
            if count >= 2.0 {
                tile.origin[axis] = [area.x, area.y][axis];
                tile.gap[axis] = ((length - count * tile.size[axis]) / (count - 1.0)).max(0.0);
            } else {
                tile.repeat[axis] = false;
            }
        }
        rect.x = tile.origin[0];
        rect.y = tile.origin[1];
        Some((rect, tile))
    }
}
