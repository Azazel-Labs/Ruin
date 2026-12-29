//! Changes tried on the live page: each a declaration in its element's own `style`, undone as if it had never been, and
//! what the page's painting costs with them against without.

use super::cards::Change;
use crate::document::{Document, NodeId};
use crate::render::capture::FrameCapture;

#[derive(Debug)]
struct Trial {
    change: Change,
    /// The element's `style` before it, and as it left it.
    old: Option<String>,
    set: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Trials {
    list: Vec<Trial>,
    /// What painting the page cost before the first.
    before: Option<f64>,
    /// A change was made, and the page hasn't been updated with it yet.
    waiting: bool,
    /// What painting it costs now, against before: 0.4 for 40%.
    pub left: Option<f64>,
}

impl Trials {
    /// Whether `change` is on the page now.
    pub fn on(&self, change: &Change) -> bool {
        self.list.iter().any(|t| t.change == *change)
    }

    /// Whether the page's next update is waited for.
    pub fn waits(&self) -> bool {
        self.waiting
    }

    /// Forgets them: the page is another one now.
    pub fn clear(&mut self) {
        *self = Trials::default();
    }

    /// Makes `change` on `page`, or says why it can't be.
    pub fn make(&mut self, page: &mut Document, scale: f32, change: &Change) -> Result<(), String> {
        let node = element(page, change).ok_or("That element isn't on the page now.")?;
        if self.list.is_empty() {
            self.before = FrameCapture::current(page, scale).map(|c| c.table.cost());
        }
        let old = page.attr(node, "style").map(str::to_owned);
        page.set_style(node, change.property, Some(change.value))
            .result()
            .map_err(|e| e.to_string())?;
        self.list.push(Trial {
            change: change.clone(),
            old,
            set: page.attr(node, "style").map(str::to_owned),
        });
        self.waiting = true;
        Ok(())
    }

    /// Takes `change` off `page` again, and leaves what else was done to the element's `style` since.
    pub fn undo(&mut self, page: &mut Document, change: &Change) {
        let Some(i) = self.list.iter().position(|t| t.change == *change) else {
            return;
        };
        let undone = self.list.remove(i);
        self.waiting = !self.list.is_empty();
        self.left = None;
        let Some(node) = element(page, change) else { return };
        let later = |t: &&mut Trial| t.change.node == change.node;
        let last = self.list[i..].iter_mut().rfind(later).map(|t| t.set.clone());
        if page.attr(node, "style").map(str::to_owned) != last.unwrap_or_else(|| undone.set.clone()) {
            // The page changed it since: only the property goes.
            _ = page.set_style(node, change.property, None);
            return;
        }
        page.set_attr(node, "style", undone.old.as_deref());
        for t in self.list[i..].iter_mut().filter(later) {
            t.old = page.attr(node, "style").map(str::to_owned);
            _ = page.set_style(node, t.change.property, Some(t.change.value));
            t.set = page.attr(node, "style").map(str::to_owned);
        }
    }

    /// Weighs the page once it was updated with the last change. Returns whether it did.
    pub fn weigh(&mut self, page: &mut Document, scale: f32) -> bool {
        if !std::mem::take(&mut self.waiting) {
            return false;
        }
        let now = FrameCapture::current(page, scale).map(|c| c.table.cost());
        self.left = now
            .zip(self.before)
            .filter(|&(_, before)| before > 0.0)
            .map(|(now, before)| now / before);
        true
    }
}

fn element(page: &Document, change: &Change) -> Option<NodeId> {
    NodeId::from_bits(change.node).filter(|&n| page.tree().get(n).is_some())
}
