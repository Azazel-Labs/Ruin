//! What opaque rectangles hide: instances drawn before a big opaque rectangle, in the same pass, wholly under it,
//! which a backend then leaves out (see [`RenderCore::draw_items`]).
//!
//! An occluder is a fill, or a gradient whose stops are all opaque, with no corners, no transform, no transition,
//! no fades and only plain clips around it ([`PLAIN`]): it covers each whole pixel inside its rectangle and its
//! clip's bounds with full alpha, so what was there before it doesn't show. Only big ones count, and only a few of
//! them, so finding them costs little: candidates are found when instances are written (a build, a splice, a
//! patch's writes), and checked again each time what's hidden is worked out. What's hidden is worked out again
//! whenever records or passes may have changed, from the records alone, so a patched core hides what a fresh one
//! does.

use super::*;

/// The fewest device pixels an occluder covers.
const OCCLUDER_AREA: i64 = 128 * 128;
/// The most occluders kept, the biggest.
const OCCLUDERS: usize = 16;
/// The most instances looked at, in all, for whether an occluder hides them.
const HIDDEN_SCAN: usize = 8192;

/// An occluder found: its pass, its item and instance there, and the whole device pixels it covers.
#[derive(Clone, Copy, Debug)]
struct Occluder {
    pass: usize,
    item: usize,
    index: u32,
    covers: [i32; 4],
}

/// Whether instance `i` is opaque wherever its rectangle covers a whole pixel, and big, whatever clips it: what
/// a candidate occluder is, before its clips are looked at.
fn opaque_rect(hot: &Hot, color: u32, colds: &[Cold], stops: &[StopRecord]) -> bool {
    let [_, _, w, h] = hot.rect;
    if hot.kind & !KIND != 0 || hot.transform != 0 || f64::from(w) * f64::from(h) < OCCLUDER_AREA as f64 {
        return false;
    }
    let cold = colds.get(hot.more as usize);
    let plain = |c: &Cold| c.radii == [0.0; 4] && c.aux1[0] == 0;
    match hot.kind & KIND {
        FILL => color >> 24 == 255 && cold.is_none_or(plain),
        LINEAR | RADIAL | CONIC => {
            let Some(c) = cold.filter(|c| hot.more != 0 && plain(c)) else {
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

impl RenderCore {
    /// Pass `pass`'s items as a backend draws them: [`Pass::items`] without the instances that opaque ones drawn
    /// after them in the pass hide.
    pub fn draw_items(&self, pass: usize) -> Culled<'_, std::iter::Cloned<std::slice::Iter<'_, PassItem>>> {
        Culled::new(self.passes[pass].items.iter().cloned(), self.hidden_in(pass))
    }

    /// [`Pass::image_batches`] of pass `pass`, without what [`RenderCore::draw_items`] leaves out.
    pub fn image_batches(&self, pass: usize) -> Culled<'_, ImageBatches<'_>> {
        Culled::new(self.passes[pass].image_batches(), self.hidden_in(pass))
    }

    /// [`Pass::texture_batches`] of pass `pass`, without what [`RenderCore::draw_items`] leaves out.
    pub fn texture_batches(&self, pass: usize) -> Culled<'_, TextureBatches<'_>> {
        Culled::new(self.passes[pass].texture_batches(), self.hidden_in(pass))
    }

    /// The instances of pass `pass` that opaque ones drawn after them hide, in order.
    pub fn hidden(&self, pass: usize) -> &[Range<u32>] {
        self.hidden_in(pass)
    }

    pub(crate) fn hidden_in(&self, pass: usize) -> &[Range<u32>] {
        self.hidden.get(pass).map_or(&[], |h| h.as_slice())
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

    /// Works out what's hidden again, as the records and passes are now.
    pub(crate) fn occlude(&mut self) {
        for h in &mut self.hidden {
            h.clear();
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

    /// The candidates that occlude now (their clips plain, no fades, big enough), where they're drawn.
    fn place_occluders(&self, candidates: &[u32]) -> Vec<Occluder> {
        let mut out = Vec::new();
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
                    if let Some(covers) = self.covers(i) {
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

    /// The whole device pixels candidate `i` covers with full alpha, if its clips are plain, nothing fades it and
    /// that's big enough.
    fn covers(&self, i: u32) -> Option<[i32; 4]> {
        let hot = &self.cpu_hot[i as usize];
        let mut c = hot.clip as usize;
        if self.cpu_clips[c].alpha != 0 {
            return None;
        }
        while c != 0 {
            let clip = &self.cpu_clips[c];
            if clip.flags != FADES | PLAIN {
                return None;
            }
            c = clip.parent as usize;
        }
        let [x, y, w, h] = hot.rect;
        let b = self.cpu_clips[hot.clip as usize].bounds;
        let covers = [
            x.max(b[0]).ceil(),
            y.max(b[1]).ceil(),
            (x + w).min(b[2]).floor(),
            (y + h).min(b[3]).floor(),
        ];
        // Past what an i32 holds (the canvas color reaches far), as far as one does.
        let covers = covers.map(|v| v.clamp(-1e9, 1e9) as i32);
        let area = i64::from(covers[2] - covers[0]).max(0) * i64::from(covers[3] - covers[1]).max(0);
        (area >= OCCLUDER_AREA).then_some(covers)
    }

    /// Hides what `occluders` (in paint order) cover, drawn before them in their passes.
    fn hide_under(&mut self, occluders: &[Occluder]) {
        if self.hidden.len() < self.passes.len() {
            self.hidden.resize_with(self.passes.len(), Vec::new);
        }
        let mut scanned = 0;
        let mut moving = Vec::new();
        let mut at = 0;
        while at < occluders.len() {
            let p = occluders[at].pass;
            let end = at + occluders[at..].iter().take_while(|o| o.pass == p).count();
            let mine = &occluders[at..end];
            at = end;
            let last = mine[mine.len() - 1];
            let mut hidden = std::mem::take(&mut self.hidden[p]);
            // What the pass's target shows: the view, for the root pass.
            let visible = if p == 0 {
                let ((x, y), (w, h)) = self.pass_frame(0);
                [x, y, x + w as f32, y + h as f32]
            } else {
                self.passes[p].bounds.map(|v| v as f32)
            };
            'items: for (k, item) in self.passes[p].items.iter().enumerate().take(last.item + 1) {
                let PassItem::Instances(r) = item else {
                    continue;
                };
                for i in r.clone() {
                    if k == last.item && i >= last.index {
                        break 'items;
                    }
                    scanned += 1;
                    if scanned > HIDDEN_SCAN {
                        break 'items;
                    }
                    let Some(d) = self.drawn_at(i, visible, &mut moving) else {
                        continue;
                    };
                    // Under one drawn after it.
                    let under = mine.iter().any(|o| {
                        (o.item, o.index) > (k, i)
                            && d[0] >= o.covers[0]
                            && d[1] >= o.covers[1]
                            && d[2] <= o.covers[2]
                            && d[3] <= o.covers[3]
                    });
                    if under {
                        match hidden.last_mut() {
                            Some(h) if h.end == i => h.end += 1,
                            _ => hidden.push(i..i + 1),
                        }
                    }
                }
            }
            // Sorted, for a backend's draws to find them by instance.
            hidden.sort_unstable_by_key(|h| h.start);
            self.hidden[p] = hidden;
        }
    }

    /// The whole device pixels instance `i` may draw where `visible`, if nothing but a patch moves it (a pixel
    /// wider each way through a transform, which the shader works out in its own arithmetic): `None` when a
    /// transition may move it, or it draws nothing. `moving` remembers which transforms transitions move.
    fn drawn_at(&self, i: u32, visible: [f32; 4], moving: &mut Vec<u8>) -> Option<[i32; 4]> {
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
            let b = xf_at(&self.xf_info, k).device_bounds(r);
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

    /// Whether a transition moves transform `k`, or one around it.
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
            if self.xf_info[x].moving {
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

/// Draw items with the hidden instances left out of their runs ([`RenderCore::draw_items`]).
pub struct Culled<'a, I> {
    items: I,
    hidden: &'a [Range<u32>],
    rest: Option<Range<u32>>,
}

impl<'a, I> Culled<'a, I> {
    fn new(items: I, hidden: &'a [Range<u32>]) -> Self {
        Culled {
            items,
            hidden,
            rest: None,
        }
    }

    /// The first run of `r` that isn't hidden, and what's left after it.
    fn split(&mut self, mut r: Range<u32>) -> Option<PassItem> {
        loop {
            if r.is_empty() {
                return None;
            }
            // The first hidden run that ends past r's start.
            let k = self.hidden.partition_point(|h| h.end <= r.start);
            match self.hidden.get(k) {
                Some(h) if h.start < r.end => {
                    if h.start <= r.start {
                        r.start = h.end.min(r.end);
                        continue;
                    }
                    self.rest = Some(h.end.min(r.end)..r.end);
                    return Some(PassItem::Instances(r.start..h.start));
                }
                _ => return Some(PassItem::Instances(r)),
            }
        }
    }
}

impl<I: Iterator<Item = PassItem>> Iterator for Culled<'_, I> {
    type Item = PassItem;

    fn next(&mut self) -> Option<PassItem> {
        if let Some(r) = self.rest.take()
            && let Some(item) = self.split(r)
        {
            return Some(item);
        }
        loop {
            let item = self.items.next()?;
            match item {
                PassItem::Instances(r) if !self.hidden.is_empty() => {
                    if let Some(item) = self.split(r) {
                        return Some(item);
                    }
                }
                other => return Some(other),
            }
        }
    }
}
