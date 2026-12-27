//! Radius bindings for host shapes and border seam fills, whose geometry differs from the animated box.

use super::*;

fn radius_binding(bindings: &[(u32, u32)], tracks: &[Track], cmd: usize) -> Option<(usize, usize)> {
    let first = bindings.partition_point(|&(c, _)| (c as usize) < cmd);
    bindings[first..]
        .iter()
        .take_while(|&&(c, _)| c as usize == cmd)
        .enumerate()
        .find_map(|(i, &(_, k))| {
            matches!(tracks[k as usize].to, AnimatedValue::Radii(_)).then_some((first + i, k as usize))
        })
}

pub(crate) fn radius_of(list: &DisplayList, cmd: usize) -> Option<usize> {
    radius_binding(&list.animated, &list.tracks, cmd).map(|(_, k)| k)
}

/// Host bindings store the local shape in `to`, and its radius scale in `head[3]`.
/// Seam bindings store the parent's inner bound in `to` and the child's radii in
/// `extra_from`. Refresh these when geometry changes, even if the track doesn't.
pub(crate) fn bind_shape_radii(
    list: &DisplayList,
    records: &[CmdRecord],
    xforms: &[XfInfo],
    tracks: &mut [TrackRecord],
) -> bool {
    let mut changed = false;
    for (i, &(c, k)) in list.animated.iter().enumerate() {
        if !matches!(list.tracks[k as usize].to, AnimatedValue::Radii(_)) {
            continue;
        }
        let binding = &mut tracks[1 + list.tracks.len() + i];
        if let Cmd::SeamUnderlay(seam) = &list.cmds[c as usize] {
            let rect = rect4(&seam.bound).map(f32::to_bits);
            let radii = seam.child.radii.map(f32::to_bits);
            changed |= binding.to != rect || binding.extra_from != radii;
            binding.to = rect;
            binding.extra_from = radii;
            continue;
        }
        let shape = match &list.cmds[c as usize] {
            Cmd::Host { shape, .. } | Cmd::Effect { shape, .. } => shape,
            _ => continue,
        };
        let Some(record) = records.get(c as usize) else {
            continue;
        };
        let r = shape.rect;
        let rect = [r.x, r.y, r.w, r.h].map(f32::to_bits);
        let scale = xf_at(xforms, record.xform as usize).scale.to_bits();
        changed |= binding.to != rect || binding.head[3] != scale;
        binding.to = rect;
        binding.head[3] = scale;
    }
    changed
}

impl RenderCore {
    /// The same live corners supplied to the host callback, effect painter and GPU canvas composite.
    pub(crate) fn host_radii(&self, slot: &HostSlot) -> [f32; 4] {
        let Some((i, _)) = radius_binding(&self.track_bindings, &self.cpu_tracks, slot.cmd) else {
            return slot.shape.radii;
        };
        let binding = &self.track_records[1 + self.cpu_tracks.len() + i];
        let [x, y, w, h] = binding.to.map(f32::from_bits);
        let mut rect = slot.shape.rect;
        (rect.x, rect.y, rect.w, rect.h) = (x, y, w, h);
        let cmd = Cmd::Host {
            node: slot.node,
            shape: RRect::new(rect, [0.0; 4]),
        };
        let first = self.track_bindings.partition_point(|&(c, _)| (c as usize) < slot.cmd);
        let count = self.track_bindings[first..].partition_point(|&(c, _)| c as usize == slot.cmd);
        let Cmd::Host { shape, .. } = crate::paint::animated_tracks(
            &cmd,
            &self.cpu_tracks,
            &self.track_bindings[first..first + count],
            self.track_time,
        ) else {
            unreachable!()
        };
        shape.radii.map(|r| corner::scale(r, f32::from_bits(binding.head[3])))
    }

    pub(crate) fn host_radius_topology_changed(&self, list: &DisplayList) -> bool {
        self.hosts.iter().any(|h| {
            h.effect.is_none()
                && radius_of(list, h.cmd).is_some()
                    != radius_binding(&self.track_bindings, &self.cpu_tracks, h.cmd).is_some()
        })
    }
}
