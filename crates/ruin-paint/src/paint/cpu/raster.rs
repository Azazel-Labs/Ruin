//! The rasterizer: transforms, clips, regions and drawing each command into pixels.

use super::*;

/// Font, glyph, size, subpixel offset, skew, blur and centered stroke width.
pub(crate) type GlyphMaskKey = (FontId, u32, u32, u8, u32, u32, u32);

/// A transform as the rasterizers apply it: from local coordinates to device pixels and back, and how much it
/// scales distances (the square root of its determinant's size; 0 when it flattens everything).
///
/// One seen in perspective ([`Cmd::PushProjection`] drawn directly) has its maps whole in `persp`; `fwd` and `inv`
/// then hold their top rows, and `scale` is 1 (0 when it flattens everything). Each pixel is then taken back to
/// local coordinates through the inverse ([`vector::projective_frame`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xf {
    pub fwd: Transform,
    pub inv: Transform,
    pub scale: f32,
    pub persp: Option<Persp>,
    /// What transitions make of it while they run.
    pub motion: Motion,
    /// Whether it and each one around it takes whole pixels to whole pixels ([`vector::keeps_pixels`]), and none is moved
    /// by a transition.
    pub keeps_pixels: bool,
}

/// A transform seen in perspective, both ways: `inv` takes device points back to local ones, `fwd` is it inverted
/// again ([`vector::invert_projective`]), as paint.wgsl's vertex stage inverts the record it reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Persp {
    pub fwd: Projective,
    pub inv: Projective,
    /// How many times larger the map it was made from is than `fwd`: times the w `fwd` gives a point, that map's own
    /// w, which is how far away the point is when its host says so.
    pub depth: f32,
}

/// What shows nothing: everything inside a transform that flattens it.
const FLAT: Xf = Xf {
    fwd: [0.0; 6],
    inv: [0.0; 6],
    scale: 0.0,
    persp: None,
    motion: Motion {
        most: 0.0,
        reshapes: false,
    },
    keeps_pixels: false,
};

/// How much `m` scales lengths, the same all round or on average.
fn plane_scale(m: &Transform) -> f32 {
    (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
}

impl Xf {
    pub const IDENTITY: Xf = Xf {
        fwd: vector::IDENTITY,
        inv: vector::IDENTITY,
        scale: 1.0,
        persp: None,
        motion: Motion {
            most: 1.0,
            reshapes: false,
        },
        keeps_pixels: true,
    };

    pub fn new(fwd: Transform) -> Xf {
        let (inv, scale) = match vector::invert(&fwd) {
            Some(inv) => (inv, plane_scale(&fwd)),
            None => ([0.0; 6], 0.0),
        };
        Xf {
            fwd,
            inv,
            scale,
            persp: None,
            motion: Motion {
                most: scale,
                reshapes: false,
            },
            keeps_pixels: vector::keeps_pixels(&fwd),
        }
    }

    /// The projective map `m` (local coordinates to device pixels), seen in perspective.
    pub fn projective(m: &Projective) -> Xf {
        Xf::projective_at(m, 1.0)
    }

    /// The same, of a map `depth` times smaller than the one it stands for ([`Persp::depth`]).
    fn projective_at(m: &Projective, depth: f32) -> Xf {
        let Some(inv) = vector::invert_projective(m) else {
            return FLAT;
        };
        let Some(fwd) = vector::invert_projective(&inv) else {
            return FLAT;
        };
        if !inv.iter().chain(&fwd).all(|v| v.is_finite()) {
            return FLAT;
        }
        let top = |m: &Projective| [m[0], m[1], m[2], m[3], m[4], m[5]];
        let most = (0..9).fold(0, |k, j| if fwd[j].abs() > fwd[k].abs() { j } else { k });
        let depth = depth * m[most] / fwd[most];
        Xf {
            fwd: top(&fwd),
            inv: top(&inv),
            scale: 1.0,
            persp: Some(Persp { fwd, inv, depth }),
            motion: Xf::IDENTITY.motion,
            keeps_pixels: false,
        }
    }

    /// Transform `t` inside this one.
    pub fn then(&self, t: &Transform) -> Xf {
        match &self.persp {
            Some(p) => Xf::projective_at(&vector::concat_projective(&p.fwd, &vector::projective_of(t)), p.depth),
            None => {
                let mut xf = Xf::new(vector::concat(&self.fwd, t));
                xf.motion.reshapes = self.motion.reshapes;
                xf.keeps_pixels = self.keeps_pixels && vector::keeps_pixels(t);
                if self.motion.most != self.scale {
                    xf.motion.most = self.motion.most * plane_scale(t);
                }
                xf
            }
        }
    }

    /// Projective map `h` inside this one: what's inside seen in perspective.
    pub fn project(&self, h: &Projective) -> Xf {
        if self.scale <= 0.0 {
            return FLAT;
        }
        let (outer, depth) = match &self.persp {
            Some(p) => (p.fwd, p.depth),
            None => (vector::projective_of(&self.fwd), 1.0),
        };
        Xf::projective_at(&vector::concat_projective(&outer, h), depth)
    }

    /// Whether it only moves things: coverage is then exact, as without one.
    #[inline]
    pub fn moves_only(&self) -> bool {
        self.persp.is_none() && vector::is_translation(&self.fwd)
    }

    /// Whether it moves by whole pixels only: masks then land on pixels exactly.
    #[inline]
    pub fn whole_pixels(&self) -> bool {
        // `fract() == 0`, without a call into libm: past 2^23 every finite float is whole.
        let whole = |v: f32| match v.abs() < 8_388_608.0 {
            true => v as i32 as f32 == v,
            false => v.is_finite(),
        };
        self.moves_only() && whole(self.fwd[4]) && whole(self.fwd[5])
    }

    /// The device pixels the local rectangle `x0, y0, x1, y1` may touch: x0, y0, x1, y1. A transform that turns or
    /// stretches grows them by a pixel, for the edges' antialiasing and masks' filtering; one seen in perspective
    /// grows the rectangle by [`Xf::grown`] and takes the bounds of the part of it in front of the eye (none:
    /// empty bounds).
    #[inline]
    pub fn device_bounds(&self, r: [f32; 4]) -> [f32; 4] {
        if self.moves_only() {
            let [_, _, _, _, e, f] = self.fwd;
            return [r[0] + e, r[1] + f, r[2] + e, r[3] + f];
        }
        if let Some(p) = &self.persp {
            return vector::projective_bounds(&p.fwd, self.grown(r)).unwrap_or([
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ]);
        }
        let b = vector::bounds(&self.fwd, r);
        [b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0]
    }

    /// The local rectangle `x0, y0, x1, y1` grown by how far drawing it may reach, through one seen in perspective
    /// ([`vector::projective_reach`]): the pixels whose centers it holds are those it's drawn in, on both renderers
    /// (paint.wgsl's vertex stage draws it as a quad).
    #[inline]
    pub fn grown(&self, r: [f32; 4]) -> [f32; 4] {
        let Some(p) = &self.persp else { return r };
        let m = vector::projective_reach(&p.fwd, &p.inv, r);
        [r[0] - m, r[1] - m, r[2] + m, r[3] + m]
    }

    /// How local coordinates change across the device at pixel (x, y): `[dx/dpx, dy/dpx, dx/dpy, dy/dpy]`, the
    /// inverse's linear part (zeros behind the eye).
    #[inline]
    pub fn axes(&self, x: usize, y: usize) -> [f32; 4] {
        match &self.persp {
            None => [self.inv[0], self.inv[1], self.inv[2], self.inv[3]],
            Some(p) => vector::projective_frame(&p.inv, [x as f32 + 0.5, y as f32 + 0.5]).map_or([0.0; 4], |f| f.1),
        }
    }

    /// Whether a glyph run `size` pixels to the em, blurred by `blur`, is drawn from its glyphs' distance fields
    /// ([`TextFields::draw`]): seen in perspective, whenever it isn't blurred, as its scale changes across it.
    #[inline]
    pub fn draws_from_fields(&self, fields: &TextFields, size: f32, blur: f32) -> bool {
        match self.shows_text() {
            None => blur == 0.0,
            Some(shown) => fields.draw(size, shown, blur),
        }
    }

    /// How many device pixels a local unit is at pixel (x, y): `scale`, or for one seen in perspective the square
    /// root of the size of its forward Jacobian's determinant there.
    #[inline]
    pub fn scale_at(&self, x: usize, y: usize) -> f32 {
        if self.persp.is_none() {
            return self.scale;
        }
        let [a, b, c, d] = self.axes(x, y);
        let det = (a * d - b * c).abs();
        if det > 0.0 { 1.0 / det.sqrt() } else { 0.0 }
    }
}

/// How far a pixel's square reaches along each local axis, from how local coordinates change across it
/// ([`Xf::axes`]): as paint.wgsl's `tile_gaps` measures it.
#[inline]
pub(crate) fn tile_footprint(a: [f32; 4]) -> [f32; 2] {
    [a[0].abs() + a[2].abs(), a[1].abs() + a[3].abs()]
}

/// A clip as pushed: its shape in its transform's coordinates, and the device bounds of it and the clips around it.
#[derive(Clone, Debug)]
pub(crate) struct Clip {
    pub(crate) shape: ClipShape,
    pub(crate) xf: Xf,
    pub(crate) bounds: [f32; 4],
    /// What of the page it covers whole, worked out as it's opened ([`span::Whole`]).
    pub(crate) whole: Whole,
}

impl Clip {
    /// A clip of `shape` drawn through `xf`, its device bounds and those of the clips around it `bounds`, on a `w`
    /// by `h` page.
    pub(crate) fn new(shape: ClipShape, xf: Xf, bounds: [f32; 4], (w, h): (usize, usize)) -> Clip {
        let whole = Whole::of(&shape, &xf, w, h);
        Clip {
            shape,
            xf,
            bounds,
            whole,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum ClipShape {
    Rect(RRect),
    /// A clip path covered exactly ([`exact_clip`]), its polygons placed in device pixels.
    Exact(Vec<ExactPart>),
    /// A clip path's mask, its top-left texel at `at`, and its key in the path cache it goes back to.
    Mask {
        mask: GlyphMask,
        at: [f32; 2],
        key: vector::MaskKey,
    },
}

impl ClipShape {
    /// Whether it's a plain rectangle.
    pub(crate) fn is_rect(&self) -> bool {
        matches!(self, ClipShape::Rect(r) if r.is_rect())
    }
}

/// Glyphs' distance fields and how many of their texels an em is, by font, glyph, skew and stroke width/em.
pub(crate) type Fields = FastMap<(FontId, u32, u32, u32), LetterField>;

/// A letter's distance field, as it's drawn.
#[derive(Clone)]
pub(crate) struct LetterField {
    pub(crate) field: GlyphField,
    /// Its texels to an em.
    pub(crate) em: f32,
    /// Where it needs no sampling ([`GlyphField::depths`]).
    pub(crate) depths: Vec<i8>,
}

impl LetterField {
    pub(crate) fn new((field, em): (GlyphField, f32)) -> Self {
        let depths = field.depths();
        Self { field, em, depths }
    }

    pub(crate) fn bytes(&self) -> usize {
        self.field.rgba.len() + self.depths.len()
    }
}

#[derive(Default)]
pub(crate) struct Raster {
    /// How its pixels blend: they hold colors as [`Blend::ink`] makes them.
    pub(crate) space: Blend,
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) layers: Vec<Layer>,
    pub(crate) clips: Vec<Clip>,
    /// The transforms open, outermost first; the page's identity is always at the bottom.
    pub(crate) xfs: Vec<Xf>,
    /// Glyph and path masks drawn before, shared with the rasters drawing bands of the page ([`band`]).
    pub(crate) glyphs: Arc<FastMap<GlyphMaskKey, GlyphMask>>,
    pub(crate) paths: Arc<FastMap<vector::MaskKey, GlyphMask>>,
    pub(crate) cuts: Cuts,
    /// Glyphs' distance fields: big and scaled text.
    pub(crate) fields: Arc<Fields>,
    /// Which text is drawn from them ([`DisplayList::text_fields`]).
    pub(crate) text_fields: TextFields,
    /// The bytes `glyphs` and `fields` have, with those of what they had no room for ([`KEPT_BYTES`]).
    pub(crate) kept: usize,
    /// Color glyphs' images.
    pub(crate) emojis: Arc<Emojis>,
    /// A band's raster: it reads the masks drawn before, and keeps none it draws.
    pub(crate) shared: bool,
    /// The page pixel at the top-left of the base layer's pixels, and how many pixels a row of them has: a band's
    /// own pixels start at the band, the page's at (0, 0).
    pub(crate) left: usize,
    pub(crate) top: usize,
    pub(crate) stride: usize,
    /// The pixels drawing may change: all of them, but for drawing part of a page again.
    pub(crate) limit: Region,
    /// The pixels what's drawn reaches, inside the page and the clips, whatever the limit: set as it's drawn.
    pub(crate) touched: std::cell::Cell<Option<Region>>,
    /// The pixels drawn inside the limit since the innermost filter opened, which its steps run over.
    pub(crate) drawn: std::cell::Cell<Option<Region>>,
    /// Layers' memory, to open more in ([`spare`]).
    pub(crate) spare: Vec<spare::Memory>,
    /// What the alpha of what's drawn is multiplied by: the `PushOpacity`s open (a mask's source starts again
    /// from 1).
    pub(crate) alpha: f32,
    /// What it was outside each `PushOpacity` and mask source open, innermost last.
    pub(crate) alphas: Vec<f32>,
    /// The list's time, which effects are drawn at.
    pub(crate) time: f64,
    /// What an effect's frame is built in, kept for the next.
    pub(crate) fx: crate::fx::Fx,
    /// Whether each projection of the list is drawn into a layer ([`crate::paint::projection_layers`]), and which is next.
    pub(crate) projection_plan: Vec<bool>,
    pub(crate) projection_next: usize,
    /// The projections open, innermost last, and how many of them are drawn into layers (or passed over).
    pub(crate) projections_open: Vec<projection::Opened>,
    pub(crate) layered_open: usize,
    /// Seen in perspective, the inverse map the command being drawn is drawn through and the local rectangle it
    /// reaches ([`Xf::grown`]): pixels whose centers aren't in it, or are behind the eye, aren't drawn, as
    /// paint.wgsl draws a quad over that rectangle.
    pub(crate) reach: std::cell::Cell<Option<(Projective, [f32; 4])>>,
    /// Draws every pixel one by one, not runs of pixels covered whole together ([`span`]): the tests' reference.
    pub(crate) per_pixel: bool,
    /// A row of coverage's memory ([`span::Row`]).
    pub(crate) row: Vec<f32>,
    /// The memory of where a letter's field is read in each column of pixels ([`Raster::field`]).
    pub(crate) columns: Vec<FieldColumn>,
    /// Where later commands paint over whole what the one being drawn would draw ([`occlusion`]): its runs
    /// leave those pixels be.
    pub(crate) hidden: Vec<Region>,
    /// The page's pixels (or the viewport's) in the base layer's: a capture's has filter input around it
    /// ([`viewport::start_capture`]), which a backdrop doesn't read, as the GPU's copy of its target doesn't.
    pub(crate) page: Region,
    /// What the next clip opened covers whole, when it's known already ([`Clip::whole`]).
    pub(crate) whole: Option<Whole>,
    /// The threads a renderer's whole-page work (a filter's blur) is shared across; the calling thread alone
    /// when none (a band's raster, already on one of them).
    pub(crate) jobs: Option<crate::jobs::Pool>,
}

/// Writes premultiplied pixels `src`, which blend as `space` says, into `dst`, straight RGBA8.
pub(crate) fn store_row(space: Blend, src: &[[f32; 4]], dst: &mut [u8]) {
    if space == Blend::Linear {
        for (p, d) in src.iter().zip(dst.as_chunks_mut::<4>().0) {
            *d = straight8(&space.encoded(*p));
        }
        return;
    }
    let (src4, src_rest) = src.as_chunks::<4>();
    let (dst16, dst_rest) = dst.as_chunks_mut::<16>();
    let mut chunks = src4.iter().zip(dst16.iter_mut());
    if let Some((p, d)) = chunks.next() {
        store4(p, d);
        // Four pixels the same as the four before, bit for bit, as most of a page's are, in runs of a color, are
        // what those made: comparing them is a few instructions, converting them many.
        let (mut last, mut made) = (*p, *d);
        for (p, d) in chunks {
            let (a, b) = (p.as_flattened(), last.as_flattened());
            let mut same = true;
            for k in 0..16 {
                same &= a[k].to_bits() == b[k].to_bits();
            }
            if same {
                *d = made;
            } else {
                store4(p, d);
                (last, made) = (*p, *d);
            }
        }
    }
    for (p, d) in src_rest.iter().zip(dst_rest.as_chunks_mut::<4>().0) {
        *d = straight8(p);
    }
}

/// Writes four premultiplied pixels `p` into `d`, straight RGBA8.
#[inline]
fn store4(p: &[[f32; 4]; 4], d: &mut [u8; 16]) {
    // Four opaque pixels, as most of a page is, in a row without a branch, which the compiler can do side by side.
    if (p[0][3] == 1.0) & (p[1][3] == 1.0) & (p[2][3] == 1.0) & (p[3][3] == 1.0) {
        // Alpha too: 1 is 255.
        for (d, &c) in d.iter_mut().zip(p.as_flattened()) {
            *d = opaque8(c);
        }
    } else {
        for (p, d) in p.iter().zip(d.as_chunks_mut::<4>().0) {
            *d = straight8(p);
        }
    }
}

/// A channel of an opaque pixel in RGBA8: divided by its alpha of 1, it's itself. As [`to8`] of it clamped (NaN
/// makes 0), with arithmetic the compiler does side by side: `v`, in 0.5..=255.5, truncated is its floor. Adding
/// 2^23 rounds it (ties to even) into the low bits, one above its floor where that's above `v`.
#[inline]
// `clamp` keeps NaN, which the arithmetic doesn't take; `max` makes it 0.
#[allow(clippy::manual_clamp)]
pub(super) fn opaque8(c: f32) -> u8 {
    const BIG: f32 = 8_388_608.0;
    let v = c.max(0.0).min(1.0) * 255.0 + 0.5;
    let t = v + BIG;
    let up = u32::from(t - BIG > v);
    t.to_bits().wrapping_sub(up) as u8
}

/// A premultiplied pixel straight, in RGBA8.
#[inline]
pub(super) fn straight8(p: &[f32; 4]) -> [u8; 4] {
    if p[3] == 1.0 {
        return [opaque8(p[0]), opaque8(p[1]), opaque8(p[2]), 255];
    }
    let a = p[3].clamp(0.0, 1.0);
    let alpha = to8(a);
    // Match GPU readback: a pixel quantized to zero alpha has canonical zero RGB.
    let un = |c: f32| if alpha > 0 { (c / a).clamp(0.0, 1.0) } else { 0.0 };
    [to8(un(p[0])), to8(un(p[1])), to8(un(p[2])), alpha]
}

/// An integer pixel region: x0..x1, y0..y1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Region {
    pub(crate) x0: usize,
    pub(crate) y0: usize,
    pub(crate) x1: usize,
    pub(crate) y1: usize,
}

impl Region {
    pub(crate) const NONE: Region = Region {
        x0: 0,
        y0: 0,
        x1: 0,
        y1: 0,
    };

    pub(crate) fn all(w: usize, h: usize) -> Region {
        Region {
            x0: 0,
            y0: 0,
            x1: w,
            y1: h,
        }
    }

    pub(crate) fn union(a: Option<Region>, b: Option<Region>) -> Option<Region> {
        match (a, b) {
            (Some(a), Some(b)) => Some(Region {
                x0: a.x0.min(b.x0),
                y0: a.y0.min(b.y0),
                x1: a.x1.max(b.x1),
                y1: a.y1.max(b.y1),
            }),
            (a, None) => a,
            (None, b) => b,
        }
    }

    pub(crate) fn area(self) -> usize {
        (self.x1 - self.x0) * (self.y1 - self.y0)
    }

    pub(crate) fn meets(self, o: Region) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    /// It grown by `by` pixels each way, inside a `w` by `h` page.
    pub(crate) fn grown(self, by: f32, w: usize, h: usize) -> Region {
        let by = by.max(0.0).ceil() as usize;
        Region {
            x0: self.x0.saturating_sub(by),
            y0: self.y0.saturating_sub(by),
            x1: (self.x1 + by).min(w),
            y1: (self.y1 + by).min(h),
        }
    }
}

impl Raster {
    /// Starts drawing a `w` by `h` page within `limit`, which starts as `canvas` there; what was drawn outside it
    /// is kept, when the page is the size it was.
    pub(crate) fn start(&mut self, w: usize, h: usize, canvas: Color, limit: Region) {
        self.drawn.set(None);
        while self.layers.len() > 1 {
            let top = self.layers.pop().expect("layer");
            self.keep(top);
        }
        if self.layers.is_empty() {
            self.layers.push(Layer {
                px: Vec::new(),
                written: Default::default(),
                opacity: 1.0,
                blend: BlendMode::Normal,
                mask: LayerMask::None,
                filter: None,
                projection: None,
            });
        }
        let c = self.space.ink(premul(canvas));
        let base = &mut self.layers[0].px;
        if (self.w, self.h) != (w, h) || base.len() != w * h {
            base.clear();
            base.resize(w * h, c);
            self.spare.clear();
        } else {
            for y in limit.y0..limit.y1 {
                base[y * w + limit.x0..y * w + limit.x1].fill(c);
            }
        }
        (self.w, self.h, self.limit, self.page) = (w, h, limit, Region::all(w, h));
        (self.left, self.top, self.stride) = (0, 0, w);
        self.reset();
    }

    /// Starts going over a `w` by `h` page to find where its commands draw ([`Raster::touched`]), drawing nothing.
    pub(crate) fn measure(&mut self, w: usize, h: usize) {
        while self.layers.len() > 1 {
            let top = self.layers.pop().expect("layer");
            self.keep(top);
        }
        if self.layers.is_empty() {
            self.layers.push(Layer {
                px: Vec::new(),
                written: Default::default(),
                opacity: 1.0,
                blend: BlendMode::Normal,
                mask: LayerMask::None,
                filter: None,
                projection: None,
            });
        }
        (self.w, self.h, self.limit) = (w, h, Region::NONE);
        (self.left, self.top, self.stride) = (0, 0, w);
        self.reset();
    }

    /// Closes everything, to start drawing.
    pub(crate) fn reset(&mut self) {
        self.drawn.set(None);
        self.clips.clear();
        self.xfs.clear();
        self.xfs.push(Xf::IDENTITY);
        self.alpha = 1.0;
        self.alphas.clear();
        self.projection_next = 0;
        self.projections_open.clear();
        self.layered_open = 0;
    }

    /// Clears `region` of the page to `canvas`, to draw there again.
    pub(crate) fn clear(&mut self, region: Region, canvas: Color) {
        let (c, w) = (self.space.ink(premul(canvas)), self.w);
        let base = &mut self.layers[0].px;
        for y in region.y0..region.y1 {
            base[y * w + region.x0..y * w + region.x1].fill(c);
        }
    }

    /// Plans how `list`'s projections are drawn ([`crate::paint::projection_layers`]), before drawing it.
    pub(crate) fn plan(&mut self, list: &DisplayList) {
        self.projection_plan = crate::paint::projection_layers(&list.cmds, crate::paint::DrawnIn::Page);
    }

    /// Keeps a path's mask for the next drawing, but in a band's raster.
    pub(crate) fn keep_path(&mut self, key: vector::MaskKey, mask: GlyphMask) {
        if !self.shared {
            Arc::make_mut(&mut self.paths).insert(key, mask);
        }
    }

    /// Closes what's left open.
    pub(crate) fn finish(&mut self) {
        while self.layers.len() > 1 {
            self.pop_layer();
        }
        while let Some(clip) = self.clips.pop() {
            if let ClipShape::Mask { mask, key, .. } = clip.shape {
                self.keep_path(key, mask);
            }
        }
    }

    /// Writes the drawing's pixels in `region` into `image`, which is the page's size, straight.
    pub(crate) fn store(&self, image: &mut Image, region: Region) {
        self.store_offset(image, region, 0);
    }

    /// Stores a viewport from a capture padded on each side for filter input.
    pub(crate) fn store_offset(&self, image: &mut Image, region: Region, margin: usize) {
        let px = &self.layers[0].px;
        let iw = image.width as usize;
        for y in region.y0..region.y1 {
            let row = (y + margin) * self.w + margin;
            let src = &px[row + region.x0..row + region.x1];
            let dst = &mut image.pixels[(y * iw + region.x0) * 4..(y * iw + region.x1) * 4];
            store_row(self.space, src, dst);
        }
    }

    pub(crate) fn xf(&self) -> Xf {
        *self.xfs.last().expect("page transform")
    }

    /// Draws `cmd`: command `i` of `list`, as it is at the list's time.
    pub(crate) fn draw(&mut self, list: &DisplayList, i: usize, cmd: &Cmd, engine: &mut dyn GlyphSource) {
        let outer = match cmd {
            Cmd::PushTransform(_) => Motion::of(list, i).map(|m| (self.xf(), m)),
            _ => None,
        };
        self.cmd(cmd, &list.glyphs, engine);
        if let (Some((outer, motion)), Some(xf)) = (outer, self.xfs.last_mut()) {
            *xf = xf.moving(&outer, motion);
        }
    }

    /// Draws `cmd`, of a list whose glyphs are `glyphs`.
    pub(crate) fn cmd(&mut self, cmd: &Cmd, glyphs: &[GlyphPos], engine: &mut dyn GlyphSource) {
        self.reach.set(None);
        if self.xf().scale <= 0.0 && !matches!(cmd, Cmd::PopTransform | Cmd::PushTransform(_)) {
            // A transform that flattens everything: nothing inside shows (clips and layers still pair up).
            match cmd {
                Cmd::PushClip(_)
                | Cmd::PushClipPath(_)
                | Cmd::PopClip
                | Cmd::PushLayer { .. }
                | Cmd::PopLayer
                | Cmd::PushOpacity { .. }
                | Cmd::PopOpacity
                | Cmd::PushMask { .. }
                | Cmd::MaskContent
                | Cmd::PopMask
                | Cmd::PushFilter(_)
                | Cmd::PopFilter
                | Cmd::PushProjection(_)
                | Cmd::PopProjection => {}
                _ => return,
            }
        }
        match cmd {
            Cmd::AnimatedShadow(shadow) => self.cmd(&shadow.draw(shadow.value), glyphs, engine),
            Cmd::Fill { shape, paint, joins } => self.fill(shape, paint, *joins),
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
            } => self.border(outer, *widths, colors.map(Rgba8::color), *dash),
            Cmd::SeamUnderlay(seam) => self.shadow(&seam.shape(), seam.color, 0.0, &seam.hole),
            Cmd::Shadow {
                shape,
                color,
                sigma,
                clip_out,
            } => self.shadow(shape, *color, *sigma, clip_out),
            Cmd::InsetShadow {
                shape,
                hole,
                color,
                sigma,
            } => self.inset_shadow(shape, hole, *color, *sigma),
            Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs: run,
            } => self.glyph_run(
                engine,
                *font,
                *size,
                *color,
                [*skew, *blur, *stroke],
                *mask,
                *origin,
                &glyphs[run.range()],
            ),
            Cmd::Path {
                path,
                transform,
                style,
                brush,
            } => self.path(path, transform, style, brush),
            Cmd::PushClip(c) => {
                let r = c.rect;
                self.push_clip(ClipShape::Rect(*c), [r.x, r.y, r.right(), r.bottom()]);
            }
            Cmd::PushClipPath(c) => {
                let xf = self.xf();
                if let Some(e) = exact_clip_snapped(c, &xf, &crate::paint::edges::Units::Drawn, &mut self.cuts) {
                    let b = e.bounds();
                    // One that reaches nowhere has no parts, and covers nothing (as `ruin::render` encodes it).
                    let parts = match b == [0.0; 4] {
                        true => Vec::new(),
                        false => e.parts().map(|p| p.placed(&xf)).collect(),
                    };
                    self.push_clip(ClipShape::Exact(parts), b);
                    return;
                }
                let (ox, oy, sub) = snap_path(&c.transform);
                let key = clip_key(c, sub);
                let mask = match self.shared {
                    true => self.paths.get(&key).cloned(),
                    false => Arc::make_mut(&mut self.paths).remove(&key),
                };
                let mask = mask.unwrap_or_else(|| clip_mask(c, sub));
                let at = [ox + mask.x as f32, oy + mask.y as f32];
                let r = [at[0], at[1], at[0] + mask.w as f32, at[1] + mask.h as f32];
                self.push_clip(ClipShape::Mask { mask, at, key }, r);
            }
            Cmd::PopClip => {
                if let Some(Clip {
                    shape: ClipShape::Mask { mask, key, .. },
                    ..
                }) = self.clips.pop()
                {
                    self.keep_path(key, mask);
                }
            }
            Cmd::PushLayer { opacity, blend } => {
                let (px, written) = self.new_layer();
                self.layers.push(Layer {
                    px,
                    written: std::cell::Cell::new(written),
                    opacity: *opacity,
                    blend: *blend,
                    mask: LayerMask::None,
                    filter: None,
                    projection: None,
                });
            }
            Cmd::PushOpacity { opacity } => {
                self.alphas.push(self.alpha);
                self.alpha *= opacity;
            }
            Cmd::PopOpacity => {
                self.alpha = self.alphas.pop().unwrap_or(1.0);
            }
            Cmd::PushMask { luminance, inverted } => {
                // A mask's own drawing isn't faded by the opacity around it: what it masks is.
                self.alphas.push(self.alpha);
                self.alpha = 1.0;
                let (px, written) = self.new_layer();
                self.layers.push(Layer {
                    px,
                    written: std::cell::Cell::new(written),
                    opacity: 1.0,
                    blend: BlendMode::Normal,
                    mask: LayerMask::Source {
                        luminance: *luminance,
                        inverted: *inverted,
                    },
                    filter: None,
                    projection: None,
                });
            }
            Cmd::MaskContent => {
                if let Some(Layer {
                    mask: LayerMask::Source { luminance, inverted },
                    ..
                }) = self.layers.last()
                {
                    self.alpha = self.alphas.pop().unwrap_or(1.0);
                    let (luminance, inverted) = (*luminance, *inverted);
                    let source = self.layers.pop().expect("the mask's layer");
                    let (px, written) = self.new_layer();
                    self.layers.push(Layer {
                        px,
                        written: std::cell::Cell::new(written),
                        opacity: 1.0,
                        blend: BlendMode::Normal,
                        mask: LayerMask::Masked {
                            written: source.written.get(),
                            px: source.px,
                            luminance,
                            inverted,
                        },
                        filter: None,
                        projection: None,
                    });
                }
            }
            Cmd::PopMask => {
                if self.layers.len() > 1 && matches!(self.layers.last(), Some(l) if !matches!(l.mask, LayerMask::None))
                {
                    self.pop_layer();
                }
            }
            Cmd::PopLayer => {
                if self.layers.len() > 1
                    && matches!(self.layers.last(), Some(l) if l.filter.is_none() && l.projection.is_none())
                {
                    self.pop_layer();
                }
            }
            Cmd::PushFilter(steps) => self.push_filter(steps),
            Cmd::Backdrop { rect, steps } => self.backdrop(rect, steps),
            Cmd::PopFilter => self.pop_filter(),
            Cmd::PushTransform(t) => {
                let xf = self.xf().then(t);
                self.xfs.push(xf);
            }
            Cmd::PopTransform => {
                if self.xfs.len() > 1 {
                    self.xfs.pop();
                }
            }
            Cmd::PushProjection(h) => self.open_projection(h),
            Cmd::PopProjection => self.close_projection(),
            Cmd::Image {
                image,
                region,
                tint,
                tile,
                shape,
                filter,
                joins,
            } => self.image(image, *region, *tint, tile, shape, (*filter, *joins)),
            // `render_with` draws canvases.
            Cmd::Host { .. } => {}
            Cmd::Effect { shape, scale, call, .. } => self.effect(shape, *scale, call),
        }
    }

    /// Opens a clip whose local bounds are `r` (x0, y0, x1, y1).
    pub(crate) fn push_clip(&mut self, shape: ClipShape, r: [f32; 4]) {
        let xf = self.xf();
        let mut bounds = xf.device_bounds(r);
        if let Some(outer) = self.clips.last() {
            let o = outer.bounds;
            bounds = [
                bounds[0].max(o[0]),
                bounds[1].max(o[1]),
                bounds[2].min(o[2]),
                bounds[3].min(o[3]),
            ];
        }
        let clip = match self.whole.take() {
            // Worked out before, for this clip ([`band`]).
            Some(whole) => Clip {
                shape,
                xf,
                bounds,
                whole,
            },
            None => Clip::new(shape, xf, bounds, (self.w, self.h)),
        };
        self.clips.push(clip);
    }

    /// A canvas: the host's image over its region. Through a transform that turns or stretches it, a canvas fills
    /// its box's bounds.
    pub(crate) fn host(&mut self, node: NodeId, shape: &RRect, host: &mut dyn FnMut(&HostSlot) -> Option<Image>) {
        let shape = host_shape(&self.xf(), shape);
        let r = shape.rect;
        let Some(reg) = self.device_region([r.x, r.y, r.right(), r.bottom()]) else {
            return;
        };
        let (w, h) = (reg.x1 - reg.x0, reg.y1 - reg.y0);
        let slot = HostSlot {
            node,
            shape,
            region: (reg.x0 as u32, reg.y0 as u32, w as u32, h as u32),
        };
        let Some(image) = host(&slot) else { return };
        if image.width as usize != w || image.height as usize != h {
            return;
        }
        let masked =
            !shape.is_rect() || self.alpha < 1.0 || self.clips.iter().any(|c| !c.shape.is_rect() || !c.xf.moves_only());
        for y in reg.y0..reg.y1 {
            for x in reg.x0..reg.x1 {
                let p = image.pixel((x - reg.x0) as u32, (y - reg.y0) as u32);
                let a = f32::from(p[3]) / 255.0;
                let c = [0, 1, 2].map(|i| f32::from(p[i]) / 255.0 * a);
                let color = self.space.ink([c[0], c[1], c[2], a]);
                if masked {
                    self.put(x, y, color, coverage(&shape, &Xf::IDENTITY, x, y));
                } else {
                    let w = self.w;
                    blend(&mut self.layers.last_mut().expect("layer").px[y * w + x], color, 1.0);
                }
            }
        }
    }

    /// An effect's frame at the list's time, inside its bounds and the clips' (cut square, as the GPU renderer
    /// cuts it with a scissor), each of its shapes blended in turn.
    pub(crate) fn effect(&mut self, shape: &RRect, scale: f32, call: &crate::fx::effect::Call) {
        let shape = host_shape(&self.xf(), shape);
        let s = if scale > 0.0 { scale } else { 1.0 };
        let r = shape.rect;
        let page = RRect::new(
            crate::paint::Rect::new(r.x / s, r.y / s, r.w / s, r.h / s),
            shape.radii.map(|v| corner::scale(v, 1.0 / s)),
        );
        let Some(reg) = self.device_region(call.bounds(&page).map(|v| v * s)) else {
            return;
        };
        let mut fx = std::mem::take(&mut self.fx);
        fx.clear();
        call.paint(&mut fx, page, self.time);
        let at = crate::fx::cpu::Placement {
            offset: [0.0, 0.0],
            scale: s,
        };
        let region = [reg.x0, reg.y0, reg.x1, reg.y1].map(|v| v as u32);
        let (w, alpha, space) = (self.w, self.alpha, self.space);
        let px = &mut self.layers.last_mut().expect("layer").px;
        crate::fx::cpu::each_pixel_blended(&fx, at, region, space, |x, y, c| {
            let d = &mut px[y as usize * w + x as usize];
            blend(d, c, alpha);
            // A target holds no more than 1: light added past it is lost, as on the GPU.
            *d = d.map(|v| v.min(1.0));
        });
        self.fx = fx;
    }

    pub(crate) fn pop_layer(&mut self) {
        let top = self.layers.pop().expect("layer");
        let (w, l, space) = (self.w, self.limit, self.space);
        // It shows only where it isn't transparent.
        if let Some(r) = top.written.get().and_then(|r| r.meet(l)) {
            self.wrote(r);
        }
        let dst = &mut self.layers.last_mut().expect("base layer").px;
        for y in l.y0..l.y1 {
            let row = y * w + l.x0..y * w + l.x1;
            match &top.mask {
                LayerMask::None if top.blend == BlendMode::Normal => {
                    for (d, s) in dst[row.clone()].iter_mut().zip(&top.px[row]) {
                        if s[3] > 0.0 {
                            blend(d, *s, top.opacity);
                        }
                    }
                }
                // Mixed with what's under it, then composited over it.
                LayerMask::None => {
                    for (d, s) in dst[row.clone()].iter_mut().zip(&top.px[row]) {
                        if s[3] > 0.0 {
                            let under = space.encoded(*d);
                            // A sum is of the layer as faded as it is, not a sum that's faded.
                            let (fade, cov) = match top.blend {
                                BlendMode::PlusLighter => (top.opacity, 1.0),
                                _ => (1.0, top.opacity),
                            };
                            let mix = |s: [f32; 4]| mix::mixed(top.blend, under, s.map(|c| c * fade));
                            blend(d, space.in_srgb(*s, mix), cov);
                        }
                    }
                }
                // A mask that's never shown its content shows nothing.
                LayerMask::Source { .. } => {}
                LayerMask::Masked {
                    px,
                    luminance,
                    inverted,
                    ..
                } => {
                    for ((d, s), m) in dst[row.clone()].iter_mut().zip(&top.px[row.clone()]).zip(&px[row]) {
                        if s[3] > 0.0 {
                            let by = MaskBy::when(*luminance);
                            let shown = mask_value(space.encoded(*m), by);
                            let shown = if *inverted { 1.0 - shown } else { shown };
                            blend(d, *s, top.opacity * shown);
                        }
                    }
                }
            }
        }
        self.keep(top);
    }

    /// The pixels a shape whose local bounds are `r` (x0, y0, x1, y1) may touch, inside the canvas and the clips.
    pub(crate) fn region(&self, r: [f32; 4]) -> Option<Region> {
        let xf = self.xf();
        if let Some(p) = &xf.persp {
            let grown = xf.grown(r);
            self.reach.set(Some((p.inv, grown)));
            return self.device_region(vector::projective_bounds(&p.fwd, grown)?);
        }
        self.device_region(xf.device_bounds(r))
    }

    /// [`Raster::region`] for device pixels `x0, y0, x1, y1`.
    pub(crate) fn device_region(&self, [mut x0, mut y0, mut x1, mut y1]: [f32; 4]) -> Option<Region> {
        if let Some(c) = self.clips.last() {
            x0 = x0.max(c.bounds[0]);
            y0 = y0.max(c.bounds[1]);
            x1 = x1.min(c.bounds[2]);
            y1 = y1.min(c.bounds[3]);
        }
        let r = Region {
            x0: x0.floor().max(0.0) as usize,
            y0: y0.floor().max(0.0) as usize,
            x1: (x1.ceil().max(0.0) as usize).min(self.w),
            y1: (y1.ceil().max(0.0) as usize).min(self.h),
        };
        if r.x0 >= r.x1 || r.y0 >= r.y1 {
            return None;
        }
        self.touched.set(Region::union(self.touched.get(), Some(r)));
        let l = self.limit;
        let r = Region {
            x0: r.x0.max(l.x0),
            y0: r.y0.max(l.y0),
            x1: r.x1.min(l.x1),
            y1: r.y1.min(l.y1),
        };
        if r.x0 >= r.x1 || r.y0 >= r.y1 {
            return None;
        }
        self.drawn.set(Region::union(self.drawn.get(), Some(r)));
        self.wrote(r);
        Some(r)
    }

    #[inline]
    pub(crate) fn clip_coverage(&self, x: usize, y: usize) -> f32 {
        let mut c = 1.0;
        for clip in &self.clips {
            c *= clip.coverage(x, y);
            if c <= 0.0 {
                break;
            }
        }
        c
    }

    /// Where page pixel (`x`, `y`) is in the layers' pixels.
    #[inline]
    pub(crate) fn at(&self, x: usize, y: usize) -> usize {
        (y - self.top) * self.stride + x - self.left
    }

    pub(crate) fn put(&mut self, x: usize, y: usize, color: [f32; 4], cov: f32) {
        if let Some((inv, g)) = self.reach.get() {
            match vector::projective_frame(&inv, [x as f32 + 0.5, y as f32 + 0.5]) {
                Some(([lx, ly], _)) if lx >= g[0] && lx <= g[2] && ly >= g[1] && ly <= g[3] => {}
                _ => return,
            }
        }
        let cov = cov * self.alpha * self.clip_coverage(x, y);
        if cov > 0.0 {
            let i = self.at(x, y);
            blend(&mut self.layers.last_mut().expect("layer").px[i], color, cov);
        }
    }

    pub(crate) fn fill(&mut self, shape: &RRect, paint: &Paint, joins: [bool; 4]) {
        let r = shape.rect;
        let Some(reg) = self.region([r.x, r.y, r.right(), r.bottom()]) else {
            return;
        };
        let xf = self.xf();
        let solid = match paint {
            Paint::Solid(c) => Some(self.space.ink(premul(*c))),
            _ => None,
        };
        // A gradient's tile, where it ends inside the shape: an edge of its own (paint.wgsl `tile_cut`).
        let tile = match paint {
            Paint::Linear { tile, .. } | Paint::Radial { tile, .. } | Paint::Conic { tile, .. } => {
                tile.as_deref().copied()
            }
            Paint::Solid(_) => None,
        };
        let cut = tile.and_then(|t| t.cut(r)).map(|c| RRect::new(c, [0.0; 4]));
        let spaced = tile.filter(Tile::has_gaps);
        let mut footprint = tile_footprint(xf.axes(0, 0));
        let mut gradient_width = gradient::footprint(paint, xf.axes(0, 0));
        let prepared = gradient::Prepared::new(paint);
        // A solid box's pixels covered alike take its color in runs; the rest are worked out one by one.
        let spans = solid.is_some() && joins == [false; 4] && !self.per_pixel;
        // Rows covered as one worked out before are drawn as it is.
        let mut row = span::Row::new(std::mem::take(&mut self.row));
        for y in reg.y0..reg.y1 {
            if let (true, Some(c)) = (spans, solid)
                && self.reach.get().is_none()
                && let Some([k0, k1]) = flat::middle(shape, &xf, y)
            {
                let run = || flat::whole(shape, &xf, y, reg);
                row.work_out([k0, k1, 0, 0], reg, |x| coverage(shape, &xf, x, y), (run, 1.0));
                self.put_row(y, reg, &row, c, true);
                continue;
            }
            let runs = match (spans, solid) {
                (true, Some(c)) => {
                    let runs = self.runs(shape, &xf, y, reg);
                    for run in runs.as_slice() {
                        self.put_run(y, run.a, run.b, c, run.cov);
                    }
                    runs
                }
                _ => flat::Runs::default(),
            };
            if let (true, Some(c), None, true) = (spans, solid, self.reach.get(), xf.moves_only()) {
                self.put_gaps((y, reg), &runs, (shape, None), &xf, c);
                continue;
            }
            // The pixels the shape covers whole (`inner`) and the clips do (`whole`) take 1 from each, as worked out.
            let (inner, whole) = match (joins == [false; 4], self.reach.get()) {
                (_, Some(_)) => ((0, 0), (0, 0)),
                (true, None) => (interior(shape, &xf, y, reg), self.clip_interior(y, reg)),
                (false, None) => ((0, 0), self.clip_interior(y, reg)),
            };
            // A gradient not seen in perspective has a loop over pixels of its own for its shape ([`pixels`]).
            if xf.persp.is_none()
                && let Some(g) = prepared.gradient()
            {
                let f = pixels::Fill {
                    shape,
                    joins,
                    xf: &xf,
                    spaced,
                    cut: cut.as_ref(),
                    footprint,
                };
                let run = (inner.0.max(whole.0), inner.1.min(whole.1));
                let (a, b) = self.gradient_run(y, run, (g, &f), reg.x1);
                for (from, to) in [(reg.x0, a), (b, reg.x1)] {
                    if from < to {
                        let gaps = runs.gaps(from, to);
                        self.paint_pixels((y, inner, whole), gaps, &f, (paint, g, gradient_width));
                    }
                }
                continue;
            }
            for x in runs.gaps(reg.x0, reg.x1) {
                if xf.persp.is_some() {
                    let axes = xf.axes(x, y);
                    (footprint, gradient_width) = (tile_footprint(axes), gradient::footprint(paint, axes));
                }
                let mut cov = match inner.0 <= x && x < inner.1 {
                    true => 1.0,
                    false => joined_coverage(shape, joins, &xf, x, y),
                };
                if let Some(t) = spaced {
                    cov *= t.gap_coverage(r, local(&xf, x, y), footprint);
                }
                if let Some(c) = &cut {
                    cov *= coverage(c, &xf, x, y);
                }
                if cov <= 0.0 {
                    continue;
                }
                let color = solid.unwrap_or_else(|| {
                    let p = local(&xf, x, y);
                    self.space.ink(spaced.map_or_else(
                        || prepared.at(p[0], p[1], gradient_width),
                        |t| spaced_paint(paint, &t, r, p, footprint),
                    ))
                });
                match whole.0 <= x && x < whole.1 {
                    true => self.put_inside(x, y, color, cov),
                    false => self.put(x, y, color, cov),
                }
            }
        }
        self.row = row.into_memory();
    }

    pub(crate) fn image(
        &mut self,
        image: &crate::image::Image,
        region: [u32; 4],
        tint: [u8; 4],
        tile: &Tile,
        shape: &RRect,
        (filter, joins): (ImageFilter, [bool; 4]),
    ) {
        if !(tile.size[0] > 0.0 && tile.size[1] > 0.0) {
            return;
        }
        let r = shape.rect;
        let xf = self.xf();
        // Seen in perspective, it's drawn over its shape grown, as paint.wgsl draws an image's quad.
        let bounds = if xf.persp.is_some() { r } else { tile.bounds(r) };
        let Some(reg) = self.region([bounds.x, bounds.y, bounds.right(), bounds.bottom()]) else {
            return;
        };
        let s = image_sampling(image, region, tile, xf.scale, filter);
        let rgba = image.rgba(s.level);
        let tint = tint_factors(tint);
        let cut = tile.cut(r).map(|r| RRect::new(r, [0.0; 4]));
        let spaced = tile.has_gaps();
        let mut footprint = tile_footprint(xf.axes(0, 0));
        let direct = texel_for_pixel(&xf, &s, tile, [reg.x1, reg.y1]);
        let mut rows = match cut.is_none() && joins == [false; 4] {
            true => rows::ImageRows::new(self, &xf, (rgba, &s, tile, tint), direct, reg),
            false => None,
        };
        for y in reg.y0..reg.y1 {
            // The pixels the shape and the clips cover whole, where they're drawn together.
            let (a, b) = match &mut rows {
                Some(rows) => {
                    let (inner, whole) = (interior(shape, &xf, y, reg), self.clip_interior(y, reg));
                    rows.draw(self, &xf, y, (inner.0.max(whole.0), inner.1.min(whole.1)), reg)
                }
                None => (reg.x1, reg.x1),
            };
            for x in (reg.x0..a).chain(b..reg.x1) {
                if xf.persp.is_some() {
                    footprint = tile_footprint(xf.axes(x, y));
                }
                let mut cov = joined_coverage(shape, joins, &xf, x, y);
                if spaced {
                    cov *= tile.gap_coverage(r, local(&xf, x, y), footprint);
                }
                if let Some(cut) = &cut {
                    cov *= coverage(cut, &xf, x, y);
                }
                if cov <= 0.0 {
                    continue;
                }
                let c = match direct {
                    Some(d) => image_texel(rgba, &s, tile, x as i64 - d[0], y as i64 - d[1]),
                    None => image_color(rgba, &s, tile, local(&xf, x, y)),
                };
                self.put(x, y, self.space.ink(std::array::from_fn(|k| c[k] * tint[k])), cov);
            }
        }
    }

    pub(crate) fn border(&mut self, outer: &RRect, widths: [f32; 4], colors: [Color; 4], dash: [Dash; 4]) {
        let inner = outer.inset(widths);
        let r = outer.rect;
        let Some(reg) = self.region([r.x, r.y, r.right(), r.bottom()]) else {
            return;
        };
        let xf = self.xf();
        let colors = colors.map(|c| self.space.ink(premul(c)));
        // One color all round, solid: what's covered alike is drawn in runs, whichever side's nearest.
        let plain = colors.iter().all(|c| *c == colors[0]) && dash == [Dash::Solid; 4];
        let mut row = span::Row::new(std::mem::take(&mut self.row));
        for y in reg.y0..reg.y1 {
            // Rows covered as one worked out before, both boxes', are drawn as it is.
            if plain
                && !self.per_pixel
                && self.reach.get().is_none()
                && let (Some(o), Some(i)) = (flat::middle(outer, &xf, y), flat::middle(&inner, &xf, y))
            {
                let cov = |x| coverage(outer, &xf, x, y) - coverage(&inner, &xf, x, y);
                // Where the inner box covers whole, the outer covers no more: nothing of the border.
                let run = || flat::whole(&inner, &xf, y, reg);
                row.work_out([o[0], o[1], i[0], i[1]], reg, cov, (run, 0.0));
                self.put_row(y, reg, &row, colors[0], false);
                continue;
            }
            // Where both boxes cover pixels alike, the border covers them alike: nothing, where both do whole.
            let runs = match self.per_pixel {
                false => {
                    let both = flat::flat(outer, &xf, y, reg).meet(&flat::flat(&inner, &xf, y, reg), |o, i| o - i);
                    match plain && self.reach.get().is_none() {
                        true => {
                            let runs = both.clipped(self.clip_interior(y, reg));
                            for run in runs.as_slice() {
                                self.put_run(y, run.a, run.b, colors[0], run.cov);
                            }
                            runs
                        }
                        false => both.empty_only(),
                    }
                }
                true => flat::Runs::default(),
            };
            if plain && !self.per_pixel && self.reach.get().is_none() && xf.moves_only() {
                self.put_gaps((y, reg), &runs, (outer, Some(&inner)), &xf, colors[0]);
                continue;
            }
            for x in runs.gaps(reg.x0, reg.x1) {
                let mut cov = coverage(outer, &xf, x, y) - coverage(&inner, &xf, x, y);
                if cov <= 0.0 {
                    continue;
                }
                let [px, py] = local(&xf, x, y);
                // The side whose edge is nearest, measured in that side's widths: the corners split on the
                // diagonal from the outer to the inner corner.
                let d = [
                    (py - r.y) / widths[0],
                    (r.right() - px) / widths[1],
                    (r.bottom() - py) / widths[2],
                    (px - r.x) / widths[3],
                ];
                let mut side = 0;
                for i in 1..4 {
                    if widths[i] > 0.0 && (widths[side] <= 0.0 || d[i] < d[side]) {
                        side = i;
                    }
                }
                match dash[side] {
                    Dash::Solid => {}
                    Dash::Dashed => {
                        let w = widths[side].max(1.0);
                        let dash = 3.0 * w;
                        let t = if side % 2 == 0 { px - r.x } else { py - r.y };
                        let corner = if side % 2 == 0 { widths[3] } else { widths[0] };
                        if t > corner && (t - corner).rem_euclid(2.0 * dash) >= dash {
                            continue;
                        }
                    }
                    Dash::Dotted => {
                        // Along the side from its start, and in from its outer edge.
                        let (along, across, len) = match side {
                            0 => (px - r.x, py - r.y, r.w),
                            1 => (py - r.y, r.right() - px, r.h),
                            2 => (px - r.x, r.bottom() - py, r.w),
                            _ => (py - r.y, px - r.x, r.h),
                        };
                        cov = cov.min(dot_coverage(along, across, widths[side], len, xf.scale_at(x, y)));
                        if cov <= 0.0 {
                            continue;
                        }
                    }
                }
                self.put(x, y, colors[side], cov);
            }
        }
        self.row = row.into_memory();
    }

    pub(crate) fn shadow(&mut self, shape: &RRect, color: Color, sigma: f32, clip_out: &RRect) {
        let pad = 3.0 * sigma + 1.0;
        let r = shape.rect;
        let Some(reg) = self.region([r.x - pad, r.y - pad, r.right() + pad, r.bottom() + pad]) else {
            return;
        };
        let xf = self.xf();
        let c = self.space.ink(premul(color));
        for y in reg.y0..reg.y1 {
            // What the box it's cut out by covers whole, the shadow leaves alone: those pixels aren't looked at.
            let (a, b) = match interior(clip_out, &xf, y, reg) {
                (a, b) if a < b => (a, b),
                _ => (reg.x1, reg.x1),
            };
            let shadow = (shape, sigma, clip_out);
            if self.shadow_run((y, reg.x0..a, reg), shadow, c, |v, cut| v * (1.0 - cut)) {
                self.shadow_run((y, b..reg.x1, reg), shadow, c, |v, cut| v * (1.0 - cut));
                continue;
            }
            for x in (reg.x0..a).chain(b..reg.x1) {
                let outside = 1.0 - coverage(clip_out, &xf, x, y);
                if outside <= 0.0 {
                    continue;
                }
                let v = shadow_value(shape, sigma, &xf, x, y);
                if v > 0.0 {
                    self.put(x, y, c, v * outside);
                }
            }
        }
    }

    pub(crate) fn inset_shadow(&mut self, shape: &RRect, hole: &RRect, color: Color, sigma: f32) {
        let r = shape.rect;
        let Some(reg) = self.region([r.x, r.y, r.right(), r.bottom()]) else {
            return;
        };
        let xf = self.xf();
        let c = self.space.ink(premul(color));
        let cover = |v: f32, inside: f32| {
            if 1.0 - v >= INSET_CLEAR {
                (1.0 - v) * inside
            } else {
                0.0
            }
        };
        for y in reg.y0..reg.y1 {
            if self.shadow_run((y, reg.x0..reg.x1, reg), (hole, sigma, shape), c, cover) {
                continue;
            }
            for x in reg.x0..reg.x1 {
                let inside = coverage(shape, &xf, x, y);
                if inside <= 0.0 {
                    continue;
                }
                let v = 1.0 - shadow_value(hole, sigma, &xf, x, y);
                if v >= INSET_CLEAR {
                    self.put(x, y, c, v * inside);
                }
            }
        }
    }

    pub(crate) fn path(&mut self, path: &Path, t: &Transform, style: &PathStyle, brush: &Brush) {
        if self.edge_path(path, t, style, brush) {
            return;
        }
        let (ox, oy, sub) = snap_path(t);
        let key = vector::mask_key(path, t, sub, style);
        let cache = Arc::clone(&self.paths);
        let fresh = match cache.contains_key(&key) {
            true => None,
            false => Some(path_mask(path, t, style, sub)),
        };
        let mask = fresh.as_ref().or_else(|| cache.get(&key)).expect("a path's mask");
        let (mx, my) = ((ox as i32).saturating_add(mask.x), (oy as i32).saturating_add(mask.y));
        match brush {
            Brush::Solid(c) => self.mask(mask, mx, my, self.space.ink(premul(*c)), None),
            Brush::Gradient(g) => {
                if let Some(to_unit) = g.to_unit_through(t) {
                    let g = PathGradient {
                        to_unit,
                        ..(**g).clone()
                    };
                    self.mask(mask, mx, my, [0.0; 4], Some(&g));
                }
            }
        }
        if let Some(fresh) = fresh
            && !self.shared
        {
            drop(cache);
            Arc::make_mut(&mut self.paths).insert(key, fresh);
        }
    }

    /// Blends `c`, or `gradient` when there is one, through `mask`, with its top-left pixel at (`mx`, `my`) in
    /// local coordinates. Through a transform that doesn't land it on whole pixels, the mask is filtered
    /// bilinearly.
    pub(crate) fn mask(&mut self, mask: &GlyphMask, mx: i32, my: i32, c: [f32; 4], gradient: Option<&PathGradient>) {
        let space = self.space;
        let color = |xf: &Xf, x: usize, y: usize| match gradient {
            None => c,
            Some(g) => space.ink(sample(&g.stops, g.t(local(xf, x, y)))),
        };
        let (mw, mh) = (mask.w as i32, mask.h as i32);
        let Some(reg) = self.region([mx as f32, my as f32, (mx + mw) as f32, (my + mh) as f32]) else {
            return;
        };
        let xf = self.xf();
        if xf.whole_pixels() && gradient.is_none() && !self.per_pixel {
            let (mx, my) = (mx + xf.fwd[4] as i32, my + xf.fwd[5] as i32);
            for y in reg.y0..reg.y1 {
                let row = (y as i32 - my) as usize * mask.w;
                let (a, b) = (row + (reg.x0 as i32 - mx) as usize, row + (reg.x1 as i32 - mx) as usize);
                let whole = self.clip_interior(y, reg);
                self.put_mask_row(y, reg.x0, &mask.cov[a..b], c, whole);
            }
            return;
        }
        if xf.whole_pixels() {
            let (mx, my) = (mx + xf.fwd[4] as i32, my + xf.fwd[5] as i32);
            for y in reg.y0..reg.y1 {
                let (row, inside) = ((y as i32 - my) as usize, self.inside(y, reg));
                for x in reg.x0..reg.x1 {
                    let a = mask.cov[row * mask.w + (x as i32 - mx) as usize];
                    if a > 0.0 {
                        self.put_within(x, y, color(&xf, x, y), a, inside);
                    }
                }
            }
            return;
        }
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            for x in reg.x0..reg.x1 {
                let [lx, ly] = local(&xf, x, y);
                let a = bilinear(mask, lx - mx as f32 - 0.5, ly - my as f32 - 0.5);
                if a > 0.0 {
                    self.put_within(x, y, color(&xf, x, y), a, inside);
                }
            }
        }
    }
}
