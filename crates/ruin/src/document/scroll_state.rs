//! What `@container scroll-state()` queries ask: which ways a scroll container can still scroll, which way it was last
//! scrolled, and what it's snapped to.

use super::*;
use crate::dom::Side;
use crate::hash::FastMap;
use crate::style::computed::{SnapAlign, WritingMode, scroll_sides};
use crate::style::container::Containers;

/// Nearer an end than this, in pixels, there's nothing more to scroll to.
const END: f32 = 0.5;

/// The document a layout's scroll-state queries are answered from.
pub(crate) struct Scrolling<'a> {
    pub tree: &'a Tree,
    pub media: &'a Media,
    pub snapping: &'a snap::Snapping,
    pub scrolled: &'a FastMap<NodeId, [Option<Side>; 2]>,
    pub viewport: (f32, f32),
}

impl Scrolling<'_> {
    /// Gives each of `containers` with `container-type: scroll-state` its answers in a layout.
    pub fn answer(&self, styles: &Styles, layout: &LayoutResult, containers: &mut Containers) {
        let mut targets: FastMap<NodeId, [Option<NodeId>; 2]> = FastMap::default();
        for (&n, c) in containers.iter_mut().filter(|(_, c)| c.container.scroll) {
            let Some(style) = styles.get(n) else { continue };
            if let Some((w, h)) = scroll_range_in(styles, layout, n) {
                let sides = scroll_sides(style);
                let (x, y) = self.media.scroll_offset(n);
                let ways = [
                    (Side::Up, y),
                    (Side::Right, w - x),
                    (Side::Down, h - y),
                    (Side::Left, x),
                ];
                for (side, _) in ways.into_iter().filter(|(_, left)| *left > END) {
                    c.state.scrollable(side, sides);
                }
                for side in self.scrolled.get(&n).into_iter().flatten().flatten() {
                    c.state.scrolled(*side, sides);
                }
            }
            if style.snap().align == [SnapAlign::None; 2] {
                continue;
            }
            let scroller = self.tree.ancestors(n).find_map(|a| {
                let s = styles.get(a)?;
                crate::paint::scrolls(s).then_some((a, s))
            });
            let Some((scroller, s)) = scroller else { continue };
            let [x, y] = *(targets.entry(scroller)).or_insert_with(|| self.targets(styles, layout, scroller));
            c.state
                .snapped(x == Some(n), y == Some(n), s.writing_mode != WritingMode::HorizontalTb);
        }
    }

    /// What `scroller` is snapped to across and down, where it is or is gliding to.
    fn targets(&self, styles: &Styles, layout: &LayoutResult, scroller: NodeId) -> [Option<NodeId>; 2] {
        let Some((w, h)) = scroll_range_in(styles, layout, scroller) else {
            return [None; 2];
        };
        let (x, y) =
            (self.snapping.glide(scroller)).map_or_else(|| self.media.scroll_offset(scroller), |g| (g.to[0], g.to[1]));
        let at = (x.clamp(0.0, w), y.clamp(0.0, h));
        snap::targets(self.tree, styles, layout, self.viewport, scroller, (w, h), at)
    }
}

impl Document {
    /// Scroll container `node` was scrolled by an amount from `from`: takes in which ways it went.
    pub(crate) fn note_scrolled(&mut self, node: NodeId, from: (f32, f32)) {
        let to = self.scroll_heading(node);
        let way = |by: f32, back, on| (by != 0.0).then_some(if by < 0.0 { back } else { on });
        let across = way(to.0 - from.0, Side::Left, Side::Right);
        let down = way(to.1 - from.1, Side::Up, Side::Down);
        if across.or(down).is_some() {
            let last = self.carousels.scrolled.entry(node).or_default();
            *last = [across.or(last[0]), down.or(last[1])];
        }
    }
}
