//! What of the root target may draw other than at the last look ([`RenderCore::root_damage`]), for a backend that
//! keeps the frame it drew and draws it again only there.
//!
//! Where each instance of the root pass draws is noted (its quad inside its clip's bounds, as overdraw counts it).
//! At a look, an instance whose records were written (see `reuse.rs`) is damage where it was and where it is now;
//! one that follows the clock, where it is; the composite of a layer that changed, where it is. What the core
//! can't place is the whole target: a build, other items or uniforms in the root pass, a view that moved, an atlas
//! upload, the root target cleared to another color, what the host draws there (an image, a canvas, an effect), a
//! backdrop, an instance seen in perspective, and a shadow whose size a transition sets.

use super::*;

/// The most rectangles damage is merged into.
const RECTS: usize = 6;
/// The share of the target past which damage is the whole target: drawing it in pieces costs more.
const MOST: f64 = 0.5;
/// How far past its quad an instance's pixels may reach, in texels: what's drawn at its edges.
const PAD: f32 = 2.0;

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
    /// Page rectangles while looking, and by clip record whether one it reads was written (0 when not yet known,
    /// 1 not, 2 written).
    found: Vec<[f32; 4]>,
    clips: Vec<u8>,
}

impl RenderCore {
    /// Works out [`RenderCore::root_damage`] from now on, or stops. A backend that keeps the frame it drew turns it on
    /// before its first look ([`RenderCore::passes_changed`]); the first look's damage is the whole target.
    pub fn set_root_damage(&mut self, on: bool) {
        let d = &mut self.reuse.damage;
        if d.on != on {
            *d = RootDamage {
                on,
                ..RootDamage::default()
            };
        }
    }

    /// What of the root target may draw other than it drew at the last look before this one, as worked out by
    /// the last [`RenderCore::passes_changed`]: rectangles in texels (x, y, width, height), none when nothing
    /// changed, or `None` for all of it (and whenever [`RenderCore::set_root_damage`] is off). A backend that drew
    /// the whole root pass at that look into a texture it kept may draw it again only inside them, starting each
    /// from what's under the page (its clear color).
    pub fn root_damage(&self) -> Option<&[[u32; 4]]> {
        let d = &self.reuse.damage;
        d.rects.as_deref().filter(|_| d.on)
    }

    /// Works out the root pass's damage at a look, with the passes' changes in `r`.
    pub(super) fn look_at_root(&self, r: &mut Reuse) {
        let mut d = std::mem::take(&mut r.damage);
        let frame = self.pass_frame(0);
        let globals = r.hit(GLOBALS, 0..std::mem::offset_of!(Globals, tracks) as u32);
        // Where instances draw is in page pixels: a view that moves, the atlas or the clear color leave it as it was.
        let again = !d.placed || r.all || d.items != self.passes[0].items;
        let whole = again || r.atlas || globals || r.clear != r.seen_clear || d.frame != frame;
        d.rects = if again {
            self.place_root(&mut d, frame);
            None
        } else {
            let rects = self.root_changes(&mut d, r, frame);
            d.frame = frame;
            rects.filter(|_| !whole)
        };
        r.damage = d;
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
        // What the core can't follow there, it can't place at a later look either.
        d.placed = !d.items.iter().any(|item| {
            matches!(
                item,
                PassItem::Image(..) | PassItem::Host(_) | PassItem::Effect(_) | PassItem::Backdrop(_)
            )
        });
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
        let only_instances = [COLDS, CLIPS, XFORMS, STOPS].iter().all(|&s| r.by[s].is_empty());
        if only_instances {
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
        let rects = (!whole).then(|| texels(&found, frame)).flatten();
        d.found = found;
        rects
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

    /// Whether instance `i` follows the clock in the shader: a transition sets it, or a fade around it.
    fn follows_clock(&self, i: usize) -> bool {
        let h = &self.cpu_hot[i];
        if h.kind & !KIND != 0 {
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

/// The instances `items` draw.
fn root_instances(items: &[PassItem]) -> impl Iterator<Item = u32> + '_ {
    items.iter().flat_map(|item| match *item {
        PassItem::Instances(ref r) => r.clone(),
        PassItem::Layer(_, k) | PassItem::Masked(_, _, k) | PassItem::Trimmed(k, _) | PassItem::Image(_, k) => k..k + 1,
        PassItem::Host(_) | PassItem::Effect(_) | PassItem::Backdrop(_) => 0..0,
    })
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
    let area = |r: &[f32; 4]| f64::from(r[2] - r[0]) * f64::from(r[3] - r[1]);
    let union = |a: &[f32; 4], b: &[f32; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    let meet = |a: &[f32; 4], b: &[f32; 4]| a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
    // Those that touch are one; then, while there are too many, the two whose union grows least.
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
    let total: f64 = rects.iter().map(area).sum();
    if total > MOST * f64::from(w) * f64::from(h) {
        return None;
    }
    Some(
        rects
            .iter()
            .map(|r| [r[0] as u32, r[1] as u32, (r[2] - r[0]) as u32, (r[3] - r[1]) as u32])
            .collect(),
    )
}
