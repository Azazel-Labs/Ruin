//! Feeding container sizes back to styles. `@container` queries and container units (`cqw` and so on) are
//! answered from the last layout, so after a layout that changed what a container answers or how big it is,
//! what's in it is styled again and laid out again.

use super::*;
use crate::style::container::{ContainerKind, Containers, QueryContainer};

/// The most layouts a frame takes for container queries: one, and one more for each level of containers whose
/// answers changed inside others whose answers changed. Past it, a frame shows what the last layout made.
pub(crate) const PASSES: usize = 8;

/// The query containers a layout left: every element with a box whose `container-type` isn't `normal`, with its
/// content box's size.
pub(crate) fn of(styles: &Styles, layout: &LayoutResult) -> Containers {
    layout
        .boxes
        .iter()
        .filter_map(|b| {
            let style = styles.get(b.node)?;
            (style.container.kind != ContainerKind::Normal).then(|| {
                let r = b.content_box();
                let size = (r.w.max(0.0), r.h.max(0.0));
                (
                    b.node,
                    QueryContainer {
                        container: style.container.clone(),
                        size,
                    },
                )
            })
        })
        .collect()
}

impl Document {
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
        let mut changed = Vec::new();
        if !index.set_containers(&self.sheets, of(&frame.styles, &frame.layout), units, &mut changed) {
            return false;
        }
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
