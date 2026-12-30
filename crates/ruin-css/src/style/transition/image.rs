//! `background-image` as it animates, as CSS Images 4 has it. Two gradients of one function with as many color stops mix
//! part by part: their angle or their size and center, and each stop's color and place. Repeating ones mix however many
//! stops they have, as both repeat forever. Any other two images fade across: the first drawn less and less as the second
//! is drawn more, their colors added.
//!
//! Lengths stay sums of pixels and parts of a box until paint knows the layer's tile, so a percentage follows a box that's
//! resized meanwhile, and one that's interrupted goes on from the sum it had reached.

use std::sync::Arc;

use super::clip::{ClipLength, fewer};
use super::mix_color;
use crate::style::border_image::BorderImage;
use crate::style::computed::MaskImage;
use crate::style::values::{
    BgImage, Color, ColorValue, Gradient, GradientKind, GradientStop, Length, LengthCtx, Mixing, RadialSize,
};

/// The most stops two repeating gradients are written out to so that each has as many: past it, they fade across.
const MOST_STOPS: usize = 64;
/// The most images one layer shows at a time, which takes as many interruptions, each to another image: the faintest go.
const MOST_IMAGES: usize = 6;

/// `background-image`: each layer's images, the first on top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImagesValue {
    layers: Vec<Vec<LayerImage>>,
}

/// One of the images a layer is made of, and how much of it: a layer has one, but while one image fades to another.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerImage {
    /// 0 to 1. A layer's come to 1 together, or less while it fades from or to no image.
    pub weight: f32,
    pub image: ImageValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImageValue {
    /// A file by its address, and how many of its own pixels it has for each CSS pixel (an `image-set()`'s `2x`).
    Url(Arc<str>, f32),
    Gradient(Arc<GradientValue>),
}

/// How two images go from one to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// Part by part.
    Mix,
    /// All at once, halfway.
    Switch,
    /// Across.
    Fade,
}

/// A gradient whose parts mix with another's: its colors and units resolved, its percentages kept.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientValue {
    line: Line,
    /// Every stop with a place, those written without one put where CSS has them.
    stops: Vec<(Color, ClipLength)>,
    repeating: bool,
    mixing: Option<Mixing>,
    /// Its stops are at lengths and at percentages, which don't mix with others yet: they switch halfway.
    combined: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Line {
    Linear(Turn),
    Radial {
        center: [ClipLength; 2],
        /// Its radii, but for the parts that `extents` add.
        radii: [ClipLength; 2],
        extents: Vec<Extent>,
    },
    Conic {
        /// Degrees.
        from: f32,
        center: [ClipLength; 2],
    },
}

/// A linear gradient's direction: degrees, and parts of the directions of corners, which are only known with the box.
#[derive(Clone, Debug, PartialEq)]
struct Turn {
    degrees: f32,
    /// Each corner's weight, and its direction in a square: 45, 135, 225 or 315.
    corners: Vec<(f32, f32)>,
    /// Written as a side or a corner, or between two that were: it goes to another such the short way.
    keyword: bool,
}

/// A part of a radial gradient's size that's a keyword's (`farthest-corner`), measured from its own center.
#[derive(Clone, Debug, PartialEq)]
struct Extent {
    weight: f32,
    circle: bool,
    size: RadialSize,
    center: [ClipLength; 2],
}

impl Turn {
    fn nominal(&self) -> f32 {
        self.degrees + self.corners.iter().map(|&(w, a)| w * a).sum::<f32>()
    }

    /// In a box `w` by `h`.
    fn angle(&self, (w, h): (f32, f32)) -> f32 {
        let corner = |nominal: f32| {
            if !(w > 0.0 && h > 0.0) {
                return nominal;
            }
            let a = (h / w).atan().to_degrees();
            match nominal {
                45.0 => a,
                135.0 => 180.0 - a,
                225.0 => 180.0 + a,
                _ => 360.0 - a,
            }
        };
        self.degrees + self.corners.iter().map(|&(w, a)| w * corner(a)).sum::<f32>()
    }

    fn mix(&self, to: &Turn, e: f32) -> Turn {
        let keyword = self.keyword && to.keyword;
        // From `to left` to `to top` is a quarter turn on, not three back.
        let back = (self.nominal() - to.nominal()) / 360.0;
        let on = if keyword && back.abs() > 0.5 {
            360.0 * back.round()
        } else {
            0.0
        };
        let mut corners: Vec<(f32, f32)> = self.corners.iter().map(|&(w, a)| (w * (1.0 - e), a)).collect();
        for &(w, a) in &to.corners {
            match corners.iter_mut().find(|c| c.1 == a) {
                Some(c) => c.0 += w * e,
                None => corners.push((w * e, a)),
            }
        }
        Turn {
            degrees: self.degrees + (to.degrees + on - self.degrees) * e,
            corners,
            keyword,
        }
    }
}

fn mix_lengths<const N: usize>(a: &[ClipLength; N], b: &[ClipLength; N], e: f32) -> [ClipLength; N] {
    std::array::from_fn(|k| a[k].sum(1.0 - e, &b[k], e))
}

impl Line {
    fn of(kind: &GradientKind, ctx: &LengthCtx) -> Line {
        let place = |c: &(Length, Length)| [ClipLength::of(c.0, ctx), ClipLength::of(c.1, ctx)];
        match kind {
            GradientKind::Linear {
                angle,
                to_corner,
                keyword,
            } => Line::Linear(Turn {
                degrees: if *to_corner { 0.0 } else { *angle },
                corners: to_corner.then_some((1.0, *angle)).into_iter().collect(),
                keyword: *keyword,
            }),
            GradientKind::Radial { circle, size, center } => {
                let center = place(center);
                match size {
                    RadialSize::Radii(x, y) => Line::Radial {
                        center,
                        radii: [ClipLength::of(*x, ctx), ClipLength::of(*y, ctx)],
                        extents: Vec::new(),
                    },
                    size => Line::Radial {
                        center: center.clone(),
                        radii: Default::default(),
                        extents: vec![Extent {
                            weight: 1.0,
                            circle: *circle,
                            size: *size,
                            center,
                        }],
                    },
                }
            }
            GradientKind::Conic { from, center } => Line::Conic {
                from: *from,
                center: place(center),
            },
        }
    }

    fn mix(&self, to: &Line, e: f32) -> Line {
        match (self, to) {
            (Line::Linear(a), Line::Linear(b)) => Line::Linear(a.mix(b, e)),
            (
                Line::Radial { center, radii, extents },
                Line::Radial {
                    center: c,
                    radii: r,
                    extents: x,
                },
            ) => {
                let mut extents = extents.clone();
                for part in &mut extents {
                    part.weight *= 1.0 - e;
                }
                for part in x {
                    let weight = part.weight * e;
                    match extents
                        .iter_mut()
                        .find(|p| (p.circle, p.size) == (part.circle, part.size) && p.center == part.center)
                    {
                        Some(p) => p.weight += weight,
                        None => extents.push(Extent { weight, ..part.clone() }),
                    }
                }
                fewer(&mut extents, |p| &mut p.weight);
                Line::Radial {
                    center: mix_lengths(center, c, e),
                    radii: mix_lengths(radii, r, e),
                    extents,
                }
            }
            (Line::Conic { from, center }, Line::Conic { from: f, center: c }) => Line::Conic {
                from: from + (f - from) * e,
                center: mix_lengths(center, c, e),
            },
            _ => to.clone(),
        }
    }
}

impl GradientValue {
    fn of(g: &Gradient, current: Color, ctx: &LengthCtx) -> GradientValue {
        let is_length = |l: Length| !l.has_percent() && !matches!(l, Length::Px(0.0));
        let places = || g.stops.iter().filter_map(|s| s.position);
        let sums = places().any(|l| matches!(l, Length::Calc(c) if c.has_percent()));
        GradientValue {
            line: Line::of(&g.kind, ctx),
            stops: placed(g, current, ctx),
            repeating: g.repeating,
            mixing: g.mixing,
            combined: sums || places().any(is_length) && places().any(Length::has_percent),
        }
    }

    fn way(&self, to: &GradientValue) -> Way {
        let alike = std::mem::discriminant(&self.line) == std::mem::discriminant(&to.line)
            && self.repeating == to.repeating
            && self.mixing == to.mixing;
        let stops = match self.repeating {
            true => together(self.stops.len(), to.stops.len()) <= MOST_STOPS,
            false => self.stops.len() == to.stops.len(),
        };
        match alike && stops {
            false => Way::Fade,
            true if self.combined || to.combined => Way::Switch,
            true => Way::Mix,
        }
    }

    fn mix(&self, to: &GradientValue, e: f32) -> GradientValue {
        let stops = |n: usize| {
            let (a, b) = (self.stops_to(n), to.stops_to(n));
            let mixed = a.iter().zip(b.iter());
            mixed
                .map(|(a, b)| (mix_color(a.0, b.0, e), a.1.sum(1.0 - e, &b.1, e)))
                .collect()
        };
        GradientValue {
            line: self.line.mix(&to.line, e),
            stops: stops(match self.repeating {
                true => together(self.stops.len(), to.stops.len()),
                false => self.stops.len(),
            }),
            repeating: self.repeating,
            mixing: self.mixing,
            combined: false,
        }
    }

    /// Its stops repeated until there are `n`, a whole number of times as many as it has.
    fn stops_to(&self, n: usize) -> std::borrow::Cow<'_, [(Color, ClipLength)]> {
        let count = self.stops.len();
        if n == count {
            return std::borrow::Cow::Borrowed(&self.stops);
        }
        let period = self.stops[count - 1].1.sum(1.0, &self.stops[0].1, -1.0);
        (0..n)
            .map(|k| {
                let (color, at) = &self.stops[k % count];
                (*color, at.sum(1.0, &period, (k / count) as f32))
            })
            .collect::<Vec<_>>()
            .into()
    }

    /// The gradient in a box `w` by `h`, all its lengths known, its colors `weight` as opaque.
    pub fn resolve(&self, w: f32, h: f32, weight: f32) -> Gradient {
        let at = |c: &[ClipLength; 2]| (c[0].resolve(w), c[1].resolve(h));
        let px = |(x, y): (f32, f32)| (Length::Px(x), Length::Px(y));
        // With the length of the line the stops are along.
        let (kind, len) = match &self.line {
            Line::Linear(turn) => {
                let angle = turn.angle((w, h));
                let (sin, cos) = angle.to_radians().sin_cos();
                let len = (w * sin).abs() + (h * cos).abs();
                let kind = match turn.corners[..] {
                    // Exactly the corner's, not its angle's.
                    [(1.0, corner)] if turn.degrees == 0.0 => GradientKind::Linear {
                        angle: corner,
                        to_corner: true,
                        keyword: true,
                    },
                    _ => GradientKind::Linear {
                        angle,
                        to_corner: false,
                        keyword: false,
                    },
                };
                (kind, len)
            }
            Line::Radial { center, radii, extents } => {
                let mut r = [radii[0].resolve(w), radii[1].resolve(h)];
                for part in extents {
                    // A keyword's radii have no lengths to resolve.
                    let radii = part
                        .size
                        .radii(part.circle, at(&part.center), (w, h), &super::clip::unitless());
                    r = [r[0] + radii[0] * part.weight, r[1] + radii[1] * part.weight];
                }
                let r = r.map(|r| r.max(0.0));
                let kind = GradientKind::Radial {
                    circle: false,
                    size: RadialSize::Radii(Length::Px(r[0]), Length::Px(r[1])),
                    center: px(at(center)),
                };
                // As paint has it: never quite nothing.
                (kind, r[0].max(1e-3))
            }
            Line::Conic { from, center } => (
                GradientKind::Conic {
                    from: *from,
                    center: px(at(center)),
                },
                1.0,
            ),
        };
        let stops = self.stops.iter().map(|(color, at)| GradientStop {
            color: ColorValue::Color(Color {
                a: color.a * weight,
                ..*color
            }),
            position: Some(match len > 0.0 {
                true => Length::Percent(at.resolve(len) / len * 100.0),
                false => Length::Percent(0.0),
            }),
        });
        Gradient {
            kind,
            stops: stops.collect(),
            repeating: self.repeating,
            mixing: self.mixing,
        }
    }

    /// Whether it hides what's under it wherever it's drawn.
    fn opaque(&self) -> bool {
        self.stops.iter().all(|s| s.0.a >= 1.0)
    }
}

/// How many stops two repeating gradients of `a` and `b` both come to: the least multiple of the two.
pub(super) fn together(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a.max(1), b.max(1));
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

/// Gradient `g`'s stops, each with a place: the first at the start and the last at the end when it doesn't say, no
/// stop before the one ahead of it (as far as that's sure without the box), and the others spread evenly between.
fn placed(g: &Gradient, current: Color, ctx: &LengthCtx) -> Vec<(Color, ClipLength)> {
    let n = g.stops.len();
    let mut at: Vec<Option<ClipLength>> = g
        .stops
        .iter()
        .map(|s| s.position.map(|p| ClipLength::of(p, ctx)))
        .collect();
    if n > 0 {
        at[0].get_or_insert_with(|| ClipLength::fraction(0.0));
        at[n - 1].get_or_insert_with(|| ClipLength::fraction(1.0));
    }
    let mut ahead: Option<ClipLength> = None;
    for a in at.iter_mut().flatten() {
        if let Some(ahead) = &ahead
            && a.compare(ahead) == Some(std::cmp::Ordering::Less)
        {
            *a = ahead.clone();
        }
        ahead = Some(a.clone());
    }
    let mut last = 0;
    for k in 0..n {
        if at[k].is_none() {
            continue;
        }
        for j in last + 1..k {
            let t = (j - last) as f32 / (k - last) as f32;
            if let (Some(a), Some(b)) = (&at[last], &at[k]) {
                at[j] = Some(a.sum(1.0 - t, b, t));
            }
        }
        last = k;
    }
    let colors = g.stops.iter().map(|s| s.color.resolve(current));
    colors.zip(at.into_iter().map(Option::unwrap_or_default)).collect()
}

impl ImageValue {
    fn way(&self, to: &ImageValue) -> Way {
        match (self, to) {
            (ImageValue::Gradient(a), ImageValue::Gradient(b)) => a.way(b),
            (ImageValue::Url(a, x), ImageValue::Url(b, y)) if a == b && x == y => Way::Mix,
            _ => Way::Fade,
        }
    }

    fn mix(&self, to: &ImageValue, e: f32) -> ImageValue {
        match (self, to) {
            (ImageValue::Gradient(a), ImageValue::Gradient(b)) => ImageValue::Gradient(Arc::new(a.mix(b, e))),
            _ => to.clone(),
        }
    }

    /// Whether it surely hides what's under it wherever it's drawn. (A file's pixels aren't known here.)
    pub fn opaque(&self) -> bool {
        matches!(self, ImageValue::Gradient(g) if g.opaque())
    }
}

/// How layer `a` goes to layer `b`.
fn way(a: &[LayerImage], b: &[LayerImage]) -> Way {
    match (a, b) {
        ([a], [b]) => a.image.way(&b.image),
        _ => Way::Fade,
    }
}

fn mix_layer(a: &[LayerImage], b: &[LayerImage], e: f32) -> Vec<LayerImage> {
    if let ([a], [b]) = (a, b) {
        match a.image.way(&b.image) {
            Way::Mix => {
                return vec![LayerImage {
                    weight: (a.weight + (b.weight - a.weight) * e).clamp(0.0, 1.0),
                    image: a.image.mix(&b.image, e),
                }];
            }
            Way::Switch => return vec![if e < 0.5 { a } else { b }.clone()],
            Way::Fade => {}
        }
    }
    // An overshooting curve can't show less than none of an image.
    let e = e.clamp(0.0, 1.0);
    let mut out: Vec<LayerImage> = Vec::with_capacity(a.len() + b.len());
    for (images, share) in [(a, 1.0 - e), (b, e)] {
        for i in images {
            let weight = i.weight * share;
            match out.iter_mut().find(|o| o.image == i.image) {
                Some(o) => o.weight += weight,
                None => out.push(LayerImage {
                    weight,
                    image: i.image.clone(),
                }),
            }
        }
    }
    while out.len() > MOST_IMAGES {
        let faintest = (0..out.len()).min_by(|&i, &j| out[i].weight.total_cmp(&out[j].weight));
        let gone = out.remove(faintest.unwrap_or(0)).weight;
        for o in &mut out {
            o.weight /= 1.0 - gone;
        }
    }
    out
}

impl ImagesValue {
    pub fn of(layers: &Option<Arc<[BgImage]>>, current: Color, ctx: &LengthCtx) -> ImagesValue {
        Self::of_each(layers.iter().flat_map(|l| l.iter()), current, ctx)
    }

    fn of_each<'a>(layers: impl Iterator<Item = &'a BgImage>, current: Color, ctx: &LengthCtx) -> ImagesValue {
        ImagesValue {
            layers: layers
                .map(|image| {
                    vec![LayerImage {
                        weight: 1.0,
                        image: match image {
                            BgImage::Gradient(g) => ImageValue::Gradient(Arc::new(GradientValue::of(g, current, ctx))),
                            // A set with no picture to show names none, and draws nothing.
                            file => {
                                let (src, density) = file.picture().unwrap_or(("", 1.0));
                                ImageValue::Url(src.into(), density)
                            }
                        },
                    }]
                })
                .collect(),
        }
    }

    /// Whether every layer goes from one to the other little by little. A gradient whose stops are at lengths and at
    /// percentages switches halfway.
    pub fn interpolates(&self, to: &ImagesValue) -> bool {
        self.layers
            .iter()
            .zip(&to.layers)
            .all(|(a, b)| way(a, b) != Way::Switch)
    }

    /// `e` of the way from `self` to `to`, layer by layer from the top one; one that the other doesn't have fades. `e`
    /// may pass 0 or 1, as an overshooting curve does.
    pub fn mix(self: &Arc<Self>, to: &Arc<Self>, e: f32) -> Arc<ImagesValue> {
        if e == 0.0 || self == to {
            return self.clone();
        }
        if e == 1.0 {
            return to.clone();
        }
        let of = |v: &'_ ImagesValue, k: usize| v.layers.get(k).cloned().unwrap_or_default();
        Arc::new(ImagesValue {
            layers: (0..self.layers.len().max(to.layers.len()))
                .map(|k| mix_layer(&of(self, k), &of(to, k), e))
                .collect(),
        })
    }

    /// Each layer's images, the top layer first.
    pub fn layers(&self) -> &[Vec<LayerImage>] {
        &self.layers
    }

    /// Whether an image that a `url()` names is in it, by a name `names` takes.
    pub fn shows(&self, names: impl Fn(&str) -> bool) -> bool {
        let mut images = self.layers.iter().flatten();
        images.any(|i| matches!(&i.image, ImageValue::Url(u, _) if names(u)))
    }
}

/// Images that aren't always ones that mix: `mask-image`'s, or the one of `border-image-source`. Gradients and pictures go
/// from one to the other as a background's do; `none`, and layers one of which is an svg `mask`, switch halfway, as each
/// draws another way.
#[derive(Clone, Debug, PartialEq)]
pub enum SoleImage {
    None,
    /// A mask's layers, one of which at least is an svg `mask` or `none`.
    Masks(Arc<[MaskImage]>),
    /// A border's one layer, or all of a mask's.
    Image(Arc<ImagesValue>),
}

impl SoleImage {
    fn of(image: BgImage, current: Color, ctx: &LengthCtx) -> SoleImage {
        SoleImage::Image(Arc::new(ImagesValue::of(&Some(Arc::new([image])), current, ctx)))
    }

    pub(super) fn of_mask(mask: Option<&Arc<[MaskImage]>>, current: Color, ctx: &LengthCtx) -> SoleImage {
        let Some(mask) = mask else {
            return SoleImage::None;
        };
        let images = || {
            mask.iter().map_while(|l| match l {
                MaskImage::Image(i) => Some(i),
                _ => None,
            })
        };
        match images().count() == mask.len() {
            true => SoleImage::Image(Arc::new(ImagesValue::of_each(images(), current, ctx))),
            false => SoleImage::Masks(mask.clone()),
        }
    }

    pub(super) fn of_border(border: Option<&BorderImage>, current: Color, ctx: &LengthCtx) -> SoleImage {
        match border.and_then(|b| b.source.clone()) {
            None => SoleImage::None,
            Some(image) => SoleImage::of(image, current, ctx),
        }
    }

    pub fn interpolates(&self, to: &SoleImage) -> bool {
        matches!((self, to), (SoleImage::Image(a), SoleImage::Image(b)) if a.interpolates(b))
    }

    pub(super) fn mix(self: &Arc<Self>, to: &Arc<Self>, e: f32) -> Arc<SoleImage> {
        match (&**self, &**to) {
            (SoleImage::Image(a), SoleImage::Image(b)) => Arc::new(SoleImage::Image(a.mix(b, e))),
            _ => if e < 0.5 { self } else { to }.clone(),
        }
    }

    /// The images a border's is made of, and how much of each: none for `none`.
    pub fn images(&self) -> &[LayerImage] {
        match self {
            SoleImage::Image(v) => v.layers.first().map_or(&[], |l| l),
            _ => &[],
        }
    }
}

#[cfg(test)]
mod tests;
