//! Patching and splicing a prepared list in place, as a fresh prepare would draw it.

use super::*;

mod commands;
mod moved;
mod splice;

/// A patch under way: what it has changed so far, for what's written to the GPU after it.
struct Patching {
    /// The build it draws with, over the core's own records.
    b: Build,
    /// The instances written, and those that have another color.
    writes: Vec<Range<u32>>,
    recolors: Vec<Range<u32>>,
    /// The clip records written.
    clip_writes: Vec<usize>,
    /// The stops of clip programs written over their old ones.
    stop_writes: Vec<Range<usize>>,
    /// The transforms that changed, with their records and how (see [`RenderCore::mark_moved`]).
    moves: Vec<(usize, usize, u8)>,
    /// The commands that outgrew their room, drawn anew once the rest is patched.
    grown: Vec<Range<usize>>,
    /// Whether what's opaque isn't now, or the other way, in what's recolored.
    opacity: bool,
    /// The `PopClip` that closes the mask clip being patched.
    closes: Option<usize>,
    /// The first transform record a changed transform altered, and the first that isn't relative: it and every one after it
    /// that isn't are composed again. One that's relative has its record written as it's patched.
    xforms_from: usize,
    deep_from: usize,
    /// The transform records written, from the first to past the last.
    written_from: usize,
    written_to: usize,
    /// The bytes of what moved with a transform.
    clips_moved: u64,
}

impl RenderCore {
    /// A build that goes on from the last: with the core's own records, to change or add to, until
    /// [`RenderCore::take_back`] has them again.
    #[inline]
    fn lend(&mut self) -> Build {
        let mut programs = std::mem::take(&mut self.build_scratch.programs);
        programs.begin_patch();
        Build {
            hot: std::mem::take(&mut self.cpu_hot),
            colors: std::mem::take(&mut self.cpu_colors),
            colds: std::mem::take(&mut self.cpu_colds),
            clips: std::mem::take(&mut self.cpu_clips),
            stops: std::mem::take(&mut self.cpu_stops),
            xforms: std::mem::take(&mut self.cpu_xforms),
            xf_info: std::mem::take(&mut self.xf_info),
            programs,
            layer_budget: self.layer_budget,
            squeeze: self.squeeze,
            edges_from: self.edges_from,
            ..Build::idle()
        }
    }

    /// Has back what it lent to `b`.
    #[inline]
    fn take_back(&mut self, b: &mut Build) {
        self.build_scratch.programs = std::mem::take(&mut b.programs);
        self.cpu_hot = std::mem::take(&mut b.hot);
        self.cpu_colors = std::mem::take(&mut b.colors);
        self.cpu_colds = std::mem::take(&mut b.colds);
        self.cpu_clips = std::mem::take(&mut b.clips);
        self.cpu_stops = std::mem::take(&mut b.stops);
        self.cpu_xforms = std::mem::take(&mut b.xforms);
        self.xf_info = std::mem::take(&mut b.xf_info);
    }

    /// Updates the commands in `ranges` (indices into `list.cmds`) after they changed in place, with the list's
    /// length and every other command the same (its page size may differ): the display list
    /// [`RenderCore::prepare`] last uploaded, patched.
    /// Only their instances are rewritten, in the room each command was given (glyph runs get some to spare, and
    /// unused instances draw nothing). A change that can't be patched (one that needs more instances than that,
    /// or draws outside its layer's texture) falls back to [`RenderCore::prepare`]; returns whether it patched.
    /// A transform it couldn't move or zoom in place two patches in a row (a map's, set each frame) is built loose by
    /// the builds after:
    /// what's inside is bounded by what's around it, and, once zoomed, its paths are covered from their edges at
    /// any scale (no masks), by programs made for a scale it was cut for (or, for one that doesn't scale evenly, a
    /// power of two of it), so the frames after patch it until it's zoomed past what they hold for. Each build
    /// cuts it ahead of the zoom, finer zooming in and coarser zooming out, so it's built again about once each
    /// time the zoom goes 2.6 times further either way. A fresh core draws it so after [`RenderCore::follow`].
    pub fn patch(&mut self, list: &DisplayList, ranges: &[Range<usize>], engine: &mut dyn GlyphSource) -> bool {
        let hot_was = self.cpu_hot.len();
        self.atlas.field_frame = self.atlas.field_frame.wrapping_add(1);
        let patched = self.try_patch(list, ranges, engine).and_then(|()| self.pictures_fit());
        if patched.is_ok() {
            self.xf_seen.clear();
            self.occlude_patched(hot_was);
        } else {
            self.build(list, engine, false);
        }
        self.make_effects(list.time, true);
        match patched {
            Ok(()) => self.took(RenderPath::Patch, None),
            Err(why) => self.took(RenderPath::Rebuilt, Some(why)),
        }
        patched.is_ok()
    }

    /// Draws `list`, the display list last drawn with `edit` spliced in ([`Damage::Splice`](Splice)): what was
    /// cut stops drawing, only what was added is built (its instances, and the records of the transforms, fades and
    /// clips it opens, after the others, drawn in its place among them), and what changed in place is patched,
    /// transitions that started or ended with it included. One it can't splice (what's added is in a layer, or in a
    /// transform a transition moves, or splices left more behind than is drawn) falls back to
    /// [`RenderCore::prepare`], which compacts what they left; returns whether it spliced.
    pub fn splice(&mut self, list: &DisplayList, edit: &Splice, engine: &mut dyn GlyphSource) -> bool {
        let hot_was = self.cpu_hot.len();
        self.atlas.field_frame = self.atlas.field_frame.wrapping_add(1);
        let spliced = self
            .try_splice(list, edit, engine, false)
            .and_then(|bytes| self.try_patch(list, edit.changed(), engine).map(|()| bytes))
            .and_then(|bytes| self.pictures_fit().map(|()| bytes));
        let why = spliced.err();
        let spliced = match spliced {
            Ok(bytes) => {
                self.uploaded += bytes;
                self.occlude_after(hot_was);
                true
            }
            Err(_) => {
                // The commands patched before keep their room to grow in the list built in its place, as they do
                // when it's spliced: text that changes each frame doesn't then outgrow it again and again.
                let count = |r: &[Range<usize>]| r.iter().map(|r| r.len()).sum::<usize>();
                if self.records.len() != list.cmds.len()
                    && self.records.len() + count(edit.added()) == list.cmds.len() + count(edit.cut())
                    && self.changing.len() <= self.records.len()
                {
                    self.changing.resize(self.records.len(), false);
                    edit.apply(&mut self.changing, |_| false);
                }
                self.build(list, engine, true);
                false
            }
        };
        self.make_effects(list.time, true);
        match why {
            None => self.took(RenderPath::Splice, None),
            Some(why) => self.took(RenderPath::Rebuilt, Some(why)),
        }
        spliced
    }

    /// Whether `list`'s projections are drawn as the last full build drew them ([`RenderCore::projection_plan`]):
    /// one that comes to hold a canvas or a filter, or stops holding one, changes from drawn directly to drawn as a
    /// pass, or back. With none, a patch can't add one (a splice can: see `spliced_projection_plan`).
    fn same_projection_plan(&self, list: &DisplayList) -> bool {
        self.projection_plan.is_empty()
            || crate::paint::projection_layers(&list.cmds, DrawnIn::when(list.in_world)) == self.projection_plan
    }

    pub(crate) fn try_patch(
        &mut self,
        list: &DisplayList,
        ranges: &[Range<usize>],
        engine: &mut dyn GlyphSource,
    ) -> Result<(), RenderFallback> {
        profiling::scope!("ruin patch draws");
        self.fallback_cmd = None;
        let zooms = self.find_visits(list, ranges);
        let retrack = self.cpu_tracks != list.tracks || self.track_bindings != list.animated;
        self.patchable(list, retrack)?;
        if zooms && let Some(why) = self.outgrows_transform(list, ranges, Some) {
            return Err(why);
        }
        // The stops the GPU has: a patch writes only what it appends or writes over, unless the buffer grows.
        let stops = (self.cpu_stops.len(), self.capacity(Buffer::Stops));
        let mut p = self.start_patch();
        let visit = std::mem::take(&mut self.patch_visit);
        let mut patched = Ok(());
        for i in visit.iter().flat_map(|r| r.clone()) {
            patched = self.patch_cmd(&mut p, list, i, &visit, engine);
            if patched.is_err() {
                self.fallback_cmd = Some(i as u32);
                break;
            }
        }
        self.patch_visit = visit;
        self.take_back(&mut p.b);
        self.patch_textured.append(&mut p.b.textured);
        // Recolored gradients' stops and strips, written over their old ones.
        p.stop_writes.append(&mut p.b.stops_written);
        self.patch_restopped = std::mem::take(&mut p.b.restopped);
        if patched.is_ok() {
            for &k in &p.clip_writes {
                self.write(Src::Clips, k..k + 1);
            }
        }
        let clips_written = (p.clip_writes.len() * size_of::<ClipRecord>()) as u64;
        self.patch_clips = std::mem::take(&mut p.clip_writes);
        if patched.is_ok() {
            patched = self.move_inside(&mut p, list);
        }
        // Each patched gradient appends its stops; past a bound, a full upload compacts them.
        if patched.is_ok() && self.cpu_stops.len() > 2 * self.prepared_stops + 256 {
            patched = Err(RenderFallback::StopsGrown);
        }
        if let Err(why) = patched {
            self.drop_patch(p, list, why);
            return Err(why);
        }
        self.write_patch(&mut p, clips_written, stops);
        self.find_motions(list);
        if retrack {
            self.make_track_records(list);
            // What moves with the clock is where it is at the list's time, as a build puts it.
            self.move_with_clock(list.time);
        } else {
            self.advance(list.time);
        }
        let shapes_changed = bind_shape_radii(list, &self.records, &self.xf_info, &mut self.track_records);
        // Whether anything but colors and gradients' stops changed, for what's hidden ([`RenderCore::occlude_patched`]).
        let moved = !p.moves.is_empty();
        self.patch_moves = p.moves;
        self.patch_reshaped = moved
            || p.xforms_from < usize::MAX
            || p.written_from < p.written_to
            || p.clips_moved > 0
            || retrack
            || shapes_changed
            || list.size != self.page
            || !p.grown.is_empty();
        self.patch_opacity = p.opacity;
        if retrack || shapes_changed {
            self.write(Src::Tracks, 0..self.track_records.len());
            self.uploaded += size_of_val(self.track_records.as_slice()) as u64;
        }
        if list.canvas != self.canvas {
            self.canvas = list.canvas;
            self.cpu_colors[0] = pack(list.canvas);
            self.write(Src::Colors, 0..1);
            self.uploaded += 4;
        }
        if list.size != self.page {
            self.resize_page(list);
        }
        if !p.grown.is_empty() {
            let edit = Splice::redrawn(p.grown);
            let bytes = self.try_splice(list, &edit, engine, true)?;
            self.uploaded += bytes;
            // They changed, and are likely to again: a build gives them room to grow too.
            self.changing.resize(self.changing.len().max(list.cmds.len()), false);
            for i in edit.added().iter().flat_map(|r| r.clone()) {
                self.changing[i] = true;
            }
        }
        Ok(())
    }

    /// Lists the commands to visit for a patch of `ranges` in `patch_visit`, in one pass over those that changed: a mask clip
    /// that changed is rewritten in place, and everything inside it is built again, so what its new bounds show or hide is
    /// culled again. Says whether any zooms, as few patches do: then what looks for transforms that outgrew what was made
    /// for them needn't go over every command again to find none.
    fn find_visits(&mut self, list: &DisplayList, ranges: &[Range<usize>]) -> bool {
        let mut visit = std::mem::take(&mut self.patch_visit);
        visit.clear();
        let mut zooms = false;
        for r in ranges {
            let mut end = r.end;
            for (i, cmd) in (r.start..).zip(list.cmds.get(r.clone()).unwrap_or_default()) {
                match cmd {
                    Cmd::PushClipPath(_) => end = end.max(clip_end(&list.cmds, i).map_or(usize::MAX, |e| e + 1)),
                    Cmd::PushTransform(t) => zooms |= self.zoomed(i, t),
                    _ => {}
                }
            }
            match visit.last_mut() {
                Some(last) if last.end >= r.start => last.end = last.end.max(end),
                _ => visit.push(r.start..end),
            }
        }
        self.patch_visit = visit;
        zooms
    }

    /// Whether `list` is one that the last build can be patched for, whatever changed in it. `retrack` says that its
    /// transitions are others.
    fn patchable(&mut self, list: &DisplayList, retrack: bool) -> Result<(), RenderFallback> {
        // A canvas color that comes or goes adds or takes away the first instance.
        if !self.same_projection_plan(list) {
            return Err(RenderFallback::ProjectionPlanChanged);
        }
        if !self.prepared {
            return Err(RenderFallback::NotPrepared);
        }
        if self.records.len() != list.cmds.len() {
            return Err(RenderFallback::CommandCountChanged);
        }
        if list.canvas.is_transparent() != self.canvas.is_transparent() {
            return Err(RenderFallback::CanvasChanged);
        }
        // Drawn into a 3D scene, everything's built otherwise, and its canvas is as big as the page.
        if list.in_world != self.in_world() || (list.in_world && list.size != self.page) {
            return Err(RenderFallback::PageResized);
        }
        // Its text is drawn from other fields, or other text is.
        if list.text_fields != self.atlas.text_fields {
            return Err(RenderFallback::PageResized);
        }
        // What a patch draws for the first time is mostly an animation's next frame.
        self.atlas.stable_paths = false;
        // Other transitions are written over the old, after the cold records: more than the buffer has room for
        // are uploaded with them.
        if retrack && self.host_radius_topology_changed(list) {
            return Err(RenderFallback::HostRadius);
        }
        if retrack
            && self
                .cpu_tracks
                .iter()
                .chain(&list.tracks)
                .any(|t| matches!(t.to, AnimatedValue::Filters(_)))
        {
            // Changed filter tracks can change pass topology or the maximum retained bounds.
            return Err(RenderFallback::FilterTrack);
        }
        let needed = self.track_at as usize * size_of::<Cold>() + tracks::track_bytes(list);
        if needed as u64 > self.capacity(Buffer::Colds) {
            return Err(RenderFallback::TrackRoom);
        }
        Ok(())
    }

    /// A patch with nothing patched yet, in the lists of the last.
    #[inline]
    fn start_patch(&mut self) -> Patching {
        let emptied = |mut ranges: Vec<Range<u32>>| {
            ranges.clear();
            ranges
        };
        let colds_written = emptied(std::mem::take(&mut self.patch_colds));
        let mut clip_writes = std::mem::take(&mut self.patch_clips);
        clip_writes.clear();
        let mut moves = std::mem::take(&mut self.patch_moves);
        moves.clear();
        Patching {
            writes: emptied(std::mem::take(&mut self.patch_writes)),
            recolors: emptied(std::mem::take(&mut self.patch_colors)),
            clip_writes,
            stop_writes: Vec::new(),
            moves,
            grown: Vec::new(),
            opacity: false,
            closes: None,
            xforms_from: usize::MAX,
            deep_from: usize::MAX,
            written_from: usize::MAX,
            written_to: 0,
            clips_moved: 0,
            b: Build {
                colds_written,
                patch: Some(Patch::default()),
                ..self.lend()
            },
        }
    }

    /// Keeps the lists of a patch for the next to fill.
    fn keep_lists(&mut self, p: &mut Patching) {
        self.patch_writes = std::mem::take(&mut p.writes);
        self.patch_colors = std::mem::take(&mut p.recolors);
        self.patch_colds = std::mem::take(&mut p.b.colds_written);
    }

    /// Gives up a patch, for the build after it, which has what moved here ready to move again.
    fn drop_patch(&mut self, mut p: Patching, list: &DisplayList, why: RenderFallback) {
        let moved = matches!(
            why,
            RenderFallback::TransformChanged
                | RenderFallback::TransformHoldsPass
                | RenderFallback::TransformZoomed
                | RenderFallback::MaskResized
                | RenderFallback::BackdropResized
        );
        if moved {
            let mut marks = Vec::new();
            for &(i, k, how) in &p.moves {
                self.mark_moved(&mut marks, i, k, list.cmds.len(), how);
            }
            self.mark_unvisited_moves(&mut marks, list);
            self.promote_moves(marks);
        } else {
            self.xf_seen.clear();
        }
        self.keep_lists(&mut p);
    }

    /// Writes what a patch changed to the GPU's buffers. `stops_were` is how many stops they had, and `stops_room` how many
    /// bytes there was room for.
    fn write_patch(&mut self, p: &mut Patching, clips_written: u64, (stops_were, stops_room): (usize, u64)) {
        // The records kept here are what the GPU has: writing a few unchanged ones between two runs of changed
        // ones costs less than another copy (a resize moves a little of everything).
        merge_ranges(&mut p.writes, HOT_GAP);
        merge_ranges(&mut p.recolors, COLOR_GAP);
        merge_ranges(&mut p.b.colds_written, COLD_GAP);
        self.uploaded = clips_written + p.clips_moved;
        for r in &p.writes {
            self.write(Src::Hot, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<Hot>() as u64;
        }
        for r in &p.recolors {
            self.write(Src::Colors, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<u32>() as u64;
        }
        for r in &p.b.colds_written {
            self.write(Src::Colds, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<Cold>() as u64;
        }
        self.keep_lists(p);
        if p.written_from < p.written_to {
            self.write(Src::Xforms, p.written_from..p.written_to);
            self.uploaded += ((p.written_to - p.written_from) * size_of::<XformRecord>()) as u64;
        }
        self.fit(Buffer::Stops, size_of_val(self.cpu_stops.as_slice()));
        if self.capacity(Buffer::Stops) > stops_room {
            // Written whole, so a bigger buffer can start empty.
            self.uploaded += size_of_val(self.cpu_stops.as_slice()) as u64;
            self.write(Src::Stops, 0..self.cpu_stops.len());
        } else {
            // What it appended, and what it wrote over in place.
            let len = self.cpu_stops.len();
            p.stop_writes.push(stops_were.min(len)..len);
            for r in std::mem::take(&mut p.stop_writes) {
                self.uploaded += (r.len() * size_of::<StopRecord>()) as u64;
                self.write(Src::Stops, r);
            }
        }
    }

    /// Takes in that the page grew or shrank: the root pass covers it, and is its size when no view was set.
    fn resize_page(&mut self, list: &DisplayList) {
        self.page = list.size;
        self.passes[0].bounds = [0, 0, list.size.0.ceil() as i32, list.size.1.ceil() as i32];
        // A canvas drawn straight into the root target stays inside the page.
        let page = self.passes[0].bounds;
        for h in self.hosts.iter_mut().filter(|h| h.pass == 0) {
            h.bounds = intersect_px(h.bounds, page);
        }
        if self.view.is_none() {
            let g = self.root_globals(list);
            self.write_root_globals(&g);
            self.uploaded += size_of::<Globals>() as u64;
        }
    }

    /// Lets go of the textures a patch or splice stopped drawing with, or says that the page's pictures no longer suit
    /// their budget at the sizes they're drawn from.
    fn pictures_fit(&mut self) -> Result<(), RenderFallback> {
        let drawn = std::mem::take(&mut self.patch_textured);
        match self.sweep_textures(drawn) {
            true => Err(RenderFallback::AtlasFull),
            false => Ok(()),
        }
    }
}
