//! Boxes that move without being laid out again. Anchored ones (see docs/anchor.md): one whose default anchor is in
//! scroll containers it isn't in moves as they scroll, and `position-visibility` hides it when its anchor is missing
//! or scrolled out of sight, or when it overflows wherever it's tried. And `position: fixed` ones the viewport holds,
//! which stay where they're seen as the host scrolls the page ([`Document::set_page_scroll`]).

use crate::document::Document;
use crate::dom::NodeId;
use crate::hash::FastMap;
use crate::layout::{Anchored, LayoutResult, Rect};
use crate::paint::Media;
use crate::style::anchor::PositionVisibility as V;

/// The boxes [`follow`] moves, as the last layout placed them.
#[derive(Default)]
pub(crate) struct Movers {
    /// The positioned boxes with a default anchor.
    pub(crate) anchored: Vec<Anchored>,
    /// The `position: fixed` boxes the viewport holds.
    pub(crate) pinned: Vec<NodeId>,
}

impl Movers {
    /// Those of `layouter`'s last pass.
    pub(crate) fn read(&mut self, layouter: &crate::layout::Layouter) {
        layouter.anchored(&mut self.anchored);
        layouter.pinned(&mut self.pinned);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.anchored.is_empty() && self.pinned.is_empty()
    }

    /// How far the host's `scroll` of the page moves box `node`, one of `pinned`. One the host moves itself (a menu, a
    /// tooltip) is on the page, where it's put, and one anchored to what scrolls with the page scrolls with it too.
    fn held(&self, node: NodeId, scroll: (f32, f32), media: &Media) -> (f32, f32) {
        let mut node = node;
        // Anchored to a box in another, and that to a third: there are no more of them than anchored boxes.
        for _ in 0..=self.anchored.len() {
            if media.translate.contains_key(&node) {
                return (0.0, 0.0);
            }
            match self.anchored.iter().find(|a| a.node == node && a.anchor.is_some()) {
                None => return scroll,
                Some(Anchored { pinned: Some(n), .. }) => node = *n,
                Some(_) => return (0.0, 0.0),
            }
        }
        (0.0, 0.0)
    }
}

impl Document {
    /// Whether `node` is in a `position: fixed` box that stays where it is in the window as the host scrolls the page.
    #[cfg(any(feature = "window", feature = "window-software"))]
    pub(crate) fn is_pinned(&self, node: NodeId) -> bool {
        let mut up = std::iter::once(node).chain(self.tree.ancestors(node));
        up.any(|n| self.movers.pinned.contains(&n) && !self.media.translate.contains_key(&n))
    }

    /// Moves the boxes that hold their place as the host scrolls the page, or that the host started or stopped moving
    /// itself, for the next update to paint.
    pub(crate) fn follow_page(&mut self) {
        if let Some((frame, _)) = &self.current {
            let (layout, media) = (&frame.layout, &mut self.media);
            let (nodes, moved) = (&mut self.repainted, &mut self.translated);
            let from = nodes.len();
            follow(
                &self.movers,
                self.page_scroll,
                &self.looks.placed,
                layout,
                media,
                nodes,
                moved,
            );
            // Those only moved are painted as moved; one shown or hidden is painted again.
            let moved = &self.translated;
            let mut i = 0;
            self.repainted.retain(|n| {
                i += 1;
                i <= from || !moved.contains(n)
            });
        }
    }
}

/// How far box `b`, placed by its anchor's box `anchor`, moves to be placed so by `at`, where the anchor is seen: on
/// each axis with the edge of the anchor it's past, or with its middle.
fn beside(b: Rect, anchor: Rect, at: Rect) -> (f32, f32) {
    let axis = |b: (f32, f32), r: (f32, f32), at: (f32, f32)| {
        const SLACK: f32 = 0.5;
        if b.1 <= r.0 + SLACK {
            at.0 - r.0
        } else if b.0 >= r.1 - SLACK {
            at.1 - r.1
        } else {
            0.5 * (at.0 + at.1 - r.0 - r.1)
        }
    };
    (
        axis((b.x, b.right()), (anchor.x, anchor.right()), (at.x, at.right())),
        axis((b.y, b.bottom()), (anchor.y, anchor.bottom()), (at.y, at.bottom())),
    )
}

/// Sets how far each of `movers` follows its anchor or the host's `scroll` of the page (`media.follow`) and which
/// are hidden (`media.hidden`), with `layout`, the scroll offsets
/// in `media` and where the host sees anchors (`placed`). The boxes that moved go in `nodes` and, sorted, in `moved`,
/// those shown or hidden in `nodes`, to paint again. Returns whether any did either.
pub(crate) fn follow(
    movers: &Movers,
    scroll: (f32, f32),
    placed: &FastMap<NodeId, Rect>,
    layout: &LayoutResult,
    media: &mut Media,
    nodes: &mut Vec<NodeId>,
    moved: &mut Vec<NodeId>,
) -> bool {
    let before = (nodes.len(), moved.len());
    let Movers { anchored, pinned } = movers;
    let anchored_box = |n: &NodeId| anchored.iter().any(|a| a.node == *n);
    media.follow.retain(|n, _| {
        let keep = anchored_box(n) || pinned.contains(n);
        if !keep {
            nodes.push(*n);
            moved.push(*n);
        }
        keep
    });
    media.hidden.retain(|n| {
        let keep = anchored_box(n);
        if !keep {
            nodes.push(*n);
        }
        keep
    });
    let mut place = |media: &mut Media, nodes: &mut Vec<NodeId>, node: NodeId, by: (f32, f32)| {
        let was = media.follow.get(&node).copied();
        if was.unwrap_or_default() != by {
            if by == (0.0, 0.0) {
                media.follow.remove(&node);
            } else {
                media.follow.insert(node, by);
            }
            nodes.push(node);
            moved.push(node);
        }
    };
    for &node in pinned.iter().filter(|n| !anchored_box(n)) {
        let by = movers.held(node, scroll, media);
        place(media, nodes, node, by);
    }
    for a in anchored {
        let anchor = a.anchor.and_then(|n| layout.box_of(n)).map(|b| b.rect);
        // Going out from the anchor, how far what it's in has scrolled it, and whether each clips it away.
        let (mut sx, mut sy) = (0.0, 0.0);
        let mut seen = true;
        for &c in &a.clips {
            let (x, y) = media.scroll_offset(c);
            sx += x;
            sy += y;
            if let (Some(r), Some(b)) = (anchor, layout.box_of(c)) {
                let p = b.padding_box();
                let (x0, y0) = (r.x - sx, r.y - sy);
                seen &= x0 <= p.right() && x0 + r.w >= p.x && y0 <= p.bottom() && y0 + r.h >= p.y;
            }
        }
        // The page's scroll moves it with the fixed box its anchor is in, or as a fixed box with no anchor.
        let held = match (a.anchor, a.pinned) {
            (Some(_), Some(box_)) => movers.held(box_, scroll, media),
            (None, _) if pinned.contains(&a.node) => movers.held(a.node, scroll, media),
            _ => (0.0, 0.0),
        };
        let seen_at = a.anchor.zip(anchor).and_then(|(n, r)| {
            let at = placed.get(&n)?;
            Some(beside(layout.box_of(a.node)?.rect, r, *at))
        });
        seen |= seen_at.is_some();
        place(media, nodes, a.node, seen_at.unwrap_or((held.0 - sx, held.1 - sy)));
        let v = a.visibility;
        let hide = (v.has(V::ANCHORS_VALID) && a.anchor.is_none())
            || (v.has(V::ANCHORS_VISIBLE) && !seen)
            || (v.has(V::NO_OVERFLOW) && a.overflows);
        let flipped = if hide {
            media.hidden.insert(a.node)
        } else {
            media.hidden.remove(&a.node)
        };
        if flipped {
            nodes.push(a.node);
        }
    }
    if moved.len() > before.1 {
        moved.sort_unstable();
        moved.dedup();
    }
    nodes.len() > before.0
}
