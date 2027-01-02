//! Tracks and effects: what moves with the clock, written each frame.

use super::*;
use crate::Change;

fn has_bindings(list: &DisplayList) -> bool {
    list.animated.windows(2).any(|w| w[0].0 == w[1].0)
        || list.tracks.iter().any(|t| matches!(t.to, AnimatedValue::Radii(_)))
}

pub(crate) fn track_bytes(list: &DisplayList) -> usize {
    if list.tracks.is_empty() {
        return 0;
    }
    let stops: usize = list
        .tracks
        .iter()
        .filter_map(|t| t.animation.as_ref())
        .map(|a| a.stops.len())
        .sum();
    let bindings = if has_bindings(list) { list.animated.len() } else { 0 };
    let points: usize = list
        .tracks
        .iter()
        .map(|t| {
            let count = |e: &Easing| match e {
                Easing::Linear(c) => c.points().len().div_ceil(16),
                _ => 0,
            };
            t.animation
                .as_ref()
                .map_or_else(|| count(&t.easing), |a| a.stops.iter().map(|s| count(&s.easing)).sum())
        })
        .sum();
    (1 + list.tracks.len() + bindings + stops + points) * size_of::<TrackRecord>()
}

impl RenderCore {
    /// Makes the records of `list`'s transitions, counting from its time, and returns their size in bytes: none
    /// without transitions, which nothing then reads.
    pub(crate) fn make_track_records(&mut self, list: &DisplayList) -> usize {
        self.cpu_tracks.clone_from(&list.tracks);
        self.track_bindings.clone_from(&list.animated);
        self.track_base = list.time;
        self.track_time = list.time;
        // Counted from now: a splice after this writes the time again.
        self.time = 0;
        self.track_records.clear();
        if list.tracks.is_empty() {
            return 0;
        }
        let base = list.time;
        self.track_records.push(TrackRecord::default());
        // Commands with several tracks use linked bindings; the common one-track case stays direct.
        let bindings = has_bindings(list);
        let first_binding = 1 + list.tracks.len() as u32;
        let first = first_binding + if bindings { list.animated.len() as u32 } else { 0 };
        let mut stops = std::mem::take(&mut self.track_stops);
        stops.clear();
        self.track_records
            .extend(list.tracks.iter().map(|t| TrackRecord::of(t, base, first, &mut stops)));
        if bindings {
            let begin = self.track_records.len();
            self.track_records
                .resize(begin + list.animated.len(), TrackRecord::default());
            let mut at = 0;
            while at < list.animated.len() {
                let c = list.animated[at].0;
                let end = at + list.animated[at..].partition_point(|a| a.0 == c);
                let radius =
                    (at..end).find(|&i| matches!(list.tracks[list.animated[i].1 as usize].to, AnimatedValue::Radii(_)));
                let mut corners = [0; 4];
                if radius.is_some() {
                    for &(_, k) in &list.animated[at..end] {
                        if let Some(corner) = list.tracks[k as usize].property.radius_corner() {
                            corners[corner] = k + 1;
                        }
                    }
                }
                let mut next = 0;
                for i in (at..end).rev() {
                    let t = list.animated[i].1;
                    // One geometry binding samples all corners. Other corner entries have
                    // reserved slots but are absent from the linked command chain.
                    if Some(i) != radius && matches!(list.tracks[t as usize].to, AnimatedValue::Radii(_)) {
                        continue;
                    }
                    let mut binding = TrackRecord {
                        head: [TRACK_BINDING, t + 1, next, 0],
                        from: list.tracks[t as usize].pivot.map(f32::to_bits),
                        ..TrackRecord::default()
                    };
                    if Some(i) == radius {
                        binding.reserved[..4].copy_from_slice(&corners.map(|k| if k == t + 1 { 0 } else { k }));
                    }
                    self.track_records[begin + i] = binding;
                    next = first_binding + i as u32;
                }
                at = end;
            }
        }
        self.track_records.extend_from_slice(&stops);
        self.track_stops = stops;
        size_of_val(self.track_records.as_slice())
    }

    /// Sets the time transitions are drawn at, in seconds on the document's clock ([`DisplayList::time`]): a
    /// write of four bytes, and for a transform that moves, its record and those inside it that aren't relative
    /// (the shader evaluates colors and opacities; transforms and rounded clips' corners are worked out here, once each). A host calls it
    /// each frame a transition runs, when the display list didn't change (prepare and patch take the time from
    /// the list).
    pub fn set_time(&mut self, seconds: f64) -> Change {
        let change = Change::when(seconds != self.track_time);
        self.uploaded = 0;
        self.advance(seconds);
        // An animated filter may move what it draws (a drop shadow's offset).
        if !self.animated_filters.is_empty() && !self.occluder_candidates.is_empty() {
            self.occlude();
        }
        self.make_effects(seconds, false);
        // After a patch or a splice of the same frame, its bytes count with theirs.
        if std::mem::take(&mut self.update_fresh) {
            self.update_bytes += self.uploaded;
        } else {
            (self.path, self.fallback, self.update_bytes) = (RenderPath::Time, None, self.uploaded);
        }
        change
    }

    /// Makes the effects' shapes for `seconds` and queues their write, unless they're made for it already and
    /// not `forced` (by a new build or patch, which may have moved them).
    pub(crate) fn make_effects(&mut self, seconds: f64, forced: bool) {
        if !forced && seconds == self.effects_time {
            return;
        }
        profiling::scope!("ruin effects");
        self.effects_time = seconds;
        let had = self.fx.len();
        self.fx.clear();
        for k in 0..self.hosts.len() {
            let radii = self.host_radii(&self.hosts[k]);
            let h = &mut self.hosts[k];
            let Some(e) = &mut h.effect else {
                continue;
            };
            let from = self.fx.len();
            // Its border box in its own units, as the CPU renderer gives it.
            let s = if e.scale > 0.0 { e.scale } else { 1.0 };
            let mut r = h.shape.rect;
            (r.x, r.y, r.w, r.h) = (r.x / s, r.y / s, r.w / s, r.h / s);
            let shape = RRect::new(r, radii.map(|v| corner::scale(v, 1.0 / s)));
            e.call.paint(&mut self.fx, shape, seconds);
            let alpha = self
                .records
                .get(h.cmd)
                .map_or(1.0, |rec| static_fade(&self.cpu_clips, rec.clip));
            self.fx.fade(from, alpha);
            e.instances = from as u32..self.fx.len() as u32;
        }
        self.lights.effects = self.fx.is_lit();
        if forced {
            self.write_effect_globals();
        }
        if self.fx.is_empty() && had == 0 {
            return;
        }
        // Room for twice as many, as an effect's frames draw more shapes or fewer.
        let bytes = size_of_val(self.fx.instances());
        self.fit(Buffer::Effects, 2 * bytes);
        self.write(Src::Effects, 0..self.fx.len());
        self.uploaded += bytes as u64;
    }

    /// Writes the uniforms of each effect's draw: its pass's target size and origin, and its scale.
    pub(crate) fn write_effect_globals(&mut self) {
        if !self.hosts.iter().any(|h| h.effect.is_some()) {
            return;
        }
        let stride = GLOBALS_STRIDE as usize;
        let len = self.hosts.len() * stride;
        self.effect_globals.clear();
        self.effect_globals.resize(len, 0);
        for (k, h) in self.hosts.iter().enumerate() {
            let Some(e) = &h.effect else {
                continue;
            };
            let (origin, size) = self.pass_frame(h.pass);
            let s = if e.scale > 0.0 { e.scale } else { 1.0 };
            let g = [size.0 as f32, size.1 as f32, -origin.0, -origin.1, s, 0.0, 0.0, 0.0];
            self.effect_globals[k * stride..k * stride + 32].copy_from_slice(bytemuck::bytes_of(&g));
        }
        self.fit(Buffer::EffectGlobals, len);
        self.write(Src::EffectGlobals, 0..len);
        self.uploaded += len as u64;
    }

    /// Where effect `slot` draws ([`PassItem::Effect`]) in pass `pass`: `None` when none of it shows.
    pub fn effect_place(&self, pass: usize, slot: usize) -> Option<EffectPlace> {
        let h = &self.hosts[slot];
        let e = h.effect.as_ref()?;
        if e.instances.is_empty() {
            return None;
        }
        let (origin, size) = self.pass_frame(pass);
        let to = |x: i32, o: f32, max: u32| ((x as f32 - o).max(0.0) as u32).min(max);
        let [x0, y0, x1, y1] = h.bounds;
        let (sx0, sy0) = (to(x0, origin.0, size.0), to(y0, origin.1, size.1));
        let (sx1, sy1) = (to(x1, origin.0, size.0), to(y1, origin.1, size.1));
        if sx1 <= sx0 || sy1 <= sy0 {
            return None;
        }
        Some(EffectPlace {
            instances: e.instances.clone(),
            globals: slot as u64 * GLOBALS_STRIDE,
            scissor: [sx0, sy0, sx1 - sx0, sy1 - sy0],
        })
    }

    /// Moves what's worked out here rather than in the shader (animated filters, rounded clips' corners and
    /// transforms) to `seconds`, writing what moved.
    pub(crate) fn move_with_clock(&mut self, seconds: f64) {
        self.animate_filters(seconds);
        self.animate_clips(seconds);
        if !self.motions.is_empty() {
            self.move_transforms(seconds);
        }
    }

    /// [`RenderCore::set_time`], adding what it writes to [`RenderCore::uploaded`].
    pub(crate) fn advance(&mut self, seconds: f64) {
        if seconds == self.track_time || self.cpu_tracks.is_empty() {
            self.track_time = seconds;
            return;
        }
        self.track_time = seconds;
        self.move_with_clock(seconds);
        if let Some(r) = self.move_lights(seconds) {
            self.uploaded += (r.len() * size_of::<TrackRecord>()) as u64;
            self.write(Src::Tracks, r);
        }
        self.time = ((seconds - self.track_base) as f32).to_bits();
        self.uploaded += size_of::<u32>() as u64;
        if !matches!(self.writes.last(), Some(w) if matches!(w.src, Src::Time)) {
            self.writes.push(Write {
                src: Src::Time,
                range: 0..1,
            });
        }
    }
}
