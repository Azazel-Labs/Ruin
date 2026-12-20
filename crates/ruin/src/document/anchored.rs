//! Anchored boxes after layout and scrolling (see docs/anchor.md): one whose default anchor is in scroll
//! containers it isn't in moves as they scroll, and `position-visibility` hides it when its anchor is missing or
//! scrolled out of sight, or when it overflows wherever it's tried.

use crate::dom::NodeId;
use crate::layout::{Anchored, LayoutResult};
use crate::paint::Media;
use crate::style::anchor::PositionVisibility as V;

/// Sets how far each of `anchored` follows its anchor (`media.follow`) and which are hidden (`media.hidden`),
/// with `layout` and the scroll offsets in `media`. The boxes that moved go in `nodes` and, sorted, in `moved`,
/// those shown or hidden in `nodes`, to paint again. Returns whether any did either.
pub(crate) fn follow(
    anchored: &[Anchored],
    layout: &LayoutResult,
    media: &mut Media,
    nodes: &mut Vec<NodeId>,
    moved: &mut Vec<NodeId>,
) -> bool {
    let before = (nodes.len(), moved.len());
    let anchored_box = |n: &NodeId| anchored.iter().any(|a| a.node == *n);
    media.follow.retain(|n, _| {
        let keep = anchored_box(n);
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
        let by = (-sx, -sy);
        let was = media.follow.get(&a.node).copied();
        if was != Some(by) && !(was.is_none() && by == (0.0, 0.0)) {
            if by == (0.0, 0.0) {
                media.follow.remove(&a.node);
            } else {
                media.follow.insert(a.node, by);
            }
            nodes.push(a.node);
            moved.push(a.node);
        }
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
