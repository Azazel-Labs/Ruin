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
//! records or passes may have changed, from the records alone, so a patched core hides what a fresh one does.
//!
//! What an instance shows is what it may draw less what the occluders drawn after it cover, a few rectangles of
//! whole pixels: none, and it's hidden; a few, and enough under the occluders (a page's background around the
//! panels over it), and it's drawn once for each, scissored to it. A scissor only leaves out pixels that an
//! opaque draw later in the pass writes over whole, so the frame is the same.

use super::*;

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
/// occluders for it to be: an instance that shows in more, or saves less, is drawn whole.
const TRIM_PIECES: usize = 16;
const TRIM_SAVES: u64 = 16 * 16;
/// The most instances looked at together, as one rectangle around them all, for whether any is near an occluder.
const QUIET_RUN: u32 = 256;
/// The most rectangles what shows of an instance is cut into on the way: an occluder that would cut it into more
/// is passed over, and what it covers drawn.
const SHOWING_PIECES: usize = 16;

/// What a transform does to what's inside it, as [`RenderCore::drawn_at`] remembers it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Placed {
    Unknown,
    /// Only moves it, this far.
    Moves(f32, f32),
    Other,
}

/// An occluder found: its pass, its item and instance there, and the whole device pixels it covers.
#[derive(Clone, Copy, Debug)]
struct Occluder {
    pass: usize,
    item: usize,
    index: u32,
    covers: [i32; 4],
}

/// Whether instance `i` is opaque wherever its rectangle covers a whole pixel, and big, whatever clips it: what
/// a candidate occluder is, before its clips and its transform are looked at.
fn opaque_rect(hot: &Hot, color: u32, colds: &[Cold], stops: &[StopRecord]) -> bool {
    let [_, _, w, h] = hot.rect;
    if hot.kind & !KIND != 0 || f64::from(w) * f64::from(h) < OCCLUDER_AREA as f64 {
        return false;
    }
    let cold = colds.get(hot.more as usize);
    let plain = |c: &Cold| c.radii.iter().all(|r| r.is_finite()) && c.aux1[0] == 0;
    // Joined sides cover whole the pixels whose centers are inside them (a big path's pieces, path.rs `pieces`).
    let joined = |c: &Cold| c.radii == [0.0; 4] && c.aux1[0] & !(15 * FILL_JOIN_TOP) == 0;
    match hot.kind & KIND {
        FILL => color >> 24 == 255 && cold.is_none_or(|c| plain(c) || joined(c)),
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
    let meets = |a: [i32; 4], b: [i32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    out.clear();
    out.push(d);
    let mut cut = false;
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
/// that meet it, in paint order, so an instance looks only at the few near it.
#[derive(Default)]
struct Cells {
    origin: [i32; 2],
    shift: u32,
    cols: i32,
    rows: i32,
    starts: Vec<u32>,
    list: Vec<u32>,
    /// Which query last took each occluder, so one in many cells is taken once.
    seen: Vec<u32>,
    query: u32,
}

/// The most cells a grid has: about 64 by 64 pixels each over a page 1600 wide and 12,000 tall, so that each lists
/// only the few occluders over it.
const CELLS: i64 = 8192;

impl Cells {
    /// Over `within` (whole pixels), the occluders `mine` (in paint order) meeting it.
    fn build(&mut self, mine: &[Occluder], within: [i32; 4]) {
        let (w, h) = (within[2] - within[0], within[3] - within[1]);
        self.shift = 5;
        let cells = |shift: u32| (i64::from((w.max(1) - 1) >> shift) + 1) * (i64::from((h.max(1) - 1) >> shift) + 1);
        while cells(self.shift) > CELLS {
            self.shift += 1;
        }
        self.origin = [within[0], within[1]];
        self.cols = ((w.max(1) - 1) >> self.shift) + 1;
        self.rows = ((h.max(1) - 1) >> self.shift) + 1;
        let n = (self.cols * self.rows) as usize;
        self.starts.clear();
        self.starts.resize(n + 1, 0);
        // Counted, then laid out, then filled in.
        for pass in 0..2 {
            for (j, o) in mine.iter().enumerate() {
                let Some([c0, r0, c1, r1]) = self.span(o.covers) else {
                    continue;
                };
                for r in r0..=r1 {
                    for c in c0..=c1 {
                        let cell = (r * self.cols + c) as usize;
                        if pass == 0 {
                            self.starts[cell + 1] += 1;
                        } else {
                            let at = self.starts[cell] as usize;
                            self.list[at] = j as u32;
                            self.starts[cell] += 1;
                        }
                    }
                }
            }
            if pass == 0 {
                for cell in 0..n {
                    self.starts[cell + 1] += self.starts[cell];
                }
                self.list.clear();
                self.list.resize(self.starts[n] as usize, 0);
            }
        }
        // Filling moved each start to its cell's end, where the next cell starts.
        for cell in (0..n).rev() {
            self.starts[cell + 1] = self.starts[cell];
        }
        self.starts[0] = 0;
        self.seen.clear();
        self.seen.resize(mine.len(), u32::MAX);
        self.query = 0;
    }

    /// The cells (first and last column and row) rectangle `r` meets, if any.
    fn span(&self, r: [i32; 4]) -> Option<[i32; 4]> {
        let c0 = (r[0] - self.origin[0]).max(0) >> self.shift;
        let r0 = (r[1] - self.origin[1]).max(0) >> self.shift;
        let c1 = ((r[2] - self.origin[0] - 1) >> self.shift).min(self.cols - 1);
        let r1 = ((r[3] - self.origin[1] - 1) >> self.shift).min(self.rows - 1);
        (r[2] > r[0] && r[3] > r[1] && c0 <= c1 && r0 <= r1).then_some([c0, r0, c1, r1])
    }

    /// Into `out`, the occluders (indices into the pass's) from `from` on in paint order that meet rectangle `d`.
    fn near(&mut self, mine: &[Occluder], from: usize, d: [i32; 4], out: &mut Vec<u32>) {
        out.clear();
        let Some([c0, r0, c1, r1]) = self.span(d) else {
            return;
        };
        self.query = self.query.wrapping_add(1);
        let meets = |a: [i32; 4], b: [i32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
        for r in r0..=r1 {
            for c in c0..=c1 {
                let cell = (r * self.cols + c) as usize;
                // Each cell's are in paint order: those drawn before the instance are skipped at once.
                let listed = &self.list[self.starts[cell] as usize..self.starts[cell + 1] as usize];
                let after = listed.partition_point(|&j| (j as usize) < from);
                for &j in &listed[after..] {
                    if self.seen[j as usize] == self.query {
                        continue;
                    }
                    self.seen[j as usize] = self.query;
                    if meets(mine[j as usize].covers, d) {
                        out.push(j);
                    }
                }
            }
        }
        // The biggest first, which cut what shows into the fewest pieces.
        let area = |o: &Occluder| i64::from(o.covers[2] - o.covers[0]) * i64::from(o.covers[3] - o.covers[1]);
        out.sort_unstable_by(|&a, &b| area(&mine[b as usize]).cmp(&area(&mine[a as usize])).then(a.cmp(&b)));
    }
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
            for i in r.start as usize..end {
                if opaque_rect(&self.cpu_hot[i], self.cpu_colors[i], &self.cpu_colds, &self.cpu_stops) {
                    self.occluder_candidates.push(i as u32);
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
        self.find_occluders(writes.iter().chain(&colors).cloned().chain(recolored).chain([added]));
        self.patch_restopped = restopped;
        (self.patch_writes, self.patch_colors) = (writes, colors);
        self.occlude();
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
        // Walked beside the candidates, which are in order, as the ranges recolored are.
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
            && self.patch_colors.iter().cloned().all(as_was)
            && self.patch_restopped.iter().map(|&i| i..i + 1).all(as_was)
            && as_was(0..1);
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
        candidates.sort_unstable();
        candidates.dedup();
        candidates.retain(|&i| {
            let i = i as usize;
            i < self.cpu_hot.len()
                && opaque_rect(&self.cpu_hot[i], self.cpu_colors[i], &self.cpu_colds, &self.cpu_stops)
        });
        if !candidates.is_empty() {
            let mut occluders = self.place_occluders(&candidates);
            // The biggest, a few of them; then in paint order.
            let area = |o: &Occluder| i64::from(o.covers[2] - o.covers[0]) * i64::from(o.covers[3] - o.covers[1]);
            occluders.sort_unstable_by(|a, b| area(b).cmp(&area(a)).then(a.index.cmp(&b.index)));
            occluders.truncate(OCCLUDERS);
            occluders.sort_unstable_by_key(|o| (o.pass, o.item, o.index));
            self.hide_under(&occluders);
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

    /// The candidates that occlude now (their clips plain, no fades, big enough), where they're drawn.
    fn place_occluders(&self, candidates: &[u32]) -> Vec<Occluder> {
        let mut out = Vec::new();
        let mut moving = Vec::new();
        for (p, pass) in self.passes.iter().enumerate() {
            // What's drawn before a backdrop or an effect may be read by it.
            if pass
                .items
                .iter()
                .any(|i| matches!(i, PassItem::Backdrop(_) | PassItem::Effect(_)))
            {
                continue;
            }
            for (k, item) in pass.items.iter().enumerate() {
                let PassItem::Instances(r) = item else {
                    continue;
                };
                let from = candidates.partition_point(|&i| i < r.start);
                for &i in candidates[from..].iter().take_while(|&&i| i < r.end) {
                    if let Some(mut covers) = self.covers(i, &mut moving) {
                        // A view between page pixels shows a pixel at each edge only partly covered.
                        if p == 0 && !whole_origin(self.view) {
                            covers = [covers[0] + 1, covers[1] + 1, covers[2] - 1, covers[3] - 1];
                        }
                        out.push(Occluder {
                            pass: p,
                            item: k,
                            index: i,
                            covers,
                        });
                    }
                }
            }
        }
        out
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
        let covers = [
            x.max(b[0]).ceil(),
            y.max(b[1]).ceil(),
            x1.min(b[2]).floor(),
            y1.min(b[3]).floor(),
        ];
        // Past what an i32 holds (the canvas color reaches far), as far as one does.
        let covers = covers.map(|v| v.clamp(-1e9, 1e9) as i32);
        let area = i64::from(covers[2] - covers[0]).max(0) * i64::from(covers[3] - covers[1]).max(0);
        (area >= OCCLUDER_AREA).then_some(covers)
    }

    /// Hides what `occluders` (in paint order) cover, drawn before them in their passes, and trims what they
    /// cover in part.
    fn hide_under(&mut self, occluders: &[Occluder]) {
        if self.hidden.len() < self.passes.len() {
            self.hidden.resize_with(self.passes.len(), Vec::new);
        }
        if self.trims.len() < self.passes.len() {
            self.trims.resize_with(self.passes.len(), Vec::new);
        }
        let mut scanned = 0;
        let (mut moving, mut placed) = (Vec::new(), Vec::new());
        let (mut showing, mut spare) = (Vec::new(), Vec::new());
        let (mut cells, mut near) = (Cells::default(), Vec::new());
        let mut at = 0;
        while at < occluders.len() {
            let p = occluders[at].pass;
            let end = at + occluders[at..].iter().take_while(|o| o.pass == p).count();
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
            let whole = [
                visible[0].floor().clamp(-1e9, 1e9) as i32,
                visible[1].floor().clamp(-1e9, 1e9) as i32,
                visible[2].ceil().clamp(-1e9, 1e9) as i32,
                visible[3].ceil().clamp(-1e9, 1e9) as i32,
            ];
            cells.build(mine, whole);
            // The first of the pass's occluders drawn after the instance looked at.
            let mut after = 0;
            'items: for (k, item) in self.passes[p].items.iter().enumerate().take(last.item + 1) {
                let PassItem::Instances(r) = item else {
                    continue;
                };
                // Instances to look at one by one, up to here.
                let (mut next, mut loud) = (r.start, r.start);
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
                    if i >= loud {
                        let to = match mine.get(after) {
                            Some(o) if o.item == k => o.index.min(r.end),
                            _ => r.end,
                        };
                        let clear = |d: [i32; 4]| {
                            cells.near(mine, after, d, &mut near);
                            near.is_empty()
                        };
                        match self.quiet_run(i, to, visible, clear, &mut moving, &mut placed) {
                            Ok(end) => {
                                scanned += (end - i) as usize;
                                if scanned > HIDDEN_SCAN {
                                    break 'items;
                                }
                                next = end;
                                continue;
                            }
                            Err(end) => loud = end.max(i + 1),
                        }
                    }
                    next += 1;
                    scanned += 1;
                    if scanned > HIDDEN_SCAN {
                        break 'items;
                    }
                    let Some(d) = self.drawn_at(i, visible, &mut moving, &mut placed) else {
                        continue;
                    };
                    // Under one drawn after it, or what those drawn after it leave showing.
                    cells.near(mine, after, d, &mut near);
                    let over = near.iter().map(|&j| mine[j as usize].covers);
                    let under = over
                        .clone()
                        .any(|c| d[0] >= c[0] && d[1] >= c[1] && d[2] <= c[2] && d[3] <= c[3]);
                    if !under && !shows(d, over, &mut showing, &mut spare) {
                        continue;
                    }
                    if under || showing.is_empty() {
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
                    if showing.len() > TRIM_PIECES || all < left + TRIM_SAVES {
                        continue;
                    }
                    for &[a, b, c, e] in &showing {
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
            hidden.sort_unstable_by_key(|h| h.start);
            trims.sort_by_key(|t| t.0);
            self.hidden[p] = hidden;
            self.trims[p] = trims;
        }
    }

    /// The whole device pixels instance `i` may draw where `visible`, if nothing but a patch moves it (a pixel
    /// wider each way through a transform, which the shader works out in its own arithmetic): `None` when a
    /// transition may move it, or it draws nothing. `moving` remembers which transforms transitions move, and
    /// `placed` which only move, and by how much: most of a page's instances are inside a few.
    fn drawn_at(&self, i: u32, visible: [f32; 4], moving: &mut Vec<u8>, placed: &mut Vec<Placed>) -> Option<[i32; 4]> {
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
            if self.moved_by_clock(k, moving) {
                return None;
            }
            let b = match self.placed(k, placed) {
                Placed::Moves(e, f) => [r[0] + e, r[1] + f, r[2] + e, r[3] + f],
                _ => xf_at(&self.xf_info, k).device_bounds(r),
            };
            r = [b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0];
        }
        let b = intersect(intersect(r, self.cpu_clips[hot.clip as usize].bounds), visible);
        if is_empty(b) || b.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some([
            b[0].floor() as i32,
            b[1].floor() as i32,
            b[2].ceil() as i32,
            b[3].ceil() as i32,
        ])
    }

    /// What transform `k` does, remembered in `placed`.
    fn placed(&self, k: usize, placed: &mut Vec<Placed>) -> Placed {
        if placed.len() < self.xf_info.len() {
            placed.resize(self.xf_info.len(), Placed::Unknown);
        }
        if placed[k] == Placed::Unknown {
            let xf = xf_at(&self.xf_info, k);
            placed[k] = if xf.moves_only() {
                Placed::Moves(xf.fwd[4], xf.fwd[5])
            } else {
                Placed::Other
            };
        }
        placed[k]
    }

    /// The instances from `from` on, before `to`, through the same transform (one that only moves) and in the same
    /// clip, and no shadow: `Ok` and where they end when `clear` says nothing drawn after the first is near
    /// where any of them may draw ([`RenderCore::drawn_at`], which takes in each), or when none draws; `Err` and
    /// where they end when it isn't, or `Err(from)` when there aren't two such.
    fn quiet_run(
        &self,
        from: u32,
        to: u32,
        visible: [f32; 4],
        clear: impl FnOnce([i32; 4]) -> bool,
        moving: &mut Vec<u8>,
        placed: &mut Vec<Placed>,
    ) -> Result<u32, u32> {
        let first = &self.cpu_hot[from as usize];
        let (xform, clip) = (first.transform, first.clip);
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        let mut end = from;
        while end < to.min(from.saturating_add(QUIET_RUN)) {
            let hot = &self.cpu_hot[end as usize];
            if hot.transform != xform || hot.clip != clip || hot.kind & KIND == SHADOW {
                break;
            }
            // Those [`RenderCore::drawn_at`] finds draw nothing are left out: one of another kind, or of no size.
            let [x, y, w, h] = hot.rect;
            if hot.kind & !KIND == 0 && w > 0.0 && h > 0.0 {
                b = [b[0].min(x), b[1].min(y), b[2].max(x + w), b[3].max(y + h)];
            }
            end += 1;
        }
        if end < from + 2 {
            return Err(from);
        }
        let k = xform as usize;
        if k != 0 {
            if self.moved_by_clock(k, moving) {
                return Ok(end);
            }
            let Placed::Moves(e, f) = self.placed(k, placed) else {
                return Err(from);
            };
            b = [b[0] + e - 1.0, b[1] + f - 1.0, b[2] + e + 1.0, b[3] + f + 1.0];
        }
        let b = intersect(intersect(b, self.cpu_clips[clip as usize].bounds), visible);
        if is_empty(b) || b.iter().any(|v| !v.is_finite()) {
            return Ok(end);
        }
        let d = [
            b[0].floor() as i32,
            b[1].floor() as i32,
            b[2].ceil() as i32,
            b[3].ceil() as i32,
        ];
        if clear(d) { Ok(end) } else { Err(end) }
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
