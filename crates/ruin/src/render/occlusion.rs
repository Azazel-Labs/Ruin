//! What opaque rectangles hide: instances drawn before big opaque rectangles, in the same pass, wholly under them,
//! which a backend then leaves out, and those big ones partly under them, which it draws scissored to the rest
//! (see [`RenderCore::draw_items`]).
//!
//! An occluder is a fill (joined sides and all), or a gradient whose stops are all opaque, tiled with no gaps if
//! at all, with no transition of its own or on its transform, no fades and only plain clips ([`PLAIN`]) or
//! rectangles moved the same way around it: it covers each whole pixel inside its rectangle (and a gradient's
//! tile, on an axis it doesn't repeat on) and its clip's bounds with full alpha, so what was there before it
//! doesn't show. Turned, scaled or slanted, it covers the largest level box inside that, a pixel in. With rounded corners, it covers that inside its
//! rectangle less [`CORNER_INSET`] of its biggest radius (and a pixel) on each side: a rounded panel hides the
//! page's background under it. Only ones of a 32 by 32 box or more count, and a grid of cells over each
//! pass gives each instance only the few near it, so finding them costs little: candidates are found when
//! instances are written (a build, a splice, a patch's
//! writes), and checked again each time what's hidden is worked out. What's hidden is worked out again whenever
//! records or passes may have changed, from the records alone, so a patched core hides what a fresh one does. All but
//! on a page of [`MANY`] instances whose occluders hide less than a [`WORTH`]th of it (small cards on a big page): it's
//! drawn whole, and while patches only move those, as each frame of a resize does, or add or take away a few small
//! ones, as a pointer going over buttons that fade does, what's hidden is worked out every second time, then every
//! fourth, up to every sixteenth ([`RenderCore::still_barren`]).
//!
//! An effect or a backdrop may read what its pass has drawn so far, so an occluder hides only what's drawn after the
//! last of those before it: a page's background is left out under a panel drawn before a blurred box, not under one
//! drawn after it.
//!
//! What an instance shows is what it may draw less what the occluders drawn after it cover, a few rectangles of
//! whole pixels: none, and it's hidden; a few, and enough under the occluders (a page's background around the
//! panels over it), and it's drawn once for each, scissored to it. A scissor only leaves out pixels that an
//! opaque draw later in the pass writes over whole, so the frame is the same.

use super::*;
use ruin_css::sort::Sort as _;

/// What of its biggest corner radius a rounded occluder is taken in by on each side, for the rectangle left to
/// be inside its corners' arcs: where the arc meets the diagonal, 1 - 1/sqrt(2) of the radius in on each axis.
const CORNER_INSET: f32 = 1.0 - std::f32::consts::FRAC_1_SQRT_2;

/// The fewest device pixels an occluder covers.
const OCCLUDER_AREA: i64 = 32 * 32;
/// The most occluders kept, the biggest: past those, a page's many small ones cover little.
const OCCLUDERS: usize = 1024;
/// The most instances looked at, in all, for whether an occluder hides them.
const HIDDEN_SCAN: usize = 1 << 16;
/// The most rectangles an instance partly hidden is drawn in, each a draw, and the fewest fragments under the
/// occluders for each of them: an instance that shows in more, or saves less, is drawn whole. Each draw takes the
/// processor time to record, which a few pixels less for the GPU don't make up for. Timed with an RTX 2080 Ti, a
/// quarter of this added about twice the recording time to the hero example, and twice this drew the dashboard and
/// players examples 4 to 5% slower.
const TRIM_PIECES: usize = 16;
const TRIM_SAVES: u64 = 64 * 64;
/// The fewest instances on a page where looking for what's hidden costs enough to leave out while it finds little, the
/// least of the page's fragments (one in this many) that isn't little, and the most times in a row it's left out.
const MANY: usize = 4096;
const WORTH: f64 = 16.0;
const REST: u8 = 15;
/// The most instances looked at together, as one rectangle around them all, for whether any is near an occluder.
const QUIET_RUN: u32 = 256;
/// The most rectangles what shows of an instance is cut into on the way: an occluder that would cut it into more
/// is passed over, and what it covers drawn.
const SHOWING_PIECES: usize = 16;
/// The most occluders passed over so: they come the biggest first, and those after cover less yet.
const PASSED_OVER: usize = 64;

/// What a transform does to what's inside it, as [`RenderCore::drawn_at`] remembers it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Placed {
    Unknown,
    /// A transition may move it ([`RenderCore::moved_by_clock`]).
    ByClock,
    /// Only moves it, this far.
    Moves(f32, f32),
    Other,
}

/// What [`RenderCore::quiet_run`] finds of a run of instances, and where it ends.
enum Run {
    /// Nothing drawn after them is near where they draw.
    Quiet(u32),
    /// Something may be near them, who are through more than one transform: each of those is to be looked at.
    Apart(u32),
    /// Something may be near each of them.
    Loud(u32),
}

/// An occluder found: its pass, the first item there that it may hide (the one after the last effect or backdrop
/// before it), its own item and instance, and the whole device pixels it covers.
#[derive(Clone, Copy, Debug)]
struct Occluder {
    pass: usize,
    from: usize,
    item: usize,
    index: u32,
    covers: [i32; 4],
}

/// `v` rounded up to a whole pixel, as `v.ceil()` is, held to what every rectangle here is: within a billion.
/// Several of these run for every instance looked at, and `f32::ceil` is a call where the processor may lack the
/// instruction.
#[inline]
fn up(v: f32) -> i32 {
    let v = v.clamp(-1e9, 1e9);
    let t = v as i32;
    t + i32::from((t as f32) < v)
}

/// [`up`], down.
#[inline]
fn down(v: f32) -> i32 {
    let v = v.clamp(-1e9, 1e9);
    let t = v as i32;
    t - i32::from((t as f32) > v)
}

/// What reaches as far as both `a` and `b` on each side, a side that isn't a number left out of `b`.
#[inline]
fn around(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let greater = |a: f32, b: f32| if b > a { b } else { a };
    [
        greater(a[0], b[0]),
        greater(a[1], b[1]),
        greater(a[2], b[2]),
        greater(a[3], b[3]),
    ]
}

/// Whether rectangle `a` holds all of `b`.
#[inline]
fn holds(a: [i32; 4], b: [i32; 4]) -> bool {
    a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3]
}

/// Whether rectangles `a` and `b` overlap.
#[inline]
fn meets(a: [i32; 4], b: [i32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// What sorts occluder `j`, which covers `r`, by how much it covers, the biggest first, and then by `j`.
#[inline]
fn biggest_first(r: [i32; 4], j: u32) -> u64 {
    let area = i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
    let area = area.clamp(0, i64::from(u32::MAX)) as u32;
    u64::from(!area) << 32 | u64::from(j)
}

/// Sorts `list`, each of its numbers once, with `spare` for what's on the way: what moved was taken out and found again,
/// after what stayed, so it's most often in order already or two runs that are.
pub(super) fn in_order(list: &mut Vec<u32>, spare: &mut Vec<u32>) {
    let run = |list: &[u32]| list.windows(2).position(|w| w[0] > w[1]).map_or(list.len(), |i| i + 1);
    let (a, b) = list.split_at(run(list));
    if !b.is_empty() {
        if run(b) == b.len() {
            spare.clear();
            let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
            while let (Some(&&x), Some(&&y)) = (a.peek(), b.peek()) {
                spare.push(x.min(y));
                if x <= y {
                    a.next();
                } else {
                    b.next();
                }
            }
            spare.extend(a.chain(b));
            std::mem::swap(list, spare);
        } else {
            list.sort_unstable();
        }
    }
    list.dedup();
}

/// Whether instance `i` is opaque wherever its rectangle covers a whole pixel, and big, whatever clips it: what
/// a candidate occluder is, before its clips and its transform are looked at.
fn opaque_rect(hot: &Hot, color: u32, colds: &[Cold], stops: &[StopRecord]) -> bool {
    // Most of a page is glyphs: those are told apart first.
    if !matches!(hot.kind, FILL | LINEAR | RADIAL | CONIC) || (hot.kind == FILL && color >> 24 != 255) {
        return false;
    }
    let [_, _, w, h] = hot.rect;
    if f64::from(w) * f64::from(h) < OCCLUDER_AREA as f64 {
        return false;
    }
    let cold = colds.get(hot.more as usize);
    let plain = |c: &Cold| c.radii.iter().all(|r| r.is_finite()) && c.aux1[0] == 0;
    // Joined sides cover whole the pixels whose centers are inside them (a big path's pieces, path.rs `pieces`).
    let joined = |c: &Cold| c.radii == [0.0; 4] && c.aux1[0] & !(15 * FILL_JOIN_TOP) == 0;
    match hot.kind & KIND {
        FILL => cold.is_none_or(|c| plain(c) || joined(c)),
        LINEAR | RADIAL | CONIC => {
            // Its stops may repeat, a ramp may follow them, and it may be tiled, but with no gaps between tiles:
            // every pixel inside its rectangle (and its tile, on an axis that doesn't repeat) takes a color
            // between two of its stops.
            let shaped = |c: &Cold| {
                let flags = REPEATING | TILED | TILE_X | TILE_Y | GRADIENT_RAMP;
                c.radii.iter().all(|r| r.is_finite()) && c.aux1[0] & !flags == 0
            };
            let Some(c) = cold.filter(|c| hot.more != 0 && shaped(c)) else {
                return false;
            };
            let (at, count) = (c.stops as usize, c.flags as usize);
            count > 0
                && stops
                    .get(at..at + count)
                    .is_some_and(|s| s.iter().all(|s| s.color >> 24 == 255))
        }
        _ => false,
    }
}

/// Whether rectangle `d` (whole pixels: x0, y0, x1, y1) shows past the rectangles `over`, and if so, what of it
/// does into `out`, as few rectangles (none when they cover it all), using `spare`. `false` when they don't
/// overlap it. One that would cut what shows into more than [`SHOWING_PIECES`] is passed over: what's left then
/// shows past the rest, and more besides.
fn shows(
    d: [i32; 4],
    over: impl Iterator<Item = [i32; 4]>,
    out: &mut Vec<[i32; 4]>,
    spare: &mut Vec<[i32; 4]>,
) -> bool {
    out.clear();
    out.push(d);
    let (mut cut, mut passed) = (false, 0);
    for o in over {
        if !out.iter().any(|&r| meets(r, o)) {
            continue;
        }
        cut = true;
        spare.clear();
        for &r in out.iter() {
            if !meets(r, o) {
                spare.push(r);
                continue;
            }
            if spare.len() > SHOWING_PIECES {
                break;
            }
            // Above it and below it the whole width; beside it, between.
            let (top, bottom) = (r[1].max(o[1]), r[3].min(o[3]));
            for piece in [
                [r[0], r[1], r[2], top],
                [r[0], bottom, r[2], r[3]],
                [r[0], top, o[0], bottom],
                [o[2], top, r[2], bottom],
            ] {
                if piece[2] > piece[0] && piece[3] > piece[1] {
                    spare.push(piece);
                }
            }
        }
        if spare.len() > SHOWING_PIECES {
            passed += 1;
            if passed == PASSED_OVER {
                break;
            }
            continue;
        }
        std::mem::swap(out, spare);
        if out.is_empty() {
            break;
        }
    }
    cut
}

/// A pass's occluders by where they cover: a grid of square cells over the pass's target, each listing those
/// that meet it, the last drawn first, so an instance looks only at the few near it that are drawn after it.
#[derive(Default)]
struct Cells {
    origin: [i32; 2],
    shift: u32,
    cols: i32,
    rows: i32,
    /// Each cell's first in `listed` ([`NONE`] for none), and each of those's occluder and the next in its cell.
    first: Vec<u32>,
    listed: Vec<(u32, u32)>,
    /// Which query last took each occluder, so one in many cells is taken once.
    seen: Vec<u32>,
    query: u32,
}

const NONE: u32 = u32::MAX;
/// The most cells a grid has: about 64 by 64 pixels each over a page 1600 wide and 12,000 tall, so that each lists
/// only the few occluders over it.
const CELLS: i64 = 8192;
/// The most cells for each occluder it lists: a page with a panel or two isn't cut into thousands to find them.
const CELLS_EACH: i64 = 16;

// Its functions stay out of `occlude`, which is large and slower with them in it.
impl Cells {
    /// Over `within` (whole pixels), the occluders `mine` (in paint order) meeting it.
    #[inline(never)]
    fn build(&mut self, mine: &[Occluder], within: [i32; 4]) {
        let (w, h) = (within[2] - within[0], within[3] - within[1]);
        self.shift = 5;
        let cells = |shift: u32| (i64::from((w.max(1) - 1) >> shift) + 1) * (i64::from((h.max(1) - 1) >> shift) + 1);
        let most = CELLS.min(CELLS_EACH * mine.len().max(1) as i64);
        while cells(self.shift) > most {
            self.shift += 1;
        }
        self.origin = [within[0], within[1]];
        self.cols = ((w.max(1) - 1) >> self.shift) + 1;
        self.rows = ((h.max(1) - 1) >> self.shift) + 1;
        self.first.clear();
        self.first.resize((self.cols * self.rows) as usize, NONE);
        self.listed.clear();
        for (j, o) in mine.iter().enumerate() {
            let Some([c0, r0, c1, r1]) = self.span(o.covers) else {
                continue;
            };
            for r in r0..=r1 {
                let row = (r * self.cols) as usize;
                for first in &mut self.first[row + c0 as usize..=row + c1 as usize] {
                    self.listed.push((j as u32, *first));
                    *first = self.listed.len() as u32 - 1;
                }
            }
        }
        self.seen.clear();
        self.seen.resize(mine.len(), 0);
        self.query = 0;
    }

    /// The cells (first and last column and row) rectangle `r` meets, if any.
    #[inline]
    fn span(&self, r: [i32; 4]) -> Option<[i32; 4]> {
        let c0 = (r[0] - self.origin[0]).max(0) >> self.shift;
        let r0 = (r[1] - self.origin[1]).max(0) >> self.shift;
        let c1 = ((r[2] - self.origin[0] - 1) >> self.shift).min(self.cols - 1);
        let r1 = ((r[3] - self.origin[1] - 1) >> self.shift).min(self.rows - 1);
        (r[2] > r[0] && r[3] > r[1] && c0 <= c1 && r0 <= r1).then_some([c0, r0, c1, r1])
    }

    /// The occluders (indices into the pass's) listed from `at` on in a cell, from `from` on in paint order.
    #[inline]
    fn listed(&self, mut at: u32, from: usize) -> impl Iterator<Item = u32> + '_ {
        std::iter::from_fn(move || {
            let &(j, next) = self.listed.get(at as usize)?;
            at = next;
            (j as usize >= from).then_some(j)
        })
    }

    /// Whether any occluder from `from` on in paint order meets rectangle `d`.
    #[inline(never)]
    fn any(&self, mine: &[Occluder], from: usize, d: [i32; 4]) -> bool {
        let Some([c0, r0, c1, r1]) = self.span(d) else {
            return false;
        };
        (r0..=r1).any(|r| {
            let row = (r * self.cols) as usize;
            self.first[row + c0 as usize..=row + c1 as usize]
                .iter()
                .any(|&at| self.listed(at, from).any(|j| meets(mine[j as usize].covers, d)))
        })
    }

    /// Into `out`, the occluders from `from` on in paint order that meet rectangle `d`: the biggest first, which
    /// cut what shows into the fewest pieces, each as [`biggest_first`] has it.
    #[inline(never)]
    fn near(&mut self, mine: &[Occluder], from: usize, d: [i32; 4], out: &mut Vec<u64>) {
        out.clear();
        let Some([c0, r0, c1, r1]) = self.span(d) else {
            return;
        };
        self.query += 1;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let mut at = self.first[(r * self.cols + c) as usize];
                while let Some(&(j, next)) = self.listed.get(at as usize)
                    && j as usize >= from
                {
                    at = next;
                    let (seen, covers) = (&mut self.seen[j as usize], mine[j as usize].covers);
                    if *seen != self.query && meets(covers, d) {
                        out.push(biggest_first(covers, j));
                    }
                    *seen = self.query;
                }
            }
        }
        out.sort_unstable();
    }
}

/// What working out what's hidden needs on the way, kept for the next time.
#[derive(Default)]
pub(crate) struct Scratch {
    occluders: Vec<Occluder>,
    sizes: Vec<u64>,
    cells: Cells,
    near: Vec<u64>,
    moving: Vec<u8>,
    placed: Vec<Placed>,
    /// For [`in_order`].
    merged: Vec<u32>,
    showing: Vec<[i32; 4]>,
    spare: Vec<[i32; 4]>,
    /// The candidates that hid little when last looked at, how many times that's left out in a row since, and how
    /// many of those are to come.
    barren: Vec<u32>,
    rest: u8,
    resting: u8,
    /// The fragments left out for what's hidden, near enough: all those of the instances hidden, and those of the
    /// ones drawn in part that aren't drawn.
    saves: u64,
    /// Looks at each instance by itself against every occluder, as the tests do to check the quicker ways.
    #[cfg(test)]
    pub(crate) plainly: bool,
}

impl RenderCore {
    /// Pass `pass`'s items as a backend draws them: [`Pass::items`] without the instances that opaque ones drawn
    /// after them in the pass hide, with those they hide in part drawn scissored to what shows of them
    /// ([`PassItem::Trimmed`]), and with their runs cut where they need another picture's texture
    /// ([`PassItem::Textured`]).
    pub fn draw_items(&self, pass: usize) -> Culled<'_, std::iter::Cloned<std::slice::Iter<'_, PassItem>>> {
        Culled::new(
            self.passes[pass].items.iter().cloned(),
            self.hidden_in(pass),
            self.trims_in(pass),
            Some(self.sources()),
        )
    }

    /// [`RenderCore::draw_items`] with the instances partly hidden drawn whole, for a backend without scissored
    /// draws: no [`PassItem::Trimmed`].
    pub fn whole_draw_items(&self, pass: usize) -> Culled<'_, std::iter::Cloned<std::slice::Iter<'_, PassItem>>> {
        let items = self.passes[pass].items.iter().cloned();
        Culled::new(items, self.hidden_in(pass), &[], Some(self.sources()))
    }

    /// [`Pass::image_batches`] of pass `pass`, without what [`RenderCore::draw_items`] leaves out (the instances
    /// partly hidden drawn whole).
    pub fn image_batches(&self, pass: usize) -> Culled<'_, ImageBatches<'_>> {
        Culled::new(self.passes[pass].image_batches(), self.hidden_in(pass), &[], None)
    }

    /// [`Pass::texture_batches`] of pass `pass`, without what [`RenderCore::draw_items`] leaves out (the instances
    /// partly hidden drawn whole).
    pub fn texture_batches(&self, pass: usize) -> Culled<'_, TextureBatches<'_>> {
        Culled::new(self.passes[pass].texture_batches(), self.hidden_in(pass), &[], None)
    }

    /// The instances of pass `pass` that opaque ones drawn after them hide, in order.
    pub fn hidden(&self, pass: usize) -> &[Range<u32>] {
        self.hidden_in(pass)
    }

    pub(crate) fn hidden_in(&self, pass: usize) -> &[Range<u32>] {
        self.hidden.get(pass).map_or(&[], |h| h.as_slice())
    }

    /// The instances of pass `pass` that opaque ones drawn after them hide in part, in order, each with a
    /// rectangle of what shows of it, in its target's texels (x, y, width, height): one for each rectangle.
    pub fn trimmed(&self, pass: usize) -> &[(u32, [u32; 4])] {
        self.trims_in(pass)
    }

    pub(crate) fn trims_in(&self, pass: usize) -> &[(u32, [u32; 4])] {
        self.trims.get(pass).map_or(&[], |t| t.as_slice())
    }

    /// A trimmed rectangle of pass `pass` (in its target's texels: x, y, width, height) in page pixels.
    pub(crate) fn trim_page(&self, pass: usize, t: [u32; 4]) -> [f32; 4] {
        let ((ox, oy), _) = self.pass_frame(pass);
        let [x, y, w, h] = t.map(|v| v as f32);
        [x + ox, y + oy, x + w + ox, y + h + oy]
    }

    /// Adds the instances in `ranges` that could hide others to the candidates.
    pub(crate) fn find_occluders(&mut self, ranges: impl IntoIterator<Item = Range<u32>>) {
        for r in ranges {
            let end = (r.end as usize).min(self.cpu_hot.len());
            let start = (r.start as usize).min(end);
            let written = self.cpu_hot[start..end].iter().zip(&self.cpu_colors[start..end]);
            for (i, (hot, &color)) in (start as u32..).zip(written) {
                if opaque_rect(hot, color, &self.cpu_colds, &self.cpu_stops) {
                    self.occluder_candidates.push(i);
                }
            }
        }
    }

    /// After a patch or splice that wrote instances `writes` and added those from `added_from` on: finds the
    /// candidates among them, and works out what's hidden again.
    pub(crate) fn occlude_after(&mut self, added_from: usize) {
        let writes = std::mem::take(&mut self.patch_writes);
        let colors = std::mem::take(&mut self.patch_colors);
        let added = added_from as u32..self.cpu_hot.len() as u32;
        // A gradient recolored in place keeps its instance record, but may have turned opaque or translucent.
        let restopped = std::mem::take(&mut self.patch_restopped);
        let recolored = restopped.iter().map(|&i| i..i + 1);
        // Those written are looked at again: left out here, the candidates stay in order when all are.
        let mut written = writes.iter().peekable();
        self.occluder_candidates.retain(|&i| {
            while written.next_if(|r| r.end <= i).is_some() {}
            written.peek().is_none_or(|r| i < r.start)
        });
        self.find_occluders(writes.iter().chain(&colors).cloned().chain(recolored).chain([added]));
        self.patch_restopped = restopped;
        (self.patch_writes, self.patch_colors) = (writes, colors);
        if !self.still_barren() {
            self.occlude();
        }
    }

    /// Whether what's hidden needn't be worked out this time, on a page of many instances whose occluders are those
    /// that hid little when it last was, but for a few small ones: moved a little, they likely hide little now, and
    /// what they do hide is drawn, under them. It's worked out again after a few times, more of them each time it
    /// finds little.
    fn still_barren(&mut self) -> bool {
        in_order(&mut self.occluder_candidates, &mut self.occlusion.merged);
        let resting = self.occlusion.resting;
        let mut moving = std::mem::take(&mut self.occlusion.moving);
        moving.clear();
        let rests = resting > 0
            && self.cpu_hot.len() >= MANY
            && self.little_more(&self.occluder_candidates, &self.occlusion.barren, &mut moving);
        self.occlusion.moving = moving;
        self.occlusion.resting = if rests { resting - 1 } else { 0 };
        rests
    }

    /// Whether `candidates` are `barren`, or some of them, and others that together cover too little of the page to be
    /// worth looking for what they hide (both in order). `moving` is for [`RenderCore::moved_by_clock`].
    fn little_more(&self, candidates: &[u32], barren: &[u32], moving: &mut Vec<u8>) -> bool {
        if candidates == barren {
            return true;
        }
        let mut room = self.root_area() / WORTH;
        let mut b = 0;
        for &i in candidates {
            while barren.get(b).is_some_and(|&j| j < i) {
                b += 1;
            }
            if barren.get(b) != Some(&i)
                && let Some([x0, y0, x1, y1]) = self.covers(i, moving)
            {
                room -= f64::from(x1 - x0) * f64::from(y1 - y0);
                if room <= 0.0 {
                    return false;
                }
            }
        }
        true
    }

    /// The pixels of what the root pass draws.
    fn root_area(&self) -> f64 {
        let [x0, y0, x1, y1] = self.pass_rect(0).map(f64::from);
        (x1 - x0) * (y1 - y0)
    }

    /// After a patch that added instances from `added_from` on: [`RenderCore::occlude_after`], unless it only
    /// recolored what it draws (a theme switched, a button hovered) and left each instance as opaque or as
    /// translucent as it was. What's hidden is worked out from where instances are, their clips, transforms and
    /// shapes, and which are opaque: none of that changed, so what's hidden is as it was.
    pub(crate) fn occlude_patched(&mut self, added_from: usize) {
        let recolored = !self.patch_reshaped
            && added_from == self.cpu_hot.len()
            && self.patch_writes.is_empty()
            && self.patch_colds.is_empty()
            && self.patch_clips.is_empty();
        // Compared with the candidates, which are in order, as the ranges are. One recolored was compared when it was
        // written.
        let candidates = &self.occluder_candidates;
        let opaque = |k: usize| {
            k < self.cpu_hot.len()
                && opaque_rect(&self.cpu_hot[k], self.cpu_colors[k], &self.cpu_colds, &self.cpu_stops)
        };
        let as_was = |mut r: Range<u32>| {
            let mut c = candidates.partition_point(|&j| j < r.start);
            r.all(|i| {
                let was = candidates.get(c) == Some(&i);
                c += usize::from(was);
                opaque(i as usize) == was
            })
        };
        // The canvas's color is the first instance's.
        let same = recolored
            && !self.patch_opacity
            && self.patch_restopped.iter().map(|&i| i..i + 1).all(as_was)
            && as_was(0..1);
        debug_assert!(
            !same || self.patch_colors.iter().cloned().all(as_was),
            "opaque as it was"
        );
        if !same {
            self.occlude_after(added_from);
        }
    }

    /// Works out what's hidden again, as the records and passes are now.
    pub(crate) fn occlude(&mut self) {
        profiling::scope!("ruin occlusion");
        #[cfg(test)]
        {
            self.occlusions += 1;
        }
        for h in &mut self.hidden {
            h.clear();
        }
        for t in &mut self.trims {
            t.clear();
        }
        let mut candidates = std::mem::take(&mut self.occluder_candidates);
        in_order(&mut candidates, &mut self.occlusion.merged);
        candidates.retain(|&i| {
            let i = i as usize;
            i < self.cpu_hot.len()
                && opaque_rect(&self.cpu_hot[i], self.cpu_colors[i], &self.cpu_colds, &self.cpu_stops)
        });
        if !candidates.is_empty() {
            // What's in the box, not the box: taking that would leave a new one in its place.
            let mut scratch = std::mem::take(&mut *self.occlusion);
            self.place_occluders(&candidates, &mut scratch);
            // The biggest, a few of them, still in paint order.
            let Scratch { occluders, sizes, .. } = &mut scratch;
            if occluders.len() > OCCLUDERS {
                sizes.clear();
                sizes.extend(occluders.iter().map(|o| biggest_first(o.covers, o.index)));
                let least = *sizes.select_nth_unstable(OCCLUDERS - 1).1;
                occluders.retain(|o| biggest_first(o.covers, o.index) <= least);
            }
            self.hide_under(&mut scratch);
            if self.cpu_hot.len() < MANY || scratch.saves as f64 * WORTH >= self.root_area() {
                scratch.barren.clear();
                (scratch.rest, scratch.resting) = (0, 0);
            } else {
                // The little there is to leave out is drawn, too: it would have to be found again each time.
                self.hidden.iter_mut().for_each(Vec::clear);
                self.trims.iter_mut().for_each(Vec::clear);
                // As long again as last time, and once more, for the same ones or nearly.
                let same = self.little_more(&candidates, &scratch.barren, &mut scratch.moving);
                scratch.rest = if same { (scratch.rest * 2 + 1).min(REST) } else { 1 };
                scratch.resting = scratch.rest;
                scratch.barren.clone_from(&candidates);
            }
            *self.occlusion = scratch;
        }
        self.occluder_candidates = candidates;
    }

    /// What a root target of `size` may be cleared to in place of drawing the first instance the root pass draws
    /// ([`RenderCore::draw_items`]), and that instance: a fill that covers every pixel of the target with one
    /// opaque color, as an opaque canvas color ([`RenderCore::canvas`]) does, or a page's background over the
    /// whole view, or a box over the whole view that hides what's under it, such as a map's ground over the
    /// page's. Its color is as the instance draws it, each channel a byte. A backend that clears to it and leaves
    /// the instance out (and what it hides) draws the frame it would have drawn, without shading the whole target
    /// once more.
    pub fn root_clear(&self, size: (u32, u32)) -> Option<([f64; 4], u32)> {
        self.passes.first()?;
        let k = match self.draw_items(0).next()? {
            PassItem::Instances(r) | PassItem::Textured(_, r) if !r.is_empty() => r.start,
            PassItem::Trimmed(k, _) => k,
            _ => return None,
        };
        let (i, color) = (k as usize, *self.cpu_colors.get(k as usize)?);
        let hot = self.cpu_hot.get(i)?;
        if hot.kind != FILL || !opaque_rect(hot, color, &self.cpu_colds, &self.cpu_stops) {
            return None;
        }
        let mut covers = self.covers(k, &mut Vec::new())?;
        // A view between page pixels shows a pixel at each edge only partly covered.
        if !whole_origin(self.view) {
            covers = [covers[0] + 1, covers[1] + 1, covers[2] - 1, covers[3] - 1];
        }
        let (ox, oy) = self.view.map_or((0.0, 0.0), |(_, o)| o);
        let [x0, y0] = [ox.floor() as i64, oy.floor() as i64];
        let [x1, y1] = [(ox + size.0 as f32).ceil() as i64, (oy + size.1 as f32).ceil() as i64];
        let c = covers.map(i64::from);
        if c[0] > x0 || c[1] > y0 || c[2] < x1 || c[3] < y1 {
            return None;
        }
        let bytes = color.to_le_bytes();
        Some(([0, 1, 2, 3].map(|c| f64::from(bytes[c]) / 255.0), k))
    }

    /// Into `scratch`, the candidates that occlude now (their clips plain, no fades, big enough), where they're
    /// drawn, in paint order.
    fn place_occluders(&self, candidates: &[u32], scratch: &mut Scratch) {
        let Scratch {
            occluders: out, moving, ..
        } = scratch;
        out.clear();
        moving.clear();
        for (p, pass) in self.passes.iter().enumerate() {
            let mut first = 0;
            for (k, item) in pass.items.iter().enumerate() {
                let r = match item {
                    PassItem::Instances(r) => r,
                    // What's drawn before it may be read by it: what's drawn after it hides none of that.
                    PassItem::Backdrop(_) | PassItem::Effect(_) => {
                        first = k + 1;
                        continue;
                    }
                    _ => continue,
                };
                let from = candidates.partition_point(|&i| i < r.start);
                for &i in candidates[from..].iter().take_while(|&&i| i < r.end) {
                    if let Some(mut covers) = self.covers(i, moving) {
                        // A view between page pixels shows a pixel at each edge only partly covered.
                        if p == 0 && !whole_origin(self.view) {
                            covers = [covers[0] + 1, covers[1] + 1, covers[2] - 1, covers[3] - 1];
                        }
                        out.push(Occluder {
                            pass: p,
                            from: first,
                            item: k,
                            index: i,
                            covers,
                        });
                    }
                }
            }
        }
    }

    /// The whole device pixels candidate `i` covers with full alpha, if its clips are plain or rectangles, nothing
    /// fades it, its transform and theirs only move them, where only a patch moves them, and that's big enough. `moving` is for
    /// [`RenderCore::moved_by_clock`].
    fn covers(&self, i: u32, moving: &mut Vec<u8>) -> Option<[i32; 4]> {
        // In a 3D scene, what's behind it as the page has it shows past it from the side.
        if self.in_world() {
            return None;
        }
        let hot = &self.cpu_hot[i as usize];
        let mut c = hot.clip as usize;
        if self.cpu_clips[c].alpha != 0 {
            return None;
        }
        while c != 0 {
            // Plain, or a rectangle without corners only moved, where only a patch moves it: whole pixels inside
            // its bounds, which hold its rectangle where it's drawn, it covers whole.
            let clip = &self.cpu_clips[c];
            let k = clip.xform as usize;
            let square = clip.flags == 0
                && clip.radii == [0.0; 4]
                && (k == 0 || (moves_only_at(&self.xf_info, k) && !self.moved_by_clock(k, moving)));
            if clip.flags != FADES | PLAIN && !square {
                return None;
            }
            c = clip.parent as usize;
        }
        let [x, y, w, h] = hot.rect;
        // Rounded, what's inside its corners.
        let radius = match self.cpu_colds.get(hot.more as usize) {
            Some(c) if hot.more != 0 => c.radii.iter().fold(0.0f32, |m, &r| m.max(corner::longest(r))),
            _ => 0.0,
        };
        let inset = if radius > 0.0 {
            (radius * CORNER_INSET + 1.0).min(w.min(h) / 2.0)
        } else {
            0.0
        };
        let mut r = [x + inset, y + inset, x + w - inset, y + h - inset];
        // A gradient's tile, on an axis it doesn't repeat on, ends where it does (paint.wgsl `tile_cut`).
        if matches!(hot.kind & KIND, LINEAR | RADIAL | CONIC)
            && let Some(c) = self.cpu_colds.get(hot.more as usize)
            && c.aux1[0] & TILED != 0
        {
            let o = [f32::from_bits(c.aux1[1]), f32::from_bits(c.aux1[2])];
            let e = [o[0] + f32::from_bits(c.aux1[3]), o[1] + c.param];
            if c.aux1[0] & TILE_X == 0 {
                (r[0], r[2]) = (r[0].max(o[0]), r[2].min(e[0]));
            }
            if c.aux1[0] & TILE_Y == 0 {
                (r[1], r[3]) = (r[1].max(o[1]), r[3].min(e[1]));
            }
            if r[2] <= r[0] || r[3] <= r[1] {
                return None;
            }
        }
        let k = hot.transform as usize;
        if k != 0 {
            if self.moved_by_clock(k, moving) {
                return None;
            }
            if moves_only_at(&self.xf_info, k) {
                // Moved, it covers what it covers there: the shader takes the move away from a pixel's place, a
                // hundredth of a pixel from exact at worst, and whole pixels inside stay covered.
                r = device_bounds_at(&self.xf_info, k, r);
            } else {
                // Turned, scaled or slanted, the largest level box inside it, a pixel in for how far the
                // shader's antialiasing reaches in from its turned sides; seen in perspective, nothing.
                let xf = xf_at(&self.xf_info, k);
                if xf.persp.is_some() {
                    return None;
                }
                let b = inscribed(&XformRecord::of(&xf), r);
                r = [b[0] + 1.0, b[1] + 1.0, b[2] - 1.0, b[3] - 1.0];
            }
        }
        let [x, y, x1, y1] = r;
        let b = self.cpu_clips[hot.clip as usize].bounds;
        let covers = [up(x.max(b[0])), up(y.max(b[1])), down(x1.min(b[2])), down(y1.min(b[3]))];
        let area = i64::from(covers[2] - covers[0]).max(0) * i64::from(covers[3] - covers[1]).max(0);
        (area >= OCCLUDER_AREA).then_some(covers)
    }

    /// Hides what the occluders in `scratch` (in paint order) cover, drawn before them in their passes, and trims
    /// what they cover in part.
    fn hide_under(&mut self, scratch: &mut Scratch) {
        #[cfg(test)]
        let plainly = scratch.plainly;
        #[cfg(not(test))]
        let plainly = false;
        let Scratch {
            occluders,
            cells,
            near,
            moving,
            placed,
            showing,
            spare,
            saves,
            ..
        } = scratch;
        *saves = 0;
        placed.clear();
        placed.resize(self.xf_info.len(), Placed::Unknown);
        if self.hidden.len() < self.passes.len() {
            self.hidden.resize_with(self.passes.len(), Vec::new);
        }
        if self.trims.len() < self.passes.len() {
            self.trims.resize_with(self.passes.len(), Vec::new);
        }
        let mut scanned = 0;
        let mut at = 0;
        while at < occluders.len() {
            // Those of a pass, between two that may read what it holds.
            let Occluder { pass: p, from, .. } = occluders[at];
            let together = |o: &&Occluder| (o.pass, o.from) == (p, from);
            let end = at + occluders[at..].iter().take_while(together).count();
            let mine = &occluders[at..end];
            at = end;
            let last = mine[mine.len() - 1];
            let mut hidden = std::mem::take(&mut self.hidden[p]);
            let mut trims = std::mem::take(&mut self.trims[p]);
            // What the pass's target shows: the view, for the root pass.
            let visible = self.pass_rect(p);
            // Page pixels to the target's texels, and the texels the pass draws in.
            let ((ox, oy), _) = self.pass_frame(p);
            let (w, h) = if p == 0 {
                self.pass_frame(0).1
            } else {
                self.passes[p].size()
            };
            let [x0, y0] = if p == 0 { [0, 0] } else { self.passes[p].offset };
            let texels = [x0 as f32, y0 as f32, (x0 + w) as f32, (y0 + h) as f32];
            let whole = [down(visible[0]), down(visible[1]), up(visible[2]), up(visible[3])];
            cells.build(mine, whole);
            // The first of the pass's occluders drawn after the instance looked at.
            let mut after = 0;
            // The last rectangle found that none drawn after it comes near, so none drawn after what's in it does
            // either: a card's, for all that's inside the card.
            let mut open = [0; 4];
            'items: for (k, item) in self.passes[p].items.iter().enumerate().take(last.item + 1).skip(from) {
                let PassItem::Instances(r) = item else {
                    continue;
                };
                // Instances to look at one by one, up to here.
                let (mut next, mut loud) = (r.start, r.start);
                // And up to here, those through each transform apart from the rest.
                let mut apart = r.start;
                while next < r.end {
                    let i = next;
                    if k == last.item && i >= last.index {
                        break 'items;
                    }
                    while after < mine.len() && (mine[after].item, mine[after].index) <= (k, i) {
                        after += 1;
                    }
                    // A run of them up to the next occluder that none drawn after them comes near is passed over
                    // whole: a card's border and text, between its body and the next card's.
                    if i >= loud && !plainly {
                        let to = match mine.get(after) {
                            Some(o) if o.item == k => o.index.min(r.end),
                            _ => r.end,
                        };
                        let clear = |d: [i32; 4]| {
                            if holds(open, d) {
                                return true;
                            }
                            let clear = !cells.any(mine, after, d);
                            if clear {
                                open = d;
                            }
                            clear
                        };
                        match self.quiet_run(i, to, i >= apart, visible, clear, moving, placed) {
                            Run::Quiet(end) => {
                                scanned += (end - i) as usize;
                                if scanned > HIDDEN_SCAN {
                                    break 'items;
                                }
                                next = end;
                                continue;
                            }
                            Run::Apart(end) => {
                                apart = end;
                                continue;
                            }
                            Run::Loud(end) => loud = end.max(i + 1),
                        }
                    }
                    next += 1;
                    scanned += 1;
                    if scanned > HIDDEN_SCAN {
                        break 'items;
                    }
                    let Some(d) = self.drawn_at(i, visible, moving, placed) else {
                        continue;
                    };
                    // Under one drawn after it, or what those drawn after it leave showing.
                    if !plainly && holds(open, d) {
                        continue;
                    }
                    if plainly {
                        near.clear();
                        let late = (after as u32..).zip(&mine[after..]).filter(|(_, o)| meets(o.covers, d));
                        near.extend(late.map(|(j, o)| biggest_first(o.covers, j)));
                        near.sort_unstable();
                    } else {
                        cells.near(mine, after, d, near);
                    }
                    if near.is_empty() {
                        open = d;
                        continue;
                    }
                    let over = near.iter().map(|&j| mine[j as u32 as usize].covers);
                    // Those that may hold all of it are as big, and come first.
                    let least = biggest_first(d, NONE);
                    let under = near
                        .iter()
                        .take_while(|&&j| j <= least)
                        .any(|&j| holds(mine[j as u32 as usize].covers, d));
                    if !under && !shows(d, over, showing, spare) {
                        continue;
                    }
                    if under || showing.is_empty() {
                        *saves += (i64::from(d[2] - d[0]) * i64::from(d[3] - d[1])).max(0) as u64;
                        match hidden.last_mut() {
                            Some(h) if h.end == i => h.end += 1,
                            _ => hidden.push(i..i + 1),
                        }
                        continue;
                    }
                    // Drawn in what shows, when that's few rectangles and saves enough.
                    let page = |r: [i32; 4]| r.map(|v| v as f32);
                    let all = self.fragments_in(i as usize, page(d));
                    let left: u64 = showing.iter().map(|&s| self.fragments_in(i as usize, page(s))).sum();
                    if showing.len() > TRIM_PIECES || all < left + TRIM_SAVES * showing.len() as u64 {
                        continue;
                    }
                    *saves += all - left;
                    for &[a, b, c, e] in showing.iter() {
                        // Whole texels, out to any a pixel of what shows touches.
                        let t = [
                            (a as f32 - ox).floor().max(texels[0]),
                            (b as f32 - oy).floor().max(texels[1]),
                            (c as f32 - ox).ceil().min(texels[2]),
                            (e as f32 - oy).ceil().min(texels[3]),
                        ];
                        if t[2] > t[0] && t[3] > t[1] {
                            trims.push((
                                i,
                                [t[0] as u32, t[1] as u32, (t[2] - t[0]) as u32, (t[3] - t[1]) as u32],
                            ));
                        }
                    }
                }
            }
            // Sorted, for a backend's draws to find them by instance (spliced instances come after the rest);
            // a trimmed instance's rectangles stay in order.
            hidden.order_by_key(|h| h.start);
            trims.order_by_key(|t| t.0);
            self.hidden[p] = hidden;
            self.trims[p] = trims;
        }
    }

    /// The whole device pixels instance `i` may draw where `visible`, if nothing but a patch moves it (a pixel
    /// wider each way through a transform, which the shader works out in its own arithmetic): `None` when a
    /// transition may move it, or it draws nothing. `moving` remembers which transforms transitions move, and
    /// `placed` which only move, and by how much: most of a page's instances are inside a few.
    fn drawn_at(&self, i: u32, visible: [f32; 4], moving: &mut Vec<u8>, placed: &mut [Placed]) -> Option<[i32; 4]> {
        let hot = &self.cpu_hot[i as usize];
        if hot.kind & !KIND != 0 || hot_words(hot).iter().all(|&w| w == 0) {
            return None;
        }
        let [x, y, w, h] = hot.rect;
        let mut r = [x, y, x + w, y + h];
        if hot.kind & KIND == SHADOW {
            let pad = 3.0 * self.cpu_colds.get(hot.more as usize)?.param + 1.0;
            r = [r[0] - pad, r[1] - pad, r[2] + pad, r[3] + pad];
        }
        let k = hot.transform as usize;
        if k != 0 {
            let b = match self.placed(k, moving, placed) {
                Placed::ByClock => return None,
                Placed::Moves(e, f) => [r[0] + e, r[1] + f, r[2] + e, r[3] + f],
                _ => xf_at(&self.xf_info, k).device_bounds(r),
            };
            r = [b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0];
        }
        let b = intersect(intersect(r, self.cpu_clips[hot.clip as usize].bounds), visible);
        if is_empty(b) || b.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some([down(b[0]), down(b[1]), up(b[2]), up(b[3])])
    }

    /// What transform `k` does, remembered in `placed`, which has a place for each.
    #[inline]
    fn placed(&self, k: usize, moving: &mut Vec<u8>, placed: &mut [Placed]) -> Placed {
        if placed[k] == Placed::Unknown {
            placed[k] = if self.moved_by_clock(k, moving) {
                Placed::ByClock
            } else {
                let xf = xf_at(&self.xf_info, k);
                if xf.moves_only() {
                    Placed::Moves(xf.fwd[4], xf.fwd[5])
                } else {
                    Placed::Other
                }
            };
        }
        placed[k]
    }

    /// Whether `clear` says that nothing drawn after the first is near where any of a run of instances may draw
    /// ([`RenderCore::drawn_at`], which takes in each): those from `from` on, before `to`, up to a shadow, one in
    /// another clip or one through a transform that does more than move them; with `together`, through as many transforms as they are.
    #[allow(clippy::too_many_arguments)]
    fn quiet_run(
        &self,
        from: u32,
        to: u32,
        together: bool,
        visible: [f32; 4],
        clear: impl FnOnce([i32; 4]) -> bool,
        moving: &mut Vec<u8>,
        placed: &mut [Placed],
    ) -> Run {
        // Glyphs, most of them, and every one on the page: little is done for each.
        let run = &self.cpu_hot[from as usize..to.min(from.saturating_add(QUIET_RUN)) as usize];
        let Some(&Hot { clip, kind, .. }) = run.first() else {
            return Run::Loud(from);
        };
        // The clip and the transform in one word, as an instance has them side by side.
        let inside = |hot: &Hot| u64::from(hot.clip) | u64::from(hot.transform) << 32;
        // Around them all, where they're moved to: how far left, up, right and down they reach, the first two negated, so
        // that each takes the greater.
        let mut all = [f32::NEG_INFINITY; 4];
        let (mut len, mut parts) = (0, 0);
        // The kind the last looked at was of, one that may draw.
        let mut plain = if kind <= KIND { kind } else { GLYPH };
        while let Some(first) = run.get(len)
            && first.clip == clip
            && first.kind & KIND != SHADOW
            && (parts == 0 || together)
        {
            let (part, k) = (inside(first), first.transform as usize);
            let (dx, dy, out, by_clock) = match k {
                0 => (0.0, 0.0, 0.0, false),
                _ => match self.placed(k, moving, placed) {
                    Placed::Moves(e, f) => (e, f, 1.0, false),
                    // None of them is hidden, wherever it draws.
                    Placed::ByClock => (0.0, 0.0, 0.0, true),
                    _ => break,
                },
            };
            // Those through this transform, before it moves them.
            let mut reach = [f32::NEG_INFINITY; 4];
            for hot in &run[len..] {
                if inside(hot) != part {
                    break;
                }
                if hot.kind != plain {
                    if hot.kind & KIND == SHADOW {
                        break;
                    }
                    // One of another kind draws nothing ([`RenderCore::drawn_at`]).
                    if hot.kind > KIND {
                        len += 1;
                        continue;
                    }
                    plain = hot.kind;
                }
                len += 1;
                // Nor does one of no size.
                let [x, y, w, h] = hot.rect;
                if w > 0.0 && h > 0.0 {
                    reach = around(reach, [-x, -y, x + w, y + h]);
                }
            }
            parts += 1;
            if !by_clock {
                let moved = [
                    reach[0] - dx + out,
                    reach[1] - dy + out,
                    reach[2] + dx + out,
                    reach[3] + dy + out,
                ];
                all = around(all, moved);
            }
        }
        if len == 0 {
            return Run::Loud(from);
        }
        let end = from + len as u32;
        let b = intersect([-all[0], -all[1], all[2], all[3]], self.cpu_clips[clip as usize].bounds);
        let b = intersect(b, visible);
        if is_empty(b) || (b.iter().all(|v| v.is_finite()) && clear([down(b[0]), down(b[1]), up(b[2]), up(b[3])])) {
            Run::Quiet(end)
        } else if parts > 1 {
            Run::Apart(end)
        } else {
            Run::Loud(end)
        }
    }

    /// Whether a transition moves transform `k`, or one around it, or one is [`XfInfo::loose`]: the clips inside
    /// are bounded by those around them, not by where they are, so what's inside covers nothing for sure.
    fn moved_by_clock(&self, k: usize, memo: &mut Vec<u8>) -> bool {
        if memo.len() < self.xf_info.len() {
            memo.resize(self.xf_info.len(), 0);
        }
        // 0: not known yet; 1: not moved; 2: moved.
        let mut x = k;
        let mut chain = 0;
        let moved = loop {
            if x == 0 {
                break false;
            }
            match memo[x] {
                1 => break false,
                2 => break true,
                _ => {}
            }
            if self.xf_info[x].moving || self.xf_info[x].loose {
                break true;
            }
            chain += 1;
            x = self.xf_info[x].parent as usize;
        };
        let mut x = k;
        for _ in 0..chain {
            memo[x] = if moved { 2 } else { 1 };
            x = self.xf_info[x].parent as usize;
        }
        moved
    }
}

/// Draw items with the hidden instances left out of their runs, those trimmed drawn alone, scissored, and the runs cut
/// where they need another picture's texture ([`RenderCore::draw_items`]).
pub struct Culled<'a, I> {
    items: I,
    hidden: &'a [Range<u32>],
    trims: &'a [(u32, [u32; 4])],
    /// The next of a trimmed instance's rectangles, when it has more, and what's left of the run it's in.
    piece: Option<usize>,
    rest: Option<Range<u32>>,
    /// What tells which texture an instance needs, when the runs are cut for them.
    sources: Option<Sources<'a>>,
}

impl<'a, I> Culled<'a, I> {
    fn new(items: I, hidden: &'a [Range<u32>], trims: &'a [(u32, [u32; 4])], sources: Option<Sources<'a>>) -> Self {
        Culled {
            items,
            hidden,
            trims,
            piece: None,
            rest: None,
            sources,
        }
    }

    /// The first run of `r` that isn't hidden (or a trimmed instance's first rectangle), and what's left after it.
    fn split(&mut self, mut r: Range<u32>) -> Option<PassItem> {
        loop {
            if r.is_empty() {
                return None;
            }
            // The first hidden run that ends past r's start.
            let k = self.hidden.partition_point(|h| h.end <= r.start);
            let hidden = self.hidden.get(k).filter(|h| h.start < r.end).map(|h| h.start..h.end);
            if let Some(h) = &hidden
                && h.start <= r.start
            {
                r.start = h.end.min(r.end);
                continue;
            }
            // The first trimmed instance in it.
            let t = self.trims.partition_point(|t| t.0 < r.start);
            let trimmed = self.trims.get(t).map(|t| t.0).filter(|&i| i < r.end);
            if trimmed == Some(r.start) {
                self.piece = Some(t + 1);
                self.rest = Some(r.start + 1..r.end);
                return Some(PassItem::Trimmed(r.start, self.trims[t].1));
            }
            let end = hidden
                .map(|h| h.start)
                .into_iter()
                .chain(trimmed)
                .min()
                .unwrap_or(r.end);
            let (item, left) = match &self.sources {
                Some(sources) => sources.cut(r.start..end),
                None => (PassItem::Instances(r.start..end), end..end),
            };
            self.rest = Some(left.start..r.end).filter(|r| !r.is_empty());
            return Some(item);
        }
    }
}

impl<I: Iterator<Item = PassItem>> Iterator for Culled<'_, I> {
    type Item = PassItem;

    fn next(&mut self) -> Option<PassItem> {
        // A trimmed instance's other rectangles.
        if let Some(t) = self.piece.take()
            && let (Some(&(i, rect)), Some(&(was, _))) = (self.trims.get(t), self.trims.get(t.wrapping_sub(1)))
            && i == was
        {
            self.piece = Some(t + 1);
            return Some(PassItem::Trimmed(i, rect));
        }
        if let Some(r) = self.rest.take()
            && let Some(item) = self.split(r)
        {
            return Some(item);
        }
        loop {
            let item = self.items.next()?;
            match item {
                PassItem::Instances(r)
                    if !self.hidden.is_empty() || !self.trims.is_empty() || self.sources.is_some() =>
                {
                    if let Some(item) = self.split(r) {
                        return Some(item);
                    }
                }
                other => return Some(other),
            }
        }
    }
}
