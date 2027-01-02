//! Scrolling to show an element or some text: each scroll container it's in, from the innermost out, by as little as
//! shows it there.
//!
//! An element goes by where its transforms draw it, with its `scroll-margin` around it and clear of each container's
//! `scroll-padding`. What was asked for before the styles or the layout took in a change is shown with what they were,
//! and then again by the next update, from where it was before.

use crate::dom::NodeId;
use crate::layout::Rect;
use crate::paint::Placement;

use super::geometry::Corners;
use super::{Document, TextRange};

/// What the next update scrolls to, once it has laid it out with what changed before it was asked for.
#[derive(Debug)]
pub(crate) struct Reveal {
    pub(crate) node: NodeId,
    /// The part of the page's text to show, rather than all of `node`.
    range: Option<TextRange>,
    /// How far each scroll container went for it already, across and down: what it counts from is where it was before.
    moved: Vec<(NodeId, (f32, f32))>,
}

/// How far to scroll along one axis to show `at` in `port`, the start and end of each, by as little as does: to its start
/// when it's longer than the port. `margin` goes around `at` and `padding` comes off the port at their start and end,
/// unless there's no room for them.
fn nearest(at: [f32; 2], margin: [f32; 2], port: [f32; 2], padding: [f32; 2]) -> f32 {
    let wide = [at[0] - margin[0], at[1] + margin[1]];
    let clear = [port[0] + padding[0], port[1] - padding[1]];
    let fits = |a: [f32; 2], v: [f32; 2]| a[1] - a[0] <= v[1] - v[0];
    let (a, v) = if fits(wide, clear) {
        (wide, clear)
    } else if fits(at, clear) || (!fits(at, port) && clear[0] < clear[1]) {
        (at, clear)
    } else {
        (at, port)
    };
    if a[0] < v[0] {
        a[0] - v[0]
    } else if a[1] > v[1] {
        (a[1] - v[1]).min(a[0] - v[0])
    } else {
        0.0
    }
}

impl Document {
    /// Scrolls the scroll containers element `node` is in, innermost first, as little as shows it in each (its
    /// start, if it doesn't fit), with its `scroll-margin` around it and clear of their `scroll-padding` where there's
    /// room. It goes by where the element is drawn, its transforms counted. Those outside a `position: fixed` box it's in
    /// (a popup's) are left alone: they don't move it. Returns where it is then (once any `scroll-behavior: smooth`
    /// glide is over), as [`Document::drawn_rect`] has it, for a host that scrolls the page to show it too.
    ///
    /// What was changed since the last update (a class, or the focus that a `:focus` rule styles) isn't laid out yet: the
    /// next update does this again with it, unless the app scrolls something meanwhile.
    pub fn scroll_into_view(&mut self, node: NodeId) -> Option<Rect> {
        self.show(node, None, &[])
    }

    /// [`Document::scroll_into_view`], of `range` of the page's text: the first line it's on, or the element it's in
    /// while `content-visibility: auto` leaves it out. `None` when it isn't on the page.
    pub fn scroll_text_into_view(&mut self, range: &TextRange) -> Option<Rect> {
        self.show(self.text_node_at(range.start)?, Some(*range), &[])
    }

    /// Scrolls to what [`Document::scroll_into_view`] was asked for before it was laid out as it is now. Returns whether
    /// that scrolled anything.
    pub(super) fn show_again(&mut self) -> bool {
        let Some(Reveal { node, range, moved }) = self.skip.reveal.take_if(|_| self.current.is_some()) else {
            return false;
        };
        let had = self.scrolled.len();
        if self.tree.get(node).is_some() {
            self.show(node, range, &moved);
        }
        // One still left out (its content is `hidden` now) isn't waited for.
        self.skip.reveal = None;
        self.scrolled.len() > had
    }

    /// Scrolls to show `node`, or `range` of the text in it, from where the scroll containers in `moved` were before they
    /// went that far.
    fn show(&mut self, node: NodeId, range: Option<TextRange>, moved: &[(NodeId, (f32, f32))]) -> Option<Rect> {
        self.skip.reveal = None;
        let (frame, _) = self.current.as_ref()?;
        // In content left out, the box it's in that has a place, until it's laid out.
        let left_out = frame.styles.in_skipped(&self.tree, node);
        let to = if left_out {
            self.tree.ancestors(node).find(|&a| frame.layout.box_index(a).is_some())
        } else {
            Some(node)
        };
        let place = to.and_then(|to| {
            if let Some(range) = range.filter(|_| !left_out) {
                return Some((to, self.text_places(&range).first()?.1));
            }
            // A shape in a drawing has no box of its own: the drawing holds it.
            self.laid_out_rect(to).map(|r| (to, r)).or_else(|| self.shapes_rect(to))
        });
        let mut went = Vec::new();
        let shown = place.and_then(|(to, rect)| self.scroll_to_show(to, rect, moved, &mut went));
        if left_out || self.style_pending() || !self.texts_changed.is_empty() {
            self.skip.reveal = Some(Reveal {
                node,
                range,
                moved: went,
            });
        }
        shown
    }

    /// [`Document::show`], of `rect`, laid out in `node`. How far each scroll container went goes in `went`.
    fn scroll_to_show(
        &mut self,
        node: NodeId,
        rect: Rect,
        moved: &[(NodeId, (f32, f32))],
        went: &mut Vec<(NodeId, (f32, f32))>,
    ) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        // What it's drawn in, from it out.
        let holders: Vec<(NodeId, Option<Placement>)> = self.placements(&frame.layout, node).collect();
        let margin = self.scroll_margin(node);
        let mut at = Corners::of(rect);
        for (i, (a, placed)) in holders.into_iter().enumerate() {
            if i > 0 {
                let back = moved.iter().find(|(n, _)| *n == a).map_or((0.0, 0.0), |m| m.1);
                let by = self.scroll_port_to(a, at.bounds(), margin, back);
                if by != (0.0, 0.0) {
                    went.push((a, by));
                }
                // Where it'll be once `a` is where it's going.
                let (x, y) = self.scroll_aim(a);
                at.shift(-x, -y);
            }
            // One that's turned away goes by where it is without that.
            if let Some(placed) = placed {
                at.go_through(&placed);
            }
        }
        Some(at.bounds())
    }

    /// Scrolls `a`, if it's a scroll container, to show `rect` of its content with `margin` around it, from where it was
    /// before it went `back`. Returns how far from there it goes.
    fn scroll_port_to(&mut self, a: NodeId, rect: Rect, margin: [f32; 4], back: (f32, f32)) -> (f32, f32) {
        const STAYS: (f32, f32) = (0.0, 0.0);
        let Some((w, h)) = self.kept_scroll_range(a) else {
            return STAYS;
        };
        let (Some(port), padding) = (self.scroll_port(a), self.scroll_padding(a)) else {
            return STAYS;
        };
        let aim = self.scroll_aim(a);
        let from = ((aim.0 - back.0).clamp(0.0, w), (aim.1 - back.1).clamp(0.0, h));
        let (x, y) = (port.x + from.0, port.y + from.1);
        let dx = nearest(
            [rect.x, rect.right()],
            [margin[3], margin[1]],
            [x, x + port.w],
            [padding[3], padding[1]],
        );
        let dy = nearest(
            [rect.y, rect.bottom()],
            [margin[0], margin[2]],
            [y, y + port.h],
            [padding[0], padding[2]],
        );
        if (dx, dy) != STAYS {
            self.scroll_onward_from(a, from, (from.0 + dx, from.1 + dy));
        } else if from != aim {
            self.send_scroll(a, from);
        }
        let to = self.scroll_aim(a);
        (to.0 - from.0, to.1 - from.1)
    }

    /// How far down the page a host that has it scrolled by `from` in a window `height` tall scrolls it to show element
    /// `node`, as [`Document::scroll_into_view`] scrolls a scroll container.
    #[cfg(any(feature = "window", feature = "window-software"))]
    pub(crate) fn page_scroll_to_show(&self, node: NodeId, from: f32, height: f32) -> f32 {
        // One that holds its place as the page scrolls is where it is.
        let Some(r) = self.drawn_rect(node).filter(|_| !self.is_pinned(node)) else {
            return from;
        };
        let (margin, (over, under)) = (self.scroll_margin(node), self.page_scroll_padding());
        let (at, port) = ([r.y, r.bottom()], [from, from + height]);
        from + nearest(at, [margin[0], margin[2]], port, [over, under])
    }

    /// The box scroll container `a` shows its content in, as it's laid out.
    fn scroll_port(&self, a: NodeId) -> Option<Rect> {
        Some(self.current()?.layout.box_of(a)?.padding_box())
    }

    /// `scroll-margin` of element `node`: top, right, bottom, left. None for a text.
    fn scroll_margin(&self, node: NodeId) -> [f32; 4] {
        let style = self.current().and_then(|f| Some((f, f.styles.get(node)?)));
        style.map_or([0.0; 4], |(f, s)| {
            let c = s.length_ctx(f.styles.root, (f.viewport.width, f.viewport.height));
            [0, 1, 2, 3].map(|i| s.snap().margin[i].resolve(0.0, &c))
        })
    }

    /// `scroll-padding` of scroll container `a`: top, right, bottom, left.
    fn scroll_padding(&self, a: NodeId) -> [f32; 4] {
        let (Some(f), Some(port)) = (self.current(), self.scroll_port(a)) else {
            return [0.0; 4];
        };
        f.styles.get(a).map_or([0.0; 4], |s| {
            let c = s.length_ctx(f.styles.root, (f.viewport.width, f.viewport.height));
            [0, 1, 2, 3].map(|i| {
                let of = if i % 2 == 0 { port.h } else { port.w };
                s.snap().padding[i].map_or(0.0, |l| l.resolve(of, &c))
            })
        })
    }
}
