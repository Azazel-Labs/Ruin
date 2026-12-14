//! A tab dragged over a drawn dock: which stack and where it would go, the hint that shows it, the ghost that
//! follows the pointer, and the layout changed when it's let go. Every front end draws its dock its own way and
//! shares these.

use sprig_document::{Document, NodeId, Translate};

use super::{DockLayout, DropZone};

/// A stack as drawn: its [`crate::DOCK_STACK`] element, its tab strip and its [`crate::DOCK_HINT`], and which
/// panels are in it: `len` of them from number `first` ([`DockLayout::panel`]'s count). The tab strip's
/// children are the panels' tabs, in order.
#[derive(Clone, Copy, Debug)]
pub struct StackAt {
    pub node: NodeId,
    pub tabs: NodeId,
    pub hint: NodeId,
    pub first: usize,
    pub len: usize,
}

/// Where a dragged tab would go if let go now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockDrop {
    /// By stack `k` (its index in the stacks given), as the zone says.
    Zone(usize, DropZone),
    /// Among stack `k`'s tabs, at `index` (counted without the dragged tab); the bar that shows where is `x`
    /// pixels across the stack.
    Tab(usize, usize, f32),
}

impl DockDrop {
    /// The stack it goes by.
    pub fn stack(self) -> usize {
        match self {
            DockDrop::Zone(k, _) | DockDrop::Tab(k, ..) => k,
        }
    }
}

/// How far from the pointer the ghost of a dragged tab is drawn, right and down.
pub const GHOST_OFFSET: (f32, f32) = (12.0, 10.0);

/// Where panel number `panel`, dragged to page point `at`, would go among `stacks`, if it would go anywhere: a
/// stack's middle or edge (not its own stack's middle, nor its own stack's edge when it's alone there), or a place
/// among a stack's tabs (not where it is).
pub fn drop_target(doc: &Document, stacks: &[StackAt], panel: usize, at: (f32, f32)) -> Option<DockDrop> {
    let (x, y) = at;
    let k = stacks
        .iter()
        .position(|s| doc.element_rect(s.node).is_some_and(|r| r.contains(x, y)))?;
    let s = stacks[k];
    let own = (s.first..s.first + s.len).contains(&panel);
    if s.len == 0 || (own && s.len == 1) {
        return None;
    }
    if doc.element_rect(s.tabs).is_some_and(|r| r.contains(x, y)) {
        // Among the tabs: before the first whose middle is right of the pointer, the dragged one not counted.
        let (mut index, mut left_of, mut right_of) = (0, None, None);
        for (i, tab) in doc.tree().children(s.tabs).enumerate() {
            let Some(r) = doc.element_rect(tab).filter(|_| s.first + i != panel) else {
                continue;
            };
            if x > r.x + r.w / 2.0 {
                index += 1;
                right_of = Some(r.x + r.w);
            } else if left_of.is_none() {
                left_of = Some(r.x);
            }
        }
        if own && index == panel - s.first {
            return None;
        }
        let stack = doc.element_rect(s.node)?;
        let bar = right_of
            .map(|r| r + 1.0)
            .or(left_of.map(|l| l - 1.0))
            .unwrap_or(stack.x);
        return Some(DockDrop::Tab(k, index, bar - stack.x));
    }
    let (across, down) = doc.fraction_in(s.node, x, y)?;
    let zone = DropZone::at(across, down);
    (!own || zone != DropZone::Center).then_some(DockDrop::Zone(k, zone))
}

/// Shows `drop` on its stack's hint (the zone's half, or a bar between tabs) and hides every other stack's.
pub fn show_drop(doc: &mut Document, stacks: &[StackAt], drop: Option<DockDrop>) {
    for (k, s) in stacks.iter().enumerate() {
        let (zone, bar) = match drop {
            Some(DockDrop::Zone(j, z)) if j == k => (Some(z), None),
            Some(DockDrop::Tab(j, _, x)) if j == k => (None, Some(x)),
            _ => (None, None),
        };
        doc.set_class(s.hint, "on", zone.is_some() || bar.is_some());
        for z in DropZone::ALL {
            doc.set_class(s.hint, z.class(), zone == Some(z));
        }
        doc.set_class(s.hint, "tab", bar.is_some());
        doc.set_offset(s.hint, bar.map(|x| Translate::px(x, 0.0)));
    }
}

/// Shows `ghost` (a [`crate::DOCK_GHOST`] in dock element `dock`) by the pointer at page point `at` while there's
/// a tab dragged, and hides it when `at` is `None`.
pub fn show_ghost(doc: &mut Document, dock: NodeId, ghost: NodeId, at: Option<(f32, f32)>) {
    doc.set_class(ghost, "on", at.is_some());
    if let Some((x, y)) = at
        && let Some(r) = doc.element_rect(dock)
    {
        doc.set_offset(
            ghost,
            Some(Translate::px(x - r.x + GHOST_OFFSET.0, y - r.y + GHOST_OFFSET.1)),
        );
    }
}

impl DockLayout {
    /// Docks panel number `panel` where `drop` says, among `stacks` as they were drawn from this layout: true
    /// when the layout changed.
    pub fn drop_at(&mut self, stacks: &[StackAt], panel: usize, drop: DockDrop) -> bool {
        let Some(at) = stacks.get(drop.stack()) else {
            return false;
        };
        let beside = if at.first == panel { at.first + 1 } else { at.first };
        let (Some(name), Some(beside)) = (self.panel(panel), self.panel(beside)) else {
            return false;
        };
        let (name, beside) = (name.to_owned(), beside.to_owned());
        match drop {
            DockDrop::Zone(_, zone) => self.dock(&name, &beside, zone),
            DockDrop::Tab(_, index, _) => self.dock_at(&name, &beside, index),
        }
    }
}
