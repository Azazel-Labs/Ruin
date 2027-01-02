//! Feeding container sizes back to styles. `@container` queries and container units (`cqw` and so on) are
//! answered from the last layout, so after a layout that changed what a container answers or how big it is,
//! what's in it is styled again and laid out again.

use super::*;
use crate::style::container::{ContainerKind, Containers, QueryContainer, ScrollState};

/// The most layouts a frame takes for container queries: one, and one more for each level of containers whose
/// answers changed inside others whose answers changed. Past it, a frame shows what the last layout made.
pub(crate) const PASSES: usize = 8;

/// The query containers a layout left: every element with a box whose `container-type` isn't `normal`, with its
/// content box's size and, when a rule asks, how it's scrolled and snapped to.
pub(crate) fn of(styles: &Styles, layout: &LayoutResult, scrolling: Option<scroll_state::Scrolling<'_>>) -> Containers {
    // Ruin's own controls have container units, so a page with them comes here each frame.
    if !styles.containing {
        return Containers::default();
    }
    let mut containers: Containers = layout
        .boxes
        .iter()
        .filter_map(|b| {
            let style = styles.get(b.node)?;
            (style.container.kind != ContainerKind::Normal || style.container.scroll).then(|| {
                let r = b.content_box();
                let size = (r.w.max(0.0), r.h.max(0.0));
                (
                    b.node,
                    QueryContainer {
                        container: style.container.clone(),
                        size,
                        state: ScrollState::default(),
                    },
                )
            })
        })
        .collect();
    if let Some(s) = scrolling {
        s.answer(styles, layout, &mut containers);
    }
    containers
}

impl Document {
    /// Styles and lays out again what's in the containers whose answers the last layout and scrolls changed, and lays
    /// out what it left out that's near the view, where it put it, until there's none. `@container` queries answer
    /// from the last layout. Only move the damage list if another pass actually runs.
    pub(crate) fn settle_containers(&mut self, damage: &mut Damage, viewport: Viewport) {
        for _ in 1..PASSES {
            if !(self.sync_containers() | self.sync_skips(viewport, false) || self.reveal_skipped()) {
                break;
            }
            let before = std::mem::replace(damage, Damage::None);
            *damage = self.joined(before, Self::update_pass, viewport);
        }
    }

    /// Gives the rule index the live layout's query containers, and queues what's in each one whose answers (or,
    /// with container units, size) changed to be styled again. Returns whether anything was queued.
    pub(crate) fn sync_containers(&mut self) -> bool {
        let Some((frame, _)) = &self.current else {
            return false;
        };
        let units = frame.styles.container_units;
        let Some(index) = self.index.as_mut().filter(|i| i.container_queries() || units) else {
            return false;
        };
        // With nothing styled, laid out or scrolled since they last answered the same, they still do.
        let mut scrolls = carousel::Scrolls::default();
        if index.scroll_queries() {
            scrolls = (
                self.media.scroll.clone(),
                self.input.snapping.headings(),
                self.carousels.scrolled.clone(),
            );
        }
        if self.carousels.answered.as_ref() == Some(&scrolls) {
            return false;
        }
        let mut changed = Vec::new();
        let scrolling = index.scroll_queries().then_some(scroll_state::Scrolling {
            tree: &self.tree,
            media: &self.media,
            snapping: &self.input.snapping,
            scrolled: &self.carousels.scrolled,
            viewport: (frame.viewport.width, frame.viewport.height),
        });
        let next = of(&frame.styles, &frame.layout, scrolling);
        if !index.set_containers(&self.sheets, next, units, &mut changed) {
            self.carousels.answered = Some(scrolls);
            return false;
        }
        self.carousels.answered = None;
        let mut queued = false;
        for node in changed {
            if self.tree.get(node).is_some() && self.tree.element(node).is_some() {
                self.history.cause(node, RestyleCause::Container);
                self.queue_restyle(node, true);
                queued = true;
            }
        }
        queued
    }
}
