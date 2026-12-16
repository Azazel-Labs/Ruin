//! Layers kept from frame to frame: which passes may draw other than they drew when a backend last looked
//! ([`RenderCore::passes_changed`]), so it keeps the textures of layers whose passes didn't change.
//!
//! Whatever changes what the GPU reads is a write ([`RenderCore::write`]), a build or an atlas upload. Writes note
//! the records they cover. When a backend looks, the records each layer pass reads are gathered: its instances,
//! their colors, cold records and stops, the clips and fades around them and their programs, the transforms all of
//! those are in, and its uniforms. A pass none of whose records were written didn't change; one with a record
//! written is compared word for word with what it read at the last look, since a write may cover records as
//! they were (a buffer that grew is written whole). A pass whose items, rectangle, or hidden or trimmed instances
//! changed (see `occlusion.rs`) changed, and so did one that composites a layer that changed, one that reads the
//! atlas after an upload, and every pass after a build. One that follows the clock in the shader (an instance or a fade
//! a transition sets) or draws what isn't in the records (an image or canvas of the host's, an effect, a
//! backdrop) changes every time. What the core works out from the clock itself (transforms, rounded clips'
//! corners, animated filters) it writes, so a layer that holds none of that is kept while the page around it
//! moves.

use super::*;

/// The most changes noted between looks; past that, every pass counts as changed.
const CHANGES: usize = 4096;

/// Which of the records' kinds a change is to, and the slot its ranges are sorted into.
const HOT: usize = 0;
const COLORS: usize = 1;
const COLDS: usize = 2;
const CLIPS: usize = 3;
const XFORMS: usize = 4;
const STOPS: usize = 5;
const GLOBALS: usize = 6;

fn slot(src: Src) -> Option<usize> {
    Some(match src {
        Src::Hot => HOT,
        Src::Colors => COLORS,
        Src::Colds => COLDS,
        Src::Clips => CLIPS,
        Src::Xforms => XFORMS,
        Src::Stops => STOPS,
        Src::Globals => GLOBALS,
        // Transitions' records and the time are read only by what follows the clock, which changes every time;
        // effects draw with a pipeline of their own, in passes that change every time.
        Src::Tracks | Src::Time | Src::Effects | Src::EffectGlobals => return None,
    })
}

/// A pass as it was at the last look: what it draws and where, what of that is hidden, whether it follows the
/// clock or the host and whether it reads the atlases, and the words of the records it read, once gathered.
#[derive(Clone, Debug)]
struct Seen {
    bounds: [i32; 4],
    offset: [u32; 2],
    target: usize,
    composited: bool,
    items: Vec<PassItem>,
    hidden: Vec<Range<u32>>,
    trims: Vec<(u32, [u32; 4])>,
    live: bool,
    atlas: bool,
    words: Option<Vec<u32>>,
}

impl Seen {
    fn is(&self, pass: &Pass, hidden: &[Range<u32>], trims: &[(u32, [u32; 4])]) -> bool {
        self.bounds == pass.bounds
            && self.offset == pass.offset
            && self.target == pass.target
            && self.composited == pass.composited
            && self.items == pass.items
            && self.hidden == hidden
            && self.trims == trims
    }
}

/// The records a pass reads, gathered by [`RenderCore::reads`].
#[derive(Debug, Default)]
struct Reads {
    instances: Vec<Range<u32>>,
    colds: Vec<u32>,
    clips: Vec<u32>,
    xforms: Vec<u32>,
    stops: Vec<Range<u32>>,
    atlas: bool,
}

/// What [`RenderCore::passes_changed`] keeps between looks.
#[derive(Debug, Default)]
pub(crate) struct Reuse {
    /// The writes since the last look, by kind and records.
    changes: Vec<(usize, Range<u32>)>,
    /// Whether everything changed since (a build, or more writes than are noted), and whether the atlases were
    /// written.
    all: bool,
    atlas: bool,
    /// By pass, how it was at the last look, and whether it changed then.
    seen: Vec<Option<Seen>>,
    changed: Vec<bool>,
    /// By layer target, whether a pass drawn into it changed at the last look.
    targets: Vec<bool>,
    /// The changes sorted by kind, each merged, while looking.
    by: [Vec<Range<u32>>; 7],
    /// What the pass being looked at reads, and its words.
    reads: Reads,
    words: Vec<u32>,
    /// The clip records gathered for the pass being looked at already, by the look's stamp, and those to visit.
    stamps: Vec<u32>,
    stamp: u32,
    todo: Vec<u32>,
}

impl Reuse {
    /// Notes that `range` of `src`'s records was written.
    pub(crate) fn note(&mut self, src: Src, range: &Range<usize>) {
        let Some(slot) = slot(src) else { return };
        if self.all {
            return;
        }
        let range = range.start as u32..range.end as u32;
        if let Some((s, last)) = self.changes.last_mut()
            && *s == slot
            && (last.start..=last.end).contains(&range.start)
        {
            last.end = last.end.max(range.end);
            return;
        }
        if self.changes.len() == CHANGES {
            self.everything();
            return;
        }
        self.changes.push((slot, range));
    }

    /// Notes that everything changed.
    pub(crate) fn everything(&mut self) {
        self.all = true;
        self.changes.clear();
    }

    /// Whether any of `range` of kind `slot`'s records changed.
    fn hit(&self, slot: usize, range: Range<u32>) -> bool {
        let list = &self.by[slot];
        let i = list.partition_point(|c| c.end <= range.start);
        list.get(i).is_some_and(|c| c.start < range.end)
    }

    /// Whether a record of [`Reuse::reads`] or pass `pass`'s uniforms changed.
    fn read_hit(&self, pass: usize) -> bool {
        let at = pass as u32 * GLOBALS_STRIDE as u32;
        let one = |k: u32| k..k.saturating_add(1);
        let r = &self.reads;
        self.hit(GLOBALS, at..at + size_of::<Globals>() as u32)
            || r.instances
                .iter()
                .any(|i| self.hit(HOT, i.clone()) || self.hit(COLORS, i.clone()))
            || r.colds.iter().any(|&k| self.hit(COLDS, one(k)))
            || r.clips.iter().any(|&k| self.hit(CLIPS, one(k)))
            || r.xforms.iter().any(|&k| self.hit(XFORMS, one(k)))
            || r.stops.iter().any(|s| self.hit(STOPS, s.clone()))
    }
}

/// Appends `records`' words to `words`.
fn words_of<T: bytemuck::Pod>(words: &mut Vec<u32>, records: &[T]) {
    let bytes: &[u8] = bytemuck::cast_slice(records);
    words.extend(bytes.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes(*w)));
}

impl RenderCore {
    /// Whether each pass may draw other than it drew when this was last called: true for every pass at the first
    /// call after a build, then for those whose records, items or rectangle changed since, those that composite
    /// a layer that did, those that read the atlases when they were written, and those that follow the clock or
    /// draw what the host draws (a canvas or a host image), every time. The root pass and backdrops' passes
    /// always count as changed. A backend that drew a layer target's passes at the last call, into a texture it
    /// still has, may keep that texture as it is when none of the passes it draws there changed. Call it once a
    /// frame, before drawing.
    pub fn passes_changed(&mut self) -> &[bool] {
        self.note_atlas_writes();
        let mut r = std::mem::take(&mut self.reuse);
        let n = self.passes.len();
        r.seen.resize(n, None);
        r.changed.clear();
        r.changed.resize(n, true);
        for b in &mut r.by {
            b.clear();
        }
        let written = r.all || !r.changes.is_empty();
        for (slot, range) in r.changes.drain(..) {
            r.by[slot].push(range);
        }
        for b in &mut r.by {
            b.sort_unstable_by_key(|c| c.start);
            b.dedup_by(|next, kept| {
                let joins = next.start <= kept.end;
                kept.end = kept.end.max(next.end);
                joins
            });
        }
        for i in 1..n {
            let pass = &self.passes[i];
            if pass.late {
                continue;
            }
            let (hidden, trims) = (self.hidden_in(i), self.trims_in(i));
            let same = r.seen[i].as_ref().is_some_and(|s| s.is(pass, hidden, trims)) && !r.all;
            if !same {
                r.seen[i] = Some(Seen {
                    bounds: pass.bounds,
                    offset: pass.offset,
                    target: pass.target,
                    composited: pass.composited,
                    items: pass.items.clone(),
                    hidden: hidden.to_vec(),
                    trims: trims.to_vec(),
                    live: true,
                    atlas: true,
                    words: None,
                });
            }
            // What it reads is gathered again only when something was written or it's new; compared, only when
            // one of its records was written.
            let mut changed = !same;
            if written || !same {
                let live = self.reads(i, &mut r);
                let compare = !live && (!same || r.read_hit(i));
                if compare {
                    self.gather(i, &mut r);
                }
                let Reuse { seen, reads, words, .. } = &mut r;
                let seen = seen[i].as_mut().expect("seen");
                (seen.live, seen.atlas) = (live, reads.atlas);
                if live {
                    seen.words = None;
                } else if compare {
                    changed |= seen.words.as_deref() != Some(&words[..]);
                    let was = seen.words.replace(std::mem::take(words));
                    *words = was.unwrap_or_default();
                }
            }
            let seen = r.seen[i].as_ref().expect("seen");
            r.changed[i] = changed || seen.live || (r.atlas && seen.atlas);
        }
        // A pass that composites a layer that changed changes with it.
        loop {
            let mut more = false;
            for i in (1..n).rev() {
                if r.changed[i] {
                    continue;
                }
                let child = |c: usize| r.changed.get(c).is_none_or(|&c| c);
                let changed = self.passes[i].items.iter().any(|item| match *item {
                    PassItem::Layer(c, _) => child(c),
                    PassItem::Masked(c, m, _) => child(c) || m.is_some_and(child),
                    _ => false,
                });
                if changed {
                    r.changed[i] = true;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        r.all = false;
        r.atlas = false;
        self.reuse = r;
        &self.reuse.changed
    }

    /// By layer target ([`RenderCore::targets`]), whether a pass drawn into it changed: the
    /// [`RenderCore::passes_changed`] of its passes (but backdrops', drawn into textures of their own), for a backend
    /// that draws a target's passes together. Call it, or that, once a frame.
    pub fn targets_changed(&mut self) -> &[bool] {
        self.passes_changed();
        let r = &mut self.reuse;
        r.targets.clear();
        r.targets.resize(self.targets.len(), false);
        for (pass, &changed) in self.passes.iter().zip(&r.changed).skip(1) {
            if pass.composited && !pass.late && pass.target > 0 {
                r.targets[pass.target - 1] |= changed;
            }
        }
        &self.reuse.targets
    }

    /// Notes the atlases' uploads waiting: a mask or image somewhere new may be where another was.
    pub(crate) fn note_atlas_writes(&mut self) {
        if !self.atlas.pending.is_empty() || !self.atlas.images.pending.is_empty() {
            self.reuse.atlas = true;
        }
    }

    /// Gathers the records pass `pass` reads into `r.reads`, and returns whether it follows the clock or the host
    /// (when what's gathered is cut short).
    fn reads(&self, pass: usize, r: &mut Reuse) -> bool {
        let reads = &mut r.reads;
        reads.instances.clear();
        reads.colds.clear();
        reads.clips.clear();
        reads.xforms.clear();
        reads.stops.clear();
        reads.atlas = false;
        r.stamp = r.stamp.wrapping_add(1);
        if r.stamp == 0 {
            r.stamps.fill(0);
            r.stamp = 1;
        }
        r.stamps.resize(self.cpu_clips.len(), 0);
        let stop_count = self.cpu_stops.len() as u32;
        for item in &self.passes[pass].items {
            let instances = match *item {
                PassItem::Instances(ref range) => range.clone(),
                PassItem::Layer(_, k) | PassItem::Masked(_, _, k) | PassItem::Trimmed(k, _) => k..k + 1,
                PassItem::Image(..) | PassItem::Host(_) | PassItem::Effect(_) | PassItem::Backdrop(_) => return true,
            };
            r.reads.instances.push(instances.clone());
            for k in instances {
                let Some(h) = self.cpu_hot.get(k as usize) else {
                    continue;
                };
                if h.kind & !KIND != 0 || self.clip_reads(h.clip, r) {
                    return true;
                }
                let reads = &mut r.reads;
                reads.xforms.push(h.transform);
                let kind = h.kind & KIND;
                reads.atlas |= matches!(kind, GLYPH | BARE_GLYPH | FIELD | IMAGE);
                if kind == BARE_GLYPH {
                    continue;
                }
                // Its cold record and the one after (a tile's gaps), a layer's matrix or projection, and the stops
                // it may name (a gradient's, a path's).
                let more = h.more;
                reads.colds.extend([more, more.saturating_add(1)]);
                if let Some(c) = self.cpu_colds.get(more as usize) {
                    if kind == LAYER {
                        reads.colds.push(c.stops);
                    }
                    if c.stops < stop_count {
                        reads
                            .stops
                            .push(c.stops..c.stops.saturating_add(c.flags).min(stop_count));
                    }
                }
            }
        }
        // The transforms' own records, and those they're relative to.
        let xforms = &mut r.reads.xforms;
        xforms.sort_unstable();
        xforms.dedup();
        for k in 0..xforms.len() {
            if let Some(x) = self.cpu_xforms.get(xforms[k] as usize)
                && x.it[3] != 0.0
            {
                xforms.push(x.it[2].to_bits());
            }
        }
        // Stops in order and merged, each gathered once.
        let stops = &mut r.reads.stops;
        stops.sort_unstable_by_key(|s| s.start);
        stops.dedup_by(|next, kept| {
            let joins = next.start <= kept.end;
            kept.end = kept.end.max(next.end);
            joins
        });
        false
    }

    /// Gathers clip `clip` and the records it reads (its clips and fades out to the page's) that weren't yet, into
    /// `r.reads`: returns whether one follows the clock.
    fn clip_reads(&self, clip: u32, r: &mut Reuse) -> bool {
        let mut todo = std::mem::take(&mut r.todo);
        todo.clear();
        todo.push(clip);
        let mut live = false;
        while let Some(k) = todo.pop() {
            let Some(c) = self.cpu_clips.get(k as usize) else {
                continue;
            };
            if k == 0 || r.stamps[k as usize] == r.stamp {
                continue;
            }
            r.stamps[k as usize] = r.stamp;
            if c.flags & FADES != 0 && c.flags >> 16 != 0 {
                live = true;
                break;
            }
            let reads = &mut r.reads;
            reads.clips.push(k);
            reads.xforms.push(c.xform);
            if c.flags & FADES == 0 && c.radii[3] == EXACT_CLIP {
                let at = c.radii[0] as u32;
                reads.stops.push(at..at.saturating_add(c.radii[2] as u32));
            }
            reads.atlas |= c.flags & FADES == 0 && c.radii[3] == MASK_CLIP;
            todo.extend([c.parent, c.alpha]);
        }
        r.todo = todo;
        live
    }

    /// The words of the records [`RenderCore::reads`] gathered for pass `pass`, and of its uniforms, into
    /// `r.words`.
    fn gather(&self, pass: usize, r: &mut Reuse) {
        let Reuse { reads, words, .. } = r;
        words.clear();
        // The target's size and origin: where transition records start only matters to a pass that follows the
        // clock, and such a pass is drawn every frame.
        let at = pass * GLOBALS_STRIDE as usize;
        if let Some(globals) = self.cpu_globals.get(at..at + std::mem::offset_of!(Globals, tracks)) {
            words_of(words, globals);
        }
        for i in &reads.instances {
            let i = i.start as usize..(i.end as usize).min(self.cpu_hot.len());
            words_of(words, &self.cpu_hot[i.clone()]);
            words_of(words, &self.cpu_colors[i]);
        }
        let one = |k: u32| k as usize..k as usize + 1;
        for &k in &reads.colds {
            words_of(words, self.cpu_colds.get(one(k)).unwrap_or_default());
        }
        for &k in &reads.clips {
            words_of(words, self.cpu_clips.get(one(k)).unwrap_or_default());
        }
        for &k in &reads.xforms {
            words_of(words, self.cpu_xforms.get(one(k)).unwrap_or_default());
        }
        for s in &reads.stops {
            let s = s.start as usize..(s.end as usize).min(self.cpu_stops.len());
            words_of(words, self.cpu_stops.get(s).unwrap_or_default());
        }
    }
}
