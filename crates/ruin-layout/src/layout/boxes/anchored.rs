//! What paint needs of a box placed against its default anchor once it's laid out (see docs/anchor.md): which
//! anchor it found, the boxes between them that clip or scroll the anchor, and whether it overflowed wherever it
//! was tried. Paint moves it as those boxes scroll and hides it by its `position-visibility`.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::style::anchor::{AnchorName, PositionVisibility};

use super::*;

/// A positioned box with a default anchor (`position-anchor`), as [`Boxes::set_default_anchor`] noted it.
pub(super) struct DefaultAnchor {
    /// Its element, and its box.
    node: crate::dom::NodeId,
    at: NodeId,
    name: AnchorName,
    visibility: PositionVisibility,
    /// Whether it overflowed its inset-modified containing block where it was last placed, noted only for one
    /// that's `no-overflow`.
    overflows: AtomicBool,
}

/// A positioned box with a default anchor, as laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Anchored {
    /// The positioned element.
    pub node: crate::dom::NodeId,
    /// The element it's placed against: `None` when no box of its default anchor's name could be its anchor.
    pub anchor: Option<crate::dom::NodeId>,
    /// The elements between the anchor and the box's containing block whose overflow isn't visible, the nearest
    /// the anchor first: as they scroll, the anchor moves and the box doesn't, and they may clip the anchor away.
    pub clips: Vec<crate::dom::NodeId>,
    /// The `position: fixed` box the anchor is in (or is) and the box isn't, held by the viewport (see
    /// [`crate::layout::Layouter::pinned`]): the box goes where it goes as the host scrolls the page.
    pub pinned: Option<crate::dom::NodeId>,
    /// Whether it overflowed its containing block wherever it was tried (noted only when it's `no-overflow`).
    pub overflows: bool,
    /// Its `position-visibility`.
    pub visibility: PositionVisibility,
}

impl Boxes {
    /// Notes box `at`'s default anchor, from `style`, its element `node`'s: only a positioned box has one.
    pub(crate) fn set_default_anchor(
        &mut self,
        node: crate::dom::NodeId,
        at: NodeId,
        style: &crate::style::ComputedStyle,
    ) {
        use crate::style::computed::Position;
        let all = &mut self.anchors.defaults;
        let had = all.iter().position(|d| d.node == node);
        let name = style
            .position_anchor()
            .filter(|_| matches!(style.position, Position::Absolute | Position::Fixed));
        match (had, name) {
            (Some(i), None) => {
                all.swap_remove(i);
            }
            (had, Some(name)) => {
                let d = DefaultAnchor {
                    node,
                    at,
                    name,
                    visibility: style.position_visibility(),
                    overflows: AtomicBool::new(false),
                };
                match had {
                    Some(i) => all[i] = d,
                    None => all.push(d),
                }
            }
            (None, None) => {}
        }
    }

    /// Forgets box `at`'s default anchor.
    pub(super) fn forget_default_anchor(&mut self, at: NodeId) {
        self.anchors.defaults.retain(|d| d.at != at);
    }

    /// Whether `ruin::flow` should say whether box `n` fits where it's placed: it's `no-overflow`.
    pub(crate) fn wants_fit(&self, n: NodeId) -> bool {
        !self.anchors.defaults.is_empty()
            && self
                .anchors
                .defaults
                .iter()
                .any(|d| d.at == n && d.visibility.has(PositionVisibility::NO_OVERFLOW))
    }

    /// Notes whether box `n` fits where it was placed.
    pub(crate) fn fit(&self, n: NodeId, fits: bool) {
        if let Some(d) = self.anchors.defaults.iter().find(|d| d.at == n) {
            d.overflows.store(!fits, Ordering::Relaxed);
        }
    }

    /// The elements of the `position: fixed` boxes `doc`, the document's box, holds, as last laid out, into `out`.
    pub(crate) fn pinned(&self, doc: NodeId, out: &mut Vec<crate::dom::NodeId>) {
        out.clear();
        out.extend(self.hoisted_of(doc).iter().filter_map(|&n| match self.kind(n) {
            Kind::Element(e) | Kind::TextBox(e, _) if self.style_at(n).position == crate::flow::Position::Fixed => {
                Some(e)
            }
            _ => None,
        }));
    }

    /// The positioned boxes with a default anchor, as last laid out, into `out`.
    pub(crate) fn anchored(&self, out: &mut Vec<Anchored>) {
        out.clear();
        for d in &self.anchors.defaults {
            let name = match self.active_try(d.node.index()) {
                Some(t) => t.default,
                None => Some(d.name),
            };
            let owner = self.hoisted_by(d.at);
            let anchor = owner.zip(name).and_then(|(owner, name)| {
                self.anchors
                    .named
                    .iter()
                    .rev()
                    .filter(|&&(m, n)| m == name && self.in_scope(name, n, d.at))
                    .find(|&&(_, n)| self.anchor_rect(n, owner, d.at).is_some())
                    .map(|&(_, n)| n)
            });
            let element = |n: NodeId| match self.kind(n) {
                Kind::Element(e) | Kind::TextBox(e, _) => Some(e),
                _ => None,
            };
            let (mut clips, mut pinned) = (Vec::new(), None);
            if let (Some(owner), Some(anchor)) = (owner, anchor) {
                let mut at = matches!(self.kind(owner), Kind::Document).then_some(anchor);
                while let Some(b) = at.filter(|&b| b != owner) {
                    if self.style_at(b).position == crate::flow::Position::Fixed && self.hoisted_by(b) == Some(owner) {
                        pinned = element(b);
                    }
                    at = self.next_out(b);
                }
                let mut at = self.next_out(anchor);
                while let Some(b) = at.filter(|&b| b != owner) {
                    let o = self.style_at(b).overflow;
                    if (o.x != crate::flow::Overflow::Visible || o.y != crate::flow::Overflow::Visible)
                        && let Kind::Element(e) | Kind::TextBox(e, _) = self.kind(b)
                    {
                        clips.push(e);
                    }
                    at = self.next_out(b);
                }
            }
            out.push(Anchored {
                node: d.node,
                anchor: anchor.and_then(element),
                clips,
                pinned,
                overflows: d.overflows.load(Ordering::Relaxed),
                visibility: d.visibility,
            });
        }
    }
}
