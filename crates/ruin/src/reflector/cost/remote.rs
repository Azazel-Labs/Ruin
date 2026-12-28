//! The Cost section over a page on another device: the reports of its frames come from there ([`crate::remote`]).

use super::*;
use crate::document::HISTORY_CAPACITY;

/// What the section needs of the page's frames now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CostWatch {
    /// Each frame's record.
    pub(crate) frames: bool,
    /// What one frame in this many costs; 0 for none.
    pub(crate) costs: u32,
    /// Count again was pressed since it was last asked.
    pub(crate) again: bool,
}

impl CostView {
    /// What to ask the device for: once a frame, after [`CostView::step`].
    pub(crate) fn watch(&mut self) -> CostWatch {
        let again = self.want.peek() != self.wanted;
        self.wanted = self.want.peek();
        if again {
            // Count again shows the live frame.
            self.record.show_at(None);
        }
        let (open, recording) = (self.open.peek(), self.record.recorder().is_recording());
        let live = open && self.record.pinned().is_none();
        CostWatch {
            frames: open || recording,
            costs: match () {
                () if recording || live && self.live.peek() => EVERY,
                // One, then no more until it's asked for.
                () if live && (again || !self.counted) => u32::MAX,
                () => 0,
            },
            again,
        }
    }

    /// Takes in the `reports` of the page's next frames, oldest first.
    pub(crate) fn hear(&mut self, reports: Vec<FrameReport>) {
        let mut counted = None;
        for report in reports {
            if self.record.recorder().is_recording() {
                self.record.push(None, report.clone());
            }
            if self.past.len() == HISTORY_CAPACITY {
                self.past.pop_front();
            }
            if report.counted() {
                counted = Some(report.clone());
            }
            // What it cost isn't listed again.
            self.past.push_back(FrameReport {
                elements: Vec::new(),
                ..report
            });
        }
        if !self.open.peek() || self.record.pinned().is_some() {
            return;
        }
        if let Some(report) = counted {
            self.show_rows(report, false);
        }
        let noted = |r: &FrameReport| r.record.is_some_and(|r| r.render.is_some());
        let rebuilt: Vec<(u64, Rebuild)> = self
            .past
            .iter()
            .rev()
            .filter_map(|r| Some((r.frame, r.rebuilt.clone()?)))
            .collect();
        let named = |why: &Rebuild| (why.node, why.element.as_ref().map(|e| e.label.clone()));
        self.list_rebuilds(self.past.len(), self.past.iter().any(noted), &rebuilt, named);
    }

    /// With a recorded frame shown, picks its element at page point (`x`, `y`), as [`CostView::pick`] does.
    pub(crate) fn pick_recorded(&mut self, x: f32, y: f32) -> Option<Option<NodeId>> {
        self.pick_of(|_| true, x, y)
    }

    /// The page, or the app, is another now: what was recorded stays to be looked at.
    pub(crate) fn page_gone(&mut self) {
        self.past.clear();
        self.counted = false;
        self.record.page_gone();
    }
}
