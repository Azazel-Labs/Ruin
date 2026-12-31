//! What's inside a transform that a patch changed moves with it: transforms, clips, canvases, masks and backdrops.

use super::*;

impl RenderCore {
    /// Moves what's in the transforms the patch changed, as long as what was made for it holds.
    pub(super) fn move_inside(&mut self, p: &mut Patching, list: &DisplayList) -> Result<(), RenderFallback> {
        if p.xforms_from < self.xf_info.len() {
            let composed = self.compose_transforms(p);
            p.clips_moved = self.move_clips();
            self.move_hosts(p, list)?;
            composed?;
            // The masks move too, as long as they keep their size.
            match self.move_masks(&mut p.writes, &mut p.b.colds_written) {
                Ok(bytes) => p.clips_moved += bytes,
                Err(cmd) => {
                    self.fallback_cmd = Some(cmd as u32);
                    return Err(RenderFallback::MaskResized);
                }
            }
        }
        // And the backdrops inside them, or whose boxes were resized, as long as their passes hold them.
        let reshaped = self.backdrops_through.iter().any(|p| p.reshaped);
        if reshaped || p.xforms_from < self.xf_info.len() {
            match self.move_backdrops(&mut p.writes, &mut p.b.colds_written) {
                Ok(bytes) => p.clips_moved += bytes,
                Err(cmd) => {
                    self.fallback_cmd = Some(cmd as u32);
                    return Err(RenderFallback::BackdropResized);
                }
            }
        }
        Ok(())
    }

    /// Composes the transform records that changed, from the first to the last: those inside a scroll container that only
    /// move from it (its rows) stay as they are when it scrolls, and aren't visited.
    fn compose_transforms(&mut self, p: &mut Patching) -> Result<(), RenderFallback> {
        let deep = self.xf_deep.partition_point(|&k| (k as usize) < p.deep_from);
        let (mut recut, mut result) = ([None; 2], Ok(()));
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
                result = Err(RenderFallback::TransformZoomed);
                // The transform that changed: this one, or the one it's in that moved first.
                let moved = p.moves.iter().find(|m| m.1 == k).or(p.moves.first());
                self.fallback_cmd = moved.map(|m| m.0 as u32);
                recut = [Some(k), moved.map(|m| m.1).filter(|&j| j != k)];
                break;
            }
            let record = XformRecord::at(&self.xf_info, k);
            if record != self.cpu_xforms[k] {
                self.cpu_xforms[k] = record;
                (p.written_from, p.written_to) = (p.written_from.min(k), p.written_to.max(k + 1));
            }
        }
        // The build after cuts the programs of one zoomed past them again, for as far as the zoom is going.
        for k in recut.into_iter().flatten() {
            self.recut(k);
        }
        result
    }

    /// Moves the canvases drawn straight into their pass with the transforms around them, as one that moved itself does.
    fn move_hosts(&mut self, p: &Patching, list: &DisplayList) -> Result<(), RenderFallback> {
        for h in &mut self.hosts {
            let (shape, reach) = match (self.records.get(h.cmd), list.cmds.get(h.cmd)) {
                (Some(_), Some(Cmd::Host { shape, .. })) => (shape, 0.0),
                (Some(_), Some(Cmd::Effect { shape, scale, call, .. })) => (shape, call.reach * scale),
                _ => {
                    self.fallback_cmd = Some(h.cmd as u32);
                    return Err(RenderFallback::HostChanged);
                }
            };
            let rec = self.records[h.cmd];
            if (rec.xform as usize) < p.xforms_from {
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
                    self.fallback_cmd = Some(h.cmd as u32);
                    return Err(RenderFallback::HostChanged);
                }
            }
        }
        Ok(())
    }
}
