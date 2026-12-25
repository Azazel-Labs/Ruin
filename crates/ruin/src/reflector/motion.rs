//! Live motion is separate from base-cascade replay and inactive while the panel is collapsed.
use crate::document::{Document, NodeId};
use crate::outline::motion::Motion;
use crate::widgets::{Ui, Var, ui};

#[derive(Debug)]
pub(crate) struct MotionView {
    open: Var<bool>,
    refresh: Var<u64>,
    selected: Var<Option<NodeId>>,
    text: Var<String>,
    last: Option<(Option<NodeId>, u64, u64, u64)>,
    motion: Motion,
}

impl MotionView {
    pub(crate) fn mount(
        ui: &mut Ui,
        panel: &mut Document,
        root: NodeId,
        selected: Var<Option<NodeId>>,
        open: Var<bool>,
    ) -> Self {
        let refresh = ui.var(0u64);
        let text = ui.var(String::new());
        ui! { ui, panel, root; [refresh, text]
            div.rf-motion {
                text("Live tracks at the page clock, from the last applied styles. Pending edits appear after update.")
                button("Refresh motion") => refresh.update(|n| *n = n.wrapping_add(1))
                pre.rf-props { text("{}", text.get()) }
            }
        }
        Self {
            open,
            refresh,
            selected,
            text,
            last: None,
            motion: Motion::default(),
        }
    }

    /// Whether to ask a page on another device for the picked element's motion: not while the section's hidden.
    #[cfg(feature = "remote")]
    pub(crate) fn needs(&mut self) -> bool {
        let wants = self.open.peek() && self.selected.peek().is_some();
        if self.open.peek() && !wants {
            self.show_text("Select an element to inspect its motion.".to_owned());
        }
        wants
    }

    /// Shows what the device says of the element's motion.
    #[cfg(feature = "remote")]
    pub(crate) fn show_text(&mut self, text: String) {
        self.text.set(text);
    }

    pub(crate) fn sync(&mut self, page: &Document, changed: bool) -> bool {
        if !self.open.peek() {
            self.last = None;
            self.motion = Motion::default();
            return false;
        }
        let selected = self.selected.peek();
        if self.motion.look_at(page, selected) {
            self.last = None;
        }
        let request = (
            selected,
            page.time().to_bits(),
            self.refresh.peek(),
            self.motion.revision(),
        );
        if !changed && self.last == Some(request) {
            return false;
        }
        let text = match selected {
            None => "Select an element to inspect its motion.".to_owned(),
            Some(node) => self.motion.text(page, node),
        };
        self.text.set(text);
        self.last = Some(request);
        true
    }
}

#[cfg(test)]
mod tests;
