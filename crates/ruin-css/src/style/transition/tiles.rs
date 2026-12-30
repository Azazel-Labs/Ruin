//! Where a background's or a mask's images are placed and how big their tiles are, as they animate:
//! `background-position-x` and `-y`, `background-size`, `mask-position` and `mask-size`. Two lists mix layer by layer, each
//! repeated until both are as long, as CSS's repeatable lists do.
//!
//! Lengths stay sums of pixels and parts of a box until paint knows the layer's area and its tile, as in
//! [`image`](super::image).

use std::sync::Arc;

use super::clip::ClipLength;
use crate::style::values::{BG_ORIGIN, BgSize, Length, LengthCtx};

/// The most entries two lists are written out to so that each has as many: past it, they switch halfway.
const MOST: usize = 64;

/// One layer's tile size.
#[derive(Clone, Debug, PartialEq)]
pub enum TileSize {
    /// Width and height, `None` for `auto`.
    Size([Option<ClipLength>; 2]),
    Cover,
    Contain,
}

impl TileSize {
    fn of(size: BgSize, ctx: &LengthCtx) -> TileSize {
        match size {
            BgSize::Size(w, h) => TileSize::Size([w, h].map(|l| l.map(|l| ClipLength::of(l, ctx)))),
            BgSize::Cover => TileSize::Cover,
            BgSize::Contain => TileSize::Contain,
        }
    }

    fn interpolates(&self, to: &TileSize) -> bool {
        match (self, to) {
            (TileSize::Size(a), TileSize::Size(b)) => a.iter().zip(b).all(|(a, b)| a.is_some() == b.is_some()),
            _ => self == to,
        }
    }

    fn mix(&self, to: &TileSize, e: f32) -> TileSize {
        match (self, to) {
            (TileSize::Size(a), TileSize::Size(b)) => TileSize::Size(std::array::from_fn(|k| {
                Some(a[k].as_ref()?.sum(1.0 - e, b[k].as_ref()?, e))
            })),
            _ => to.clone(),
        }
    }

    /// In a positioning area `w` by `h`. An overshooting curve can't make it less than nothing.
    pub fn resolve(&self, area: (f32, f32)) -> BgSize {
        match self {
            TileSize::Size([w, h]) => {
                let px = |l: &Option<ClipLength>, of: f32| l.as_ref().map(|l| Length::Px(l.resolve(of).max(0.0)));
                BgSize::Size(px(w, area.0), px(h, area.1))
            }
            TileSize::Cover => BgSize::Cover,
            TileSize::Contain => BgSize::Contain,
        }
    }
}

/// Along `axis` (0 across, 1 down), each layer's place.
pub(super) fn positions(list: &Option<Arc<[(Length, Length)]>>, axis: usize, ctx: &LengthCtx) -> Arc<[ClipLength]> {
    let list = list.as_deref().unwrap_or(&[BG_ORIGIN]);
    list.iter().map(|&(x, y)| ClipLength::of([x, y][axis], ctx)).collect()
}

/// Each layer's place across, then down: a mask's, which animate as one.
pub(super) fn pairs(list: &Option<Arc<[(Length, Length)]>>, ctx: &LengthCtx) -> Arc<[ClipLength]> {
    let list = list.as_deref().unwrap_or(&[BG_ORIGIN]);
    list.iter()
        .flat_map(|&(x, y)| [x, y])
        .map(|l| ClipLength::of(l, ctx))
        .collect()
}

/// Whether two lists of places are surely the same along `axis`.
pub(super) fn same_positions(
    a: &Option<Arc<[(Length, Length)]>>,
    b: &Option<Arc<[(Length, Length)]>>,
    axis: usize,
) -> bool {
    let along = |l: &Option<Arc<[(Length, Length)]>>| -> Vec<Length> {
        let list = l.as_deref().unwrap_or(&[BG_ORIGIN]);
        list.iter().map(|&(x, y)| [x, y][axis]).collect()
    };
    a == b || along(a) == along(b)
}

pub(super) fn sizes(list: &Option<Arc<[BgSize]>>, ctx: &LengthCtx) -> Arc<[TileSize]> {
    let list = list.as_deref().unwrap_or(&[BgSize::AUTO]);
    list.iter().map(|&s| TileSize::of(s, ctx)).collect()
}

/// Lists `a` and `b`, entry beside entry, each repeated until both end together; `None` when that's never soon.
fn beside<'a, T>(a: &'a [T], b: &'a [T]) -> Option<impl Iterator<Item = (&'a T, &'a T)>> {
    let n = super::image::together(a.len(), b.len());
    (n <= MOST).then(|| a.iter().cycle().zip(b.iter().cycle()).take(n))
}

pub(super) fn positions_interpolate(a: &[ClipLength], b: &[ClipLength]) -> bool {
    beside(a, b).is_some()
}

pub(super) fn mix_positions(a: &Arc<[ClipLength]>, b: &Arc<[ClipLength]>, e: f32) -> Arc<[ClipLength]> {
    match beside(a, b) {
        _ if e == 0.0 => a.clone(),
        _ if e == 1.0 => b.clone(),
        Some(pairs) => pairs.map(|(a, b)| a.sum(1.0 - e, b, e)).collect(),
        None => if e < 0.5 { a } else { b }.clone(),
    }
}

/// `over` added to `under` (`animation-composition`).
pub(super) fn add_positions(under: &[ClipLength], over: &Arc<[ClipLength]>) -> Arc<[ClipLength]> {
    match beside(under, over) {
        Some(pairs) => pairs.map(|(a, b)| a.sum(1.0, b, 1.0)).collect(),
        None => over.clone(),
    }
}

/// Whether every layer's size goes little by little: `auto`, `cover` and `contain` don't, to anything but themselves.
pub(super) fn sizes_interpolate(a: &[TileSize], b: &[TileSize]) -> bool {
    beside(a, b).is_some_and(|mut pairs| pairs.all(|(a, b)| a.interpolates(b)))
}

pub(super) fn mix_sizes(a: &Arc<[TileSize]>, b: &Arc<[TileSize]>, e: f32) -> Arc<[TileSize]> {
    if e == 0.0 || e == 1.0 || !sizes_interpolate(a, b) {
        return if e < 0.5 { a } else { b }.clone();
    }
    beside(a, b).map_or_else(|| b.clone(), |pairs| pairs.map(|(a, b)| a.mix(b, e)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::transition::clip::unitless;

    fn places(list: &[Length]) -> Arc<[ClipLength]> {
        list.iter().map(|&l| ClipLength::of(l, &unitless())).collect()
    }

    fn sizes_of(list: &[BgSize]) -> Arc<[TileSize]> {
        sizes(&Some(list.into()), &unitless())
    }

    #[test]
    fn places_mix_layer_by_layer() {
        let (a, b) = (
            places(&[Length::Px(10.0), Length::Percent(50.0)]),
            places(&[Length::Percent(100.0)]),
        );
        let at = |v: &[ClipLength]| v.iter().map(|l| l.resolve(200.0)).collect::<Vec<_>>();
        assert_eq!(at(&mix_positions(&a, &b, 0.5)), [105.0, 150.0]);
        // Two and three come to six.
        let c = places(&[0.0, 10.0, 20.0].map(Length::Px));
        assert_eq!(mix_positions(&a, &c, 0.5).len(), 6);
        assert_eq!(at(&add_positions(&a, &b)), [210.0, 300.0]);
        assert!(positions_interpolate(&a, &c));
    }

    #[test]
    fn sizes_mix_when_each_side_has_a_length() {
        let px = |w: f32, h: f32| BgSize::Size(Some(Length::Px(w)), Some(Length::Px(h)));
        let half = BgSize::Size(Some(Length::Percent(50.0)), None);
        let whole = BgSize::Size(Some(Length::Percent(100.0)), None);
        let mid = |a, b, e| mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), e)[0].resolve((80.0, 60.0));
        assert_eq!(mid(px(10.0, 20.0), px(30.0, 0.0), 0.5), px(20.0, 10.0));
        assert_eq!(mid(half, whole, 0.5), BgSize::Size(Some(Length::Px(60.0)), None));
        // Never less than nothing.
        assert_eq!(mid(px(10.0, 20.0), px(30.0, 0.0), 1.5), px(40.0, 0.0));
        for (a, b) in [(BgSize::Cover, half), (BgSize::AUTO, half), (px(1.0, 1.0), half)] {
            assert!(!sizes_interpolate(&sizes_of(&[a]), &sizes_of(&[b])));
            assert_eq!(mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), 0.4), sizes_of(&[a]));
            assert_eq!(mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), 0.5), sizes_of(&[b]));
        }
        assert!(sizes_interpolate(
            &sizes_of(&[BgSize::Cover]),
            &sizes_of(&[BgSize::Cover])
        ));
    }
}
