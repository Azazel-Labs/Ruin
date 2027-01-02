//! The atlases: glyph and image texels packed into pages, with budgets and eviction.

use super::letters::Letters;
use super::*;
use crate::paint::edges::TileCover;
use ruin_css::sort::Sort as _;

/// Where a glyph's mask is in the atlas, in the forms instances take it: worked out once when the mask is put in,
/// rather than for every glyph drawn with it.
#[derive(Clone, Copy)]
pub(crate) struct AtlasSlot {
    /// Top-left texel in the atlas, x in the low half and y in the high (an instance's `more`), y counted through the
    /// texture's array layers, [`ATLAS_LAYER_ROWS`] to each.
    pub(crate) uv: u32,
    /// The mask's offset from the snapped origin, and size, in pixels.
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

impl AtlasSlot {
    /// Its top-left texel.
    pub(crate) fn u(&self) -> u32 {
        self.uv & 0xffff
    }

    pub(crate) fn v(&self) -> u32 {
        self.uv >> 16
    }
}

/// A glyph's distance field as an image for the image atlas (none for a glyph without an outline), and its
/// top-left corner in texels from the glyph's origin (see [`ruin::text::GlyphField`]), `em` of them to the em.
pub(crate) struct FieldImage {
    pub(crate) image: Option<Arc<Image>>,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) em: f32,
    /// The frame it was last drawn in ([`Atlas::field_frame`]).
    pub(crate) drawn: u32,
}

/// Where a glyph's distance field is in the image atlas: its top-left texel (u in the low half, v in the high),
/// its size in texels, width in the low half, and its corner from the glyph's origin, in texels, `em` of them to
/// the em.
#[derive(Clone, Copy)]
pub(crate) struct FieldSlot {
    pub(crate) uv: u32,
    pub(crate) size: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) em: f32,
}

/// A field's font, glyph, skew and stroke width/em.
pub(crate) type FieldKey = (FontId, u32, u32, u32);

pub(crate) fn field_key(font: FontId, glyph: u32, [skew, stroke_em]: [f32; 2]) -> FieldKey {
    (font, glyph, skew.to_bits(), stroke_em.to_bits())
}

/// The bytes of glyphs' fields an [`Atlas`] keeps beside those it's drawing, to put in the image atlas again: thousands of
/// plain letters'.
const FIELD_ROOM: usize = 64 << 20;

/// The fewest texels to an em that fields are halved to for want of room: with fewer, how far their distances reach
/// ([`crate::text::FIELD_RANGE`]) is most of a letter.
const COARSEST_FIELD: f32 = 16.0;

/// A glyph mask's font, glyph, size, subpixel offset, skew, blur and centered stroke width.
pub(crate) type GlyphKey = (FontId, u32, u32, u8, u32, u32, u32);

pub(crate) fn glyph_mask_key(font: FontId, glyph: u32, size: f32, style: [f32; 3], sub: u8) -> GlyphKey {
    let [skew, blur, stroke] = style.map(f32::to_bits);
    (font, glyph, size.to_bits(), sub, skew, blur, stroke)
}

/// A glyph [`Atlas::recent`] holds, and its slot.
pub(crate) type Recent = (GlyphKey, Option<AtlasSlot>);

/// A run's font, size, skew, blur and centered stroke width: what its glyphs share.
pub(crate) type FaceKey = (FontId, u32, u32, u32, u32);

/// The glyph ids a page of a face's dense table holds, each at four subpixel offsets.
pub(crate) const DENSE: usize = 128;

/// A page of a face's slots by glyph id and subpixel offset: `None` until the glyph is looked up.
pub(crate) type Dense = Box<[Option<Option<AtlasSlot>>; DENSE * 4]>;

/// A page with no slots, for [`known_glyphs`] to start from.
pub(crate) static NO_PAGE: [Option<Option<AtlasSlot>>; DENSE * 4] = [None; DENSE * 4];

/// A face's pages, by glyph id / [`DENSE`], made when a run first draws a glyph in them: a page's text uses a
/// few pages of its fonts' glyphs, wherever the font puts them.
pub(crate) type Pages = Vec<Option<Dense>>;

/// The pages a face may have: glyph ids past them go through the shared maps.
pub(crate) const PAGES: usize = 512;

/// How many glyphs [`Atlas::recent`] holds.
pub(crate) const RECENT: usize = 256;

/// How many paths [`Atlas::recent_paths`] holds.
pub(crate) const RECENT_PATHS: usize = 4;

/// The fewest texels a side a big path mask's tiles have, the most of them across or down, and the fewest it has
/// for them to be kept (see [`MaskTiles`]).
const MASK_TILE: usize = 16;
const MASK_GRID: usize = 32;
const MASK_TILES: usize = 16;

/// Which tiles of a big path's mask it reaches, so it's drawn only there (`Build::mask_pieces`): `side` texels
/// square, `cols` by `rows` of them row by row, those on the right and bottom cut by its `w` by `h`. A tile is
/// [`TileCover::Outside`] where every texel in it and the texels around it are 0 as uploaded, and
/// [`TileCover::Edges`] otherwise: a mask filtered through a transform reads a texel past its pixel's, so with
/// those 0 the pixels over a tile left out shade 0, and a piece reads 0s past a side it doesn't share with another.
pub(crate) struct MaskTiles {
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) side: u32,
    pub(crate) cols: usize,
    pub(crate) rows: usize,
    pub(crate) covers: Vec<TileCover>,
}

/// A mask's tiles, when it has [`MASK_TILES`] and some are empty.
pub(super) fn mask_tiles(w: usize, h: usize, pixels: &[u8]) -> Option<MaskTiles> {
    let side = MASK_TILE.max(w.max(h).div_ceil(MASK_GRID));
    let (cols, rows) = (w.div_ceil(side), h.div_ceil(side));
    if cols * rows < MASK_TILES {
        return None;
    }
    // Read the bytes already packed for upload. A single nonzero texel inside the tile or
    // its one-texel border (including the corners) settles the whole tile.
    let mut covers = vec![TileCover::Outside; cols * rows];
    let span = |i: usize, n: usize| (i * side).saturating_sub(1)..((i + 1) * side + 1).min(n);
    for (r, row) in covers.chunks_exact_mut(cols).enumerate() {
        let ys = span(r, h);
        let band = &pixels[ys.start * w..ys.end * w];
        for (c, cover) in row.iter_mut().enumerate() {
            let xs = span(c, w);
            if band
                .chunks_exact(w)
                .any(|line| line[xs.clone()].iter().any(|&v| v != 0))
            {
                *cover = TileCover::Edges;
            }
        }
    }
    covers.contains(&TileCover::Outside).then_some(MaskTiles {
        w: w as u32,
        h: h as u32,
        side: side as u32,
        cols,
        rows,
        covers,
    })
}

/// Takes the rows and columns along `mask`'s sides whose texels are all clear off it, as a glyph's or a thin stroke's
/// raster leaves them around its ink: a glyph's quad is its mask's, a texel to a pixel, and the pixels over them
/// shade nothing. One that's nothing but those stays as it is. Through a transform, which filters it, a mask's quad
/// reaches half a texel past it (paint.wgsl `ruin_vertex`), where the clear texels it reads are past its edge.
pub(crate) fn trim(mask: &mut GlyphMask) {
    let w = mask.w;
    let ink = |c: &f32| texel(*c) != 0;
    let rows = || mask.cov.chunks_exact(w.max(1));
    let any = |r: &[f32]| r.iter().any(ink);
    let (Some(top), Some(under)) = (rows().position(any), rows().rev().position(any)) else {
        return;
    };
    let bottom = mask.h - under;
    let (mut left, mut right) = (w, 0);
    for r in rows().take(bottom).skip(top) {
        // Only past the ink found so far on either side: most of a glyph's texels aren't looked at.
        if let Some(i) = r[..left].iter().position(ink) {
            left = i;
        }
        if let Some(i) = r[right..].iter().rposition(ink) {
            right += i + 1;
        }
    }
    if (left, top, right, bottom) == (0, 0, w, mask.h) {
        return;
    }
    let across = right - left;
    for (to, from) in (top..bottom).enumerate() {
        mask.cov.copy_within(from * w + left..from * w + right, to * across);
    }
    (mask.w, mask.h) = (across, bottom - top);
    (mask.x, mask.y) = (mask.x + left as i32, mask.y + top as i32);
    mask.cov.truncate(mask.w * mask.h);
}

/// A mask's coverage as an atlas texel.
fn texel(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Where a glyph goes in [`Atlas::recent`].
pub(crate) fn recent_slot(key: &GlyphKey) -> usize {
    let (_, glyph, size, sub, skew, blur, stroke) = *key;
    let h = (glyph.wrapping_mul(4) | u32::from(sub))
        ^ size.rotate_right(13)
        ^ skew.rotate_right(7)
        ^ blur.rotate_right(19)
        ^ stroke.rotate_right(23);
    h.wrapping_mul(0x9e37_79b9) as usize >> 24 & (RECENT - 1)
}

/// Side of an atlas page, in texels: masks are packed on shelves within a page, a mask bigger than one takes a block
/// of them, and pages are what the atlas lets go of when it's full at its limit (see [`Atlas::evict`]).
pub(crate) const PAGE: u32 = 256;

/// The faces whose tables [`Atlas::dense`] keeps from one build to the next: past this many, a build starts them
/// again (they're a cache of [`Atlas::slots`], so nothing is rasterized again for it).
pub(crate) const FACES: usize = 256;

/// What a page of the atlas holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PageUse {
    Free,
    /// Shelves of masks of a [`Class`].
    Shelves(Class),
    /// Part of one mask bigger than a page, whose block's top-left page is `head`.
    Block {
        head: u32,
        class: Class,
    },
}

/// Masks likely to stay (glyphs, and paths a full build draws) or not (paths an animation's patch draws for the first
/// time): kept on pages of their own, so an animation's leave whole pages behind when it moves on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Class {
    Stable = 0,
    Churn = 1,
}

#[derive(Clone, Copy)]
pub(crate) struct Page {
    pub(crate) used: PageUse,
    /// The last build that put a mask on it or drew one from it, as far as is known (see [`Atlas::evict`]).
    pub(crate) stamp: u32,
}

pub(crate) const FREE_PAGE: Page = Page {
    used: PageUse::Free,
    stamp: 0,
};

/// The page a class's masks are being packed on: its index, and its shelf being filled (top, height, next free x),
/// in texels from the page's corner.
#[derive(Clone, Copy, Default)]
pub(crate) struct Shelf {
    pub(crate) page: Option<u32>,
    pub(crate) y: u32,
    pub(crate) h: u32,
    pub(crate) x: u32,
}

/// How full the atlas of glyph and path masks is, and what it has let go of (see [`RenderCore::atlas_stats`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtlasStats {
    /// Its texture's side, in texels (one byte each).
    pub size: u32,
    /// The side it may grow to, for a mask bigger than it: the budget's, or the backend's largest texture if that's
    /// less, and at most [`ATLAS_LAYER_ROWS`] for the glyph atlas.
    pub limit: u32,
    /// The texture array's layers, each `size` square, and the most of that size its budget holds. The image atlas has
    /// one.
    pub layers: u32,
    pub max_layers: u32,
    /// Its pages, [`ATLAS_PAGE`] texels square, and how many hold masks.
    pub pages: u32,
    pub used_pages: u32,
    /// The glyph and path masks it holds.
    pub masks: usize,
    /// Pages let go of to make room at its limit, since it was made.
    pub evicted_pages: u64,
    /// Times it was emptied whole: grown to a bigger side, or full at its limit with what one frame draws. A layer more
    /// empties nothing.
    pub clears: u64,
}

/// Side of an atlas page, in texels: what [`AtlasStats::pages`] counts.
pub const ATLAS_PAGE: u32 = PAGE;

/// The rows a texel's v counts for each layer of the glyph atlas's texture array: texel (u, v) of a slot is (u, v %
/// 4096) in layer v / 4096 (paint_wgpu.wgsl `ruin_atlas`). A layer is at most as many texels a side.
pub const ATLAS_LAYER_ROWS: u32 = 4096;

/// The most layers the glyph atlas's texture has: what a slot's 16 bits of v hold.
pub(crate) const ATLAS_LAYERS: u32 = (1 << 16) / ATLAS_LAYER_ROWS;

/// The pages of a square texture, or of an array of them, packed with rectangles: on the shelves of a page, or (bigger
/// than a page) on a block of pages, each [`Class`] on pages of its own, and each page stamped with the last build that
/// used it, for [`Packer::evict`] to let the least recently used go. The glyph atlas's and the image atlas's.
pub(crate) struct Packer {
    /// Its side, in texels: a multiple of [`PAGE`].
    pub(crate) size: u32,
    /// Its pages, layer by layer and row by row, `size / PAGE` to a row and rows to a layer: a layer more leaves the
    /// others' where they are.
    pub(crate) pages: Vec<Page>,
    /// Each class's page being packed.
    pub(crate) shelves: [Shelf; 2],
    /// The build being made, counted: what pages are stamped with.
    pub(crate) build: u32,
    /// The pages, across and down, the last rectangle that found no room wanted.
    pub(crate) wanted: (u32, u32),
    /// Scratch for [`Packer::evict`]: the pages let go of, by index.
    pub(crate) gone: Vec<bool>,
    pub(crate) evicted_pages: u64,
    /// Whether texels were let go of (emptied, resized or evicted) since [`Packer::take_reused`]: until they are, every
    /// write goes to texels nothing has read, so what was drawn from it before still draws the same.
    pub(crate) reused: bool,
}

impl Packer {
    pub(crate) fn new(size: u32) -> Packer {
        let cols = (size / PAGE) as usize;
        Packer {
            size,
            pages: vec![FREE_PAGE; cols * cols],
            shelves: [Shelf::default(); 2],
            build: 0,
            wanted: (1, 1),
            gone: Vec::new(),
            evicted_pages: 0,
            reused: true,
        }
    }

    /// Empties it at `size`, keeping its count of builds and of the pages it let go of.
    pub(crate) fn resize(&mut self, size: u32) {
        let cols = (size / PAGE) as usize;
        self.size = size;
        self.pages.clear();
        self.pages.resize(cols * cols, FREE_PAGE);
        self.shelves = [Shelf::default(); 2];
        self.wanted = (1, 1);
        self.reused = true;
    }

    /// Empties it.
    pub(crate) fn clear(&mut self) {
        self.pages.fill(FREE_PAGE);
        self.shelves = [Shelf::default(); 2];
        self.reused = true;
    }

    /// Whether texels were let go of since the last call (see [`Packer::reused`]).
    pub(crate) fn take_reused(&mut self) -> bool {
        std::mem::take(&mut self.reused)
    }

    /// Its pages to a row, and its rows of them to a layer.
    pub(crate) fn cols(&self) -> u32 {
        self.size / PAGE
    }

    /// The texture array's layers.
    pub(crate) fn layers(&self) -> u32 {
        self.pages.len() as u32 / (self.cols() * self.cols())
    }

    /// Adds a layer of free pages, moving nothing. Its side is at most [`ATLAS_LAYER_ROWS`].
    pub(crate) fn add_layer(&mut self) {
        let layer = (self.cols() * self.cols()) as usize;
        self.pages.resize(self.pages.len() + layer, FREE_PAGE);
    }

    /// The page texel `(u, v)` is on, v counted through the layers.
    pub(crate) fn page_at(&self, u: u32, v: u32) -> usize {
        let (cols, row) = (self.cols(), v / PAGE);
        // One layer alone may be taller than `ATLAS_LAYER_ROWS`: the image atlas's.
        const ROWS: u32 = ATLAS_LAYER_ROWS / PAGE;
        let row = if cols < ROWS {
            row / ROWS * cols + row % ROWS
        } else {
            row
        };
        (row * cols + u / PAGE) as usize
    }

    /// The page whose stamp stands for page `at`'s: the head of its block, if it's in one.
    pub(crate) fn head(&self, at: usize) -> usize {
        match self.pages[at].used {
            PageUse::Block { head, .. } => head as usize,
            _ => at,
        }
    }

    /// The pages that hold something.
    pub(crate) fn used_pages(&self) -> usize {
        self.pages.iter().filter(|p| p.used != PageUse::Free).count()
    }

    /// The pages holding what this build is known to draw.
    pub(crate) fn stamped_pages(&self) -> usize {
        let stamped = |&at: &usize| {
            let p = &self.pages[self.head(at)];
            p.used != PageUse::Free && p.stamp == self.build
        };
        (0..self.pages.len()).filter(stamped).count()
    }

    /// The [`Class::Stable`] pages that hold something.
    pub(crate) fn stable_pages(&self) -> usize {
        let stable = |p: &&Page| {
            matches!(
                p.used,
                PageUse::Shelves(Class::Stable)
                    | PageUse::Block {
                        class: Class::Stable,
                        ..
                    }
            )
        };
        self.pages.iter().filter(stable).count()
    }

    /// Places a `w` by `h` rectangle of `class`, or `None` when there's no room for it: on the shelves of its
    /// class's page, or a new page's, or (bigger than a page) a block of free pages.
    pub(crate) fn allocate(&mut self, w: u32, h: u32, class: Class) -> Option<(u32, u32)> {
        if w > PAGE || h > PAGE {
            let (kw, kh) = (w.div_ceil(PAGE), h.div_ceil(PAGE));
            let Some(head) = self.free_block(kw, kh) else {
                self.wanted = (kw, kh);
                return None;
            };
            let (cols, head32) = (self.cols() as usize, head as u32);
            for row in 0..kh as usize {
                for col in 0..kw as usize {
                    self.pages[head + row * cols + col] = Page {
                        used: PageUse::Block { head: head32, class },
                        stamp: self.build,
                    };
                }
            }
            return Some(self.corner(head));
        }
        let mut s = self.shelves[class as usize];
        if let Some(page) = s.page {
            if s.x + w > PAGE {
                s.y += s.h;
                s.h = 0;
                s.x = 0;
            }
            if s.y + h <= PAGE {
                let (u, v) = self.corner(page as usize);
                let at = (u + s.x, v + s.y);
                s.x += w;
                s.h = s.h.max(h);
                self.shelves[class as usize] = s;
                self.pages[page as usize].stamp = self.build;
                return Some(at);
            }
        }
        let Some(page) = self.free_block(1, 1) else {
            self.wanted = (1, 1);
            return None;
        };
        self.pages[page] = Page {
            used: PageUse::Shelves(class),
            stamp: self.build,
        };
        self.shelves[class as usize] = Shelf {
            page: Some(page as u32),
            y: 0,
            h,
            x: w,
        };
        Some(self.corner(page))
    }

    /// Page `at`'s top-left texel, its v counted through the layers.
    pub(crate) fn corner(&self, at: usize) -> (u32, u32) {
        let (cols, at) = (self.cols(), at as u32);
        let (layer, at) = (at / (cols * cols), at % (cols * cols));
        (at % cols * PAGE, layer * ATLAS_LAYER_ROWS + at / cols * PAGE)
    }

    /// The top-left page of the first `kw` by `kh` block of free pages, if there is one.
    pub(crate) fn free_block(&self, kw: u32, kh: u32) -> Option<usize> {
        self.best_block(kw, kh, |p| (p.used == PageUse::Free).then_some(0))
    }

    /// The top-left page of the `kw` by `kh` block every page of which `cost` takes (`None` for one it can't),
    /// whose costliest page costs least: the first such, on a tie. A block is in one layer.
    pub(crate) fn best_block(&self, kw: u32, kh: u32, cost: impl Fn(&Page) -> Option<u32>) -> Option<usize> {
        let cols = self.cols();
        if kw > cols || kh > cols {
            return None;
        }
        let mut best: Option<(u32, usize)> = None;
        let rows = (0..self.layers()).flat_map(|layer| (0..=cols - kh).map(move |row| layer * cols + row));
        for row in rows {
            'at: for col in 0..=cols - kw {
                let mut worst = 0;
                for r in row..row + kh {
                    for c in col..col + kw {
                        let at = (r * cols + c) as usize;
                        let Some(k) = cost(&self.pages[self.head(at)]) else {
                            continue 'at;
                        };
                        worst = worst.max(k);
                    }
                }
                let head = (row * cols + col) as usize;
                if worst == 0 {
                    return Some(head);
                }
                if best.is_none_or(|(b, _)| worst < b) {
                    best = Some((worst, head));
                }
            }
        }
        best.map(|(_, head)| head)
    }

    /// Stamps the page texel `uv` (u in the low half, v in the high) is on with this build.
    pub(crate) fn stamp(&mut self, uv: u32) {
        let at = self.page_at(uv & 0xffff, uv >> 16);
        let head = self.head(at);
        self.pages[head].stamp = self.build;
    }

    /// Lets pages go: of those this build hasn't stamped, the least recently stamped first, until a quarter of the
    /// pages are free and there's a block for the rectangle that wanted one. Unless `at_limit`, only
    /// [`Class::Churn`] pages go. Marks those that went in `gone`, and returns how many did.
    pub(crate) fn evict(&mut self, at_limit: bool) -> usize {
        profiling::scope!("ruin evict atlas");
        let build = self.build;
        // What letting a page go costs: 0 for a free one, more the more recently it was stamped, and `None` for one
        // that can't go.
        let cost = |p: &Page| -> Option<u32> {
            let class = match p.used {
                PageUse::Free => return Some(0),
                PageUse::Shelves(class) | PageUse::Block { class, .. } => class,
            };
            (p.stamp != build && (at_limit || class == Class::Churn)).then(|| u32::MAX - build.wrapping_sub(p.stamp))
        };
        self.gone.clear();
        self.gone.resize(self.pages.len(), false);
        let mut free = self.pages.iter().filter(|p| p.used == PageUse::Free).count();
        // The oldest first, among heads (a block goes whole).
        let mut old: Vec<(u32, usize)> = (0..self.pages.len())
            .filter(|&at| self.head(at) == at)
            .filter_map(|at| Some((cost(&self.pages[at]).filter(|&c| c > 0)?, at)))
            .collect();
        old.order();
        let mut evicted = 0;
        for &(_, head) in &old {
            if free >= self.pages.len() / 4 {
                break;
            }
            let n = self.free_page(head);
            free += n;
            evicted += n;
        }
        let (kw, kh) = self.wanted;
        if self.free_block(kw, kh).is_none()
            && let Some(head) = self.best_block(kw, kh, cost)
        {
            let cols = self.cols() as usize;
            for row in 0..kh as usize {
                for col in 0..kw as usize {
                    let at = self.head(head + row * cols + col);
                    evicted += self.free_page(at);
                }
            }
        }
        if evicted > 0 {
            self.evicted_pages += evicted as u64;
            for s in &mut self.shelves {
                if s.page.is_some_and(|p| self.gone[p as usize]) {
                    *s = Shelf::default();
                }
            }
        }
        evicted
    }

    /// Whether the page texel `uv` is on went in the last [`Packer::evict`].
    pub(crate) fn gone_uv(&self, uv: u32) -> bool {
        self.gone[self.page_at(uv & 0xffff, uv >> 16)]
    }

    /// Lets page `head` go, with the rest of its block if it heads one, marking them in `gone`. Returns how many
    /// pages went.
    pub(crate) fn free_page(&mut self, head: usize) -> usize {
        self.reused = true;
        match self.pages[head].used {
            PageUse::Free => 0,
            PageUse::Shelves(_) => {
                self.pages[head] = FREE_PAGE;
                self.gone[head] = true;
                1
            }
            PageUse::Block { head: h, .. } => {
                // A block is one rectangle. Walk just its rows from the top left, even when
                // the page we found was in the middle of it.
                let cols = self.cols() as usize;
                let first = h as usize;
                let width = cols - first % cols;
                let mut n = 0;
                for row in (first..self.pages.len()).step_by(cols) {
                    let start = n;
                    for at in row..row + width {
                        if !matches!(self.pages[at].used, PageUse::Block { head, .. } if head == h) {
                            break;
                        }
                        self.pages[at] = FREE_PAGE;
                        self.gone[at] = true;
                        n += 1;
                    }
                    if n == start {
                        break;
                    }
                }
                n
            }
        }
    }
}

/// An image level waiting for a backend to copy it into the image atlas: its pixels are the image's own, or, for a level
/// the image doesn't keep, `made`.
pub(crate) struct ImagePending {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) image: Arc<Image>,
    pub(crate) level: u32,
    pub(crate) made: Option<Vec<u8>>,
}

impl ImagePending {
    pub(crate) fn pixels(&self) -> &[u8] {
        match &self.made {
            Some(made) => made,
            None => self.image.rgba(self.level),
        }
    }
}

/// The atlas of icons (RGBA8, premultiplied and sRGB-encoded, as [`Image::rgba`] gives them), by image and mip
/// level, and of glyphs' distance fields: packed on pages as masks are, without padding (the shader never samples past an image's own texels), and
/// held to a budget the same way.
pub(crate) struct ImageAtlas {
    pub(crate) packer: Packer,
    /// The biggest side it may grow to: a multiple of [`PAGE`], at most the backend's largest texture (see
    /// [`RenderCore::set_image_budget`]).
    pub(crate) limit: u32,
    /// Whether icons left no room for what draws from nothing else, glyphs' distance fields: icons have textures of
    /// their own then.
    pub(crate) crowded: bool,
    /// The full builds in a row that drew from a quarter of it or less.
    idle: u32,
    /// Each image level's top-left texel (u in the low half, v in the high), by image id and level.
    pub(crate) slots: SlimMap<(u64, u32), u32>,
    pub(crate) pending: Vec<ImagePending>,
    /// Whether the build being made may let pages go when it runs out of room: a full build's, which draws every
    /// image it needs (see [`ImageAtlas::evict`]).
    pub(crate) may_evict: bool,
    pub(crate) clears: u64,
}

impl ImageAtlas {
    pub(crate) fn new(limit: u32) -> ImageAtlas {
        ImageAtlas {
            packer: Packer::new(IMAGE_ATLAS_SIZE.min(limit)),
            limit,
            crowded: false,
            idle: 0,
            slots: SlimMap::default(),
            pending: Vec::new(),
            may_evict: false,
            clears: 0,
        }
    }

    /// Whether an image level of this size goes in it, `icon` being the longest side one may have: an icon's, or a color
    /// glyph's.
    pub(crate) fn takes(&self, (w, h): (u32, u32), icon: u32) -> bool {
        w.max(h) <= icon && !self.crowded
    }

    /// Goes back to the size it starts with, empty, when the full build just made drew nothing from it, or the last many
    /// drew from little of it. Returns whether what it drew has to be put in it again.
    pub(crate) fn outgrown(&mut self) -> bool {
        let start = IMAGE_ATLAS_SIZE.min(self.limit);
        let used = self.packer.stamped_pages();
        self.idle = if used * 4 <= self.packer.pages.len() {
            self.idle + 1
        } else {
            0
        };
        let kept = match used {
            0 => self.slots.is_empty(),
            _ => self.size() <= start || self.idle < ATLAS_IDLE,
        };
        if kept {
            return false;
        }
        self.idle = 0;
        self.resize(start);
        used > 0
    }

    pub(crate) fn size(&self) -> u32 {
        self.packer.size
    }

    /// Starts a full build: a new stamp.
    pub(crate) fn begin(&mut self) {
        self.packer.build = self.packer.build.wrapping_add(1);
    }

    /// Empties it. The images waiting to be copied go too.
    pub(crate) fn clear(&mut self) {
        self.clears += 1;
        self.slots.clear();
        self.pending.clear();
        self.packer.clear();
    }

    /// Empties it at `size` on a side.
    pub(crate) fn resize(&mut self, size: u32) {
        self.packer.resize(size);
        self.clear();
    }

    /// Empties it at twice the size (or its limit, if that's less), when that's bigger. Returns whether it did.
    pub(crate) fn grow(&mut self) -> bool {
        profiling::scope!("ruin grow atlas");
        let size = (self.size() * 2).min(self.limit);
        if size <= self.size() {
            return false;
        }
        self.resize(size);
        true
    }

    /// The top-left texel of `image`'s level `level`, put in the first time (and copied by the backend from the
    /// image itself), its page stamped with this build. `Err` when there's no room.
    pub(crate) fn slot(&mut self, image: &Arc<Image>, level: u32) -> Result<u32, ()> {
        let key = (image.id(), level);
        if let Some(&uv) = self.slots.get(&key) {
            self.packer.stamp(uv);
            return Ok(uv);
        }
        let (w, h) = image.level_size(level);
        let (u, v) = self.packer.allocate(w, h, Class::Stable).ok_or(())?;
        let uv = u | v << 16;
        self.slots.insert(key, uv);
        self.pending.push(ImagePending {
            x: u,
            y: v,
            image: image.clone(),
            level,
            made: match image.pixels(level) {
                std::borrow::Cow::Borrowed(_) => None,
                std::borrow::Cow::Owned(made) => Some(made),
            },
        });
        Ok(uv)
    }

    /// Makes room, when a full build finds none and it's at its limit: the pages this build hasn't drawn from go,
    /// least recently used first (see [`Packer::evict`]). Below its limit nothing goes: it grows instead. Returns
    /// whether any went; once none can, the rest of the build doesn't ask.
    pub(crate) fn evict(&mut self) -> bool {
        if !self.may_evict || self.packer.evict(self.size() >= self.limit) == 0 {
            self.may_evict = false;
            return false;
        }
        let packer = &self.packer;
        self.slots.retain(|_, uv| !packer.gone_uv(*uv));
        self.pending.retain(|p| !packer.gone_uv(p.x | p.y << 16));
        true
    }

    pub(crate) fn stats(&self) -> AtlasStats {
        AtlasStats {
            size: self.size(),
            limit: self.limit,
            layers: 1,
            max_layers: 1,
            pages: self.packer.pages.len() as u32,
            used_pages: self.packer.used_pages() as u32,
            masks: self.slots.len(),
            evicted_pages: self.packer.evicted_pages,
            clears: self.clears,
        }
    }
}

/// The atlas of glyph and path masks, and beside it the atlas of images.
///
/// Its texture is an array, and grows a layer at a time, which moves nothing in it: as its pages fill while it's under
/// [`ATLAS_USUAL`] bytes, and past that only when what one frame draws doesn't fit. Its side grows, which empties it,
/// only for a mask bigger than a layer.
pub(crate) struct Atlas {
    /// Its pages, and its side, in texels: a multiple of [`PAGE`].
    pub(crate) packer: Packer,
    /// The backend's largest texture.
    pub(crate) max: u32,
    /// The side it starts with.
    pub(crate) start: u32,
    /// The bytes it takes before it lets go of what a frame doesn't draw rather than grow: [`ATLAS_USUAL`].
    pub(crate) usual: u64,
    /// The bytes it may take (see [`RenderCore::set_atlas_budget`]).
    pub(crate) budget: u64,
    /// The biggest side it may grow to: a multiple of [`PAGE`], at most `max`, [`ATLAS_LAYER_ROWS`] and what `budget`
    /// holds.
    pub(crate) limit: u32,
    /// The full builds in a row, past [`ATLAS_USUAL`], whose masks would have fit well within it (see
    /// [`Atlas::outgrown`]).
    pub(crate) idle: u32,
    /// The masks put in since a backend last copied them: where each goes, and where its pixels start in
    /// `pixels`. Kept from frame to frame for their room.
    pub(crate) pending: Vec<Pending>,
    pub(crate) pixels: Vec<u8>,
    pub(crate) slots: SlimMap<GlyphKey, Option<AtlasSlot>>,
    /// The glyphs last looked up, in a slot each by their glyph, subpixel offset and size, ahead of `slots`: a
    /// run of text asks for the same few again and again.
    pub(crate) recent: Box<[Option<Recent>; RECENT]>,
    /// The faces runs have drawn in since their tables were last started again, each with its index in `dense`.
    pub(crate) faces: SlimMap<FaceKey, u32>,
    /// The face last looked up in `faces`, and its index: runs side by side are mostly in one.
    pub(crate) last_face: Option<(FaceKey, usize)>,
    /// The faces' slots, looked up ahead of `recent` and `slots`. Kept when the atlas empties, to be filled
    /// again.
    pub(crate) dense: Vec<Pages>,
    /// Vector paths' masks, by [`vector::mask_key`].
    pub(crate) paths: SlimMap<MaskKey, Option<AtlasSlot>>,
    /// The paths last looked up, ahead of `paths`, the oldest next to go: copies of an animation or an icon ask
    /// for the same few masks in turn.
    pub(crate) recent_paths: [Option<(MaskKey, Option<AtlasSlot>)>; RECENT_PATHS],
    pub(crate) next_recent_path: usize,
    /// Big paths' masks' tiles, by their slots' corners ([`AtlasSlot::uv`]).
    pub(crate) tiles: SlimMap<u32, Arc<MaskTiles>>,
    /// Pixels per texel of a downscaled clip, by its slot's corner. Evicted with the slot.
    pub(crate) shrunk: SlimMap<u32, u32>,
    /// The fewest pixels a side a texel of a new clip mask covers: more than one where a page's masks fill the atlas
    /// at its limit (see [`SQUEEZES`]).
    pub(crate) clip_shrink: u32,
    /// Whether new paths' masks are [`Class::Stable`]: while a full build draws a page, rather than a patch an
    /// animation's next frame (see [`RenderCore::build`]).
    pub(crate) stable_paths: bool,
    /// Whether the build being made may let pages go when it runs out of room: a full build's, which knows every
    /// mask it draws (see [`Build::evict`]).
    pub(crate) may_evict: bool,
    /// Whether the build being made may add a layer when it runs out of room: a full build's. A patch builds whole
    /// first, which lets go of an animation's old frames.
    pub(crate) may_grow: bool,
    pub(crate) clears: u64,
    /// What rasterizing a path's or a clip's mask works in, kept: an animation asks for new ones every frame.
    pub(crate) mask: MaskScratch,
    /// How many times masks were let go of: a slot found in one epoch is good until the next.
    pub(crate) epoch: u32,
    pub(crate) images: ImageAtlas,
    /// The textures of pictures too big for it.
    pub(crate) textures: Textures,
    /// Glyphs' distance fields, by font, glyph, skew and stroke width/em: made once, they draw a glyph at any
    /// size, from the image atlas, which copies one in again after letting it go.
    pub(crate) fields: SlimMap<FieldKey, FieldImage>,
    /// How many bytes `fields` hold, how many those not being drawn may, and how many there are when it next looks for
    /// such: a stroke whose width animates has another field for every width.
    pub(crate) field_bytes: usize,
    pub(crate) field_room: usize,
    pub(crate) field_full: usize,
    /// Counts the frames that are built, spliced or patched.
    pub(crate) field_frame: u32,
    /// Which text is drawn from them, and how fine they are ([`DisplayList::text_fields`]).
    pub(crate) text_fields: TextFields,
    /// How many times their texels to an em are halved, for a page whose fields don't all fit the image atlas at its limit
    /// (see [`Atlas::coarser_fields`]).
    pub(crate) coarser: u32,
    /// Color glyphs' images, drawn from the image atlas too.
    pub(crate) emojis: Emojis,
    /// The letters drawn ahead of the build that wants them.
    pub(crate) letters: Letters,
}

impl Atlas {
    pub(crate) fn new(max: u32, budget: u64) -> Atlas {
        Atlas {
            start: ATLAS_SIZE,
            ..Atlas::sized(ATLAS_SIZE.min(mask_side(budget, max)), max, budget)
        }
    }

    pub(crate) fn sized(size: u32, max: u32, budget: u64) -> Atlas {
        let textures = Textures::new(IMAGE_BUDGET, max);
        Atlas {
            packer: Packer::new(size),
            max,
            start: size,
            usual: ATLAS_USUAL,
            budget,
            limit: mask_side(budget, max),
            idle: 0,
            pending: Vec::new(),
            pixels: Vec::new(),
            slots: SlimMap::default(),
            recent: Box::new([None; RECENT]),
            faces: SlimMap::default(),
            last_face: None,
            dense: Vec::new(),
            paths: SlimMap::default(),
            recent_paths: [None; RECENT_PATHS],
            next_recent_path: 0,
            tiles: SlimMap::default(),
            shrunk: SlimMap::default(),
            clip_shrink: 1,
            stable_paths: true,
            may_evict: false,
            may_grow: false,
            clears: 0,
            mask: MaskScratch::default(),
            epoch: 0,
            images: ImageAtlas::new(atlas_side(textures.sheet_bytes() / 4, max)),
            textures,
            fields: SlimMap::default(),
            field_bytes: 0,
            field_room: FIELD_ROOM,
            field_full: 0,
            field_frame: 0,
            text_fields: TextFields::default(),
            coarser: 0,
            emojis: Emojis::default(),
            letters: Letters::default(),
        }
    }

    /// Its side, in texels.
    pub(crate) fn size(&self) -> u32 {
        self.packer.size
    }

    /// Its texture's layers.
    pub(crate) fn layers(&self) -> u32 {
        self.packer.layers()
    }

    /// The most layers of its size its budget holds.
    pub(crate) fn max_layers(&self) -> u32 {
        mask_layers(self.budget, self.size())
    }

    /// The bytes its texture takes.
    pub(crate) fn bytes(&self) -> u64 {
        self.packer.pages.len() as u64 * u64::from(PAGE * PAGE)
    }

    /// Whether what it holds that a frame doesn't draw goes before it grows.
    pub(crate) fn full_size(&self) -> bool {
        self.bytes() >= self.budget.min(self.usual) || self.layers() >= self.max_layers()
    }

    /// Adds a layer, moving nothing, when its budget holds one more and the mask that found no room would fit in it.
    /// Returns whether it did.
    pub(crate) fn add_layer(&mut self) -> bool {
        profiling::scope!("ruin grow atlas");
        let (w, h) = self.packer.wanted;
        if self.layers() >= self.max_layers() || w.max(h) > self.packer.cols() {
            return false;
        }
        self.packer.add_layer();
        true
    }

    /// Adds layers until the pages that stay (glyphs', and paths a page draws again) are at most half of it, under its
    /// usual size: the masks of the next frames of an animation fit beside them, and a patch doesn't have to start over.
    pub(crate) fn leave_room(&mut self) {
        self.packer.wanted = (1, 1);
        while !self.full_size() && self.packer.stable_pages() > self.packer.pages.len() / 2 && self.add_layer() {}
    }

    /// Whether the masks of the last many full builds, `live` the last one's corners, would have fit well within its
    /// usual size though it's past it: then it starts again at that, so one big page doesn't keep its memory.
    pub(crate) fn outgrown(&mut self, live: impl Iterator<Item = u32>) -> bool {
        if self.bytes() <= self.usual {
            self.idle = 0;
            return false;
        }
        for uv in live {
            self.packer.stamp(uv);
        }
        let used = self.packer.stamped_pages() as u64 * u64::from(PAGE * PAGE);
        self.idle = if used <= self.usual / 2 { self.idle + 1 } else { 0 };
        self.idle >= ATLAS_IDLE
    }

    /// Empties it at `size` on a side and one layer, keeping what its maps and lists have room for.
    pub(crate) fn resize(&mut self, size: u32) {
        self.packer.resize(size);
        self.idle = 0;
        (self.stable_paths, self.may_evict, self.next_recent_path) = (true, false, 0);
        self.clear();
    }

    /// Empties it at a bigger side, twice it or its limit, when the mask that found no room is bigger than a layer, or
    /// when that holds more than all the layers it may have. Returns whether it did.
    pub(crate) fn grow(&mut self) -> bool {
        profiling::scope!("ruin grow atlas");
        let (was, (w, h)) = (self.size(), self.packer.wanted);
        let mut size = (was * 2).min(self.limit);
        while size < self.limit && size < w.max(h) * PAGE {
            size = (size * 2).min(self.limit);
        }
        let holds = |side: u32| u64::from(side).pow(2) * u64::from(mask_layers(self.budget, side));
        if size <= was || (w.max(h) * PAGE <= was && holds(size) <= holds(was)) {
            return false;
        }
        self.resize(size);
        true
    }

    /// Lets the build about to run find room as a full build does, after the atlas was emptied for it.
    pub(crate) fn start_build(&mut self) {
        (self.stable_paths, self.may_evict, self.may_grow) = (true, true, true);
    }

    /// Empties it at the size it starts with.
    pub(crate) fn reset(&mut self) {
        self.resize(self.start.min(self.limit));
    }

    /// Starts a full build: a new stamp, and the faces' tables started again when there are too many to keep.
    pub(crate) fn begin(&mut self) {
        self.packer.build = self.packer.build.wrapping_add(1);
        if self.faces.len() > FACES {
            self.faces.clear();
            self.last_face = None;
            self.dense.truncate(FACES);
        }
    }

    pub(crate) fn stats(&self) -> AtlasStats {
        AtlasStats {
            size: self.size(),
            limit: self.limit,
            layers: self.layers(),
            max_layers: self.max_layers(),
            pages: self.packer.pages.len() as u32,
            used_pages: self.packer.used_pages() as u32,
            masks: self.slots.values().chain(self.paths.values()).flatten().count(),
            evicted_pages: self.packer.evicted_pages,
            clears: self.clears,
        }
    }

    /// Empties it. The masks waiting to be copied go too: nothing draws them any more.
    pub(crate) fn clear(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.clears += 1;
        self.pending.clear();
        self.pixels.clear();
        self.slots.clear();
        self.recent.fill(None);
        self.faces.clear();
        self.last_face = None;
        self.paths.clear();
        self.shrunk.clear();
        self.recent_paths = [None; RECENT_PATHS];
        self.tiles.clear();
        self.packer.clear();
    }

    /// Places a `w` by `h` mask with a texel of padding, or `None` when there's no room for it (see
    /// [`Packer::allocate`]).
    pub(crate) fn allocate(&mut self, w: u32, h: u32, path: bool) -> Option<(u32, u32)> {
        let class = if path && !self.stable_paths {
            Class::Churn
        } else {
            Class::Stable
        };
        self.packer.allocate(w + 1, h + 1, class)
    }

    /// Makes room, when a full build finds none: the pages holding the masks in `live` (all the build has drawn so
    /// far) are stamped with this build, and of the rest, those the build hasn't touched are let go of, the least
    /// recently stamped first, until a quarter of the pages are free and there's a block for the mask that wanted
    /// one. Below its usual size, only [`Class::Churn`] pages go: it grows instead. Returns whether any went: a new
    /// epoch, so what found a slot in one of them looks it up again.
    pub(crate) fn evict(&mut self, live: impl Iterator<Item = u32>) -> bool {
        for uv in live {
            self.packer.stamp(uv);
        }
        if self.packer.evict(self.full_size()) == 0 {
            return false;
        }
        self.epoch = self.epoch.wrapping_add(1);
        let packer = &self.packer;
        let kept = |slot: &Option<AtlasSlot>| slot.is_none_or(|s| !packer.gone_uv(s.uv));
        self.slots.retain(|_, slot| kept(slot));
        self.paths.retain(|_, slot| kept(slot));
        self.tiles.retain(|&uv, _| !packer.gone_uv(uv));
        self.shrunk.retain(|&uv, _| !packer.gone_uv(uv));
        for r in self.recent.iter_mut() {
            if r.is_some_and(|(_, slot)| !kept(&slot)) {
                *r = None;
            }
        }
        for r in &mut self.recent_paths {
            if r.is_some_and(|(_, slot)| !kept(&slot)) {
                *r = None;
            }
        }
        // Only the faces' tables in use: one kept since the atlas was emptied holds slots of the atlas as it was
        // then, maybe bigger, and is emptied when a face takes it again.
        for page in self.dense.iter_mut().take(self.faces.len()).flatten().flatten() {
            for known in page.iter_mut() {
                if known.is_some_and(|slot| !kept(&slot)) {
                    *known = None;
                }
            }
        }
        // Their pixels stay in `pixels` until the next copy, unread.
        self.pending.retain(|p| !packer.gone_uv(p.x | p.y << 16));
        true
    }

    /// The index in `dense` of a run's face, emptying a kept table for one new since the atlas was emptied.
    pub(crate) fn face(&mut self, font: FontId, size: f32, [skew, blur, stroke]: [f32; 3]) -> usize {
        let key = (font, size.to_bits(), skew.to_bits(), blur.to_bits(), stroke.to_bits());
        if let Some((last, at)) = self.last_face
            && last == key
        {
            return at;
        }
        let next = self.faces.len();
        let at = *self.faces.entry(key).or_insert(next as u32) as usize;
        if at == next {
            match self.dense.get_mut(at) {
                Some(pages) => pages.iter_mut().flatten().for_each(|page| page.fill(None)),
                None => self.dense.push(Vec::new()),
            }
        }
        self.last_face = Some((key, at));
        at
    }

    /// The slot [`Atlas::face_glyph`] gave a glyph in a face before, if it did: small enough to inline where every
    /// glyph of a run is placed, which almost always finds it.
    #[inline]
    pub(crate) fn known_glyph(&self, face: usize, glyph: u32, sub: u8) -> Option<Option<AtlasSlot>> {
        let page = self.dense[face].get(glyph as usize / DENSE)?.as_ref()?;
        page[glyph as usize % DENSE * 4 + usize::from(sub & 3)]
    }

    /// [`Atlas::glyph`] for a run's glyph, in the face [`Atlas::face`] gave.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn face_glyph(
        &mut self,
        face: usize,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        size: f32,
        style: [f32; 3],
        sub: u8,
    ) -> Result<Option<AtlasSlot>, ()> {
        let (page, at) = (
            glyph as usize / DENSE,
            glyph as usize % DENSE * 4 + usize::from(sub & 3),
        );
        if page >= PAGES {
            return self.glyph(engine, font, glyph, size, style, sub);
        }
        if let Some(Some(p)) = self.dense[face].get(page)
            && let Some(slot) = p[at]
        {
            return Ok(slot);
        }
        let slot = self.glyph(engine, font, glyph, size, style, sub)?;
        let pages = &mut self.dense[face];
        if pages.len() <= page {
            pages.resize_with(page + 1, || None);
        }
        pages[page].get_or_insert_with(|| Box::new([None; DENSE * 4]))[at] = Some(slot);
        Ok(slot)
    }

    /// The glyph's slot, rasterizing and uploading it the first time. `Err` when the atlas is full.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glyph(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        size: f32,
        [skew, blur, stroke]: [f32; 3],
        sub: u8,
    ) -> Result<Option<AtlasSlot>, ()> {
        let key = glyph_mask_key(font, glyph, size, [skew, blur, stroke], sub);
        let at = recent_slot(&key);
        if let Some((k, slot)) = self.recent[at]
            && k == key
        {
            return Ok(slot);
        }
        let slot = match self.slots.get(&key) {
            Some(slot) => *slot,
            None => {
                let mask = self.letters.take(&key).unwrap_or_else(|| {
                    profiling::scope!("ruin rasterize glyph");
                    let mask = match stroke > 0.0 {
                        true => crate::paint::cpu::glyph_stroke_mask(engine, font, glyph, size, skew, stroke, sub),
                        false => glyph_mask_with(engine, font, glyph, size, skew, sub, &mut self.mask),
                    };
                    let mut mask = blur_mask(mask, blur);
                    trim(&mut mask);
                    mask
                });
                let slot = self.upload(&mask, false);
                self.mask.reuse(mask);
                let slot = slot?;
                self.slots.insert(key, slot);
                slot
            }
        };
        self.recent[at] = Some((key, slot));
        Ok(slot)
    }

    /// The slot of the path's mask whose key ([`vector::mask_key`]'s) is `key`, if it's one of the last few
    /// looked up: small enough to inline where paths are drawn, and an animation draws the same few in turn.
    #[inline]
    pub(crate) fn known_path(&self, key: &MaskKey) -> Option<Option<AtlasSlot>> {
        self.recent_paths
            .iter()
            .flatten()
            .find(|(k, _)| k == key)
            .map(|&(_, slot)| slot)
    }

    /// The slot of a path's mask, its key `key` ([`vector::mask_key`]'s), rasterizing and uploading it the first
    /// time; ask [`Atlas::known_path`] first. `Err` when the atlas is full.
    pub(crate) fn path(
        &mut self,
        key: MaskKey,
        path: &vector::Path,
        t: &vector::Transform,
        style: &vector::PathStyle,
        sub: [u8; 2],
    ) -> Result<Option<AtlasSlot>, ()> {
        let slot = match self.paths.get(&key) {
            Some(&slot) => slot,
            None => {
                profiling::scope!("ruin rasterize path");
                let mut scratch = std::mem::take(&mut self.mask);
                let mask = path_mask_with(path, t, style, sub, &mut scratch);
                trim(mask);
                let at = self.pixels.len();
                let slot = self.upload(mask, true);
                if let Ok(Some(s)) = &slot {
                    match mask_tiles(mask.w, mask.h, &self.pixels[at..]) {
                        Some(tiles) => self.tiles.insert(s.uv, Arc::new(tiles)),
                        None => self.tiles.remove(&s.uv),
                    };
                }
                self.mask = scratch;
                let slot = slot?;
                self.paths.insert(key, slot);
                slot
            }
        };
        self.recent_paths[self.next_recent_path] = Some((key, slot));
        self.next_recent_path = (self.next_recent_path + 1) % RECENT_PATHS;
        Ok(slot)
    }

    /// The slot of a clip path's mask, as [`Atlas::path`], and how many pixels a side each of its texels covers.
    /// A mask bigger than the atlas can grow to (with its texel of padding), such as a clip path across a wide
    /// page at a high pixel ratio, is kept at a lower resolution, each texel the mean of a square of its pixels,
    /// rather than left out: its slot's size is in texels, as its room in the atlas is.
    pub(crate) fn clip(&mut self, clip: &ClipPath, sub: [u8; 2]) -> Result<Option<(AtlasSlot, u32)>, ()> {
        let key = clip_key(clip, sub);
        if let Some(slot) = self.paths.get(&key) {
            return Ok(slot.map(|s| (s, self.shrunk.get(&s.uv).copied().unwrap_or(1))));
        }
        profiling::scope!("ruin rasterize clip");
        let mut scratch = std::mem::take(&mut self.mask);
        let mask = clip_mask_with(clip, sub, &mut scratch);
        let side = self.limit.saturating_sub(1).max(1) as usize;
        let k = mask.w.max(mask.h).div_ceil(side).max(self.clip_shrink as usize);
        let slot = if k > 1 {
            self.upload(&shrunk(mask, k), true)
        } else {
            self.upload(mask, true)
        };
        self.mask = scratch;
        let slot = slot?;
        if k > 1
            && let Some(s) = slot
        {
            self.shrunk.insert(s.uv, k as u32);
        }
        self.paths.insert(key, slot);
        Ok(slot.map(|s| (s, k as u32)))
    }

    /// Where the first of `glyphs`, of `font` and sheared by `skew`, has its distance field in the image atlas, made the
    /// first time, along with those the others have none of, and put in the image atlas when it isn't there: `None` for
    /// a glyph without an outline, `Err` when the image atlas is full.
    pub(crate) fn field(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyphs: &[GlyphPos],
        style: [f32; 2],
    ) -> Result<Option<FieldSlot>, ()> {
        self.leave_fields();
        let Some(first) = glyphs.first() else {
            return Ok(None);
        };
        let key = field_key(font, first.glyph, style);
        if !self.fields.contains_key(&key) {
            self.fields_of(engine, font, glyphs, style);
        }
        let Some(f) = self.fields.get_mut(&key) else {
            return Ok(None);
        };
        f.drawn = self.field_frame;
        let Some(image) = &f.image else {
            return Ok(None);
        };
        let uv = self.images.slot(image, 0)?;
        Ok(Some(FieldSlot {
            uv,
            size: image.width() | image.height() << 16,
            x: f.x,
            y: f.y,
            em: f.em,
        }))
    }

    /// Takes which text a page draws from fields, and lets go of those it has when they're to be of another size.
    pub(crate) fn set_text_fields(&mut self, fields: TextFields) {
        if self.text_fields.em != fields.em {
            self.fields.clear();
            (self.field_bytes, self.coarser) = (0, 0);
        }
        self.text_fields = fields;
    }

    /// How many texels of a new field an em is.
    pub(crate) fn field_em(&self) -> f32 {
        self.text_fields.em / (1 << self.coarser) as f32
    }

    /// Makes fields half as fine from here on, for a build whose letters' fields don't all fit the image atlas at its
    /// limit: letters a little softer rather than some missing. Lets go of the finer ones there are; the image atlas is to be
    /// emptied with them. `false`, and nothing done, when they're as coarse as they get.
    pub(crate) fn coarser_fields(&mut self) -> bool {
        if self.field_em() / 2.0 < COARSEST_FIELD {
            return false;
        }
        self.coarser += 1;
        // One no finer than that already, for a stroke many ems wide, would be made just the same.
        let em = self.field_em();
        self.keep_fields(|f| f.em <= em);
        true
    }

    /// Makes fields as fine as the page asks for again, once what the last build drew from the image atlas would fit it
    /// so, with room to spare: a letter takes four times the texels for each time they were halved.
    pub(crate) fn finer_fields(&mut self) {
        let packer = &self.images.packer;
        let most = (self.images.limit / PAGE).pow(2) as usize;
        if self.coarser > 0 && (packer.stamped_pages() << (2 * self.coarser)) * 5 / 4 <= most {
            self.finest_fields();
        }
    }

    /// Makes fields as fine as the page asks for again, letting go of what the image atlas has.
    pub(crate) fn finest_fields(&mut self) {
        if std::mem::take(&mut self.coarser) > 0 {
            self.fields.clear();
            self.field_bytes = 0;
            self.images.clear();
        }
    }

    /// Puts a mask in the atlas: `None` if it covers nothing, `Err` when the atlas is full.
    pub(crate) fn upload(&mut self, mask: &GlyphMask, path: bool) -> Result<Option<AtlasSlot>, ()> {
        if mask.w == 0 || mask.h == 0 || mask.cov.iter().all(|&c| c <= 0.0) {
            return Ok(None);
        }
        let (w, h) = (mask.w as u32, mask.h as u32);
        let (u, v) = self.allocate(w, h, path).ok_or(())?;
        let at = self.pixels.len();
        self.pixels.extend(mask.cov.iter().map(|&c| texel(c)));
        self.pending.push(Pending { x: u, y: v, w, h, at });
        Ok(Some(AtlasSlot {
            uv: u | v << 16,
            x: mask.x as f32,
            y: mask.y as f32,
            w: w as f32,
            h: h as f32,
        }))
    }
}

/// `m` shrunk by `k` on each side, at its origin: each texel the mean of the `k` by `k` square of pixels it covers,
/// those past its edge uncovered.
fn shrunk(m: &GlyphMask, k: usize) -> GlyphMask {
    let (w, h) = (m.w.div_ceil(k), m.h.div_ceil(k));
    let mut cov = vec![0.0f32; w * h];
    for (y, row) in m.cov.chunks_exact(m.w).enumerate() {
        let to = &mut cov[y / k * w..][..w];
        for (x, &c) in row.iter().enumerate() {
            to[x / k] += c;
        }
    }
    let n = 1.0 / (k * k) as f32;
    cov.iter_mut().for_each(|c| *c *= n);
    GlyphMask {
        x: m.x,
        y: m.y,
        w,
        h,
        cov,
    }
}
