use super::*;
use crate::frames::{MirrorState, SprigFrame};
use sprig::Mirror;

impl SprigCore {
    pub(crate) fn apply_frame(&mut self, frame: &SprigFrame) -> Result<(), Fail> {
        let info = frame.info;
        let previous = self.frame.as_ref().map(|m| m.info);
        let same_stream = previous.is_some_and(|p| p.stream == info.stream);
        if same_stream && previous.is_some_and(|p| info.sequence <= p.sequence) {
            return Err(Fail::new(
                SPRIG_ERROR_STATE,
                "frame was already applied or is older than the core",
            ));
        }
        if !frame.delta.is_full()
            && !previous.is_some_and(|p| {
                p.stream == info.stream
                    && p.sequence.checked_add(1) == Some(info.sequence)
                    && p.document == info.document
                    && p.scale == info.scale
            })
        {
            return Err(Fail::new(
                SPRIG_ERROR_STATE,
                "frame stream has a gap or changed: apply the missing packets or record a full snapshot",
            ));
        }
        // Validate ordering before touching the core, its pending writes, or its mirror.
        if self.doc != info.document && self.doc != 0 {
            self.core.forget_glyphs();
        }
        if !same_stream || previous.is_some_and(|p| p.document != info.document) {
            self.frame = Some(MirrorState {
                mirror: Mirror::new(),
                info,
            });
        }
        let state = self.frame.as_mut().expect("full packet initialized a mirror");
        state.mirror.apply(&frame.delta);
        self.target = (info.width, info.height);
        if self.view.is_none() && self.core.view() != Some((self.target, (0.0, 0.0))) {
            self.core.set_view(self.target, (0.0, 0.0));
        }
        let Mirror { list, glyphs } = &mut state.mirror;
        if frame.delta.is_full() || !self.core.is_prepared() {
            self.core.prepare(list, glyphs);
        } else if let Some(edit) = frame.delta.splice() {
            self.core.splice(list, edit, glyphs);
        } else if !frame.delta.ranges().is_empty() {
            self.core.patch(list, frame.delta.ranges(), glyphs);
        } else {
            self.core.set_time(frame.delta.time());
        }
        state.info = info;
        self.doc = info.document;
        // A direct document update must rebuild its separate scaled list before using incremental damage.
        self.seen = 0;
        self.scale = info.scale;
        self.list.forget();
        Ok(())
    }
}

#[cfg(test)]
mod tests;
