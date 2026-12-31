//! Patching one command: a changed one is written over what it drew, or says why it can't be.

use super::*;

/// A command that may have changed: which of the list's it is, and what it drew. It's made for each, so it only borrows.
#[derive(Clone, Copy)]
struct Changed<'a> {
    list: &'a DisplayList,
    i: usize,
    cmd: &'a Cmd,
    rec: &'a CmdRecord,
}

/// What tells a glyph run from the one it was, as its record keeps it: nothing, for another command.
struct RunKey {
    key: u64,
    at: [f32; 2],
    /// Its glyphs changed before, so they're likely to have again (see [`STALE_KEY`]).
    stale: bool,
}

impl RunKey {
    #[inline]
    fn of(one: Changed<'_>) -> RunKey {
        let stale = one.rec.key == STALE_KEY;
        let Cmd::Glyphs {
            font,
            size,
            skew,
            blur,
            stroke,
            mask,
            origin,
            glyphs,
            ..
        } = one.cmd
        else {
            return RunKey {
                key: 0,
                at: [0.0; 2],
                stale,
            };
        };
        RunKey {
            key: match stale {
                true => STALE_KEY,
                false => glyph_key(*font, *size, [*skew, *blur, *stroke], *mask, one.list.run(*glyphs)),
            },
            at: run_at(*origin),
            stale,
        }
    }
}

impl RenderCore {
    /// Patches command `i` of `list`, one of those `visit` has.
    #[inline]
    pub(super) fn patch_cmd(
        &mut self,
        p: &mut Patching,
        list: &DisplayList,
        i: usize,
        visit: &[Range<usize>],
        engine: &mut dyn GlyphSource,
    ) -> Result<(), RenderFallback> {
        let (Some(cmd), Some(&rec)) = (list.cmds.get(i), self.records.get(i)) else {
            return Err(RenderFallback::CommandCountChanged);
        };
        // A backdrop moved with a box that was resized (a hover card filled for another place) keeps its passes
        // while they hold its clip's new shape.
        if !self.backdrops_through.is_empty() && self.reshape_backdrop(list, i, &mut p.b.clips, &mut p.clip_writes) {
            return Ok(());
        }
        let one = Changed {
            list,
            i,
            cmd,
            rec: &rec,
        };
        // Text and boxes first, as most commands are one of the two.
        let patched = match cmd {
            Cmd::Glyphs { .. } => false,
            Cmd::Fill { .. } | Cmd::Border { .. } => self.recolor_box(p, one),
            _ => self.patch_record(p, one)?,
        };
        if patched {
            return Ok(());
        }
        let run = RunKey::of(one);
        if recolor_run(p, one, &run) {
            return Ok(());
        }
        self.redraw(p, one, &run, visit, engine)
    }

    /// Patches a command that opens or closes something, or that a host draws, in the records it has of its own. Says
    /// whether it's one: anything else draws instances.
    fn patch_record(&mut self, p: &mut Patching, one: Changed<'_>) -> Result<bool, RenderFallback> {
        let Changed { list, i, cmd, rec } = one;
        match cmd {
            Cmd::PushClipPath(c) if p.closes.is_none() => self.patch_clip_path(p, one, c)?,
            Cmd::PopClip if p.closes == Some(i) => p.closes = None,
            Cmd::PushLayer { opacity, .. } if rec.count == 1 || rec.first == NO_COMPOSITE => {
                // The composite's opacity is in its cold record, and the transition of it in its kind.
                if rec.count == 1 {
                    let at = rec.first as usize;
                    let more = p.b.hot[at].more;
                    p.b.colds[more as usize].param = *opacity;
                    p.b.colds_written.push(more..more + 1);
                    if tag(&mut p.b.hot[at..at + 1], track_of(list, i)) {
                        p.writes.push(rec.first..rec.first + 1);
                    }
                }
            }
            // A layer built as a fade past the budget has its fade's record, as a `PushOpacity` does.
            Cmd::PushOpacity { opacity } | Cmd::PushLayer { opacity, .. }
                if matches!(cmd, Cmd::PushOpacity { .. }) || (rec.count == 0 && rec.first != NO_COMPOSITE) =>
            {
                // Everything inside refers to its record: rewriting that fades it all.
                let k = rec.first as usize;
                match p.b.clips.get_mut(k) {
                    Some(c) if c.fades() => {
                        c.rect[0] = *opacity;
                        c.flags = FADES | track_of(list, i) << 16;
                        p.clip_writes.push(k);
                    }
                    _ => return Err(RenderFallback::ClipChanged),
                }
            }
            // The end of a fade holds nothing.
            Cmd::PopOpacity => {}
            Cmd::PushTransform(t) => self.patch_transform(p, one, t)?,
            Cmd::PushProjection(h) if rec.first != LAYERED && !self.projection_plan.is_empty() => {
                patch_projection(p, one, h)?;
            }
            // The end of a transform holds nothing: one in a range is the end of a group the range was joined
            // across. Nor does a projection's drawn directly (drawn through its record, which is open there).
            Cmd::PopTransform => {}
            Cmd::PopProjection
                if !self.projection_plan.is_empty()
                    && p.b.xf_info.get(rec.xform as usize).is_some_and(|x| x.h.is_some()) => {}
            // A filter whose steps only changed parameters its passes have room for rewrites them in place;
            // its end holds nothing. One that can't is built again, with room to change more.
            Cmd::PushFilter(steps) => {
                let log = self.filter_logs.binary_search_by_key(&i, |l| l.cmd);
                if let Ok(k) = log
                    && self.filter_logs[k].rewrite(
                        steps,
                        &mut p.b.hot,
                        &mut p.b.colds,
                        &mut p.b.colds_written,
                        &mut p.writes,
                    )
                {
                    return Ok(true);
                }
                if self.changing.len() < list.cmds.len() {
                    self.changing.resize(list.cmds.len(), false);
                }
                self.changing[i] = true;
                return Err(RenderFallback::PassChanged);
            }
            Cmd::PopFilter => {}
            Cmd::PushClip(_)
            | Cmd::PushClipPath(_)
            | Cmd::PopClip
            | Cmd::PopLayer
            | Cmd::PushMask { .. }
            | Cmd::MaskContent
            | Cmd::PopMask
            | Cmd::PushProjection(_)
            | Cmd::PopProjection
            | Cmd::Backdrop { .. } => return Err(RenderFallback::PassChanged),
            // On a sheet of its own: a build makes that again.
            Cmd::Host { .. } | Cmd::Effect { .. } if list.in_world && rec.pass == 0 => {
                return Err(RenderFallback::HostChanged);
            }
            Cmd::Host { node, shape } => self.patch_host(p, one, *node, shape)?,
            Cmd::Effect {
                node,
                shape,
                scale,
                call,
            } => self.patch_effect(p, one, *node, shape, *scale, call)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Writes a mask clip that changed over its record. What's inside is built again after it, until it closes.
    fn patch_clip_path(&mut self, p: &mut Patching, one: Changed<'_>, c: &ClipPath) -> Result<(), RenderFallback> {
        let Changed { list, i, rec, .. } = one;
        let Patching {
            b,
            clip_writes,
            stop_writes,
            ..
        } = p;
        let Some(end) = clip_end(&list.cmds, i) else {
            return Err(RenderFallback::ClipPathChanged);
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
            return Err(RenderFallback::ClipPathChanged);
        }
        p.closes = Some(end);
        // The clip's record is the one what's inside it was drawn in.
        if end == i + 1 {
            return Ok(());
        }
        let index = self.records[i + 1].clip as usize;
        b.clip = rec.clip;
        b.xform = rec.xform;
        let from = b.stops.len();
        let mut record = b.clip_path(c, &mut self.atlas);
        if b.full || index >= b.clips.len() {
            return Err(RenderFallback::ClipPathChanged);
        }
        // One covered exactly that keeps its program's length writes it over the old.
        if let Some(r) = reuse_program(&b.clips[index], &mut record, from, &mut b.stops) {
            stop_writes.push(r);
        }
        b.clips[index] = record;
        clip_writes.push(index);
        Ok(())
    }

    /// Writes a transform that changed over its record.
    fn patch_transform(
        &mut self,
        p: &mut Patching,
        one: Changed<'_>,
        t: &vector::Transform,
    ) -> Result<(), RenderFallback> {
        let Changed { list, i, rec, .. } = one;
        let Patching { b, moves, .. } = p;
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
                return Err(RenderFallback::TransformChanged);
            }
            if !info.motion_paths && info.motion != scales {
                info.motion = scales;
                p.xforms_from = p.xforms_from.min(k);
                p.deep_from = p.deep_from.min(k);
            }
        }
        // Text inside one drawn from its record may come to be drawn otherwise.
        let holds_text = b
            .xf_info
            .get(k)
            .is_none_or(|info| !info.relative || info.holds_text_moved(&b.xf_info[info.parent as usize].xf, t));
        match b.xf_info.get_mut(k) {
            Some(info) if info.moving != motion.is_some() || !holds_text => {
                return Err(RenderFallback::TransformChanged);
            }
            // Another transition of it, that scales it past what the paths inside were made for.
            Some(info) if motion.is_some_and(|m| !info.holds_motion(list.tracks[m].scales())) => {
                return Err(RenderFallback::TransformChanged);
            }
            // One the same (a range joined across it) changes nothing.
            Some(info) if info.local == *t => {}
            Some(info) if info.simple && k > 0 && (!info.relative || vector::is_translation(t)) => {
                info.local = *t;
                p.xforms_from = p.xforms_from.min(k);
                if info.relative {
                    b.xforms[k] = XformRecord::at(&b.xf_info, k);
                    (p.written_from, p.written_to) = (p.written_from.min(k), p.written_to.max(k + 1));
                } else {
                    p.deep_from = p.deep_from.min(k);
                }
            }
            _ => return Err(RenderFallback::TransformHoldsPass),
        }
        Ok(())
    }

    /// Moves the canvas a host draws.
    fn patch_host(
        &mut self,
        p: &Patching,
        one: Changed<'_>,
        node: NodeId,
        shape: &RRect,
    ) -> Result<(), RenderFallback> {
        let (Changed { i, rec, .. }, b) = (one, &p.b);
        // A canvas drawn straight into its pass moves with no upload. One with a texture of its
        // own, or one coming into or out of view, needs a new texture or pass.
        let shape = &host_shape(&xf_at(&b.xf_info, rec.xform as usize), shape);
        let page = self.passes[rec.pass as usize].bounds;
        let bounds = host_bounds(shape, b.clips[rec.clip as usize].bounds, page);
        let Some(h) = self.hosts.iter_mut().find(|h| h.cmd == i) else {
            return Err(RenderFallback::HostChanged);
        };
        if h.shape == *shape && h.node == node {
            return Ok(());
        }
        match bounds {
            Some(b) if !h.masked && shape.is_rect() && h.node == node => {
                h.shape = *shape;
                h.bounds = b;
            }
            _ => return Err(RenderFallback::HostChanged),
        }
        Ok(())
    }

    /// Moves an effect, or gives it other inputs.
    fn patch_effect(
        &mut self,
        p: &Patching,
        one: Changed<'_>,
        node: NodeId,
        shape: &RRect,
        scale: f32,
        call: &Arc<crate::fx::effect::Call>,
    ) -> Result<(), RenderFallback> {
        let (Changed { i, rec, .. }, b) = (one, &p.b);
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
            return Err(RenderFallback::HostChanged);
        };
        match (&mut h.effect, bounds) {
            (Some(e), Some(bounds)) if h.node == node && e.scale == scale => {
                e.call = call.clone();
                (h.shape, h.bounds) = (shape, bounds);
            }
            _ => return Err(RenderFallback::HostChanged),
        }
        Ok(())
    }

    /// Gives a box that only changed color the new one, and says whether that's all it needed.
    #[inline]
    fn recolor_box(&mut self, p: &mut Patching, one: Changed<'_>) -> bool {
        let Changed { list, i, cmd, rec } = one;
        if rec.count == 1 && p.closes.is_none() && track_of(list, i) == 0 {
            let at = rec.first as usize;
            if let Some(color) = cmd::only_recolored(cmd, &p.b.hot[at], &p.b.colds) {
                if p.b.colors[at] != color {
                    p.opacity |= opacity_changes(p.b.colors[at], color);
                    p.b.colors[at] = color;
                    p.recolors.push(rec.first..rec.first + 1);
                }
                if self.changing.len() < list.cmds.len() {
                    self.changing.resize(list.cmds.len(), false);
                }
                self.changing[i] = true;
                let r = &mut self.records[i];
                (r.key, r.at, r.whole) = (0, [0.0; 2], NOT_WHOLE);
                return true;
            }
        }
        false
    }

    /// Draws a command again where it was drawn: what's the same there stays as the GPU has it.
    #[inline]
    fn redraw(
        &mut self,
        p: &mut Patching,
        one: Changed<'_>,
        run: &RunKey,
        visit: &[Range<usize>],
        engine: &mut dyn GlyphSource,
    ) -> Result<(), RenderFallback> {
        let Changed { list, i, cmd, rec } = one;
        p.b.clip = rec.clip;
        p.b.xform = rec.xform;
        let end = (rec.first + rec.count) as usize;
        p.b.patch = Some(Patch {
            at: rec.first as usize,
            end,
            within: (rec.pass > 0).then(|| self.passes[rec.pass as usize].bounds.map(|v| v as f32)),
            fits: true,
            // A glyph run with other glyphs draws other instances: they're written without comparing each.
            changed: matches!(cmd, Cmd::Glyphs { .. }) && (run.stale || run.key != rec.key || run.at != rec.at),
            recolored: false,
            opacity: false,
            run_at: run.at,
        });
        if self.changing.len() < list.cmds.len() {
            self.changing.resize(list.cmds.len(), false);
        }
        self.changing[i] = true;
        p.b.index = i;
        p.b.cmd(cmd, &list.glyphs, &mut self.atlas, engine);
        if p.b.programs.looks_ahead(programs::PATCHED) {
            p.b.programs_of(list, visit, i + 1, &self.records, &self.atlas.letters.jobs);
        }
        let patch = p.b.patch.expect("patching");
        // Fewer instances than it has room for is fine (the rest draw nothing); more isn't.
        if p.b.full || p.b.images_full || !patch.fits {
            // One that only draws and outgrew its room (text that got longer) draws nothing where it was, and
            // is drawn anew after the rest, in its place among them, as a splice draws what it adds.
            if !p.b.full && !p.b.images_full && p.closes.is_none() && cmd.draws_only() {
                p.b.hot[rec.first as usize..end].fill(Hot::default());
                if rec.count > 0 {
                    p.writes.push(rec.first..rec.first + rec.count);
                    p.recolors.push(rec.first..rec.first + rec.count);
                }
                match p.grown.last_mut() {
                    Some(last) if last.end == i => last.end = i + 1,
                    _ => p.grown.push(i..i + 1),
                }
                return Ok(());
            }
            return Err(match p.b.full || p.b.images_full {
                true => RenderFallback::AtlasFull,
                false => RenderFallback::Outgrown,
            });
        }
        // The room it no longer fills draws nothing. It's written with the rest: runs side by side (a table of
        // numbers) then make one copy, which costs less than a copy each without their room.
        let blank = Hot::default();
        let mut changed = patch.changed;
        // What it drew follows its transition, if it has one (built afresh, it follows none; what it had on
        // the GPU, compared with that, did or didn't).
        let track = track_of(list, i);
        if track != 0 {
            changed |= tag(&mut p.b.hot[rec.first as usize..patch.at], track);
        }
        if changed {
            p.b.hot[patch.at..end].fill(blank);
        } else {
            for h in &mut p.b.hot[patch.at..end] {
                changed |= !hot_words(h).iter().all(|&w| w == 0);
                *h = blank;
            }
        }
        // What draws the same is left as it is on the GPU, and colors that are the same likewise: text that
        // changes in one color has only its instances written.
        if rec.count > 0 && changed {
            p.writes.push(rec.first..rec.first + rec.count);
        }
        p.opacity |= patch.opacity;
        if rec.count > 0 && patch.recolored {
            p.recolors.push(rec.first..rec.first + rec.count);
        }
        // A run given other glyphs is likely given others again (see [`STALE_KEY`]).
        let key = match cmd {
            Cmd::Glyphs { .. } if run.key != rec.key => STALE_KEY,
            _ => run.key,
        };
        let r = &mut self.records[i];
        (r.key, r.at, r.whole) = (key, run.at, NOT_WHOLE);
        Ok(())
    }
}

/// Writes a projection that's drawn directly over its transform record, which turns everything inside. One that turns into
/// or out of view (a face behind it, through a map that flattens it) is built again: text inside draws from glyph fields
/// only while it's seen in perspective.
fn patch_projection(p: &mut Patching, one: Changed<'_>, h: &vector::Projective) -> Result<(), RenderFallback> {
    let (rec, b) = (one.rec, &mut p.b);
    let k = rec.first as usize;
    let seen = |h: &vector::Projective| vector::invert_projective(h).is_some();
    match b.xf_info.get_mut(k) {
        Some(info) if info.h == Some(*h) => {}
        Some(info) if info.h.is_some_and(|was| seen(&was) != seen(h)) => {
            return Err(RenderFallback::TransformChanged);
        }
        Some(info) if info.h.is_some() && info.simple && k > 0 => {
            info.h = Some(*h);
            p.xforms_from = p.xforms_from.min(k);
            p.deep_from = p.deep_from.min(k);
        }
        _ => return Err(RenderFallback::Outgrown),
    }
    Ok(())
}

/// Gives a glyph run that only changed color (a theme, a hover) the new one, and says whether that's all it needed. Inside a
/// mask clip that changed, it's culled against the clip's new bounds again.
#[inline]
fn recolor_run(p: &mut Patching, one: Changed<'_>, run: &RunKey) -> bool {
    let Changed { list, i, cmd, rec } = one;
    let Cmd::Glyphs { color, .. } = cmd else {
        return false;
    };
    if run.stale || run.key != rec.key || run.at != rec.at || p.closes.is_some() {
        return false;
    }
    let color = pack(*color);
    let range = rec.first as usize..(rec.first + rec.count) as usize;
    // It may start or stop following a transition too (see `tag`).
    let track = track_of(list, i) << 16;
    let (mut recolored, mut retagged) = (false, false);
    let Build { hot, colors, .. } = &mut p.b;
    for (h, c) in hot[range.clone()].iter_mut().zip(&mut colors[range]) {
        let kind = (h.kind & KIND) | track;
        retagged |= kind != h.kind;
        h.kind = kind;
        if kind & KIND == BARE_GLYPH && *c != color {
            *c = color;
            recolored = true;
        }
    }
    if retagged {
        p.writes.push(rec.first..rec.first + rec.count);
    }
    if recolored {
        p.recolors.push(rec.first..rec.first + rec.count);
    }
    true
}
