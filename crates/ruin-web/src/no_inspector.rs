//! What stands in for the inspector and the perf overlay in a release build without them (no feature `inspector`): an
//! app's own web build is about 0.3 MB less to download. Nothing opens, and all input is the page's.

use std::convert::Infallible;

use ruin::reflector::PageUpdate;
use ruin::render::{RenderCore, SavedCapture};
use ruin::{Change, CodeSite, Damage, DisplayList, Document, Input};

use crate::Pane;

/// Why a message that asks for them opens nothing.
pub(crate) const MISSING: Option<&str> =
    Some("this build of ruin-web has no inspector or perf overlay: build it with the feature `inspector`");

#[derive(Default)]
pub struct Inspector {
    pub perf: PerfOverlay,
}

#[derive(Default)]
pub struct PerfOverlay;

impl PerfOverlay {
    pub fn is_shown(&self) -> bool {
        false
    }

    pub fn document_mut(&mut self) -> Option<&mut Document> {
        None
    }
}

/// Never made.
pub struct CpuLayer(Infallible);

impl CpuLayer {
    pub fn draw(&mut self, _: &mut Document, _: &crate::Canvas, _: &Damage) -> Option<&ruin::Image> {
        match self.0 {}
    }

    pub fn behind(&self, _: &Document, _: &Damage, _: f32) -> bool {
        match self.0 {}
    }

    pub fn forget(&mut self) {
        match self.0 {}
    }
}

/// Never made.
pub struct Open {
    pub doc: Document,
    pub fresh: bool,
    never: Infallible,
}

impl Open {
    pub fn draw_on_cpu(&mut self, _: &crate::Canvas, _: &Damage) -> Option<&ruin::Image> {
        match self.never {}
    }

    pub fn cpu_behind(&self, _: &Damage, _: f32) -> bool {
        match self.never {}
    }
}

pub enum Routed {
    Page,
    Inspector,
}

impl Inspector {
    pub fn is_open(&self) -> bool {
        false
    }

    pub fn open(&self) -> Option<&Open> {
        None
    }

    pub fn open_mut(&mut self) -> Option<&mut Open> {
        None
    }

    pub fn set_scroll(&mut self, _: f32, _: f32) -> Change {
        Change::Unchanged
    }

    pub fn set_open(&mut self, _: &mut Document, _: bool) -> Change {
        Change::Unchanged
    }

    pub(crate) fn record(&mut self, _: &mut Document, _: bool) {}

    pub fn is_recording(&self) -> bool {
        false
    }

    pub fn is_animating(&self) -> bool {
        false
    }

    pub fn take_toggled(&mut self) -> bool {
        false
    }

    pub fn take_opened(&mut self) -> Option<CodeSite> {
        None
    }

    pub fn take_saves(&mut self) -> Vec<SavedCapture> {
        Vec::new()
    }

    pub fn route(&mut self, _: &mut Document, _: Input<'_>) -> Routed {
        Routed::Page
    }

    pub fn set_perf(&mut self, _: bool) -> Change {
        Change::Unchanged
    }

    pub fn update_perf(
        &mut self,
        _: &mut Document,
        _: Pane,
        _: Option<(&RenderCore, &DisplayList)>,
    ) -> Option<(Damage, bool)> {
        None
    }

    pub fn overlays_mut(&mut self) -> (Option<&mut Document>, Option<&mut Open>) {
        (None, None)
    }

    pub fn perf_on_cpu(&mut self) -> Option<(&mut Document, &mut CpuLayer)> {
        None
    }

    pub fn picking(&self) -> bool {
        false
    }

    pub fn take_copied(&mut self) -> Option<String> {
        None
    }

    pub fn captures_keyboard(&self) -> bool {
        false
    }

    pub fn cursor(&self) -> Option<&str> {
        None
    }

    pub fn reload(&mut self, _: Option<&Document>, _: &mut Document) {}

    pub fn update(
        &mut self,
        _: &mut Document,
        _: PageUpdate,
        _: Pane,
        _: Option<(&RenderCore, &DisplayList)>,
    ) -> Option<Damage> {
        None
    }
}
