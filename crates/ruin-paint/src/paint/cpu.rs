//! The CPU reference renderer: draws a [`DisplayList`] into an RGBA8 image.
//!
//! Pixels are premultiplied sRGB in `f32` and blend source-over in sRGB, as browsers do, or in linear light when asked
//! to ([`Blend`]): they hold linear light then, and are written as sRGB at the end. Rounded rectangles
//! get analytic coverage from a signed distance; plain rectangles get exact area coverage. Box shadows use
//! Evan Wallace's closed-form gaussian for rounded boxes. Glyph outlines are filled with a signed-area
//! accumulation rasterizer and cached per glyph, size and quarter-pixel offset.

mod ahead;
mod band;
pub(crate) mod bare;
mod blur;
mod carried;
mod coverage;
mod edge_path;
mod emoji;
mod exact;
mod filter;
pub(crate) mod flat;
mod glyph_stroke;
pub(crate) mod gradient;
mod ink;
mod kinds;
mod mask_runs;
mod masks;
pub mod mix;
mod motion;
mod occlusion;
mod path;
mod pixels;
mod projection;
mod raster;
mod rows;
mod runs;
mod scroll;
mod span;
mod spare;
mod splice;
pub(crate) mod viewport;
mod wide;

pub use coverage::*;
pub use emoji::{Emoji, EmojiAt, Emojis, WORLD_EM, WORLD_LEVELS, emoji_at};
pub use exact::*;
pub use glyph_stroke::*;
use mask_runs::{MaskRuns, Sums};
pub use mask_runs::{path_mask, path_mask_with};
pub use masks::*;
pub use motion::{Motion, motion_of};
pub use raster::*;
use ruin_css::Change;
use ruin_css::sort::Sort as _;
#[cfg(test)]
pub(crate) use scroll::shift;
pub(crate) use span::Whole;
pub(crate) use span::interior;
/// Compiles functions over rows of pixels for each level of processor, and has a call run the best one this one has: what
/// they call for each pixel has to be `#[inline(always)]`, or it runs as it was compiled for any processor.
use warpforge::wide as by_level;

use crate::hash::SlimMap;
use edge_path::Programs;
use path::PathMask;

use crate::style::computed::BlendMode;
use crate::style::corner;
use crate::style::transition::AnimatedValue;
use crate::style::values::Color;
use crate::text::{
    FIELD_RANGE, FieldColumn, FontId, GlyphField, GlyphSource, OutlineSegment, Shown, TextFields, band_coverage,
    field_coverage, sized_field, stroke_from,
};
use std::ops::Range;
use std::sync::Arc;

use crate::paint::vector::{
    self, FillRule, Path, PathStyle, Polylines, Projective, Transform, flatten, max_scale, signed_area, stroke,
};
use crate::paint::{
    Blend, Brush, ClipPath, Cmd, Dash, DisplayList, GlyphPos, ImageFilter, NodeId, Paint, PathGradient, RRect, Rgba8,
    Stop, Tile,
};

/// An image in straight-alpha RGBA8, rows top to bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Image {
    /// The image over `backdrop`: what a page that's see-through ([`DisplayList::canvas`]) looks like on it.
    pub fn over(&mut self, backdrop: Color) {
        for p in self.pixels.as_chunks_mut::<4>().0 {
            let c = |k: usize| f32::from(p[k]) / 255.0;
            let o = Blend::Srgb.over(Color::rgba(c(0), c(1), c(2), c(3)), backdrop);
            let a = o.a.clamp(0.0, 1.0);
            p.copy_from_slice(&[to8(o.r), to8(o.g), to8(o.b), to8(a)]);
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }
}

/// A `canvas`, as [`render_with`] asks the host to fill it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostSlot {
    pub node: NodeId,
    /// The canvas's content box, in the list's pixels.
    pub shape: RRect,
    /// The whole pixels the host's image covers, inside the clips and the page: x, y, width, height.
    pub region: (u32, u32, u32, u32),
}

/// Renders a display list; its size is in device pixels (see [`DisplayList::scaled`]). Canvases show what's
/// under them.
pub fn render(list: &DisplayList, engine: &mut dyn GlyphSource) -> Image {
    render_with(list, engine, &mut |_| None)
}

/// Renders a display list as [`render`] does, asking `host` for each canvas's content: an image the size of
/// the slot's region, drawn over what's under the canvas and under what comes after it. A rectangular canvas's
/// image covers its region whole, as a GPU host's drawing fills its scissor; a rounded one, or one in a
/// rounded clip, is masked by its corners and clips, as the GPU renderer composites it.
pub fn render_with(
    list: &DisplayList,
    engine: &mut dyn GlyphSource,
    host: &mut dyn FnMut(&HostSlot) -> Option<Image>,
) -> Image {
    render_blended(list, engine, Blend::Srgb, host)
}

/// Renders a display list as [`render_with`] does, blending as `space` says: what the GPU renderer made for that
/// (`ruin::gpu::Renderer::with_blend`) is held to. The image is sRGB either way.
pub fn render_blended(
    list: &DisplayList,
    engine: &mut dyn GlyphSource,
    space: Blend,
    host: &mut dyn FnMut(&HostSlot) -> Option<Image>,
) -> Image {
    profiling::scope!("ruin draw on CPU");
    let (w, h) = list_size(list);
    let mut r = Raster {
        space,
        time: list.time,
        text_fields: list.text_fields,
        ..Raster::default()
    };
    let margin = carried::room(&mut r, list, (w, h), engine);
    r.plan(list);
    viewport::start_capture(&mut r, w, h, list.canvas, margin);
    // A command a transition changes is drawn as it is at the list's time.
    let mut tied = list.animated.as_slice();
    for (i, cmd) in list.cmds.iter().enumerate() {
        let now;
        let cmd = if tied.first().is_some_and(|&(c, _)| c as usize == i) {
            let count = tied.partition_point(|&(c, _)| c as usize == i);
            let (bindings, rest) = tied.split_at(count);
            tied = rest;
            now = crate::paint::animated_tracks(cmd, &list.tracks, bindings, list.time);
            &now
        } else {
            cmd
        };
        match cmd {
            Cmd::Host { node, shape } => r.host(*node, shape, &mut |slot| {
                viewport::host_capture(slot, margin, (w, h), host)
            }),
            _ => r.draw(list, i, cmd, engine),
        }
    }
    r.finish();
    let mut image = Image {
        width: w as u32,
        height: h as u32,
        pixels: vec![0; w * h * 4],
    };
    r.store_offset(&mut image, Region::all(w, h), margin);
    image
}

/// A list's size in whole device pixels, at least one each way.
fn list_size(list: &DisplayList) -> (usize, usize) {
    (
        list.size.0.ceil().max(1.0) as usize,
        list.size.1.ceil().max(1.0) as usize,
    )
}

/// Draws display list after display list as [`render`] does, keeping what it drew: a list patched in place since
/// the last ([`crate::paint::patch`]) is drawn again only where what changed was or is now, and the glyphs, path masks
/// and layer memory of one drawing are kept for the next. Each drawing is the same, pixel for pixel, as
/// [`render`]'s of the list.
#[derive(Default)]
pub struct Renderer {
    pub(crate) raster: Raster,
    image: Image,
    view: Option<viewport::View>,
    origin: (f32, f32),
    /// What the host's drawn under the page (see [`Renderer::set_backdrop`]); none is transparent.
    backdrop: Option<Color>,
    /// What the last list was drawn on (its canvas over the backdrop), and at what time.
    canvas: Option<Color>,
    time: f64,
    filter_animation: bool,
    /// The pixels each of the last list's commands drew in, whatever the limit (none for what draws nothing, or
    /// only opens or closes).
    bounds: Vec<Option<Region>>,
    /// The pixels each paints over whole, whatever's under them ([`Raster::cover`]), of those.
    pub(crate) covers: Vec<Option<Region>>,
    /// What of those each border leaves alone ([`Raster::hole`]).
    pub(crate) holes: bare::Holes,
    /// What kinds of commands the last list had ([`kinds::Kinds`]).
    kinds: kinds::Kinds,
    /// The clips, transforms and opacity around each command measured alone ([`kinds::Opened`]).
    around: kinds::Opened,
    /// Whether the groups the workers worked out ([`band::group`]) are right for the list drawn last and where its
    /// commands draw.
    grouped: bool,
    /// Which commands changed, for the drawing under way.
    changed: Vec<bool>,
    /// What's open while finding what changed: whether each open command changed (what it holds changes with it).
    open: Vec<bool>,
    /// Where what changed was and is, to draw again ([`disjoint`]).
    rects: Vec<Region>,
    /// For a list that was spliced, where what it lost was ([`Renderer::render_spliced`]).
    gone: Option<Vec<Region>>,
    /// Where the last drawing wrote the image ([`Renderer::redrawn`]).
    written: Vec<Region>,
    /// The threads big drawings are split across ([`band`]), and the rasters drawing their bands.
    jobs: crate::jobs::Pool,
    workers: band::Workers,
    ahead: ahead::Ahead,
    /// Where each transform put what it holds, the drawing under way's count, and memory for rows of pixels
    /// moved ([`scroll`]).
    placed: Vec<scroll::Placed>,
    drawing: u32,
    spare: Vec<u8>,
    /// The groups open inside a scrolled transform, kept between frames.
    opened: Vec<bool>,
    /// How many drawings were drawn in bands, and how many moved pixels, for the tests.
    #[cfg(test)]
    pub(crate) banded: usize,
    #[cfg(test)]
    pub(crate) scrolled: usize,
    /// How many drawings measured what changed inside what's around it alone ([`kinds::Kinds::plain`]).
    #[cfg(test)]
    pub(crate) plain: usize,
}

/// The most places a drawing keeps apart to draw again; past them, it draws again all they span.
const MOST_APART: usize = 1024;

/// `rects` made into as few as don't overlap and cover them: each two that meet, or nearly do, taken together.
fn disjoint(rects: &mut Vec<Region>) {
    loop {
        rects.order_by_key(|r| r.y0);
        let mut merged = false;
        let mut i = 0;
        while i < rects.len() {
            let mut j = i + 1;
            while j < rects.len() && rects[j].y0 <= rects[i].y1 {
                let (a, b) = (rects[i], rects[j]);
                let union = Region::union(Some(a), Some(b)).expect("two regions");
                // Two that meet, or whose span is hardly bigger than both: one place.
                if a.meets(b) || union.area() <= a.area() + b.area() + 64 {
                    rects[i] = union;
                    rects.swap_remove(j);
                    merged = true;
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
        if !merged {
            return;
        }
    }
}

/// How many glyph and path masks a [`Renderer`] keeps from drawing to drawing before starting over.
const KEPT_MASKS: usize = 8192;

/// How much memory a [`Renderer`]'s glyph masks and fields may take, in bytes: a page's own letters take a few
/// megabytes, and hundreds of them with wide shadows many times that.
const KEPT_BYTES: usize = 128 << 20;

impl Renderer {
    pub fn new() -> Renderer {
        Renderer::default()
    }

    /// Draws each page over `backdrop`, which is transparent at first: where a page and its canvas
    /// ([`DisplayList::canvas`]) are see-through, what's drawn shows the backdrop. A browser's is white.
    pub fn set_backdrop(&mut self, backdrop: Color) -> Change {
        Change::set(&mut self.backdrop, Some(backdrop))
    }

    /// Blends in sRGB, as browsers do and as it does at first, or in linear light. The image is sRGB either way.
    pub fn set_blend(&mut self, space: Blend) -> Change {
        let change = Change::set(&mut self.raster.space, space);
        if change.changed() {
            // The next drawing is drawn whole, as on another canvas.
            self.canvas = None;
        }
        change
    }

    /// Draws only `size` device pixels, with the page pixel `origin` at the top-left corner. Dimensions
    /// are at least one. Scrolling redraws this viewport while retaining glyph and path caches; pixel
    /// storage covers the viewport and any filter input padding, not the entire document.
    ///
    /// # Panics
    /// Panics if either origin coordinate is not finite.
    pub fn set_view(&mut self, size: (u32, u32), origin: (f32, f32)) -> Change {
        assert!(
            origin.0.is_finite() && origin.1.is_finite(),
            "viewport origin must be finite"
        );
        Change::set(&mut self.view, Some(viewport::View { size, origin }))
    }

    /// Returns to drawing the whole list at its own size, starting at page pixel (0, 0).
    pub fn clear_view(&mut self) {
        self.view = None;
    }

    /// Splits big drawings (a whole page, much of one changing) across `jobs`' threads, in bands of rows: rayon's
    /// global pool by default with Ruin's `threads` feature, the calling thread alone otherwise. Each drawing is
    /// the same, pixel for pixel, however it's split.
    pub fn set_jobs(&mut self, jobs: crate::jobs::Pool) -> Change {
        self.jobs = jobs;
        Change::Changed
    }

    /// The last drawing.
    pub fn image(&self) -> &Image {
        &self.image
    }

    /// The parts of [`Renderer::image`] the last drawing wrote, each `(x, y, width, height)` in pixels: the image is
    /// as it was everywhere else. For a host that keeps a copy of it, a texture say, and copies only those. They
    /// don't overlap; there are none when nothing showed a change, and one of the whole image when it was drawn whole.
    pub fn redrawn(&self) -> impl ExactSizeIterator<Item = (u32, u32, u32, u32)> + '_ {
        let of = |r: &Region| (r.x0 as u32, r.y0 as u32, (r.x1 - r.x0) as u32, (r.y1 - r.y0) as u32);
        self.written.iter().map(of)
    }

    /// Draws `list`. `changed` is the commands that changed in place since the list drawn last, which had as many
    /// (a patch's ranges, empty when only the clock moved), or `None` when the list is new: it's drawn whole then,
    /// as it is when its size, viewport origin or canvas color changed.
    pub fn render(
        &mut self,
        list: &DisplayList,
        engine: &mut dyn GlyphSource,
        changed: Option<&[Range<usize>]>,
    ) -> &Image {
        profiling::scope!("ruin draw on CPU");
        let ((w, h), origin) = match self.view {
            Some(view) => ((view.size.0.max(1) as usize, view.size.1.max(1) as usize), view.origin),
            None => (list_size(list), (0.0, 0.0)),
        };
        let base = (self.raster.space).over(list.canvas, self.backdrop.unwrap_or(Color::TRANSPARENT));
        self.kinds.count(list, changed);
        let flat = self.kinds.flat();
        let margin = match self.kinds.any(kinds::FILTERS) {
            true => carried::room(&mut self.raster, list, (w, h), engine),
            false => 0,
        };
        let filter_animation = list.tracks.iter().any(|t| t.property.is_filter());
        // A shrinking animated filter must clear its old extent too. The software reference redraws its
        // retained layers whole; GPU backends keep fixed envelopes and only rewrite filter parameters.
        let same = margin == 0
            && self.origin == origin
            && (self.raster.w, self.raster.h) == (w, h)
            && !filter_animation
            && !self.filter_animation
            && (self.image.width, self.image.height) == (w as u32, h as u32)
            && self.canvas == Some(base)
            && self.bounds.len() == list.cmds.len();
        let r = &mut self.raster;
        let same = same && r.text_fields == list.text_fields;
        if r.text_fields.em != list.text_fields.em {
            r.fields = Arc::default();
        }
        r.text_fields = list.text_fields;
        r.time = list.time;
        r.jobs = Some(self.jobs.clone());
        match self.kinds.any(kinds::PROJECTS) {
            true => r.plan(list),
            false => r.projection_plan.clear(),
        }
        self.drawing = self.drawing.wrapping_add(1);
        let drawing = self.drawing;
        self.written.clear();
        // What transforms move is noted only where they're all drawn as the list has them ([`scroll`]).
        let bandable = !self.kinds.any(kinds::UNBANDABLE);
        if r.glyphs.len() > KEPT_MASKS || r.fields.len() > KEPT_MASKS || r.kept > KEPT_BYTES {
            (r.glyphs, r.fields, r.kept) = Default::default();
        }
        // What's drawn other than in bands may move what's drawn, without working the groups out again.
        let grouped = std::mem::take(&mut self.grouped);
        let gone = self.gone.take();
        let changed = changed.filter(|_| same);
        self.ahead
            .make(&*self.jobs, (r, viewport::page_xf(margin, origin)), list, changed);
        match changed {
            None => {
                self.written.push(Region::all(w, h));
                self.bounds.clear();
                self.bounds.resize(list.cmds.len(), None);
                self.covers.clear();
                self.covers.resize(list.cmds.len(), None);
                self.holes.clear();
                self.placed.clear();
                self.placed.resize(list.cmds.len(), scroll::Placed::default());
                // A big page drawn in bands on several threads, once where each command draws is known.
                if margin == 0 && w * h >= band::LEAST && self.jobs.threads() > 1 && bandable {
                    r.measure(w, h);
                    viewport::set_origin(r, 0, origin);
                    for_each_drawn(list, |i, cmd| {
                        r.touched.set(None);
                        r.draw(list, i, cmd, engine);
                        if draws(cmd) {
                            self.bounds[i] = r.touched.get();
                            self.covers[i] = r.cover(cmd, self.bounds[i]);
                            self.holes.set(i, r.hole(cmd, self.bounds[i]));
                        } else if let (Cmd::PushTransform(_), true) = (cmd, bandable) {
                            scroll::place(&mut self.placed, i, r, drawing);
                        }
                    });
                    r.finish();
                    self.image.width = w as u32;
                    self.image.height = h as u32;
                    // Each pixel is stored, so what was there needn't be cleared.
                    self.image.pixels.resize(w * h * 4, 0);
                    let all = [Region::all(w, h)];
                    let drawing = (base, origin);
                    let (jobs, workers) = (&*self.jobs, &mut self.workers);
                    let bounds = (&self.bounds[..], &self.covers[..], &self.holes);
                    let groups = if flat { band::Groups::None } else { band::Groups::New };
                    if band::draw(jobs, workers, (r, groups), list, bounds, &all, drawing, &mut self.image) {
                        self.grouped = !flat;
                        #[cfg(test)]
                        {
                            self.banded += 1;
                        }
                        return self.drawn(base, origin, list.time, filter_animation);
                    }
                }
                viewport::start_capture(r, w, h, base, margin);
                viewport::set_origin(r, margin, origin);
                for_each_drawn(list, |i, cmd| {
                    if draws(cmd) {
                        r.touched.set(None);
                        r.draw(list, i, cmd, engine);
                        self.bounds[i] = r.touched.get();
                        self.covers[i] = r.cover(cmd, self.bounds[i]);
                        self.holes.set(i, r.hole(cmd, self.bounds[i]));
                    } else {
                        r.draw(list, i, cmd, engine);
                        if let (Cmd::PushTransform(_), true) = (cmd, bandable) {
                            scroll::place(&mut self.placed, i, r, drawing);
                        }
                    }
                });
                r.finish();
                self.image.width = w as u32;
                self.image.height = h as u32;
                self.image.pixels.clear();
                self.image.pixels.resize(w * h * 4, 0);
                r.store_offset(&mut self.image, Region::all(w, h), margin);
            }
            Some(ranges) => {
                self.changed.clear();
                self.changed.resize(list.cmds.len(), false);
                for range in ranges {
                    self.changed[range.clone()].fill(true);
                }
                // What a transition ties is drawn as at the list's time, and effects are drawn at it.
                if list.time != self.time {
                    for &(c, _) in &list.animated {
                        self.changed[c as usize] = true;
                    }
                    if self.kinds.any(kinds::EFFECTS) {
                        for (i, cmd) in list.cmds.iter().enumerate() {
                            if matches!(cmd, Cmd::Effect { .. }) {
                                self.changed[i] = true;
                            }
                        }
                    }
                }
                // Where what changed was and is now: what changed is drawn where nothing shows, to see where it
                // reaches. Only clips and transforms are opened, as only they move or cut what's drawn. What
                // changed inside filters reaches as far again as they do, and what's that far from where it
                // reaches shows there through them. A backdrop that reads where something changed under it
                // changes where it draws.
                // What draws in bands needs none of the page's own pixels (each band has its own), so they're
                // made only for what's drawn otherwise.
                match bandable {
                    true => r.measure(w, h),
                    false => r.start(w, h, base, Region::NONE),
                }
                viewport::set_origin(r, 0, origin);
                self.open.clear();
                let mut inside = 0;
                let mut dirty: Option<Region> = None;
                let (mut filters, mut spread, mut reach) = (Vec::new(), 0.0f32, 0.0f32);
                // Inside a projection drawn into a layer, what's drawn is where its layer has it, not where it
                // shows: a change there may show anywhere. One drawn directly draws where it shows.
                // With backdrops, which read what filters drew and filters read, all they reach adds up.
                let (mut backdrops, mut total) = (false, 0.0f32);
                let mut fading = 0usize;
                // Where each change was and is, apart, while nothing draws into layers: drawn again in those
                // places alone, rather than in all they span.
                self.rects.clear();
                let mut apart = true;
                for &was in gone.iter().flatten() {
                    dirty = Region::union(dirty, Some(was));
                    self.rects.push(was);
                }
                // Nothing nesting but clips, transforms and opacity, none of them changed, each command that changed
                // is measured inside those around it alone, as the walk below would. Where transforms put what they
                // hold is as last noted, so it's this drawing's no more than that one's.
                let plain = !flat && self.kinds.plain(list, &self.changed);
                if plain {
                    self.drawing = self.drawing.wrapping_sub(1);
                    #[cfg(test)]
                    {
                        self.plain += 1;
                    }
                }
                // A transform that moved what it holds by whole pixels: its pixels are moved, not drawn again.
                let mut shift = match bandable && !plain && gone.is_none() {
                    true => scroll::Shift::find(list, &self.changed, (&self.placed, drawing), &mut self.opened),
                    false => None,
                };
                // Nothing opening or closing, each command is measured through the page's transform alone: only
                // those that changed are, in order, as the walk below would. What opens and closes is as it was,
                // so the groups are too, unless what changed draws elsewhere.
                let mut regroup = !grouped;
                if flat || plain {
                    for i in (0..list.cmds.len()).filter(|&i| self.changed[i]) {
                        if plain {
                            self.around.to(i, (list, &self.kinds), r, engine);
                        }
                        let now;
                        let cmd = match drawn_at(list, i) {
                            Some(c) => {
                                now = c;
                                &now
                            }
                            None => &list.cmds[i],
                        };
                        let before = self.bounds[i];
                        r.touched.set(None);
                        r.draw(list, i, cmd, engine);
                        self.bounds[i] = r.touched.get();
                        self.covers[i] = match self.around.fading {
                            0 => r.cover(cmd, self.bounds[i]),
                            _ => None,
                        };
                        self.holes.set(i, r.hole(cmd, self.bounds[i]));
                        regroup |= before != self.bounds[i];
                        dirty = Region::union(Region::union(dirty, before), self.bounds[i]);
                        if self.rects.len() < MOST_APART {
                            self.rects.extend(before);
                            self.rects.extend(self.bounds[i]);
                        }
                    }
                    self.around.close_all(list, r, engine);
                } else {
                    regroup = true;
                    for_each_drawn(list, |i, cmd| {
                        let changed = self.changed[i] || inside > 0;
                        apart &= !matches!(
                            cmd,
                            Cmd::PushLayer { .. }
                                | Cmd::PushMask { .. }
                                | Cmd::MaskContent
                                | Cmd::PushFilter(_)
                                | Cmd::PushProjection(_)
                                | Cmd::Backdrop { .. }
                        );
                        match cmd {
                            Cmd::PushClip(_) | Cmd::PushClipPath(_) | Cmd::PushTransform(_) => {
                                r.draw(list, i, cmd, engine);
                            }
                            Cmd::PopClip | Cmd::PopTransform => r.draw(list, i, cmd, engine),
                            Cmd::PushFilter(steps) => {
                                let by = crate::paint::scaled_filter_reach(steps, r.xf().scale);
                                filters.push(by);
                                spread += by;
                                reach = reach.max(spread);
                                total += by;
                            }
                            Cmd::PopFilter => spread -= filters.pop().unwrap_or(0.0),
                            // What's faded paints over nothing whole.
                            Cmd::PushOpacity { .. } => fading += 1,
                            Cmd::PopOpacity => fading = fading.saturating_sub(1),
                            Cmd::PushProjection(_) if r.next_projection_layered() => r.skip_projection(),
                            Cmd::PushProjection(_) | Cmd::PopProjection => r.draw(list, i, cmd, engine),
                            _ => {}
                        }
                        let grow = |b: Option<Region>| b.map(|b| if spread > 0.0 { b.grown(spread, w, h) } else { b });
                        if let Cmd::Backdrop { steps, .. } = cmd {
                            let by = crate::paint::scaled_filter_reach(steps, r.xf().scale);
                            (backdrops, total) = (true, total + spread + by);
                            if !changed
                                && let (Some(d), Some(b)) = (dirty, self.bounds[i])
                                && b.grown(by, w, h).meets(d)
                            {
                                dirty = Region::union(dirty, grow(Some(b)));
                            }
                        }
                        // What drew and now draws nothing (opens or closes, say): where it drew is drawn again.
                        if self.changed[i]
                            && !draws(cmd)
                            && let Some(b) = self.bounds[i].take()
                        {
                            dirty = Region::union(dirty, grow(Some(b)));
                            self.covers[i] = None;
                            self.holes.set(i, None);
                            if apart && self.rects.len() < MOST_APART {
                                self.rects.push(b);
                            }
                        }
                        if opens(cmd) || closes(cmd) {
                            if shift
                                .as_mut()
                                .is_some_and(|s| !s.note(i, cmd, self.changed[i], r, &self.placed))
                                && let Some(s) = shift.take()
                            {
                                self.opened = s.recycle();
                            }
                            if let (Cmd::PushTransform(_), true) = (cmd, bandable) {
                                scroll::place(&mut self.placed, i, r, drawing);
                            }
                        }
                        if opens(cmd) {
                            self.open.push(changed);
                            inside += usize::from(changed);
                        } else if closes(cmd) {
                            if self.open.pop() == Some(true) {
                                inside -= 1;
                            }
                        } else if changed && draws(cmd) && r.layered_open > 0 {
                            dirty = Some(Region::all(w, h));
                            self.covers[i] = None;
                            self.holes.set(i, None);
                        } else if changed && draws(cmd) {
                            dirty = Region::union(dirty, grow(self.bounds[i]));
                            let before = self.bounds[i];
                            r.touched.set(None);
                            r.draw(list, i, cmd, engine);
                            self.bounds[i] = r.touched.get();
                            self.covers[i] = match fading {
                                0 => r.cover(cmd, self.bounds[i]),
                                _ => None,
                            };
                            self.holes.set(i, r.hole(cmd, self.bounds[i]));
                            dirty = Region::union(dirty, grow(self.bounds[i]));
                            let after = self.bounds[i];
                            let moves = (shift.as_mut())
                                .is_some_and(|s| s.moves(i, cmd, self.changed[i], &r.xf(), [before, after]));
                            if apart && self.rects.len() < MOST_APART && !moves {
                                self.rects.extend(before);
                                self.rects.extend(after);
                                // Where its pixels are moved to.
                                self.rects.extend(before.and_then(|b| shift.as_ref()?.moved(b)));
                            }
                        }
                    });
                }
                r.finish();
                // Nothing that opens or closes changed, nor where anything draws: the groups are still right.
                self.grouped = !flat && !regroup;
                if backdrops {
                    reach = reach.max(total);
                }
                // Then all that reaches there, drawn there (and as far around as filters reach, which they
                // read).
                apart &= reach == 0.0 && self.rects.len() < MOST_APART;
                let moving = match (apart, &shift) {
                    (true, Some(shift)) => shift.finish(list, (&self.bounds, &self.covers), &mut self.rects),
                    _ => None,
                };
                if let Some(shift) = shift {
                    self.opened = shift.recycle();
                }
                apart &= self.rects.len() < MOST_APART;
                if apart && dirty.is_some() {
                    if let Some((to, d)) = moving {
                        let jobs: &dyn crate::jobs::Jobs = &*self.jobs;
                        scroll::shift(jobs, &mut self.image, to, d, &mut self.spare);
                        #[cfg(test)]
                        {
                            self.scrolled += 1;
                        }
                    }
                    disjoint(&mut self.rects);
                    self.written.extend(self.rects.iter().filter(|r| r.area() > 0));
                    if let Some((to, _)) = moving {
                        self.written.push(to);
                        disjoint(&mut self.written);
                    }
                    // Much to draw again is drawn in bands on several threads; a little, on this one, in pieces
                    // of their own, which stay in the cache as they're drawn, rather than in the page's pixels.
                    let area: usize = self.rects.iter().map(|r| r.area()).sum();
                    let threaded = area >= band::LEAST && self.jobs.threads() > 1;
                    let jobs: &dyn crate::jobs::Jobs = if threaded { &*self.jobs } else { &crate::jobs::Serial };
                    let groups = match (flat, regroup) {
                        (true, _) => band::Groups::None,
                        (false, true) => band::Groups::New,
                        (false, false) => band::Groups::Kept,
                    };
                    if bandable
                        && band::draw(
                            jobs,
                            &mut self.workers,
                            (r, groups),
                            list,
                            (&self.bounds, &self.covers, &self.holes),
                            &self.rects,
                            (base, origin),
                            &mut self.image,
                        )
                    {
                        self.grouped = !flat;
                        #[cfg(test)]
                        {
                            self.banded += usize::from(threaded);
                        }
                        return self.drawn(base, origin, list.time, filter_animation);
                    }
                    r.start(w, h, base, Region::NONE);
                    viewport::set_origin(r, 0, origin);
                    for &rect in &self.rects {
                        if !covers_first(list, r, rect) {
                            r.clear(rect, base);
                        }
                    }
                    let rects = &self.rects;
                    for_each_drawn(list, |i, cmd| {
                        if !draws(cmd) {
                            r.draw(list, i, cmd, engine);
                            return;
                        }
                        let Some(b) = self.bounds[i] else { return };
                        for &rect in rects {
                            if b.meets(rect) {
                                r.limit = rect;
                                r.draw(list, i, cmd, engine);
                            }
                        }
                    });
                    r.finish();
                    for &rect in &self.rects {
                        r.store(&mut self.image, rect);
                    }
                } else if let Some(dirty) = dirty {
                    let around = if reach > 0.0 { dirty.grown(reach, w, h) } else { dirty };
                    r.start(w, h, base, around);
                    viewport::set_origin(r, 0, origin);
                    for_each_drawn(list, |i, cmd| {
                        if !draws(cmd) || r.layered_open > 0 || self.bounds[i].is_some_and(|b| b.meets(around)) {
                            r.draw(list, i, cmd, engine);
                        }
                    });
                    r.finish();
                    r.store(&mut self.image, dirty);
                    self.written.push(dirty);
                }
            }
        }
        self.drawn(base, origin, list.time, filter_animation)
    }

    /// Notes what the drawing just made was drawn with, and returns it.
    fn drawn(&mut self, base: Color, origin: (f32, f32), time: f64, filter_animation: bool) -> &Image {
        self.canvas = Some(base);
        self.origin = origin;
        self.time = time;
        self.filter_animation = filter_animation;
        &self.image
    }
}

/// Calls `f` with each of `list`'s commands, as it's drawn at the list's time.
fn for_each_drawn(list: &DisplayList, mut f: impl FnMut(usize, &Cmd)) {
    let mut tied = list.animated.as_slice();
    for (i, cmd) in list.cmds.iter().enumerate() {
        if tied.first().is_some_and(|&(c, _)| c as usize == i) {
            let count = tied.partition_point(|&(c, _)| c as usize == i);
            let (bindings, rest) = tied.split_at(count);
            tied = rest;
            f(
                i,
                &crate::paint::animated_tracks(cmd, &list.tracks, bindings, list.time),
            );
        } else {
            f(i, cmd);
        }
    }
}

/// Command `i` of `list` as it's drawn at the list's time, if a transition ties it ([`for_each_drawn`]'s).
fn drawn_at(list: &DisplayList, i: usize) -> Option<Cmd> {
    let at = list.animated.partition_point(|&(c, _)| (c as usize) < i);
    let count = list.animated[at..].partition_point(|&(c, _)| c as usize == i);
    (count > 0)
        .then(|| crate::paint::animated_tracks(&list.cmds[i], &list.tracks, &list.animated[at..at + count], list.time))
}

/// Whether `list`'s first command paints every pixel of `rect` over, whatever's under it, as `r` (just reset, its
/// origin set) draws it ([`first_cover`]). What was there needn't be cleared.
fn covers_first(list: &DisplayList, r: &Raster, rect: Region) -> bool {
    let some = !r.per_pixel && rect.x0 < rect.x1 && rect.y0 < rect.y1;
    some && first_cover(list, &r.xf(), (r.w, r.h)).is_some_and(|f| f.holds(rect))
}

/// The pixels of a `w` by `h` page that `list`'s first command paints over, whatever's under them, drawn through
/// `xf` (the page's): an opaque box of one color, nothing open or moving with the clock, covering each of them
/// whole, which [`Raster::fill`] fills with its color. A plain rectangle's are the rows and columns [`interior`]
/// finds whole ([`Whole::of`] works them out once).
pub(crate) fn first_cover(list: &DisplayList, xf: &Xf, (w, h): (usize, usize)) -> Option<Region> {
    let Some(Cmd::Fill {
        shape,
        paint: Paint::Solid(c),
        joins,
    }) = list.cmds.first()
    else {
        return None;
    };
    if c.a != 1.0 || *joins != [false; 4] || !shape.is_rect() || list.animated.first().is_some_and(|&(i, _)| i == 0) {
        return None;
    }
    match Whole::of(&ClipShape::Rect(*shape), xf, w, h) {
        Whole::Rect(r) if r.x0 < r.x1 && r.y0 < r.y1 => Some(r),
        _ => None,
    }
}

/// Whether `cmd` draws, rather than opening or closing.
fn draws(cmd: &Cmd) -> bool {
    !opens(cmd) && !closes(cmd) && !matches!(cmd, Cmd::MaskContent)
}

fn opens(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::PushClip(_)
            | Cmd::PushClipPath(_)
            | Cmd::PushLayer { .. }
            | Cmd::PushOpacity { .. }
            | Cmd::PushMask { .. }
            | Cmd::PushFilter(_)
            | Cmd::PushTransform(_)
            | Cmd::PushProjection(_)
    )
}

fn closes(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::PopClip
            | Cmd::PopLayer
            | Cmd::PopOpacity
            | Cmd::PopMask
            | Cmd::PopFilter
            | Cmd::PopTransform
            | Cmd::PopProjection
    )
}

fn to8(v: f32) -> u8 {
    (v * 255.0 + 0.5) as u8
}

/// The premultiplied color of `paint` at `p`, its tile repeated: what a mask draws at a point that's hit.
pub(crate) fn paint_color(paint: &Paint, p: [f32; 2]) -> [f32; 4] {
    paint_at(paint, p[0], p[1], 0.0)
}

/// The premultiplied color gradient `stops` have at `t`.
#[doc(hidden)]
pub fn stops_color(stops: &[Stop], t: f32) -> [f32; 4] {
    sample(stops, t)
}

fn premul(c: Color) -> [f32; 4] {
    [c.r * c.a, c.g * c.a, c.b * c.a, c.a]
}

pub(crate) struct Layer {
    pub(crate) px: Vec<[f32; 4]>,
    /// Where its pixels may not be transparent ([`spare::Memory`]): what's drawn in it is marked as it's drawn.
    pub(crate) written: std::cell::Cell<Option<Region>>,
    opacity: f32,
    /// How it mixes with what's under it ([`Cmd::PushLayer`]'s `blend`).
    blend: BlendMode,
    mask: LayerMask,
    /// A filter's, when it's one ([`Cmd::PushFilter`]).
    filter: Option<Box<filter::FilterLayer>>,
    /// A projection's, when it's one ([`Cmd::PushProjection`]).
    projection: Option<Box<projection::ProjectionLayer>>,
}

/// What a layer is to a mask ([`Cmd::PushMask`]).
pub(crate) enum LayerMask {
    None,
    /// The mask's own drawing.
    Source {
        luminance: bool,
        inverted: bool,
    },
    /// What the mask, drawn earlier, masks.
    Masked {
        px: Vec<[f32; 4]>,
        /// Where the mask's pixels may not be transparent ([`spare::Memory`]).
        written: Option<Region>,
        luminance: bool,
        inverted: bool,
    },
}

/// What of a mask's pixels says how much shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaskBy {
    Alpha,
    Luminance,
}

ruin_css::when!(MaskBy: Luminance else Alpha);

/// How much of what's masked a mask pixel `m` (premultiplied) shows, before it's turned round for an
/// inverted mask. The luminance is CSS Masking's, of the
/// premultiplied sRGB color, so it's times the alpha.
#[inline(always)]
pub fn mask_value(m: [f32; 4], by: MaskBy) -> f32 {
    let v = match by {
        MaskBy::Luminance => 0.2125 * m[0] + 0.7154 * m[1] + 0.0721 * m[2],
        MaskBy::Alpha => m[3],
    };
    v.clamp(0.0, 1.0)
}

/// A glyph's coverage, positioned relative to its origin: `cov` is `w` by `h`, row by row, and its top-left
/// pixel is at (`x`, `y`) from the snapped origin (see [`snap_glyph`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlyphMask {
    pub x: i32,
    pub y: i32,
    pub w: usize,
    pub h: usize,
    pub cov: Vec<f32>,
}

/// Where a glyph whose origin is at (`x`, `y`) is drawn: a whole-pixel origin and a quarter-pixel horizontal
/// offset (0 to 3) to rasterize it at. Every renderer snaps glyphs the same way, so their pixels agree.
#[inline]
pub fn snap_glyph(x: f32, y: f32) -> (f32, f32, u8) {
    let (sx, sub) = snap_glyph_x(x);
    (sx, snap_glyph_y(y), sub)
}

/// [`snap_glyph`] across: the whole-pixel x and the quarter-pixel offset.
#[inline]
pub fn snap_glyph_x(x: f32) -> (f32, u8) {
    // The nearest quarter pixel, counted in quarters: its whole pixels and the quarters past them. Scaling by 4
    // and adding a half are exact for any page coordinate (under 2^21).
    let quarters = floor_i32(x * 4.0 + 0.5);
    ((quarters >> 2) as f32, (quarters & 3) as u8)
}

/// [`snap_glyph`] down: the whole-pixel y, the nearest.
#[inline]
pub fn snap_glyph_y(y: f32) -> f32 {
    floor_px(y + 0.5)
}

/// `floor_px(x) as i32`, with one conversion rather than two.
#[inline]
fn floor_i32(x: f32) -> i32 {
    let t = x as i32;
    if t as f32 > x { t.saturating_sub(1) } else { t }
}

/// `x.floor()` for a page coordinate (well inside `i32`), by a truncating conversion: `floor` is a call into libm
/// where the CPU has no rounding instruction, and every glyph snaps. (Inline: [`snap_glyph`] is, into other crates.)
#[inline]
fn floor_px(x: f32) -> f32 {
    let t = x as i32 as f32;
    if t > x { t - 1.0 } else { t }
}

/// Where the top-left corner of the distance field of a glyph whose origin is `at` ([`field_at`]) goes, drawn `k`
/// pixels a texel.
#[inline]
pub fn field_corner(at: [f32; 2], field: &GlyphField, k: f32) -> [f32; 2] {
    [at[0] + field.x as f32 * k, at[1] + field.y as f32 * k]
}

/// The size, in the run's own pixels to the em, from which text drawn from fields has its baseline where it is, and not on
/// the nearest whole pixel.
const FREE_BASELINE: f32 = 48.0;

/// Whether text is seen as flat on the screen, or in perspective, where it has no pixels of its own to be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Flat,
    InPerspective,
}

/// Where glyph `g`'s origin goes, in a run `size` pixels to the em from `origin` drawn from fields: at its own place, as
/// scaled text moves smoothly. Smaller text has its baseline on a whole pixel, where a mask's is, or the flat edges of
/// its letters would be soft: but not in perspective.
#[inline]
pub fn field_at(origin: [f32; 2], g: &GlyphPos, size: f32, seen: Seen) -> [f32; 2] {
    let y = match size >= FREE_BASELINE || seen == Seen::InPerspective {
        true => origin[1] + g.y,
        false => round_px(origin[1]) + snap_glyph_y(g.y),
    };
    [origin[0] + g.x, y]
}

/// [`snap_glyph`] for a glyph at (`x`, `y`) from a run's `origin`: the origin snaps to the nearest pixel, and the
/// glyph from there. Glyphs keep their spacing to a quarter pixel, and the same run anywhere draws the same
/// pixels, moved, so text that moves (a resize, an animation) doesn't shimmer.
#[inline]
pub fn snap_glyph_at(origin: [f32; 2], x: f32, y: f32) -> (f32, f32, u8) {
    let (sx, sy, sub) = snap_glyph(x, y);
    (sx + round_px(origin[0]), sy + round_px(origin[1]), sub)
}

/// The nearest whole number, the higher of two as near, in a few instructions rather than a math library call (a CPU
/// without SSE4.1 has no instruction to round with): text rounds its origin with it. Halves go one way on both sides of
/// zero, so that a run half a pixel off goes where it would in a box of its own, whose corner it may be left of.
#[inline]
pub fn round_px(x: f32) -> f32 {
    // Past 2^23 every float is whole (and NaN and infinity round to themselves).
    if x.is_nan() || x.abs() >= 8_388_608.0 {
        return x;
    }
    // Truncated toward zero, then the fraction left, which is exact. The step away from zero is worked out
    // without a branch: text's origins fall anywhere in their pixel, so one would be guessed wrong half the time.
    let t = x as i32 as f32;
    let f = x - t;
    let step = f32::from(u8::from(f >= 0.5)) - f32::from(u8::from(f < -0.5));
    // A negative fraction rounds to -0.
    (t + step).copysign(x)
}

#[cfg(test)]
mod tests;
