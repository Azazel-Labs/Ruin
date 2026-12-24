//! Drawing a page in bands of rows, side by side on several threads (or one after another on one, for the
//! band's pixels staying in the cache).
//!
//! Each band's raster draws into pixels of its own, the band's size, reading the glyph and path masks the page's
//! raster drew before (it measured every command first, which draws their masks), and stores its rows straight into
//! the image. A band draws only the commands whose pixels meet it, and what opens and closes around them.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::jobs::Jobs;

use super::bare::{Bares, Holes};
use super::occlusion::Hiding;
use super::*;

/// How many pixels a band has, at most, about: few enough that they stay in a core's cache as each command is drawn
/// over them, and enough that each command is gone through for few bands.
const PIXELS: usize = 64 * 1024;

/// The fewest bands for each thread, about, that what's to draw is cut into, so threads share the work evenly: a
/// few rows to draw are in thinner bands.
const SHARE: usize = 3;

/// How many a band has, about, on one thread: more, as the work needn't be shared, so each command is gone
/// through for fewer bands.
const ALONE: usize = 64 * 1024;

/// The fewest pixels worth drawing in bands on several threads.
pub(super) const LEAST: usize = 32 * 1024;

/// What's to draw spans less than this part of the image (1 in this many) for its bands to look for their commands
/// among those near it all ([`Near::find_in`]): as it spans more, few commands are passed over to pay for that.
const AMONG: usize = 4;

/// Whether a list with `cmd` in it can't be drawn in bands: it draws into a layer, reads what's drawn under it or
/// asks the host, which read and write pixels beyond a band. A list with none such can ([`super::kinds`] counts
/// them).
pub(super) fn unbandable(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::PushLayer { .. }
            | Cmd::PushMask { .. }
            | Cmd::MaskContent
            | Cmd::PushFilter(_)
            | Cmd::PushProjection(_)
            | Cmd::Backdrop { .. }
            | Cmd::Host { .. }
            | Cmd::Effect { .. }
    )
}

/// What a band's raster asks for a glyph's outline: it has none to give, as every glyph's mask was drawn before,
/// and notes that one was asked for.
struct Missing<'a>(&'a AtomicBool);

impl GlyphSource for Missing<'_> {
    fn outline(&mut self, _: FontId, _: u32) -> crate::text::Outline {
        self.0.store(true, Ordering::Relaxed);
        Vec::new().into()
    }

    fn has_color(&self, _: FontId) -> bool {
        self.0.store(true, Ordering::Relaxed);
        false
    }

    fn color_art(&mut self, _: FontId, _: u32, _: [u8; 4]) -> Option<crate::text::ColorArt> {
        self.0.store(true, Ordering::Relaxed);
        None
    }
}

/// A band of rows to draw: the image's rows, the first of them, and which of the places to draw are in it.
struct Band<'a> {
    rows: &'a mut [u8],
    y0: usize,
    pieces: Range<usize>,
}

/// The rasters that draw bands, and what's kept from drawing to drawing to split one into bands.
#[derive(Default)]
pub(super) struct Workers {
    rasters: Vec<Mutex<Worker>>,
    /// The places to draw, each cut to its band, and the bands with places in them: the band's number, and which
    /// places.
    pieces: Vec<Region>,
    bands: Vec<(usize, Range<usize>)>,
    /// For each command that opens, the command that closes it and where the commands between draw, so a band
    /// skips what opens, draws nothing in it and closes, whole.
    groups: Vec<Group>,
    open: Vec<usize>,
    /// Empty masks for the rasters to hold between drawings, so the page's are its own.
    empty: Masks,
    /// Which drawing this is, counted, so what a worker kept from another is known stale ([`Wholes`]).
    drawing: u32,
    /// The commands that may draw in any of the places to draw, which each band finds its own among.
    near: Near,
}

/// A command that opens: the one that closes it, and where the commands between draw.
type Group = (u32, Option<Region>);

/// What [`draw`] knows of a list's groups ([`group`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Groups {
    /// Nothing opens: there are none.
    None,
    /// As worked out for the list drawn last, which nothing that opens or closes changed in, nor where any
    /// command draws.
    Kept,
    /// To work out.
    New,
}

/// A thread's raster, the commands that draw in the band it's drawing ([`Near`]) and the boxes that hide what's
/// under them there ([`Hiding`]).
#[derive(Default)]
struct Worker {
    raster: Raster,
    near: Near,
    hiding: Hiding,
    wholes: Wholes,
    /// Where in a piece boxes show that nothing draws over ([`Bares`]).
    bares: Bares,
}

/// What each clip of a drawing covers whole ([`Whole::of`]), kept by command as a worker's raster opens it in one
/// piece, for the next pieces to open it again without working it out: the drawing it's kept from, the transform it
/// was opened through (the same in every piece, but checked), and what it covers.
#[derive(Default)]
pub(super) struct Wholes(Vec<(u32, Xf, Whole)>);

impl Wholes {
    /// What clip command `i` covers whole, if kept from drawing `drawing` and opened through `xf`.
    pub(super) fn get(&self, i: usize, drawing: u32, xf: &Xf) -> Option<Whole> {
        let &(d, ref x, whole) = self.0.get(i)?;
        (d == drawing && x == xf).then_some(whole)
    }

    /// Keeps what clip command `i`, of `n` commands, opened through `xf` in drawing `drawing`, covers whole.
    pub(super) fn keep(&mut self, (i, n): (usize, usize), drawing: u32, xf: Xf, whole: Whole) {
        if self.0.len() < n {
            self.0.resize(n, (0, Xf::IDENTITY, Whole::Rows));
        }
        self.0[i] = (drawing, xf, whole);
    }
}

/// The commands that may draw in a band, in order: those that draw there, and those that open and close around
/// them, with where after each that opens its group ends. Each piece of the band goes through these alone.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Near {
    pub(super) cmds: Vec<u32>,
    /// For each command that opens, the place in `cmds` after the one that closes it (or the end).
    ends: Vec<u32>,
    open: Vec<usize>,
}

impl Near {
    /// The commands of `list` that may draw in `area`: `bounds` are where each draws, `groups` what [`group`] worked
    /// out.
    pub(super) fn find(&mut self, list: &DisplayList, (bounds, groups): (&[Option<Region>], &[Group]), area: Region) {
        let Near { cmds, ends, open } = self;
        cmds.clear();
        ends.clear();
        open.clear();
        let mut i = 0;
        while let Some(cmd) = list.cmds.get(i) {
            if opens(cmd) {
                // A group that draws nothing here is passed over whole.
                if !groups[i].1.is_some_and(|b| b.meets(area)) {
                    i = groups[i].0 as usize + 1;
                    continue;
                }
                open.push(cmds.len());
            } else if draws(cmd) && !bounds[i].is_some_and(|b| b.meets(area)) {
                i += 1;
                continue;
            }
            cmds.push(i as u32);
            ends.push(0);
            if closes(cmd)
                && let Some(k) = open.pop()
            {
                ends[k] = cmds.len() as u32;
            }
            i += 1;
        }
        // What's never closed runs to the end.
        for k in open.drain(..) {
            ends[k] = cmds.len() as u32;
        }
    }

    /// [`Near::find`] of `area`, among the commands `all` found of an area holding it: the same commands, found
    /// without going through those that draw nowhere near it. A command that opens and was found draws in the area,
    /// so the commands around it do, and were found too; one that was passed over is passed over here as well.
    pub(super) fn find_in(
        &mut self,
        all: &Near,
        list: &DisplayList,
        (bounds, groups): (&[Option<Region>], &[Group]),
        area: Region,
    ) {
        let Near { cmds, ends, open } = self;
        cmds.clear();
        ends.clear();
        open.clear();
        let mut k = 0;
        while let Some(&i) = all.cmds.get(k) {
            let cmd = &list.cmds[i as usize];
            if opens(cmd) {
                if !groups[i as usize].1.is_some_and(|b| b.meets(area)) {
                    k = all.ends[k] as usize;
                    continue;
                }
                open.push(cmds.len());
            } else if draws(cmd) && !bounds[i as usize].is_some_and(|b| b.meets(area)) {
                k += 1;
                continue;
            }
            cmds.push(i);
            ends.push(0);
            if closes(cmd)
                && let Some(o) = open.pop()
            {
                ends[o] = cmds.len() as u32;
            }
            k += 1;
        }
        for o in open.drain(..) {
            ends[o] = cmds.len() as u32;
        }
    }
}

/// A raster's glyph masks, path masks, distance fields and color glyphs.
type Masks = (
    Arc<FastMap<GlyphMaskKey, GlyphMask>>,
    Arc<FastMap<vector::MaskKey, GlyphMask>>,
    Arc<FastMap<(FontId, u32, u32, u32), GlyphField>>,
    Arc<Emojis>,
);

/// Draws `rects` (apart) of `list`, which nothing [`unbandable`] is in, into `image`, in bands on `jobs`' threads, with
/// `page`'s masks; `bounds` are where each command draws. Returns false, having drawn what it could, if a glyph's
/// mask wasn't there to draw from: the page is to be drawn another way then. `covers` are what each command paints
/// over whole ([`Raster::cover`]), and `holes` what each leaves alone ([`Raster::hole`]). `flat` says nothing in
/// `list` opens or closes ([`super::kinds::Kinds::flat`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    jobs: &dyn Jobs,
    workers: &mut Workers,
    (page, known): (&Raster, Groups),
    list: &DisplayList,
    (bounds, covers, holes): (&[Option<Region>], &[Option<Region>], &Holes),
    rects: &[Region],
    (base, origin): (Color, (f32, f32)),
    image: &mut Image,
) -> bool {
    let iw = image.width as usize;
    // On several threads, bands as wide as the image, so even a little to draw is shared among them, and thin
    // enough for each to have a few; on one, as wide as what's drawn, so the fewer bands each go through the page's
    // commands.
    let rows = match jobs.threads() > 1 {
        true => (PIXELS / iw.max(1)).min(rows_each(rects, image.height as usize, jobs.threads() + 1)),
        false => ALONE / widest(rects, iw),
    }
    .clamp(4, 64);
    let Workers {
        rasters,
        pieces,
        bands: places,
        groups,
        open,
        empty,
        drawing,
        near: all,
    } = workers;
    // Never 0, which no worker's kept clips are from.
    *drawing = drawing.wrapping_add(1).max(1);
    let drawing = *drawing;
    // What nothing opens in has no groups, which are looked up only for what opens.
    if known == Groups::New {
        group(list, bounds, groups, open);
    }
    pieces.clear();
    places.clear();
    for k in 0..image.height as usize / rows + 1 {
        let (y0, y1) = (k * rows, ((k + 1) * rows).min(image.height as usize));
        let first = pieces.len();
        pieces.extend(rects.iter().filter(|r| r.y0 < y1 && y0 < r.y1).map(|r| Region {
            y0: r.y0.max(y0),
            y1: r.y1.min(y1),
            ..*r
        }));
        if pieces.len() > first {
            places.push((k, first..pieces.len()));
        }
    }
    let mut bands: Vec<Mutex<Band<'_>>> = Vec::with_capacity(places.len());
    let mut chunks = image.pixels.chunks_mut(rows * iw * 4).enumerate();
    for (k, range) in places.iter() {
        let Some((_, pixels)) = chunks.find(|(i, _)| i == k) else {
            break;
        };
        bands.push(Mutex::new(Band {
            rows: pixels,
            y0: k * rows,
            pieces: range.clone(),
        }));
    }
    let count = (jobs.threads() + 1).min(bands.len()).max(1);
    if rasters.len() < count {
        rasters.resize_with(count, || Mutex::new(Worker::default()));
    }
    for worker in rasters.iter_mut() {
        let r = &mut worker.get_mut().unwrap_or_else(PoisonError::into_inner).raster;
        (r.w, r.h, r.time, r.shared, r.per_pixel) = (page.w, page.h, page.time, true, false);
        r.space = page.space;
        r.glyphs = Arc::clone(&page.glyphs);
        r.paths = Arc::clone(&page.paths);
        r.fields = Arc::clone(&page.fields);
        r.emojis = Arc::clone(&page.emojis);
        if r.layers.is_empty() {
            r.layers.push(Layer {
                px: Vec::new(),
                written: Default::default(),
                opacity: 1.0,
                blend: BlendMode::Normal,
                mask: LayerMask::None,
                filter: None,
                projection: None,
            });
        }
    }
    // When what's to draw is a small part of the image, the commands that may draw anywhere in it, found once for
    // every band to look among; most of the page's are passed over then. Otherwise each band goes through them all.
    let union = rects.iter().fold(None, |a, r| Region::union(a, Some(*r)));
    let among = union.is_some_and(|u| u.area() * AMONG < iw * image.height as usize);
    if among {
        all.find(list, (bounds, groups), union.unwrap_or(Region::NONE));
    }
    let missed = AtomicBool::new(false);
    let (free, pieces, groups, all) = (&*rasters, &*pieces, &*groups, &*all);
    let canvas = page.space.ink(premul(base));
    // What the first command paints over whole, found once for every piece.
    let first = first_cover(list, &origin_xf(origin), (page.w, page.h));
    // A task for each raster, taking the next band to draw until none is left: a thread that's slow to start finds
    // the others drew its share.
    let next = AtomicUsize::new(0);
    jobs.run(count, &|t| {
        let mut worker = free[t].lock().unwrap_or_else(PoisonError::into_inner);
        while let Some(band) = bands.get(next.fetch_add(1, Ordering::Relaxed)) {
            let mut band = band.lock().unwrap_or_else(PoisonError::into_inner);
            draw_band(
                &mut worker,
                &mut band,
                (list, bounds, covers, groups, all, among),
                (pieces, first, holes),
                (drawing, canvas, origin),
                iw,
                &missed,
            );
        }
    });
    // The masks are the page's own again, to keep more in.
    drop(bands);
    for worker in rasters.iter_mut() {
        let r = &mut worker.get_mut().unwrap_or_else(PoisonError::into_inner).raster;
        (r.glyphs, r.paths, r.fields, r.emojis) = empty.clone();
    }
    !missed.load(Ordering::Relaxed)
}

/// Draws `band` with `worker`'s raster: the commands of `list` near its pieces, found among `all`'s if `among`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_band(
    worker: &mut Worker,
    band: &mut Band<'_>,
    (list, bounds, covers, groups, all, among): (
        &DisplayList,
        &[Option<Region>],
        &[Option<Region>],
        &[Group],
        &Near,
        bool,
    ),
    (pieces, first, holes): (&[Region], Option<Region>, &Holes),
    (drawing, canvas, origin): (u32, [f32; 4], (f32, f32)),
    iw: usize,
    missed: &AtomicBool,
) {
    let Worker {
        raster: r,
        near,
        hiding,
        wholes,
        bares,
    } = worker;
    let mut engine = Missing(missed);
    let pieces = &pieces[band.pieces.clone()];
    // Where in the band its pieces are, and the commands that draw there, found once for them all.
    let area = pieces
        .iter()
        .fold(pieces[0], |a, p| Region::union(Some(a), Some(*p)).expect("regions"));
    match among {
        true => near.find_in(all, list, (bounds, groups), area),
        false => near.find(list, (bounds, groups), area),
    }
    hiding.find(&near.cmds, covers, area);
    for &piece in pieces {
        let covered = first.is_some_and(|f| f.holds(piece));
        bares.find(list, (bounds, covers, holes), &near.cmds, piece, (first, r.space));
        draw_piece(
            r,
            list,
            (bounds, groups, near, hiding),
            (wholes, drawing),
            (piece, covered, bares),
            (canvas, origin),
            &mut engine,
        );
        store((&r.layers[0].px, r.space), piece, bares, (band, iw));
    }
}

/// Stores `px`, `piece`'s pixels, which blend as `space` says, into `band`'s rows of an image `iw` wide: those `bares` has as the color of the
/// box that shows there, the rest as [`store_row`] does.
fn store((px, space): (&[[f32; 4]], Blend), piece: Region, bares: &mut Bares, (band, iw): (&mut Band<'_>, usize)) {
    let pw = piece.x1 - piece.x0;
    for y in piece.y0..piece.y1 {
        let src = &px[(y - piece.y0) * pw..(y - piece.y0 + 1) * pw];
        let at = ((y - band.y0) * iw + piece.x0) * 4;
        let dst = &mut band.rows[at..at + pw * 4];
        let mut x = 0;
        for &(a, b, made) in bares.row(y) {
            let (a, b) = (a - piece.x0, b - piece.x0);
            store_row(space, &src[x..a], &mut dst[x * 4..a * 4]);
            for d in dst[a * 4..b * 4].as_chunks_mut::<4>().0 {
                *d = made;
            }
            x = b;
        }
        store_row(space, &src[x..], &mut dst[x * 4..]);
    }
}

/// Works out, into `groups`, for each of `list`'s commands that opens, the one that closes it (the last command if
/// none does) and the union of `bounds` of the commands between; `open` is room for the groups still open.
pub(super) fn group(list: &DisplayList, bounds: &[Option<Region>], groups: &mut Vec<Group>, open: &mut Vec<usize>) {
    let n = list.cmds.len();
    groups.clear();
    groups.resize(n, (0, None));
    open.clear();
    for (i, cmd) in list.cmds.iter().enumerate() {
        if opens(cmd) {
            open.push(i);
        } else if closes(cmd) {
            if let Some(o) = open.pop() {
                groups[o].0 = i as u32;
                if let Some(&outer) = open.last() {
                    groups[outer].1 = Region::union(groups[outer].1, groups[o].1);
                }
            }
        } else if let Some(&o) = open.last() {
            groups[o].1 = Region::union(groups[o].1, bounds[i]);
        }
    }
    // What's never closed runs to the end, with what's in it.
    while let Some(o) = open.pop() {
        groups[o].0 = n as u32 - 1;
        if let Some(&outer) = open.last() {
            groups[outer].1 = Region::union(groups[outer].1, groups[o].1);
        }
    }
}

/// How many pixels wide the most of `rects` (apart) side by side in any row are, about (at least one, at most the
/// image's `iw`): a band of rows drawn on one thread is as tall as fits its pixels in the cache, so a band of narrow
/// pieces is taller.
pub(super) fn widest(rects: &[Region], iw: usize) -> usize {
    // Many places: as wide as the image, rather than comparing each with each.
    if rects.len() > 64 {
        return iw.max(1);
    }
    let beside = |r: &Region| -> usize {
        let rows = |o: &&Region| o.y0 < r.y1 && r.y0 < o.y1;
        rects.iter().filter(rows).map(|o| o.x1 - o.x0).sum()
    };
    rects.iter().map(beside).max().unwrap_or(0).clamp(1, iw.max(1))
}

/// How many rows a band has for each of `tasks` to draw [`SHARE`] bands of `rects`, in an image `ih` tall.
pub(super) fn rows_each(rects: &[Region], ih: usize, tasks: usize) -> usize {
    let tall = rects.iter().map(|r| r.y1 - r.y0).sum::<usize>().min(ih);
    tall / (tasks * SHARE).max(1)
}

/// The page's transform with its pixel `origin` at the top-left corner ([`viewport::set_origin`]'s).
fn origin_xf(origin: (f32, f32)) -> Xf {
    Xf::new([1.0, 0.0, 0.0, 1.0, -origin.0, -origin.1])
}

/// Draws `list` in `piece` alone, into `r`'s own pixels, the piece's size; `bounds` are where each command draws,
/// `groups` what [`group`] worked out, `near` the commands that may draw in the piece's band and `hiding` the boxes
/// that paint over what's under them there: what's all under them isn't drawn, and a box's or border's runs leave
/// out what's under them. `wholes` are what clips cover whole kept from other pieces of drawing `drawing`, and
/// `covered` is whether the first command paints over the piece whole ([`first_cover`]), and `bares` where boxes
/// show that nothing draws over, which they don't draw in: their color is stored there.
#[allow(clippy::too_many_arguments)]
fn draw_piece(
    r: &mut Raster,
    list: &DisplayList,
    (bounds, groups, near, hiding): (&[Option<Region>], &[Group], &Near, &Hiding),
    (wholes, drawing): (&mut Wholes, u32),
    (piece, covered, bares): (Region, bool, &Bares),
    (canvas, origin): ([f32; 4], (f32, f32)),
    engine: &mut dyn GlyphSource,
) {
    (r.left, r.top, r.stride, r.limit) = (piece.x0, piece.y0, piece.x1 - piece.x0, piece);
    r.reset();
    viewport::set_origin(r, 0, origin);
    let px = &mut r.layers[0].px;
    if covered {
        // Painted over whole by the first command: what's there is left.
        px.resize(piece.area(), canvas);
    } else {
        px.clear();
        px.resize(piece.area(), canvas);
    }
    let mut tied = list.animated.as_slice();
    let mut k = 0;
    while let Some(&i) = near.cmds.get(k) {
        let i = i as usize;
        let cmd = &list.cmds[i];
        // What draws nothing here, or only under boxes after it, changes no pixel that shows; nor does a group
        // of such, opened and closed.
        let shows = |b: Option<Region>, after: &[Region]| match b.and_then(|b| b.meet(piece)) {
            Some(b) => !after.iter().any(|h| h.holds(b)),
            None => false,
        };
        let after = hiding.after(k);
        let skip = if opens(cmd) {
            !shows(groups[i].1, hiding.after(near.ends[k] as usize - 1))
        } else {
            draws(cmd) && !shows(bounds[i], after)
        };
        if skip {
            k = if opens(cmd) { near.ends[k] as usize } else { k + 1 };
            continue;
        }
        if matches!(cmd, Cmd::Fill { .. } | Cmd::Border { .. }) {
            r.hidden.clear();
            r.hidden
                .extend(after.iter().copied().filter(|&h| bounds[i].is_some_and(|b| b.meets(h))));
            // Where it shows and nothing draws over it, its color is stored without drawing it.
            r.hidden.extend(bares.of(i));
        }
        let first = tied.partition_point(|&(c, _)| (c as usize) < i);
        tied = &tied[first..];
        let count = tied.partition_point(|&(c, _)| c as usize == i);
        let clip = matches!(cmd, Cmd::PushClip(_));
        if clip {
            r.whole = wholes.get(i, drawing, &r.xf());
        }
        if count > 0 {
            let cmd = crate::paint::animated_tracks(cmd, &list.tracks, &tied[..count], list.time);
            r.cmd(&cmd, &list.glyphs, engine);
        } else {
            r.cmd(cmd, &list.glyphs, engine);
        }
        if clip && let Some(c) = r.clips.last() {
            wholes.keep((i, list.cmds.len()), drawing, c.xf, c.whole);
        }
        r.whole = None;
        r.hidden.clear();
        k += 1;
    }
    r.finish();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few rows to draw, as a hovered button's, are cut into thin bands, a few for each thread; a whole page
    /// into bands of about [`PIXELS`].
    #[test]
    fn bands_are_shared_among_threads() {
        let (iw, ih, tasks) = (2560, 1440, 5);
        let rows = |rects: &[Region]| (PIXELS / iw).min(rows_each(rects, ih, tasks)).clamp(4, 64);
        let button = Region {
            x0: 100,
            y0: 200,
            x1: 400,
            y1: 264,
        };
        let moved = Region {
            y0: 600,
            y1: 664,
            ..button
        };
        assert_eq!(rows(&[button, moved]), 128 / (tasks * SHARE));
        assert_eq!(rows(&[button]), 4, "never thinner than 4 rows");
        assert_eq!(rows(&[Region::all(iw, ih)]), PIXELS / iw);
        assert_eq!(rows_each(&[], ih, tasks), 0);
    }
}
