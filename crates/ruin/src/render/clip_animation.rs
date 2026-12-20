//! Clips whose corners transitions change: their radii worked out once a frame here, not per pixel in the shader.

use super::*;

/// A clip record whose corners move: its index in the clips, its shape as the display list has it, and its
/// command's bindings (in [`RenderCore::clip_bindings`]).
#[derive(Clone, Debug)]
pub(crate) struct ClipMotion {
    clip: u32,
    shape: RRect,
    bindings: Range<usize>,
}

impl RenderCore {
    /// Finds the clips `list`'s transitions round ([`RADIUS_CLIP`]) and sets their corners for its time.
    pub(crate) fn find_clip_motions(&mut self, list: &DisplayList) {
        self.clip_motions.clear();
        self.clip_bindings.clear();
        let first = 1 + list.tracks.len();
        for (clip, c) in self.cpu_clips.iter().enumerate() {
            if c.flags & FADES != 0 || c.flags & RADIUS_CLIP == 0 {
                continue;
            }
            // The clip's record names its command's first binding (records.rs `track_of`).
            let Some(at) = ((c.flags >> 16) as usize).checked_sub(first) else {
                continue;
            };
            let Some(&(cmd, _)) = list.animated.get(at) else {
                continue;
            };
            let Some(Cmd::PushClip(shape)) = list.cmds.get(cmd as usize) else {
                continue;
            };
            let count = list.animated[at..].partition_point(|a| a.0 == cmd);
            let from = self.clip_bindings.len();
            self.clip_bindings.extend_from_slice(&list.animated[at..at + count]);
            self.clip_motions.push(ClipMotion {
                clip: clip as u32,
                shape: *shape,
                bindings: from..self.clip_bindings.len(),
            });
        }
        self.animate_clips_with(&list.tracks, list.time);
    }

    /// Sets the corners of the clips transitions round to theirs at `seconds`, writing the records that changed.
    pub(crate) fn animate_clips(&mut self, seconds: f64) {
        if self.clip_motions.is_empty() {
            return;
        }
        let tracks = std::mem::take(&mut self.cpu_tracks);
        self.animate_clips_with(&tracks, seconds);
        self.cpu_tracks = tracks;
    }

    fn animate_clips_with(&mut self, tracks: &[Track], seconds: f64) {
        for i in 0..self.clip_motions.len() {
            let m = &self.clip_motions[i];
            let k = m.clip as usize;
            let cmd = Cmd::PushClip(m.shape);
            let Cmd::PushClip(now) =
                crate::paint::animated_tracks(&cmd, tracks, &self.clip_bindings[m.bindings.clone()], seconds)
            else {
                unreachable!()
            };
            let record = &mut self.cpu_clips[k];
            if record.radii.map(f32::to_bits) != now.radii.map(f32::to_bits) {
                record.radii = now.radii;
                self.write(Src::Clips, k..k + 1);
                self.uploaded += size_of::<ClipRecord>() as u64;
            }
        }
    }
}
