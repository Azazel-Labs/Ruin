//! What of the root target may draw other than at the last look ([`RenderCore::root_damage`]), for a backend that
//! keeps the frame it drew and draws it again only there.
//!
//! Where each instance of the root pass draws is noted (its quad inside its clip's bounds, as overdraw counts it).
//! At a look, an instance whose records were written (see `reuse.rs`) is damage where it was and where it is now;
//! one that follows the clock, or draws a host's texture, where it is; the composite of a layer that changed, where it is. What the core
//! can't place is the whole target: a build, other items or uniforms in the root pass, a view that moved, an atlas
//! upload, the root target cleared to another color, what the host draws there (a canvas, an effect), a
//! backdrop that's drawn again, an instance seen in perspective, and a shadow whose size a transition sets. So are many
//! changes that would cost more to draw again in pieces ([`whole_costs_less`]).

use super::*;
use crate::Change;

/// The most rectangles damage is merged into.
const RECTS: usize = 6;
/// The share of the target past which damage is the whole target: drawing it in pieces costs more.
const MOST: f64 = 0.5;
/// How far past its quad an instance's pixels may reach, in texels: what's drawn at its edges.
const PAD: f32 = 2.0;
/// What copying a texel of the kept frame, or filling one with what's under the page, costs, of what shading one does.
const COPY: f64 = 0.2;
/// What each more run of instances drawn costs, in texels shaded.
const RUN: f64 = 5000.0;
/// How many looks in a row may find that most of the target changed before the next only count what was written, rather
/// than work out where it draws, which takes as long as drawing it. A backend keeps and copies the frames of the first
/// ones too: the first small change after those it draws straight into the target draws all of it once more.
pub(crate) const BUSY: u32 = 4;
/// Every how many looks one works it out all the same, and [`Estimate`]s are made again.
pub(crate) const PROBE: u32 = 16;

/// Where an instance of the root pass draws, in page pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Place {
    /// Not in the root pass, or drawing nothing.
    #[default]
    Nowhere,
    At([f32; 4]),
    /// Somewhere the core can't bound.
    Unknown,
}

/// Whether all of the target costs less than the pieces ([`whole_costs_less`]), kept while about as much changes: finding
/// out looks at every instance, which would cost each frame of a few numbers counting about as much as it saves.
#[derive(Clone, Copy, Debug)]
struct Estimate {
    whole: bool,
    pieces: usize,
    filled: f64,
    frame: ((f32, f32), (u32, u32)),
    /// How many looks have used it.
    looks: u32,
}

impl Estimate {
    /// Whether it still holds for `pieces` in a target at `frame`.
    fn holds(&self, pieces: &[[u32; 4]], frame: ((f32, f32), (u32, u32))) -> bool {
        self.looks < PROBE
            && self.frame == frame
            && self.pieces == pieces.len()
            && (filled(pieces) - self.filled).abs() <= self.filled / 4.0
    }
}

/// What [`RenderCore::root_damage`] keeps between looks.
#[derive(Debug, Default)]
pub(crate) struct RootDamage {
    /// Whether it's worked out ([`RenderCore::set_root_damage`]).
    pub(super) on: bool,
    /// Whether `places` is where the root pass drew at the last look, its items `items` in a target at `frame`.
    placed: bool,
    items: Vec<PassItem>,
    frame: ((f32, f32), (u32, u32)),
    /// By instance, where it drew at the last look, and whether the root pass draws it.
    places: Vec<Place>,
    root: Vec<bool>,
    /// The root pass's instances that follow the clock, in order.
    live: Vec<u32>,
    /// What may have changed at the last look: rectangles of the root target in texels (x, y, width, height), or
    /// `None` for all of it.
    rects: Option<Vec<[u32; 4]>>,
    /// How many looks in a row found that most of the target changed.
    big: u32,
    estimate: Option<Estimate>,
    /// Page rectangles while looking, and by clip record whether one it reads was written (0 when not yet known,
    /// 1 not, 2 written).
    found: Vec<[f32; 4]>,
    clips: Vec<u8>,
}

impl RenderCore {
    /// Works out [`RenderCore::root_damage`] from now on, or stops. A backend that keeps the frame it drew turns it on
    /// before its first look ([`RenderCore::passes_changed`]); the first look's damage is the whole target.
    pub fn set_root_damage(&mut self, on: bool) -> Change {
        let d = &mut self.reuse.damage;
        if d.on == on {
            return Change::Unchanged;
        }
        *d = RootDamage {
            on,
            ..RootDamage::default()
        };
        Change::Changed
    }

    /// What of the root target may draw other than it drew at the last look before this one, as worked out by
    /// the last [`RenderCore::passes_changed`]: rectangles in texels (x, y, width, height), none when nothing
    /// changed, or `None` for all of it (also when that costs less than so many changes one by one, and whenever
    /// [`RenderCore::set_root_damage`] is off). A backend that drew
    /// the whole root pass at that look into a texture it kept may draw it again only inside them, starting each
    /// from what's under the page (its clear color).
    pub fn root_damage(&self) -> Option<&[[u32; 4]]> {
        let d = &self.reuse.damage;
        d.rects.as_deref().filter(|_| d.on)
    }

    /// Of root pass instances `range`, those that may draw inside `piece` of the root target (texels: x, y, width,
    /// height) cut into [`RenderCore::runs`] into `out` (emptied first): what a backend drawing again only
    /// [`RenderCore::root_damage`] draws in each of its rectangles. The rest draw nothing there. Without damage
    /// worked out, all of `range`.
    pub fn root_runs_in(&self, range: Range<u32>, piece: [u32; 4], out: &mut Vec<(Range<u32>, Shading)>) {
        out.clear();
        let mut start = range.start;
        for k in range.clone() {
            if !self.root_meets(k, piece) {
                if start < k {
                    self.runs_onto(start..k, out);
                }
                start = k + 1;
            }
        }
        if start < range.end {
            self.runs_onto(start..range.end, out);
        }
    }

    /// Whether root pass instance `k` may draw inside `piece` of the root target (texels: x, y, width, height), as
    /// [`RenderCore::root_runs_in`] tells: true without damage worked out.
    pub fn root_meets(&self, k: u32, piece: [u32; 4]) -> bool {
        let d = &self.reuse.damage;
        if !d.on || !d.placed || d.rects.is_none() {
            return true;
        }
        // One that follows the clock may draw other than where it did at the last look (a fade that starts).
        if d.live.binary_search(&k).is_ok() {
            return true;
        }
        let b = match d.places.get(k as usize) {
            Some(Place::At(b)) => b,
            Some(Place::Nowhere) => return false,
            _ => return true,
        };
        let (ox, oy) = d.frame.0;
        let [x, y, w, h] = piece.map(|v| v as f32);
        (b[0] - ox - PAD).floor() < x + w
            && (b[2] - ox + PAD).ceil() > x
            && (b[1] - oy - PAD).floor() < y + h
            && (b[3] - oy + PAD).ceil() > y
    }

    /// Drops the root pass's damage worked out at this look for all of the target when a backdrop the root pass
    /// draws isn't kept ([`RenderCore::backdrops_kept`]): drawn again in pieces, its copy would read the frame drawn
    /// before, what's over it included. One that's kept is only composited, which the pieces do.
    pub(super) fn keep_root_damage(&self, r: &mut Reuse) {
        if r.damage.rects.is_none() {
            return;
        }
        let gone = self.passes[0]
            .items
            .iter()
            .any(|item| matches!(*item, PassItem::Backdrop(b) if !r.kept.get(b).is_some_and(|&k| k)));
        if gone {
            r.damage.rects = None;
        }
    }

    /// Works out the root pass's damage at a look, with the passes' changes in `r` (backdrops' too), and whether
    /// the root target is `cleared` to another color than at the last look.
    pub(super) fn look_at_root(&self, r: &mut Reuse, cleared: bool) {
        let mut d = std::mem::take(&mut r.damage);
        let frame = self.pass_frame(0);
        let globals = r.hit(GLOBALS, 0..std::mem::offset_of!(Globals, tracks) as u32);
        let all = r.all || r.atlas || globals || cleared || d.frame != frame;
        let busy = d.big > BUSY;
        // Where instances draw is in page pixels: a view that moves, the atlas or the clear color leave it as it was.
        let again = !d.placed || r.all || d.items != self.passes[0].items;
        let mut small = false;
        d.rects = if busy && (all || !(d.big.is_multiple_of(PROBE) || self.few_written(&mut d.clips, r))) {
            // Where they draw isn't known from here on.
            d.placed = false;
            None
        } else if again {
            self.place_root(&mut d, frame);
            // What they drew before isn't known, but where what changed draws now is.
            small = busy && self.root_changes(&mut d, r, frame).is_some();
            None
        } else {
            self.root_changes(&mut d, r, frame).filter(|_| !all)
        };
        d.frame = frame;
        d.big = if small || d.rects.is_some() {
            0
        } else {
            d.big.saturating_add(1)
        };
        r.damage = d;
    }

    /// How many looks in a row, up to the last, found that most of the root target changed: 0 when the last found a
    /// small change, though [`RenderCore::root_damage`] is still all of it at the first after more than [`BUSY`].
    #[cfg_attr(not(any(feature = "wgpu", feature = "wgpu-30")), allow(dead_code))]
    pub(crate) fn root_mostly_changed(&self) -> u32 {
        self.reuse.damage.big
    }

    /// Whether few enough of the root pass's instances were written, or read a record that was, to look at each.
    fn few_written(&self, clips: &mut Vec<u8>, r: &Reuse) -> bool {
        let few = CELLS * CELLS / 2;
        if only_instances(r) {
            let written = r.by[HOT].iter().chain(&r.by[COLORS]);
            return written.map(|range| range.len()).sum::<usize>() <= few;
        }
        clips.clear();
        clips.resize(self.cpu_clips.len(), 0);
        root_instances(&self.passes[0].items)
            .filter(|&k| (k as usize) < self.cpu_hot.len() && self.reads_written(k as usize, r, clips))
            .nth(few)
            .is_none()
    }

    /// Notes where the root pass's instances draw, its items and frame.
    fn place_root(&self, d: &mut RootDamage, frame: ((f32, f32), (u32, u32))) {
        d.items.clone_from(&self.passes[0].items);
        d.frame = frame;
        d.places.clear();
        d.places.resize(self.cpu_hot.len(), Place::Nowhere);
        d.root.clear();
        d.root.resize(self.cpu_hot.len(), false);
        d.live.clear();
        d.estimate = None;
        // What the core can't follow there, it can't place at a later look either. A backdrop it can, while its
        // passes hold what they drew (see `RenderCore::keep_root_damage`).
        d.placed = !d
            .items
            .iter()
            .any(|item| matches!(item, PassItem::Host(_) | PassItem::Effect(_)));
        for k in root_instances(&d.items) {
            let i = k as usize;
            if i >= self.cpu_hot.len() {
                continue;
            }
            d.root[i] = true;
            d.places[i] = self.place(i);
            if self.follows_clock(i) {
                d.live.push(k);
            }
        }
        d.live.sort_unstable();
        d.live.dedup();
    }

    /// The damage since the last look, in texels, or `None` for all of it.
    fn root_changes(&self, d: &mut RootDamage, r: &Reuse, frame: ((f32, f32), (u32, u32))) -> Option<Vec<[u32; 4]>> {
        let mut found = std::mem::take(&mut d.found);
        found.clear();
        let mut whole = false;
        let mut touch = |d: &mut RootDamage, found: &mut Vec<[f32; 4]>, i: usize| {
            let now = self.place(i);
            for p in [std::mem::replace(&mut d.places[i], now), now] {
                match p {
                    Place::Nowhere => {}
                    Place::At(b) => found.push(b),
                    Place::Unknown => whole = true,
                }
            }
            // Whether it follows the clock may change with its records.
            let live = self.follows_clock(i);
            let k = i as u32;
            match (d.live.binary_search(&k), live) {
                (Err(at), true) => d.live.insert(at, k),
                (Ok(at), false) => _ = d.live.remove(at),
                _ => {}
            }
        };
        // The instances written: by their own records alone, or by any they read.
        if only_instances(r) {
            for range in r.by[HOT].iter().chain(&r.by[COLORS]) {
                let end = (range.end as usize).min(d.root.len());
                for i in range.start as usize..end {
                    if d.root[i] {
                        touch(d, &mut found, i);
                    }
                }
            }
        } else {
            d.clips.clear();
            d.clips.resize(self.cpu_clips.len(), 0);
            let items = std::mem::take(&mut d.items);
            for k in root_instances(&items) {
                let i = k as usize;
                if i < self.cpu_hot.len() && self.reads_written(i, r, &mut d.clips) {
                    touch(d, &mut found, i);
                }
            }
            d.items = items;
        }
        // What follows the clock, where it is now (and was, when it moved).
        let live = std::mem::take(&mut d.live);
        for &k in &live {
            let i = k as usize;
            match self.place(i) {
                Place::Nowhere => {}
                Place::At(b) => found.push(b),
                Place::Unknown => whole = true,
            }
            if let Place::At(b) = d.places[i] {
                found.push(b);
            }
        }
        d.live = live;
        // The composites of layers that changed.
        let changed = |c: usize| r.changed.get(c).is_none_or(|&c| c);
        for item in &d.items {
            let k = match *item {
                PassItem::Layer(c, k) if changed(c) => k,
                PassItem::Masked(c, m, k) if changed(c) || m.is_some_and(changed) => k,
                _ => continue,
            };
            match d.places.get(k as usize) {
                Some(Place::At(b)) => found.push(*b),
                Some(Place::Unknown) => whole = true,
                _ => {}
            }
        }
        // A few changes are drawn again where they are; for many, all of it may cost less.
        let many = found.len() > CELLS * CELLS;
        let rects = (!whole)
            .then(|| texels(&found, frame))
            .flatten()
            .filter(|pieces| !many || !self.estimate(d, pieces, frame));
        d.found = found;
        rects
    }

    /// [`RenderCore::whole_costs_less`], as it was found for about as much while that holds.
    fn estimate(&self, d: &mut RootDamage, pieces: &[[u32; 4]], frame: ((f32, f32), (u32, u32))) -> bool {
        let kept = d.estimate.filter(|e| e.holds(pieces, frame));
        let mut e = kept.unwrap_or_else(|| Estimate {
            whole: self.whole_costs_less(d, pieces, frame),
            pieces: pieces.len(),
            filled: filled(pieces),
            frame,
            looks: 0,
        });
        e.looks += 1;
        d.estimate = Some(e);
        e.whole
    }

    /// Whether the root pass, its instances placed in `d`, costs less drawn whole than again in `pieces`.
    fn whole_costs_less(&self, d: &RootDamage, pieces: &[[u32; 4]], frame: ((f32, f32), (u32, u32))) -> bool {
        // What the target is cleared to isn't drawn either way.
        let cleared = self.root_clear(frame.1).map(|(_, k)| k);
        let boxes = root_instances(&d.items)
            .filter(|&k| Some(k) != cleared)
            .filter_map(|k| match d.places.get(k as usize) {
                Some(Place::At(b)) => Some(*b),
                _ => None,
            });
        whole_costs_less(boxes, pieces, frame)
    }

    /// Where instance `i` draws now.
    fn place(&self, i: usize) -> Place {
        let h = &self.cpu_hot[i];
        if h.transform != 0 && self.xform_record(h.transform).t[3] == PROJECTIVE {
            return Place::Unknown;
        }
        // A transition of a shadow may draw it past the box its records give.
        if h.kind & !KIND != 0 && matches!(h.kind & KIND, SHADOW | INSET) {
            return Place::Unknown;
        }
        self.quad(i).map_or(Place::Nowhere, Place::At)
    }

    /// Whether instance `i` may draw other than it did with no record written: a transition sets it, or a fade around
    /// it, or it draws a texture of the host's.
    fn follows_clock(&self, i: usize) -> bool {
        let h = &self.cpu_hot[i];
        if h.kind & !KIND != 0 || self.draws_host_texture(i as u32) {
            return true;
        }
        let mut k = self.cpu_clips.get(h.clip as usize).map_or(0, |c| c.alpha);
        while k != 0 {
            let Some(c) = self.cpu_clips.get(k as usize) else { break };
            if c.flags >> 16 != 0 {
                return true;
            }
            k = self.cpu_clips.get(c.parent as usize).map_or(0, |c| c.alpha);
        }
        false
    }

    /// Whether a record instance `i` reads was written: its own, its cold record (and the one after, a tile's
    /// gaps), a layer's matrix, its stops, its transform and the one that's relative to, and its clip's.
    fn reads_written(&self, i: usize, r: &Reuse, clips: &mut [u8]) -> bool {
        let one = |k: u32| k..k.saturating_add(1);
        let k = i as u32;
        let h = &self.cpu_hot[i];
        if r.hit(HOT, one(k)) || r.hit(COLORS, one(k)) || self.xform_written(h.transform, r) {
            return true;
        }
        if self.clip_written(h.clip, r, clips) {
            return true;
        }
        let kind = h.kind & KIND;
        if kind == BARE_GLYPH {
            return false;
        }
        if r.hit(COLDS, h.more..h.more.saturating_add(2)) {
            return true;
        }
        let Some(c) = self.cpu_colds.get(h.more as usize) else {
            return false;
        };
        let stops = self.cpu_stops.len() as u32;
        (kind == LAYER && r.hit(COLDS, one(c.stops)))
            || (c.stops < stops && r.hit(STOPS, c.stops..c.stops.saturating_add(c.flags).min(stops)))
    }

    fn xform_written(&self, x: u32, r: &Reuse) -> bool {
        let one = |k: u32| k..k.saturating_add(1);
        if r.hit(XFORMS, one(x)) {
            return true;
        }
        self.cpu_xforms
            .get(x as usize)
            .is_some_and(|f| f.it[3] != 0.0 && r.hit(XFORMS, one(f.it[2].to_bits())))
    }

    /// Whether clip record `clip`, or one it reads (its transform, an exact clip's stops, the clips and fades out
    /// to the page's), was written; noted by clip in `known`.
    fn clip_written(&self, clip: u32, r: &Reuse, known: &mut [u8]) -> bool {
        let k = clip as usize;
        if k == 0 {
            return false;
        }
        match known.get(k) {
            Some(1) | None => return false,
            Some(2) => return true,
            _ => {}
        }
        let c = self.cpu_clips[k];
        let exact = c.flags & FADES == 0 && c.radii[3] == EXACT_CLIP;
        let stops = exact.then(|| {
            let at = c.radii[0] as u32;
            at..at.saturating_add(c.radii[2] as u32)
        });
        // Out to the page, no deeper than a nest of clips goes.
        known[k] = 1;
        let written = r.hit(CLIPS, clip..clip + 1)
            || self.xform_written(c.xform, r)
            || stops.is_some_and(|s| r.hit(STOPS, s))
            || self.clip_written(c.parent, r, known)
            || self.clip_written(c.alpha, r, known);
        known[k] = if written { 2 } else { 1 };
        written
    }
}

/// Whether instances were written by their own records alone, and none of those they share.
fn only_instances(r: &Reuse) -> bool {
    [COLDS, CLIPS, XFORMS, STOPS].iter().all(|&s| r.by[s].is_empty())
}

/// The instances `items` draw.
fn root_instances(items: &[PassItem]) -> impl Iterator<Item = u32> + '_ {
    items.iter().flat_map(|item| match *item {
        PassItem::Instances(ref r) | PassItem::Textured(_, ref r) => r.clone(),
        PassItem::Layer(_, k) | PassItem::Masked(_, _, k) | PassItem::Trimmed(k, _) => k..k + 1,
        PassItem::Host(_) | PassItem::Effect(_) | PassItem::Backdrop(_) => 0..0,
    })
}

/// Whether instances that draw in page rectangles `boxes`, in order, cost less drawn once, straight into a target at
/// `frame`, than again in each of `pieces` (texels) of a kept frame that is then copied there. An estimate: what they
/// shade, what's copied and filled, and the runs that leaving out what's outside a piece cuts them into.
fn whole_costs_less(
    boxes: impl Iterator<Item = [f32; 4]>,
    pieces: &[[u32; 4]],
    ((ox, oy), (w, h)): ((f32, f32), (u32, u32)),
) -> bool {
    let within = |b: &[f32; 4], [x, y, w, h]: [f32; 4]| {
        let across = (b[2] - ox).min(x + w) - (b[0] - ox).max(x);
        let down = (b[3] - oy).min(y + h) - (b[1] - oy).max(y);
        f64::from(across.max(0.0)) * f64::from(down.max(0.0))
    };
    let all = [0.0, 0.0, w as f32, h as f32];
    let mut again = COPY * (f64::from(w) * f64::from(h) + filled(pieces));
    let mut whole = 0.0;
    // By piece, whether the instance before draws in it.
    let mut before = [false; RECTS];
    for b in boxes {
        whole += within(&b, all);
        for (piece, before) in pieces.iter().zip(&mut before) {
            let shaded = within(&b, piece.map(|v| v as f32));
            let drawn = shaded > 0.0;
            again += shaded;
            if drawn && !*before {
                again += RUN;
            }
            *before = drawn;
        }
    }
    whole < again
}

/// How many texels `pieces` cover.
fn filled(pieces: &[[u32; 4]]) -> f64 {
    pieces.iter().map(|p| f64::from(p[2]) * f64::from(p[3])).sum()
}

/// Page rectangles `found` in the texels of a target at `frame`, padded, merged into a few, or `None` when they
/// cover too much of it.
fn texels(found: &[[f32; 4]], ((ox, oy), (w, h)): ((f32, f32), (u32, u32))) -> Option<Vec<[u32; 4]>> {
    let (fw, fh) = (w as f32, h as f32);
    let mut rects: Vec<[f32; 4]> = Vec::new();
    for b in found {
        let t = [
            (b[0] - ox - PAD).floor().max(0.0),
            (b[1] - oy - PAD).floor().max(0.0),
            (b[2] - ox + PAD).ceil().min(fw),
            (b[3] - oy + PAD).ceil().min(fh),
        ];
        if t[2] > t[0] && t[3] > t[1] {
            rects.push(t);
        }
    }
    let most = MOST * f64::from(w) * f64::from(h);
    if rects.len() > CELLS * CELLS {
        rects = gather(&rects, (w, h));
        // The cells' rectangles don't overlap, and what they're merged into covers them.
        if rects.iter().map(area).sum::<f64>() > most {
            return None;
        }
    }
    merge(&mut rects);
    if rects.iter().map(area).sum::<f64>() > most {
        return None;
    }
    Some(
        rects
            .iter()
            .map(|r| [r[0] as u32, r[1] as u32, (r[2] - r[0]) as u32, (r[3] - r[1]) as u32])
            .collect(),
    )
}

/// Past `CELLS * CELLS` rectangles, they're gathered first into a grid of that many cells across a target, a
/// rectangle by cell around what's in it, so merging them costs no more however many change.
const CELLS: usize = 6;

fn area(r: &[f32; 4]) -> f64 {
    f64::from(r[2] - r[0]) * f64::from(r[3] - r[1])
}

fn union(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Rectangles of texels `rects` in a target of `size`, as a rectangle around what of them is in each cell of a
/// grid: whole texels, none overlapping another.
fn gather(rects: &[[f32; 4]], (w, h): (u32, u32)) -> Vec<[f32; 4]> {
    let n = CELLS as u32;
    // A cell's edges, in whole texels.
    let edge = |c: u32, of: u32| (u64::from(c) * u64::from(of) / u64::from(n)) as f32;
    let cell = |at: f32, of: u32| ((at as u64 * u64::from(n)) / u64::from(of.max(1))).min(u64::from(n - 1)) as u32;
    let mut cells: Vec<Option<[f32; 4]>> = vec![None; CELLS * CELLS];
    for r in rects {
        // The cells from the first texel's to the last's.
        for cy in cell(r[1], h)..=cell(r[3] - 1.0, h) {
            for cx in cell(r[0], w)..=cell(r[2] - 1.0, w) {
                let piece = [
                    r[0].max(edge(cx, w)),
                    r[1].max(edge(cy, h)),
                    r[2].min(edge(cx + 1, w)),
                    r[3].min(edge(cy + 1, h)),
                ];
                if piece[2] > piece[0] && piece[3] > piece[1] {
                    let c = &mut cells[(cy * n + cx) as usize];
                    *c = Some(c.map_or(piece, |c| union(&c, &piece)));
                }
            }
        }
    }
    cells.into_iter().flatten().collect()
}

/// Merges `rects`: those that touch are one; then, while there are more than `RECTS`, the two whose union grows
/// least.
fn merge(rects: &mut Vec<[f32; 4]>) {
    let meet = |a: &[f32; 4], b: &[f32; 4]| a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
    loop {
        let mut merged = false;
        let mut i = 0;
        while i < rects.len() {
            let mut j = i + 1;
            while j < rects.len() {
                if meet(&rects[i], &rects[j]) {
                    rects[i] = union(&rects[i], &rects[j]);
                    rects.swap_remove(j);
                    merged = true;
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
        if rects.len() > RECTS {
            let mut best = (f64::INFINITY, 0, 1);
            for i in 0..rects.len() {
                for j in i + 1..rects.len() {
                    let grows = area(&union(&rects[i], &rects[j])) - area(&rects[i]) - area(&rects[j]);
                    if grows < best.0 {
                        best = (grows, i, j);
                    }
                }
            }
            let (_, i, j) = best;
            rects[i] = union(&rects[i], &rects[j]);
            rects.swap_remove(j);
            merged = true;
        }
        if !merged {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `rects` (texels) cover page rectangle `b`'s texels in a target at the page's origin.
    fn covers(rects: &[[u32; 4]], b: &[f32; 4]) -> bool {
        let (x0, y0, x1, y1) = (
            b[0].floor() as u32,
            b[1].floor() as u32,
            b[2].ceil() as u32,
            b[3].ceil() as u32,
        );
        (y0..y1).all(|y| {
            (x0..x1).all(|x| {
                rects
                    .iter()
                    .any(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3])
            })
        })
    }

    #[test]
    fn many_small_changes_merge_into_a_few_rectangles_that_cover_them() {
        // Digits along a column of a wide target, and a few far apart: hundreds of rectangles.
        let mut found = Vec::new();
        for row in 0..40 {
            for digit in 0..6 {
                let x = 20.0 + digit as f32 * 9.0;
                let y = 12.0 + row as f32 * 17.0;
                found.push([x, y, x + 8.0, y + 12.0]);
            }
        }
        found.push([1200.0, 30.0, 1210.0, 44.0]);
        found.push([900.0, 600.0, 903.0, 640.0]);
        let rects = texels(&found, ((0.0, 0.0), (1280, 720))).expect("a few rectangles");
        assert!(rects.len() <= RECTS, "{rects:?}");
        assert!(found.iter().all(|b| covers(&rects, b)), "{rects:?}");
        let drawn: u64 = rects.iter().map(|r| u64::from(r[2]) * u64::from(r[3])).sum();
        assert!(drawn < 1280 * 720 / 4, "{rects:?}");
    }

    #[test]
    fn many_changes_over_most_of_the_target_are_all_of_it() {
        let mut found = Vec::new();
        for row in 0..16 {
            for col in 0..8 {
                for digit in 0..6 {
                    let x = 16.0 + col as f32 * 156.0 + 50.0 + digit as f32 * 9.0;
                    let y = 16.0 + row as f32 * 36.0;
                    found.push([x - 50.0, y, x + 100.0, y + 30.0]);
                }
            }
        }
        assert_eq!(texels(&found, ((0.0, 0.0), (1280, 720))), None);
    }

    #[test]
    fn many_changes_draw_all_of_it_where_that_costs_less() {
        let frame = ((0.0, 0.0), (1280, 720));
        // A list's rows of text on a page with nothing else: all of it is a few glyphs, less than the copy.
        let rows: Vec<_> = (0..22)
            .flat_map(|row| (0..9).map(move |c| (20.0 + c as f32 * 8.0, 20.0 + row as f32 * 30.0)))
            .map(|(x, y)| [x, y, x + 8.0, y + 12.0])
            .collect();
        let pieces = texels(&rows, frame).expect("a column");
        assert!(whole_costs_less(rows.iter().copied(), &pieces, frame), "{pieces:?}");
        // The same rows beside pictures over the whole page, twice: those needn't be drawn again.
        let under = [[0.0, 0.0, 1280.0, 720.0]; 2];
        let page = || under.iter().chain(&rows).copied();
        assert!(!whole_costs_less(page(), &pieces, frame), "{pieces:?}");
        // Digits in each button of a grid: pieces of most columns, each of many short runs.
        let (mut page, mut digits) = (Vec::new(), Vec::new());
        for k in 0..128 {
            let (x, y) = (16.0 + (k % 8) as f32 * 156.0, 16.0 + (k / 8) as f32 * 36.0);
            page.push([x, y, x + 150.0, y + 30.0]);
            for digit in 0..6 {
                let x = x + 50.0 + digit as f32 * 9.0;
                page.push([x, y + 9.0, x + 8.0, y + 21.0]);
                digits.push([x, y + 9.0, x + 8.0, y + 21.0]);
            }
        }
        if let Some(pieces) = texels(&digits, frame) {
            assert!(whole_costs_less(page.iter().copied(), &pieces, frame), "{pieces:?}");
        }
    }

    #[test]
    fn a_rectangle_across_cells_comes_back_whole() {
        let mut found = vec![[100.0, 100.0, 700.0, 500.0]];
        // Enough far apart ones to gather.
        for k in 0..CELLS * CELLS {
            let x = 1000.0 + (k % 6) as f32 * 40.0;
            let y = 560.0 + (k / 6) as f32 * 25.0;
            found.push([x, y, x + 4.0, y + 4.0]);
        }
        let rects = texels(&found, ((0.0, 0.0), (1280, 720))).expect("a few rectangles");
        assert!(found.iter().all(|b| covers(&rects, b)), "{rects:?}");
        assert!(rects.contains(&[98, 98, 604, 404]), "{rects:?}");
    }

    #[test]
    fn an_estimate_holds_while_about_as_much_changes() {
        let frame = ((0.0, 0.0), (800, 600));
        let made = Estimate {
            whole: true,
            pieces: 2,
            filled: 2000.0,
            frame,
            looks: 1,
        };
        let holds = |e: Estimate, pieces: &[[u32; 4]], frame| e.holds(pieces, frame);
        assert!(holds(made, &[[0, 0, 100, 10], [0, 50, 110, 10]], frame));
        assert!(!holds(made, &[[0, 0, 100, 10], [0, 50, 200, 10]], frame), "more of it");
        assert!(!holds(made, &[[0, 0, 200, 10]], frame), "other pieces");
        assert!(
            !holds(made, &[[0, 0, 100, 10], [0, 50, 100, 10]], ((0.0, 9.0), (800, 600))),
            "scrolled"
        );
        assert!(
            !holds(
                Estimate { looks: PROBE, ..made },
                &[[0, 0, 100, 10], [0, 50, 100, 10]],
                frame
            ),
            "old"
        );
    }
}
