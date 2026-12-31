//! Splicing a prepared list in place: what a page lost stops drawing, and what it gained is built after the rest and drawn in
//! its place.

use super::*;

/// How long each of the core's lists was before a splice added to it.
struct Ends {
    hot: usize,
    colds: usize,
    stops: usize,
    clips: usize,
    xforms: usize,
}

impl RenderCore {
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
        let mut work = std::mem::take(&mut self.splice_work);
        let spliced = self.splice_with(&mut work, list, edit, engine, (roomy, projections_added));
        self.splice_work = work;
        let bytes = spliced?;
        self.dead = dead;
        self.projection_plan = plan;
        Ok(bytes)
    }

    /// Makes a splice that nothing about the list as a whole rules out, a stage at a time, and says how many bytes it wrote.
    /// `roomy` and `projections` are what's added's: whether it's given room to grow, and how many projections it has.
    fn splice_with(
        &mut self,
        work: &mut SpliceWork,
        list: &DisplayList,
        edit: &Splice,
        engine: &mut dyn GlyphSource,
        (roomy, projections): (bool, usize),
    ) -> Result<u64, RenderFallback> {
        self.find_anchors(work, list, edit)?;
        if let Some(why) = self.outgrows_transform(list, edit.changed(), |i| edit.was(i)) {
            return Err(why);
        }
        let were = Ends {
            hot: self.cpu_hot.len(),
            colds: self.cpu_colds.len(),
            stops: self.cpu_stops.len(),
            clips: self.cpu_clips.len(),
            xforms: self.cpu_xforms.len(),
        };
        let textured = self.build_added(work, list, edit.added(), engine, (roomy, projections), &were)?;
        let bytes = self.link_transforms(work, list, edit.added(), &were);
        self.stop_drawing(edit.cut(), textured);
        self.place_added(work, edit.added())?;
        self.renumber(work, edit, &were);
        Ok(bytes + self.write_added(list, &were))
    }

    /// Finds where each run added goes. Each draws in the root pass with what was open there (what was open for the command
    /// after it, or after the one before it), and in order: right after the instances of the nearest command before it
    /// that drew, or else right before those of the nearest after it, with nothing between that draws apart from the
    /// root pass's instances (a layer, mask or canvas).
    fn find_anchors(&mut self, work: &mut SpliceWork, list: &DisplayList, edit: &Splice) -> Result<(), RenderFallback> {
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
        for r in edit.added() {
            let cmds = &list.cmds[r.clone()];
            if !Cmd::splice_in_groups(cmds) {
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
                self.fallback_cmd = Some(r.start as u32);
                return Err(RenderFallback::TransformInMotion);
            }
            work.opened.push(open);
            work.anchors.push(anchor);
        }
        Ok(())
    }

    /// Builds what's added after what's there, and says which instances of it draw with textures.
    fn build_added(
        &mut self,
        work: &mut SpliceWork,
        list: &DisplayList,
        added: &[Range<usize>],
        engine: &mut dyn GlyphSource,
        (roomy, projections_added): (bool, usize),
        were: &Ends,
    ) -> Result<Vec<u32>, RenderFallback> {
        self.atlas.stable_paths = true;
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
            passes,
            open,
            roomy,
            any_moving: !self.motions.is_empty(),
            // Every projection added is drawn directly (see `spliced_projection_plan`).
            projection_plan: vec![false; projections_added],
            clips_through: std::mem::take(&mut self.clips_through),
            ..self.lend()
        };
        let through_were = b.clips_through.len();
        work.records.clear();
        work.items.clear();
        for (k, r) in added.iter().enumerate() {
            (b.clip, b.xform) = work.opened[k];
            for i in r.clone() {
                let record = b.step(list, i, &list.cmds[i], &mut self.atlas, engine);
                work.records.push(record);
                if b.programs.looks_ahead(b.xform) {
                    b.programs_after(&list.cmds[i + 1..r.end], &self.atlas.letters.jobs);
                }
            }
            work.items.extend(b.passes[0].items.drain(..).map(|item| (k, item)));
        }
        let failed = b.full || b.images_full;
        self.take_back(&mut b);
        (work.passes, work.open) = (b.passes, b.open);
        // The clips added inside transforms, after the others: a clip is still opened after those around it.
        self.clips_through = b.clips_through;
        if failed {
            self.cpu_hot.truncate(were.hot);
            self.cpu_colors.truncate(were.hot);
            self.cpu_colds.truncate(were.colds);
            self.cpu_clips.truncate(were.clips);
            self.clips_through.truncate(through_were);
            self.cpu_stops.truncate(were.stops);
            self.cpu_xforms.truncate(were.xforms);
            self.xf_info.truncate(were.xforms);
            return Err(RenderFallback::AtlasFull);
        }
        Ok(b.textured)
    }

    /// Takes the clips and transforms added into the lists that say how a patch moves them. Says how many bytes it wrote.
    fn link_transforms(&mut self, work: &SpliceWork, list: &DisplayList, added: &[Range<usize>], were: &Ends) -> u64 {
        self.mark_plain_clips(were.clips);
        // The transforms added that a patch composes again (see `xf_deep`).
        self.xf_deep
            .extend((were.xforms as u32..self.xf_info.len() as u32).filter(|&k| !self.xf_info[k as usize].relative));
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
        bytes
    }

    /// Takes what was cut out of the passes' items. `textured` is what was added that draws with textures.
    fn stop_drawing(&mut self, cut: &[Range<usize>], textured: Vec<u32>) {
        // What was cut stops drawing: its instances come out of the items that drew them, and let go of their textures.
        self.patch_textured.extend(textured);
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
    }

    /// Draws what was added beside its anchors.
    fn place_added(&mut self, work: &mut SpliceWork, added: &[Range<usize>]) -> Result<(), RenderFallback> {
        for (k, &(rec, after)) in work.anchors.iter().enumerate() {
            let at = if after { rec.first + rec.count - 1 } else { rec.first };
            let items = &mut self.passes[0].items;
            let Some(i) = items
                .iter()
                .position(|item| matches!(item, PassItem::Instances(r) if r.contains(&at)))
            else {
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
        Ok(())
    }

    /// Has everything that names a command name it where it is now, and the added ones' records take their places.
    fn renumber(&mut self, work: &SpliceWork, edit: &Splice, were: &Ends) {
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
        for x in self.xf_info[..were.xforms].iter_mut().filter(|x| x.cmd != NO_PUSH) {
            x.cmd = edit.moved(x.cmd as usize).map_or(NO_PUSH, |cmd| cmd as u32);
        }
        // A mask cut isn't drawn: what moves it goes with it.
        self.masks_through
            .retain_mut(|m| edit.moved(m.cmd).map(|cmd| m.cmd = cmd).is_some());
        self.backdrops_through
            .retain_mut(|b| edit.moved(b.cmd).map(|cmd| b.cmd = cmd).is_some());
    }

    /// Writes what was added to the GPU's buffers, and says how many bytes that took.
    fn write_added(&mut self, list: &DisplayList, were: &Ends) -> u64 {
        // What was appended is written, or the whole buffer when it grew (it starts empty).
        let colds_len = self.cpu_colds.len();
        let mut bytes = 0;
        let tracks_moved = colds_len as u32 != self.track_at;
        self.track_at = colds_len as u32;
        let track_bytes = size_of_val(self.track_records.as_slice());
        // Room for the transitions the patch after it makes, if they changed.
        let track_room = track_bytes.max(tracks::track_bytes(list));
        let lens = [
            (
                Buffer::Instances,
                Src::Hot,
                were.hot,
                self.cpu_hot.len(),
                size_of::<Hot>(),
                0,
            ),
            (Buffer::Colors, Src::Colors, were.hot, self.cpu_colors.len(), 4, 0),
            (
                Buffer::Colds,
                Src::Colds,
                were.colds,
                colds_len,
                size_of::<Cold>(),
                track_room,
            ),
            (
                Buffer::Clips,
                Src::Clips,
                were.clips,
                self.cpu_clips.len(),
                size_of::<ClipRecord>(),
                0,
            ),
            (
                Buffer::Stops,
                Src::Stops,
                were.stops,
                self.cpu_stops.len(),
                size_of::<StopRecord>(),
                0,
            ),
            (
                Buffer::Xforms,
                Src::Xforms,
                were.xforms,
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
        bytes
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
}
