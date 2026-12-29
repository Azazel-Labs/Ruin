//! Patching and splicing a prepared list in place, as a fresh prepare would draw it.

use super::*;

impl RenderCore {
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

    /// [`RenderCore::splice`] but for what changed in place: the bytes it wrote, or why it can't. Until
    /// its records are spliced last, the instances it appends draw nothing and the core is as it was, for a
    /// build to move runs from. Transitions that changed are left to the patch after it.
    pub(crate) fn try_splice(
        &mut self,
        list: &DisplayList,
        edit: &Splice,
        engine: &mut dyn GlyphSource,
        roomy: bool,
    ) -> Result<u64, RenderFallback> {
        profiling::scope!("ruin splice draws");
        self.fallback_cmd = None;
        // The commands after what it cuts or adds move: the filters' logs name them where they were.
        self.filter_logs.clear();
        let (cut, added) = (edit.cut(), edit.added());
        let count = |r: &[Range<usize>]| r.iter().map(|r| r.len()).sum::<usize>();
        // Splices leave the records of the clips and transforms they cut behind, as they do instances.
        let (clips_built, xforms_built) = self.records_built;
        if !self.prepared {
            return Err(RenderFallback::NotPrepared);
        }
        if list.size != self.page || list.in_world != self.in_world() || list.text_fields != self.atlas.text_fields {
            return Err(RenderFallback::PageResized);
        }
        if list.cmds.len() + count(cut) != self.records.len() + count(added)
            || cut.last().is_some_and(|r| r.end > self.records.len())
            || added.last().is_some_and(|r| r.end > list.cmds.len())
        {
            return Err(RenderFallback::CommandCountChanged);
        }
        if self.passes[0].items.len() > 2 * self.items_built + 64
            || self.cpu_clips.len() > 2 * clips_built + SPLICE_RECORDS
            || self.cpu_xforms.len() > 2 * xforms_built + SPLICE_RECORDS
        {
            return Err(RenderFallback::TooManyLeftovers);
        }
        let (plan, projections_added) = self.spliced_projection_plan(list, edit)?;
        // A canvas or effect cut leaves a slot behind: a build drops it.
        if self.hosts.iter().any(|h| cut.iter().any(|r| r.contains(&h.cmd))) {
            return Err(RenderFallback::HostCut);
        }
        let gone: usize = cut
            .iter()
            .flat_map(|r| &self.records[r.clone()])
            .map(|r| r.count as usize)
            .sum();
        let dead = self.dead + gone;
        if dead > (self.cpu_hot.len() - self.dead).max(SPLICE_ROOM) {
            return Err(RenderFallback::DeadInstances);
        }
        // Each run added draws in the root pass with what was open where it goes (what was open for the command
        // after it, or after the one before it), and in order: right after the instances of the nearest command
        // before it that drew, or else right before those of the nearest after it, with nothing between that
        // draws apart from the root pass's instances (a layer, mask or canvas).
        let mut work = std::mem::take(&mut self.splice_work);
        work.anchors.clear();
        work.opened.clear();
        let kept = |i: usize| edit.was(i).map(|k| self.records[k]).filter(|rec| rec.pass == 0);
        let walks = |cmd: &Cmd| {
            cmd.draws_only()
                || matches!(
                    cmd,
                    Cmd::PushTransform(_)
                        | Cmd::PopTransform
                        | Cmd::PushProjection(_)
                        | Cmd::PopProjection
                        | Cmd::PushClip(_)
                        | Cmd::PushClipPath(_)
                        | Cmd::PopClip
                        | Cmd::PushOpacity { .. }
                        | Cmd::PopOpacity
                )
        };
        let drew = |i: usize| match kept(i) {
            Some(rec) if walks(&list.cmds[i]) => Some((rec.count > 0).then_some(rec)),
            _ => None,
        };
        // Whether a transition moves transform `x` or one it's in.
        let in_motion = |mut x: u32| {
            while x != 0 {
                if self.xf_info[x as usize].moving {
                    return true;
                }
                x = self.xf_info[x as usize].parent;
            }
            false
        };
        for r in added {
            let cmds = &list.cmds[r.clone()];
            if !Cmd::splice_in_groups(cmds) {
                self.splice_work = work;
                self.fallback_cmd = Some(r.start as u32);
                return Err(RenderFallback::NotInGroups);
            }
            let open = match (r.end < list.cmds.len()).then(|| kept(r.end)).flatten() {
                Some(rec) => Some((rec.clip, rec.xform)),
                None => match r.start.checked_sub(1).map(|i| (kept(i), &list.cmds[i])) {
                    None => Some((0, 0)),
                    Some((Some(rec), Cmd::PushTransform(_))) => Some((rec.clip, rec.first)),
                    Some((Some(rec), Cmd::PopTransform)) => Some((rec.clip, self.xf_info[rec.xform as usize].parent)),
                    // A projection drawn directly is a transform record, as a transform's is.
                    Some((Some(rec), Cmd::PushProjection(_))) if rec.first != LAYERED => Some((rec.clip, rec.first)),
                    Some((Some(rec), Cmd::PopProjection)) if self.xf_info[rec.xform as usize].h.is_some() => {
                        Some((rec.clip, self.xf_info[rec.xform as usize].parent))
                    }
                    Some((Some(rec), cmd)) if cmd.draws_only() => Some((rec.clip, rec.xform)),
                    _ => None,
                },
            };
            let back = (r.start.saturating_sub(SPLICE_WALK)..r.start)
                .rev()
                .map(drew)
                .take_while(Option::is_some)
                .find_map(|d| d.flatten())
                .map(|rec| (rec, true));
            let anchor = back.or_else(|| {
                (r.end..list.cmds.len().min(r.end + SPLICE_WALK))
                    .map(drew)
                    .take_while(Option::is_some)
                    .find_map(|d| d.flatten())
                    .map(|rec| (rec, false))
            });
            let (Some(open), Some(anchor)) = (open, anchor) else {
                self.splice_work = work;
                self.fallback_cmd = Some(r.start as u32);
                return Err(RenderFallback::NoAnchor);
            };
            // A transform added inside one a transition moves is numbered after every other, not with those
            // inside it, which are the ones `move_transforms` moves with it; a clip path pins it where it is.
            if open.1 != 0
                && in_motion(open.1)
                && cmds
                    .iter()
                    .any(|c| matches!(c, Cmd::PushTransform(_) | Cmd::PushProjection(_) | Cmd::PushClipPath(_)))
            {
                self.splice_work = work;
                self.fallback_cmd = Some(r.start as u32);
                return Err(RenderFallback::TransformInMotion);
            }
            work.opened.push(open);
            work.anchors.push(anchor);
        }
        // What's added, built after what's there.
        self.atlas.stable_paths = true;
        let (hot_from, colds_from, stops_from) = (self.cpu_hot.len(), self.cpu_colds.len(), self.cpu_stops.len());
        let (clips_were, xforms_were) = (self.cpu_clips.len(), self.cpu_xforms.len());
        let deep_were = self.xf_deep.len();
        let mut passes = std::mem::take(&mut work.passes);
        passes.truncate(1);
        if passes.is_empty() {
            passes.push(Pass {
                bounds: self.passes[0].bounds,
                items: Vec::new(),
                composited: true,
                target: 0,
                offset: [0; 2],
                late: false,
                kind: PassKind::Root,
            });
        }
        passes[0].items.clear();
        let mut open = std::mem::take(&mut work.open);
        open.clear();
        open.push((0, 1.0, [0.0; 4], 0));
        let mut b = Build {
            hot: std::mem::take(&mut self.cpu_hot),
            colors: std::mem::take(&mut self.cpu_colors),
            colds: std::mem::take(&mut self.cpu_colds),
            colds_written: Vec::new(),
            clips: std::mem::take(&mut self.cpu_clips),
            stops: std::mem::take(&mut self.cpu_stops),
            stops_written: Vec::new(),
            restopped: Vec::new(),
            xforms: std::mem::take(&mut self.cpu_xforms),
            xf_info: std::mem::take(&mut self.xf_info),
            passes,
            hosts: Vec::new(),
            open,
            masks: Vec::new(),
            item_pool: Vec::new(),
            programs: Programs::default(),
            clip: 0,
            xform: 0,
            full: false,
            images_full: false,
            textured: Vec::new(),
            records: Vec::new(),
            patch: None,
            roomy,
            prev: Prev::default(),
            prev_shift: 0,
            index: 0,
            run_key: 0,
            run_whole: NOT_WHOLE,
            moving: false,
            motion_scales: [1.0; 2],
            motion_reshapes: false,
            rounding: false,
            any_moving: !self.motions.is_empty(),
            layer_budget: self.layer_budget,
            layer_texels: 0,
            path_texels: 0.0,
            path_budget: f32::INFINITY,
            squeeze: self.squeeze,
            edges_from: self.edges_from,
            faded: Vec::new(),
            blends: Vec::new(),
            filters: Vec::new(),
            projections: Vec::new(),
            // Every projection added is drawn directly (see `spliced_projection_plan`).
            projection_plan: vec![false; projections_added],
            projection_next: 0,
            animated_filters: Vec::new(),
            filter_logs: Vec::new(),
            backdrops: Vec::new(),
            clips_through: std::mem::take(&mut self.clips_through),
            masks_through: Vec::new(),
            backdrops_through: Vec::new(),
            in_world: false,
            sheet: None,
        };
        let through_were = b.clips_through.len();
        work.records.clear();
        work.items.clear();
        for (k, r) in added.iter().enumerate() {
            (b.clip, b.xform) = work.opened[k];
            for i in r.clone() {
                let record = b.step(list, i, &list.cmds[i], &mut self.atlas, engine);
                work.records.push(record);
            }
            work.items.extend(b.passes[0].items.drain(..).map(|item| (k, item)));
        }
        let failed = b.full || b.images_full;
        let b_textured = b.textured;
        (self.cpu_hot, self.cpu_colors, self.cpu_colds) = (b.hot, b.colors, b.colds);
        (self.cpu_clips, self.cpu_stops, self.cpu_xforms, self.xf_info) = (b.clips, b.stops, b.xforms, b.xf_info);
        (work.passes, work.open) = (b.passes, b.open);
        // The clips added inside transforms, after the others: a clip is still opened after those around it.
        self.clips_through = b.clips_through;
        if failed {
            self.cpu_hot.truncate(hot_from);
            self.cpu_colors.truncate(hot_from);
            self.cpu_colds.truncate(colds_from);
            self.cpu_clips.truncate(clips_were);
            self.clips_through.truncate(through_were);
            self.cpu_stops.truncate(stops_from);
            self.cpu_xforms.truncate(xforms_were);
            self.xf_info.truncate(xforms_were);
            self.splice_work = work;
            return Err(RenderFallback::AtlasFull);
        }
        self.mark_plain_clips(clips_were);
        // The transforms added that a patch composes again (see `xf_deep`).
        debug_assert_eq!(self.xf_deep.len(), deep_were);
        self.xf_deep
            .extend((xforms_were as u32..self.xf_info.len() as u32).filter(|&k| !self.xf_info[k as usize].relative));
        // One only moving from its parent that now has a transform inside isn't any more, as a build makes it: a
        // patch that moves it then composes what's inside it again.
        let mut bytes = 0;
        for (k, r) in added.iter().enumerate() {
            let x = work.opened[k].1 as usize;
            if x != 0
                && self.xf_info[x].relative
                && list.cmds[r.clone()]
                    .iter()
                    .any(|c| matches!(c, Cmd::PushTransform(_) | Cmd::PushProjection(_)))
            {
                let xf = xf_at(&self.xf_info, x);
                (self.xf_info[x].xf, self.xf_info[x].relative) = (xf, false);
                self.cpu_xforms[x] = XformRecord::of(&xf);
                self.write(Src::Xforms, x..x + 1);
                bytes += size_of::<XformRecord>() as u64;
                let at = self.xf_deep.partition_point(|&d| (d as usize) < x);
                self.xf_deep.insert(at, x as u32);
            }
        }
        // What was cut stops drawing: its instances come out of the items that drew them, and let go of their textures.
        self.patch_textured.extend(b_textured);
        for i in cut.iter().flat_map(|r| r.clone()) {
            let rec = self.records[i];
            if rec.count > 0 {
                let from = self.textured.partition_point(|&k| k < rec.first);
                let to = self.textured.partition_point(|&k| k < rec.first + rec.count);
                self.textured.drain(from..to);
                carve(
                    &mut self.passes[rec.pass as usize].items,
                    rec.first..rec.first + rec.count,
                );
            }
        }
        // What was added draws beside its anchor.
        for (k, &(rec, after)) in work.anchors.iter().enumerate() {
            let at = if after { rec.first + rec.count - 1 } else { rec.first };
            let items = &mut self.passes[0].items;
            let Some(i) = items
                .iter()
                .position(|item| matches!(item, PassItem::Instances(r) if r.contains(&at)))
            else {
                self.splice_work = work;
                self.fallback_cmd = added.get(k).map(|r| r.start as u32);
                return Err(RenderFallback::NoAnchor);
            };
            let PassItem::Instances(r) = items[i].clone() else {
                unreachable!("an instance range")
            };
            let split = if after { at + 1 } else { at };
            work.seq.clear();
            let put = |seq: &mut Vec<PassItem>, item: PassItem| match (seq.last_mut(), &item) {
                (Some(PassItem::Instances(a)), PassItem::Instances(b)) if a.end == b.start && !b.is_empty() => {
                    a.end = b.end
                }
                _ if matches!(&item, PassItem::Instances(b) if b.is_empty()) => {}
                _ => seq.push(item),
            };
            put(&mut work.seq, PassItem::Instances(r.start..split));
            for (_, item) in work.items.iter().filter(|(run, _)| *run == k) {
                put(&mut work.seq, item.clone());
            }
            put(&mut work.seq, PassItem::Instances(split..r.end));
            items.splice(i..i + 1, work.seq.drain(..));
        }
        // The records last: from here on, the core draws the list as it is now.
        let mut new = work.records.iter().copied();
        let before = self.records.len();
        edit.apply(&mut self.records, |_| {
            new.next().expect("a record for every command added")
        });
        if self.changing.len() == before {
            edit.apply(&mut self.changing, |_| false);
        } else {
            self.changing.clear();
        }
        for h in &mut self.hosts {
            h.cmd = edit.moved(h.cmd).expect("a slot isn't cut");
        }
        // A mask cut isn't drawn: what moves it goes with it.
        self.masks_through
            .retain_mut(|m| edit.moved(m.cmd).map(|cmd| m.cmd = cmd).is_some());
        self.backdrops_through
            .retain_mut(|b| edit.moved(b.cmd).map(|cmd| b.cmd = cmd).is_some());
        self.dead = dead;
        self.splice_work = work;
        self.projection_plan = plan;
        // What was appended is written, or the whole buffer when it grew (it starts empty).
        let colds_len = self.cpu_colds.len();
        let tracks_moved = colds_len as u32 != self.track_at;
        self.track_at = colds_len as u32;
        let track_bytes = size_of_val(self.track_records.as_slice());
        // Room for the transitions the patch after it makes, if they changed.
        let track_room = track_bytes.max(tracks::track_bytes(list));
        let lens = [
            (
                Buffer::Instances,
                Src::Hot,
                hot_from,
                self.cpu_hot.len(),
                size_of::<Hot>(),
                0,
            ),
            (Buffer::Colors, Src::Colors, hot_from, self.cpu_colors.len(), 4, 0),
            (
                Buffer::Colds,
                Src::Colds,
                colds_from,
                colds_len,
                size_of::<Cold>(),
                track_room,
            ),
            (
                Buffer::Clips,
                Src::Clips,
                clips_were,
                self.cpu_clips.len(),
                size_of::<ClipRecord>(),
                0,
            ),
            (
                Buffer::Stops,
                Src::Stops,
                stops_from,
                self.cpu_stops.len(),
                size_of::<StopRecord>(),
                0,
            ),
            (
                Buffer::Xforms,
                Src::Xforms,
                xforms_were,
                self.cpu_xforms.len(),
                size_of::<XformRecord>(),
                0,
            ),
        ];
        for (buffer, src, from, len, size, more) in lens {
            if from == len {
                continue;
            }
            let was = self.capacity(buffer);
            self.fit(buffer, len * size + more);
            let from = if self.capacity(buffer) > was { 0 } else { from };
            self.write(src, from..len);
            bytes += ((len - from) * size) as u64;
        }
        // The transitions' records follow the cold records, and every pass says where.
        if tracks_moved {
            for i in 0..self.passes.len() {
                let at = i * GLOBALS_STRIDE as usize;
                let mut g: Globals = bytemuck::pod_read_unaligned(&self.cpu_globals[at..at + size_of::<Globals>()]);
                g.tracks = self.track_at;
                self.cpu_globals[at..at + size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(&g));
            }
            self.write(Src::Globals, 0..self.cpu_globals.len());
            bytes += self.cpu_globals.len() as u64;
            // Unless the transitions changed: the patch after it makes them anew and writes them all.
            if !self.track_records.is_empty() && self.cpu_tracks == list.tracks && self.track_bindings == list.animated
            {
                self.write(Src::Tracks, 0..self.track_records.len());
                self.write(Src::Time, 0..4);
                bytes += track_bytes as u64;
            }
        }
        Ok(bytes)
    }

    /// How `list`'s projections are drawn with `edit` spliced in, and how many of them it adds: those kept as they
    /// were drawn ([`RenderCore::projection_plan`]), those added directly. One added that would be drawn as a pass
    /// (it holds a clip path), one cut that was, or one kept that would now be drawn otherwise (a clip path
    /// added inside it, or cut from it) builds again.
    fn spliced_projection_plan(&self, list: &DisplayList, edit: &Splice) -> Result<(Vec<bool>, usize), RenderFallback> {
        let added = edit.added();
        let adds = |c: &Cmd| matches!(c, Cmd::PushProjection(_));
        if self.projection_plan.is_empty() && !added.iter().any(|r| list.cmds[r.clone()].iter().any(adds)) {
            return Ok((Vec::new(), 0));
        }
        // Only a projection's record is `LAYERED` of those a splice cuts (no layer is cut).
        if edit
            .cut()
            .iter()
            .any(|r| self.records[r.clone()].iter().any(|rec| rec.first == LAYERED))
        {
            return Err(RenderFallback::ProjectionPlanChanged);
        }
        let plan = crate::paint::projection_layers(&list.cmds, DrawnIn::when(list.in_world));
        let (mut k, mut new, mut run) = (0, 0, 0);
        for (i, c) in list.cmds.iter().enumerate() {
            if !adds(c) {
                continue;
            }
            while added.get(run).is_some_and(|r| r.end <= i) {
                run += 1;
            }
            let layered = match added.get(run).is_some_and(|r| r.contains(&i)) {
                true => {
                    new += 1;
                    false
                }
                false => edit.was(i).is_none_or(|j| self.records[j].first == LAYERED),
            };
            if plan[k] != layered {
                return Err(RenderFallback::ProjectionPlanChanged);
            }
            k += 1;
        }
        Ok((plan, new))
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
        // The commands to visit, in one pass over those that changed: a mask clip that changed is rewritten in
        // place, and everything inside it is built again, so what its new bounds show or hide is culled again.
        let mut visit = std::mem::take(&mut self.patch_visit);
        visit.clear();
        for r in ranges {
            let mut end = r.end;
            for i in r.clone() {
                if let Some(Cmd::PushClipPath(_)) = list.cmds.get(i) {
                    end = end.max(clip_end(&list.cmds, i).map_or(usize::MAX, |e| e + 1));
                }
            }
            match visit.last_mut() {
                Some(last) if last.end >= r.start => last.end = last.end.max(end),
                _ => visit.push(r.start..end),
            }
        }
        self.patch_visit = visit;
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
        let retrack = self.cpu_tracks != list.tracks || self.track_bindings != list.animated;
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
        let mut colds_written = std::mem::take(&mut self.patch_colds);
        colds_written.clear();
        // The stops the GPU has: a patch writes only what it appends or writes over, unless the buffer grows.
        let (stops_were, stops_room) = (self.cpu_stops.len(), self.capacity(Buffer::Stops));
        let mut b = Build {
            hot: std::mem::take(&mut self.cpu_hot),
            colors: std::mem::take(&mut self.cpu_colors),
            colds: std::mem::take(&mut self.cpu_colds),
            colds_written,
            clips: std::mem::take(&mut self.cpu_clips),
            stops: std::mem::take(&mut self.cpu_stops),
            stops_written: Vec::new(),
            restopped: Vec::new(),
            xforms: std::mem::take(&mut self.cpu_xforms),
            xf_info: std::mem::take(&mut self.xf_info),
            passes: Vec::new(),
            hosts: Vec::new(),
            open: Vec::new(),
            masks: Vec::new(),
            item_pool: Vec::new(),
            programs: Programs::default(),
            clip: 0,
            xform: 0,
            full: false,
            images_full: false,
            textured: Vec::new(),
            records: Vec::new(),
            patch: Some(Patch::default()),
            roomy: false,
            prev: Prev::default(),
            prev_shift: 0,
            index: 0,
            run_key: 0,
            run_whole: NOT_WHOLE,
            moving: false,
            motion_scales: [1.0; 2],
            motion_reshapes: false,
            rounding: false,
            any_moving: false,
            layer_budget: self.layer_budget,
            layer_texels: 0,
            path_texels: 0.0,
            path_budget: f32::INFINITY,
            squeeze: self.squeeze,
            edges_from: self.edges_from,
            faded: Vec::new(),
            blends: Vec::new(),
            filters: Vec::new(),
            projections: Vec::new(),
            projection_plan: Vec::new(),
            projection_next: 0,
            animated_filters: Vec::new(),
            filter_logs: Vec::new(),
            backdrops: Vec::new(),
            clips_through: Vec::new(),
            masks_through: Vec::new(),
            backdrops_through: Vec::new(),
            in_world: false,
            sheet: None,
        };
        let mut writes = std::mem::take(&mut self.patch_writes);
        writes.clear();
        let mut recolors = std::mem::take(&mut self.patch_colors);
        recolors.clear();
        // Whether what's opaque isn't now, or the other way, in what's recolored.
        let mut opacity = false;
        let visit = std::mem::take(&mut self.patch_visit);
        let mut clip_writes = std::mem::take(&mut self.patch_clips);
        clip_writes.clear();
        // The stops of clip programs written over their old ones.
        let mut stop_writes: Vec<Range<usize>> = Vec::new();
        // The `PopClip` that closes the mask clip being patched.
        let mut closes = None;
        // The first transform record a changed transform altered, and the first that isn't relative: it and every
        // one after it that isn't are composed again. One that's relative has its record written here.
        let (mut xforms_from, mut deep_from) = (usize::MAX, usize::MAX);
        let (mut written_from, mut written_to) = (usize::MAX, 0);
        let mut ok = true;
        // Why `ok` went false.
        let mut why = RenderFallback::Outgrown;
        // The commands that outgrew their room, drawn anew once the rest is patched.
        let mut grown: Vec<Range<usize>> = Vec::new();
        // The transforms that changed, with their records and how (see `RenderCore::mark_moved`).
        let mut moves = std::mem::take(&mut self.patch_moves);
        moves.clear();
        // The command being patched: the one that fell back, when one did.
        let mut at = None;
        for i in visit.iter().flat_map(|r| r.clone()) {
            at = Some(i as u32);
            let (Some(cmd), Some(&rec)) = (list.cmds.get(i), self.records.get(i)) else {
                (ok, why) = (false, RenderFallback::CommandCountChanged);
                break;
            };
            // A backdrop moved with a box that was resized (a hover card filled for another place) keeps its passes
            // while they hold its clip's new shape.
            if self.reshape_backdrop(list, i, &mut b.clips, &mut clip_writes) {
                continue;
            }
            match cmd {
                Cmd::PushClipPath(c) if closes.is_none() => {
                    let Some(end) = clip_end(&list.cmds, i) else {
                        (ok, why) = (false, RenderFallback::ClipPathChanged);
                        break;
                    };
                    // Only drawing inside, through transforms and projections drawn directly (a piece of a 3D
                    // scene, in the clip it was cut by): a clip, layer or canvas there was built against the old one.
                    let opens = list.cmds[i + 1..end].iter().any(|c| {
                        matches!(
                            c,
                            Cmd::PushClip(_)
                                | Cmd::PushClipPath(_)
                                | Cmd::PushLayer { .. }
                                | Cmd::PushOpacity { .. }
                                | Cmd::PushMask { .. }
                                | Cmd::PushFilter(_)
                                | Cmd::Backdrop { .. }
                                | Cmd::Host { .. }
                                | Cmd::Effect { .. }
                        )
                    }) || (i + 1..end).any(|k| {
                        matches!(list.cmds[k], Cmd::PushProjection(_))
                            && (self.projection_plan.is_empty() || self.records[k].first == LAYERED)
                    });
                    if opens {
                        (ok, why) = (false, RenderFallback::ClipPathChanged);
                        break;
                    }
                    closes = Some(end);
                    // The clip's record is the one what's inside it was drawn in.
                    if end == i + 1 {
                        continue;
                    }
                    let index = self.records[i + 1].clip as usize;
                    b.clip = rec.clip;
                    b.xform = rec.xform;
                    let from = b.stops.len();
                    let mut record = b.clip_path(c, &mut self.atlas);
                    if b.full || index >= b.clips.len() {
                        (ok, why) = (false, RenderFallback::ClipPathChanged);
                        break;
                    }
                    // One covered exactly that keeps its program's length writes it over the old.
                    if let Some(r) = reuse_program(&b.clips[index], &mut record, from, &mut b.stops) {
                        stop_writes.push(r);
                    }
                    b.clips[index] = record;
                    clip_writes.push(index);
                    continue;
                }
                Cmd::PopClip if closes == Some(i) => {
                    closes = None;
                    continue;
                }
                Cmd::PushLayer { opacity, .. } if rec.count == 1 || rec.first == NO_COMPOSITE => {
                    // The composite's opacity is in its cold record, and the transition of it in its kind.
                    if rec.count == 1 {
                        let at = rec.first as usize;
                        let more = b.hot[at].more;
                        b.colds[more as usize].param = *opacity;
                        b.colds_written.push(more..more + 1);
                        if tag(&mut b.hot[at..at + 1], track_of(list, i)) {
                            writes.push(rec.first..rec.first + 1);
                        }
                    }
                    continue;
                }
                // A layer built as a fade past the budget has its fade's record, as a `PushOpacity` does.
                Cmd::PushOpacity { opacity } | Cmd::PushLayer { opacity, .. }
                    if matches!(cmd, Cmd::PushOpacity { .. }) || (rec.count == 0 && rec.first != NO_COMPOSITE) =>
                {
                    // Everything inside refers to its record: rewriting that fades it all.
                    let k = rec.first as usize;
                    match b.clips.get_mut(k) {
                        Some(c) if c.fades() => {
                            c.rect[0] = *opacity;
                            c.flags = FADES | track_of(list, i) << 16;
                            clip_writes.push(k);
                        }
                        _ => {
                            (ok, why) = (false, RenderFallback::ClipChanged);
                            break;
                        }
                    }
                    continue;
                }
                // The end of a fade holds nothing.
                Cmd::PopOpacity => continue,
                Cmd::PushTransform(t) => {
                    // Everything inside refers to its record: rewriting that moves it all. One that's relative
                    // stays so only while it only moves. One a transition moves is its value now, and one that
                    // starts or stops moving is built again.
                    let k = rec.first as usize;
                    let motion = motion_of(list, i);
                    let t = &match motion {
                        Some(m) => list.tracks[m].transform_at(list.time).unwrap_or(*t),
                        None => *t,
                    };
                    // One a patch changes where it can't patch it is built loose next time (see
                    // [`XfInfo::loose`]); one a transition moves is built moving while it does.
                    if let Some(info) = b.xf_info.get(k).filter(|info| motion.is_none() && info.local != *t) {
                        moves.push((i, k, moved_how(&info.local, t)));
                    }
                    if let (Some(m), Some(info)) = (motion, b.xf_info.get_mut(k))
                        && info.moving
                    {
                        let track = &list.tracks[m];
                        let scales = track.scales();
                        let now = Motion {
                            most: scales[1],
                            reshapes: track.reshapes(),
                        };
                        // Another transition of it, that has the text inside drawn otherwise.
                        if info.text_motion() != now && !info.holds_text_motion(now) {
                            (ok, why) = (false, RenderFallback::TransformChanged);
                            break;
                        }
                        if !info.motion_paths && info.motion != scales {
                            info.motion = scales;
                            xforms_from = xforms_from.min(k);
                            deep_from = deep_from.min(k);
                        }
                    }
                    match b.xf_info.get_mut(k) {
                        Some(info) if info.moving != motion.is_some() => {
                            (ok, why) = (false, RenderFallback::TransformChanged);
                            break;
                        }
                        // Another transition of it, that scales it past what the paths inside were made for.
                        Some(info) if motion.is_some_and(|m| !info.holds_motion(list.tracks[m].scales())) => {
                            (ok, why) = (false, RenderFallback::TransformChanged);
                            break;
                        }
                        // One the same (a range joined across it) changes nothing.
                        Some(info) if info.local == *t => {}
                        Some(info) if info.simple && k > 0 && (!info.relative || vector::is_translation(t)) => {
                            info.local = *t;
                            xforms_from = xforms_from.min(k);
                            if info.relative {
                                b.xforms[k] = XformRecord::at(&b.xf_info, k);
                                (written_from, written_to) = (written_from.min(k), written_to.max(k + 1));
                            } else {
                                deep_from = deep_from.min(k);
                            }
                        }
                        _ => {
                            (ok, why) = (false, RenderFallback::TransformHoldsPass);
                            break;
                        }
                    }
                    continue;
                }
                // A projection drawn directly is a transform record too: rewriting it turns all that's inside. One
                // that turns into or out of view (a face behind it, through a map that flattens it) is built again:
                // text inside draws from glyph fields only while it's seen in perspective.
                Cmd::PushProjection(h) if rec.first != LAYERED && !self.projection_plan.is_empty() => {
                    let k = rec.first as usize;
                    let seen = |h: &vector::Projective| vector::invert_projective(h).is_some();
                    match b.xf_info.get_mut(k) {
                        Some(info) if info.h == Some(*h) => {}
                        Some(info) if info.h.is_some_and(|was| seen(&was) != seen(h)) => {
                            (ok, why) = (false, RenderFallback::TransformChanged);
                            break;
                        }
                        Some(info) if info.h.is_some() && info.simple && k > 0 => {
                            info.h = Some(*h);
                            xforms_from = xforms_from.min(k);
                            deep_from = deep_from.min(k);
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                    continue;
                }
                // The end of a transform holds nothing: one in a range is the end of a group the range was joined
                // across. Nor does a projection's drawn directly (drawn through its record, which is open there).
                Cmd::PopTransform => continue,
                Cmd::PopProjection
                    if !self.projection_plan.is_empty()
                        && b.xf_info.get(rec.xform as usize).is_some_and(|x| x.h.is_some()) =>
                {
                    continue;
                }
                // A filter whose steps only changed parameters its passes have room for rewrites them in place;
                // its end holds nothing. One that can't is built again, with room to change more.
                Cmd::PushFilter(steps) => {
                    let log = self.filter_logs.binary_search_by_key(&i, |l| l.cmd);
                    if let Ok(k) = log
                        && self.filter_logs[k].rewrite(
                            steps,
                            &mut b.hot,
                            &mut b.colds,
                            &mut b.colds_written,
                            &mut writes,
                        )
                    {
                        continue;
                    }
                    if self.changing.len() < list.cmds.len() {
                        self.changing.resize(list.cmds.len(), false);
                    }
                    self.changing[i] = true;
                    (ok, why) = (false, RenderFallback::PassChanged);
                    break;
                }
                Cmd::PopFilter => continue,
                Cmd::PushClip(_)
                | Cmd::PushClipPath(_)
                | Cmd::PopClip
                | Cmd::PopLayer
                | Cmd::PushMask { .. }
                | Cmd::MaskContent
                | Cmd::PopMask
                | Cmd::PushProjection(_)
                | Cmd::PopProjection
                | Cmd::Backdrop { .. } => {
                    (ok, why) = (false, RenderFallback::PassChanged);
                    break;
                }
                // On a sheet of its own: a build makes that again.
                Cmd::Host { .. } | Cmd::Effect { .. } if list.in_world && rec.pass == 0 => {
                    (ok, why) = (false, RenderFallback::HostChanged);
                    break;
                }
                Cmd::Host { node, shape } => {
                    // A canvas drawn straight into its pass moves with no upload. One with a texture of its
                    // own, or one coming into or out of view, needs a new texture or pass.
                    let shape = &host_shape(&xf_at(&b.xf_info, rec.xform as usize), shape);
                    let page = self.passes[rec.pass as usize].bounds;
                    let bounds = host_bounds(shape, b.clips[rec.clip as usize].bounds, page);
                    let Some(h) = self.hosts.iter_mut().find(|h| h.cmd == i) else {
                        (ok, why) = (false, RenderFallback::HostChanged);
                        break;
                    };
                    if h.shape == *shape && h.node == *node {
                        continue;
                    }
                    match bounds {
                        Some(b) if !h.masked && shape.is_rect() && h.node == *node => {
                            h.shape = *shape;
                            h.bounds = b;
                        }
                        _ => {
                            (ok, why) = (false, RenderFallback::HostChanged);
                            break;
                        }
                    }
                    continue;
                }
                Cmd::Effect {
                    node,
                    shape,
                    scale,
                    call,
                } => {
                    // An effect that moved, or whose inputs changed (set live, or a transition of them starting or
                    // ending), draws where it is now with what it has now: its shapes are made again each frame. One
                    // drawn another way, or coming into or out of view, is in another pass's items.
                    let shape = host_shape(&xf_at(&b.xf_info, rec.xform as usize), shape);
                    let page = self.passes[rec.pass as usize].bounds;
                    let bounds = host_bounds(
                        &shape.outset(call.reach * scale),
                        b.clips[rec.clip as usize].bounds,
                        page,
                    );
                    let Some(h) = self.hosts.iter_mut().find(|h| h.cmd == i) else {
                        (ok, why) = (false, RenderFallback::HostChanged);
                        break;
                    };
                    match (&mut h.effect, bounds) {
                        (Some(e), Some(bounds)) if h.node == *node && e.scale == *scale => {
                            e.call = call.clone();
                            (h.shape, h.bounds) = (shape, bounds);
                        }
                        _ => {
                            (ok, why) = (false, RenderFallback::HostChanged);
                            break;
                        }
                    }
                    continue;
                }
                _ => {}
            }
            // A box that only changed color keeps its instance and takes the new color.
            if rec.count == 1 && closes.is_none() && track_of(list, i) == 0 {
                let at = rec.first as usize;
                if let Some(color) = cmd::only_recolored(cmd, &b.hot[at], &b.colds) {
                    if b.colors[at] != color {
                        opacity |= opacity_changes(b.colors[at], color);
                        b.colors[at] = color;
                        recolors.push(rec.first..rec.first + 1);
                    }
                    if self.changing.len() < list.cmds.len() {
                        self.changing.resize(list.cmds.len(), false);
                    }
                    self.changing[i] = true;
                    let r = &mut self.records[i];
                    (r.key, r.at, r.whole) = (0, [0.0; 2], NOT_WHOLE);
                    continue;
                }
            }
            // A glyph run that only changed color (a theme, a hover) keeps its instances and takes the new color.
            // Inside a mask clip that changed, it's culled against the clip's new bounds again.
            let mut key = 0;
            let mut at = [0.0; 2];
            let stale = rec.key == STALE_KEY;
            if let Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs,
            } = cmd
            {
                at = run_at(*origin);
                key = if stale {
                    STALE_KEY
                } else {
                    glyph_key(*font, *size, [*skew, *blur, *stroke], *mask, list.run(*glyphs))
                };
                if !stale && key == rec.key && at == rec.at && closes.is_none() {
                    let color = pack(*color);
                    let range = rec.first as usize..(rec.first + rec.count) as usize;
                    // It may start or stop following a transition too (see `tag`).
                    let track = track_of(list, i) << 16;
                    let (mut recolored, mut retagged) = (false, false);
                    for (h, c) in b.hot[range.clone()].iter_mut().zip(&mut b.colors[range]) {
                        let kind = (h.kind & KIND) | track;
                        retagged |= kind != h.kind;
                        h.kind = kind;
                        if kind & KIND == BARE_GLYPH && *c != color {
                            *c = color;
                            recolored = true;
                        }
                    }
                    if retagged {
                        writes.push(rec.first..rec.first + rec.count);
                    }
                    if recolored {
                        recolors.push(rec.first..rec.first + rec.count);
                    }
                    continue;
                }
            }
            b.clip = rec.clip;
            b.xform = rec.xform;
            let end = (rec.first + rec.count) as usize;
            b.patch = Some(Patch {
                at: rec.first as usize,
                end,
                within: (rec.pass > 0).then(|| self.passes[rec.pass as usize].bounds.map(|v| v as f32)),
                fits: true,
                // A glyph run with other glyphs draws other instances: they're written without comparing each.
                changed: matches!(cmd, Cmd::Glyphs { .. }) && (stale || key != rec.key || at != rec.at),
                recolored: false,
                opacity: false,
                run_at: at,
            });
            if self.changing.len() < list.cmds.len() {
                self.changing.resize(list.cmds.len(), false);
            }
            self.changing[i] = true;
            b.index = i;
            b.cmd(cmd, &list.glyphs, &mut self.atlas, engine);
            let patch = b.patch.expect("patching");
            // Fewer instances than it has room for is fine (the rest draw nothing); more isn't.
            if b.full || b.images_full || !patch.fits {
                // One that only draws and outgrew its room (text that got longer) draws nothing where it was, and
                // is drawn anew after the rest, in its place among them, as a splice draws what it adds.
                if !b.full && !b.images_full && closes.is_none() && cmd.draws_only() {
                    b.hot[rec.first as usize..end].fill(Hot::default());
                    if rec.count > 0 {
                        writes.push(rec.first..rec.first + rec.count);
                        recolors.push(rec.first..rec.first + rec.count);
                    }
                    match grown.last_mut() {
                        Some(last) if last.end == i => last.end = i + 1,
                        _ => grown.push(i..i + 1),
                    }
                    continue;
                }
                ok = false;
                if b.full || b.images_full {
                    why = RenderFallback::AtlasFull;
                }
                break;
            }
            // The room it no longer fills draws nothing. It's written with the rest: runs side by side (a table of
            // numbers) then make one copy, which costs less than a copy each without their room.
            let blank = Hot::default();
            let mut changed = patch.changed;
            // What it drew follows its transition, if it has one (built afresh, it follows none; what it had on
            // the GPU, compared with that, did or didn't).
            let track = track_of(list, i);
            if track != 0 {
                changed |= tag(&mut b.hot[rec.first as usize..patch.at], track);
            }
            if changed {
                b.hot[patch.at..end].fill(blank);
            } else {
                for h in &mut b.hot[patch.at..end] {
                    changed |= !hot_words(h).iter().all(|&w| w == 0);
                    *h = blank;
                }
            }
            // What draws the same is left as it is on the GPU, and colors that are the same likewise: text that
            // changes in one color has only its instances written.
            if rec.count > 0 && changed {
                writes.push(rec.first..rec.first + rec.count);
            }
            opacity |= patch.opacity;
            if rec.count > 0 && patch.recolored {
                recolors.push(rec.first..rec.first + rec.count);
            }
            // A run given other glyphs is likely given others again (see [`STALE_KEY`]).
            if matches!(cmd, Cmd::Glyphs { .. }) && key != rec.key {
                key = STALE_KEY;
            }
            let r = &mut self.records[i];
            (r.key, r.at, r.whole) = (key, at, NOT_WHOLE);
        }
        if !ok {
            self.fallback_cmd = at;
        }
        self.patch_textured.extend(b.textured);
        self.cpu_hot = b.hot;
        self.cpu_colors = b.colors;
        self.cpu_colds = b.colds;
        let mut colds_written = b.colds_written;
        self.cpu_clips = b.clips;
        self.cpu_stops = b.stops;
        // Recolored gradients' stops and strips, written over their old ones.
        stop_writes.extend(b.stops_written);
        self.patch_restopped = b.restopped;
        self.cpu_xforms = b.xforms;
        self.xf_info = b.xf_info;
        self.patch_visit = visit;
        if ok {
            for &k in &clip_writes {
                self.write(Src::Clips, k..k + 1);
            }
        }
        let clips_written = clip_writes.len() * size_of::<ClipRecord>();
        let mut clips_moved = 0;
        self.patch_clips = clip_writes;
        // The transform records that changed, from the first to the last: those inside a scroll container that
        // only move from it (its rows) stay as they are when it scrolls, and aren't visited.
        if ok && xforms_from < self.xf_info.len() {
            let deep = self.xf_deep.partition_point(|&k| (k as usize) < deep_from);
            let mut recut = [None; 2];
            for &k in &self.xf_deep[deep..] {
                let k = k as usize;
                let info = self.xf_info[k];
                self.xf_info[k].xf = compose_info(&self.xf_info[info.parent as usize].xf, &info);
                // Where a zoom is going, for its next cut.
                let (was, now) = (&info.xf.fwd, &self.xf_info[k].xf.fwd);
                if was[..4] != now[..4] {
                    self.xf_info[k].trail = [info.trail[1], crate::paint::edges::max_scale(was)];
                }
                // What's inside was made for some scales of it.
                if !info.scales_within(&self.xf_info[k].xf) || !info.holds_text(&self.xf_info[k].xf) {
                    (ok, why) = (false, RenderFallback::TransformZoomed);
                    // The transform that changed: this one, or the one it's in that moved first.
                    let moved = moves.iter().find(|m| m.1 == k).or(moves.first());
                    self.fallback_cmd = moved.map(|m| m.0 as u32);
                    recut = [Some(k), moved.map(|m| m.1).filter(|&j| j != k)];
                    break;
                }
                let record = XformRecord::at(&self.xf_info, k);
                if record != self.cpu_xforms[k] {
                    self.cpu_xforms[k] = record;
                    (written_from, written_to) = (written_from.min(k), written_to.max(k + 1));
                }
            }
            // The build after cuts the programs of one zoomed past them again, for as far as the zoom is going.
            for k in recut.into_iter().flatten() {
                self.recut(k);
            }
            // The clips inside them move with them.
            clips_moved = self.move_clips();
            // A canvas drawn straight into its pass moves with the transforms around it, as one that moved itself
            // does.
            for h in &mut self.hosts {
                let (shape, reach) = match (self.records.get(h.cmd), list.cmds.get(h.cmd)) {
                    (Some(_), Some(Cmd::Host { shape, .. })) => (shape, 0.0),
                    (Some(_), Some(Cmd::Effect { shape, scale, call, .. })) => (shape, call.reach * scale),
                    _ => {
                        (ok, why) = (false, RenderFallback::HostChanged);
                        self.fallback_cmd = Some(h.cmd as u32);
                        break;
                    }
                };
                let rec = self.records[h.cmd];
                if (rec.xform as usize) < xforms_from {
                    continue;
                }
                let shape = host_shape(&xf_at(&self.xf_info, rec.xform as usize), shape);
                if shape == h.shape {
                    continue;
                }
                let page = self.passes[rec.pass as usize].bounds;
                match host_bounds(&shape.outset(reach), self.cpu_clips[rec.clip as usize].bounds, page) {
                    Some(bounds) if !h.masked && (h.effect.is_some() || shape.is_rect()) => {
                        h.shape = shape;
                        h.bounds = bounds;
                    }
                    _ => {
                        (ok, why) = (false, RenderFallback::HostChanged);
                        self.fallback_cmd = Some(h.cmd as u32);
                        break;
                    }
                }
            }
            // So do the masks inside them, as long as they keep their size.
            if ok {
                match self.move_masks(&mut writes, &mut colds_written) {
                    Ok(bytes) => clips_moved += bytes,
                    Err(cmd) => {
                        (ok, why) = (false, RenderFallback::MaskResized);
                        self.fallback_cmd = Some(cmd as u32);
                    }
                }
            }
        }
        // And the backdrops inside them, or whose boxes were resized, as long as their passes hold them.
        let reshaped = self.backdrops_through.iter().any(|p| p.reshaped);
        if ok && (reshaped || xforms_from < self.xf_info.len()) {
            match self.move_backdrops(&mut writes, &mut colds_written) {
                Ok(bytes) => clips_moved += bytes,
                Err(cmd) => {
                    (ok, why) = (false, RenderFallback::BackdropResized);
                    self.fallback_cmd = Some(cmd as u32);
                }
            }
        }
        // Each patched gradient appends its stops; past a bound, a full upload compacts them.
        if !ok || self.cpu_stops.len() > 2 * self.prepared_stops + 256 {
            let moved = matches!(
                why,
                RenderFallback::TransformChanged
                    | RenderFallback::TransformHoldsPass
                    | RenderFallback::TransformZoomed
                    | RenderFallback::MaskResized
                    | RenderFallback::BackdropResized
            );
            if !ok && moved {
                let mut marks = Vec::new();
                for &(i, k, how) in &moves {
                    self.mark_moved(&mut marks, i, k, list.cmds.len(), how);
                }
                self.mark_unvisited_moves(&mut marks, list);
                self.promote_moves(marks);
            } else {
                self.xf_seen.clear();
            }
            self.patch_writes = writes;
            self.patch_colors = recolors;
            self.patch_colds = colds_written;
            return Err(if ok { RenderFallback::StopsGrown } else { why });
        }
        // The records kept here are what the GPU has: writing a few unchanged ones between two runs of changed
        // ones costs less than another copy (a resize moves a little of everything).
        merge_ranges(&mut writes, HOT_GAP);
        merge_ranges(&mut recolors, COLOR_GAP);
        merge_ranges(&mut colds_written, COLD_GAP);
        self.uploaded = clips_written as u64 + clips_moved;
        for r in &writes {
            self.write(Src::Hot, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<Hot>() as u64;
        }
        for r in &recolors {
            self.write(Src::Colors, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<u32>() as u64;
        }
        for r in &colds_written {
            self.write(Src::Colds, r.start as usize..r.end as usize);
            self.uploaded += u64::from(r.end - r.start) * size_of::<Cold>() as u64;
        }
        self.patch_colors = recolors;
        self.patch_writes = writes;
        self.patch_colds = colds_written;
        if written_from < written_to {
            self.write(Src::Xforms, written_from..written_to);
            self.uploaded += ((written_to - written_from) * size_of::<XformRecord>()) as u64;
        }
        self.fit(Buffer::Stops, size_of_val(self.cpu_stops.as_slice()));
        if self.capacity(Buffer::Stops) > stops_room {
            // Written whole, so a bigger buffer can start empty.
            self.uploaded += size_of_val(self.cpu_stops.as_slice()) as u64;
            self.write(Src::Stops, 0..self.cpu_stops.len());
        } else {
            // What it appended, and what it wrote over in place.
            let len = self.cpu_stops.len();
            stop_writes.push(stops_were.min(len)..len);
            for r in stop_writes {
                self.uploaded += (r.len() * size_of::<StopRecord>()) as u64;
                self.write(Src::Stops, r);
            }
        }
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
        let moved = !moves.is_empty();
        self.patch_moves = moves;
        self.patch_reshaped = moved
            || xforms_from < usize::MAX
            || written_from < written_to
            || clips_moved > 0
            || retrack
            || shapes_changed
            || list.size != self.page
            || !grown.is_empty();
        self.patch_opacity = opacity;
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
        // A page that grew or shrank: the root pass covers it, and is its size when no view was set.
        if list.size != self.page {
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
        if !grown.is_empty() {
            let edit = Splice::redrawn(grown);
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

    /// Lets go of the textures a patch or splice stopped drawing with, or says that the page's pictures no longer suit
    /// their budget at the sizes they're drawn from.
    fn pictures_fit(&mut self) -> Result<(), RenderFallback> {
        let drawn = std::mem::take(&mut self.patch_textured);
        match self.sweep_textures(drawn) {
            true => Err(RenderFallback::AtlasFull),
            false => Ok(()),
        }
    }

    /// Picks the scale the build after cuts the programs inside transform `k` for, which a patch zoomed past what
    /// they were made for, from where the zoom is going ([`crate::paint::edges::cut_toward`]): built zoomed, it then
    /// patches as far as their programs hold. (A transform that doesn't scale evenly has none.)
    fn recut(&mut self, k: usize) {
        let info = &self.xf_info[k];
        let Some(scale) = crate::paint::edges::even_scale(&info.xf.fwd) else {
            return;
        };
        let cut = crate::paint::edges::cut_toward(info.trail, scale);
        if self.xf_cut.len() <= k {
            self.xf_cut.resize(k + 1, 0.0);
        }
        self.xf_cut[k] = cut;
    }

    /// Notes in `marks` that transform command `i` (its record `k`) changed where a patch couldn't change it.
    fn mark_moved(&mut self, marks: &mut Vec<u8>, i: usize, k: usize, cmds: usize, how: u8) {
        if self.changing.len() < cmds {
            self.changing.resize(cmds, false);
        }
        self.changing[i] = true;
        if marks.len() <= k {
            marks.resize(k + 1, 0);
        }
        marks[k] |= how;
    }

    /// Builds loose (see [`XfInfo::loose`]) the transforms in `marks` that the patch before couldn't change in place
    /// either: one set each frame (a map panned or zoomed) likely changes again, one changed once (a page restyled,
    /// a HUD scaled to fit its window) likely doesn't, and is built as a fresh frame builds it.
    fn promote_moves(&mut self, marks: Vec<u8>) {
        let xforms = self.xf_info.len().max(marks.len());
        if self.xf_moved.len() < xforms {
            self.xf_moved.resize(xforms, 0);
        }
        for (k, &how) in marks.iter().enumerate() {
            if how != 0 && self.xf_seen.get(k).is_some_and(|&seen| seen != 0) {
                self.xf_moved[k] |= how;
            }
        }
        self.xf_seen = marks;
    }

    /// A patch that couldn't patch a changed transform, and may have given up before it reached every one (a map's,
    /// then its pin's): those after it changed too, so the build that follows makes them loose as well, and the
    /// next frame patches.
    fn mark_unvisited_moves(&mut self, marks: &mut Vec<u8>, list: &DisplayList) {
        let visit = std::mem::take(&mut self.patch_visit);
        for i in visit.iter().flat_map(|r| r.clone()) {
            let (Some(Cmd::PushTransform(t)), Some(rec)) = (list.cmds.get(i), self.records.get(i)) else {
                continue;
            };
            let k = rec.first as usize;
            if let Some(info) = self
                .xf_info
                .get(k)
                .filter(|info| motion_of(list, i).is_none() && info.local != *t)
            {
                let how = moved_how(&info.local, t);
                self.mark_moved(marks, i, k, list.cmds.len(), how);
            }
        }
        self.patch_visit = visit;
    }
}

/// How transform `now` changed from `was`: [`MOVED`] alone when it only moved, with [`ZOOMED`] when it scaled, turned
/// or slanted too.
fn moved_how(was: &vector::Transform, now: &vector::Transform) -> u8 {
    if was[..4] == now[..4] { MOVED } else { MOVED | ZOOMED }
}
