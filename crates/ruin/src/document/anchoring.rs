//! Scroll anchoring (`overflow-anchor`): when what's above a scroll container's view turns out another size (rows
//! added there, or content that was left out and is laid out now), it's scrolled as much further, so that what's in
//! view stays where it is. What stays is the first box in the view, or if that one's only partly in it, the first in it
//! that is, as browsers choose.
//!
//! One scrolled to its end stays at its end as what was left out there is laid out: End, or a scrollbar dragged all the
//! way, goes to the last row, not to where it was guessed to be.
//!
//! One the host scrolls after it changed the page has been told where to be in the page as it is now, and isn't moved from
//! there, as a browser lays the changes out before it scrolls. Nor is one whose content the host has placed by hand:
//! immediate mode code that builds only the rows in view, between two spaces.
//!
//! A scroll container at its start isn't anchored, so that what's added there shows; nor one that snaps, which comes
//! to rest by its snap positions; nor one whose anchor, or what holds it, was moved or sized by its own style, or that
//! something left the flow of or joined it: a page that moves things itself means them to move.

use super::*;
use crate::layout::Rect;
use crate::style::StyleChange;
use crate::style::computed::{SnapAxis, Unanchors};

/// What stays where it is in a scroll container (or, with no `scroller`, the host's view of the page) while it's laid
/// out again.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Anchor {
    scroller: Option<NodeId>,
    node: NodeId,
    /// How far down it is in what's scrolled.
    at: f32,
    /// Whether the view is at the end of it, and is to be at its end after.
    end: bool,
}

/// Farther than anything scrolls.
const FAR: f32 = 1e7;

/// The anchors of the layout being taken in, and how the host's view of the page is held still.
#[derive(Debug, Default)]
pub(crate) struct Anchoring {
    anchors: Vec<Anchor>,
    /// The scroll containers (`None` for the host's view of the page) told where to be in the page that the next layout
    /// makes, and whether that's a place in it already: one told to be at the end of the page as it was is at the end
    /// of what it turns out.
    pub(crate) told: Vec<(Option<NodeId>, bool)>,
    /// The scroll containers sent further than the last layout has them go, once what they hold had changed: the next
    /// layout says how far that is.
    pub(crate) beyond: Vec<NodeId>,
    /// Whether the host scrolls its view as it's told to: it asked how far once.
    taken: bool,
    /// How much further it's to scroll its view.
    shift: f32,
}

/// Finds the anchors of a page in the layout it's about to change.
struct Seek<'a> {
    tree: &'a Tree,
    styles: &'a Styles,
    layout: &'a LayoutResult,
}

impl Seek<'_> {
    /// The anchor among what's in `node`, in what shows from `top` to `bottom` of it.
    fn within(&self, node: NodeId, top: f32, bottom: f32) -> Option<NodeId> {
        self.tree.rendered(node).find_map(|n| {
            let b = self.layout.box_of(n);
            // Most are out of view, which their boxes alone tell.
            if b.is_some_and(|b| b.rect.bottom() <= top || b.rect.y >= bottom || b.rect.h <= 0.0) {
                return None;
            }
            let style = self.styles.get(n)?;
            if style.skipping().no_anchor || style.position.out_of_flow() {
                return None;
            }
            // An element with no box of its own (an inline one, or `display: contents`) may hold some.
            let Some(b) = b else {
                return self.within(n, top, bottom);
            };
            let r = b.rect;
            if (r.y >= top && r.bottom() <= bottom) || crate::paint::scrolls(style) {
                return Some(n);
            }
            self.within(n, top, bottom).or(Some(n))
        })
    }

    /// The anchor of `scroller` (or the page), scrolled by `offset`, whose view is `port` when it isn't scrolled.
    fn anchor(&self, scroller: Option<NodeId>, port: Rect, offset: f32, changes: &[StyleChange]) -> Option<Anchor> {
        let from = scroller.unwrap_or(self.tree.root());
        let node = self.within(from, port.y + offset, port.bottom() + offset)?;
        let mut path = std::iter::once(node).chain(self.tree.ancestors(node));
        // The scroll container itself counts, but nothing that holds it.
        let mut done = false;
        let held = path.any(|n| {
            let counts = !done;
            done |= Some(n) == scroller;
            counts && (changes.iter()).any(|c| c.unanchors == Unanchors::Held && c.node == n)
        });
        let mut around = changes.iter().filter(|c| c.unanchors == Unanchors::Around);
        let meant = held || around.any(|c| scroller.is_none_or(|s| self.tree.ancestors(c.node).any(|n| n == s)));
        let at = self.layout.box_of(node)?.rect.y - port.y;
        (!meant).then_some(Anchor {
            scroller,
            node,
            at,
            end: false,
        })
    }
}

impl Anchoring {
    /// Finds the anchors of what's scrolled, in `frame`'s layout as it is before it takes in `changes`: of every
    /// scroll container not at its start, and of the host's view of the page, scrolled by `page`. With `turned`, content
    /// that was left out is laid out or the other way round: a view that's at its end is held there, however tall what
    /// it came to turns out.
    pub(crate) fn find(
        &mut self,
        tree: &Tree,
        frame: &Frame,
        media: &Media,
        page: f32,
        changes: &[StyleChange],
        turned: bool,
    ) {
        let (out, told) = (&mut self.anchors, &mut self.told);
        out.clear();
        let page = (self.taken && page > 0.0 && !told.contains(&(None, true))).then_some(page);
        if page.is_none() && media.scroll.is_empty() {
            told.clear();
            return;
        }
        let (styles, layout) = (&frame.styles, &frame.layout);
        let seek = Seek { tree, styles, layout };
        if let Some(y) = page {
            let port = Rect::new(0.0, 0.0, frame.viewport.width, frame.viewport.height);
            let end = turned && y + port.h >= layout.size.1 - 1.0;
            let anchor = seek.anchor(None, port, y, changes);
            out.extend(anchor.map(|a| Anchor { end, ..a }));
        }
        let may = |s: &ComputedStyle| !s.skipping().no_anchor && s.snap().axis == SnapAxis::None;
        out.extend(media.scroll.iter().filter(|(_, o)| o.1 > 0.0).filter_map(|(&n, o)| {
            styles.get(n).filter(|s| may(s))?;
            let end = turned && media.scroll_range.get(&n).is_some_and(|r| o.1 >= r.1 - 1.0);
            if told.iter().any(|&(t, there)| t == Some(n) && (there || !end)) {
                return None;
            }
            let anchor = seek.anchor(Some(n), layout.box_of(n)?.padding_box(), o.1, changes)?;
            Some(Anchor { end, ..anchor })
        }));
        // What a later pass of this update lays out moves them as anything does.
        told.clear();
    }

    /// Whether the last [`Anchoring::find`] found any.
    pub(crate) fn any(&self) -> bool {
        !self.anchors.is_empty()
    }

    /// Scrolls what the anchors are in as much further as `layout`, made since they were found, has them further
    /// down: the scroll containers, which it returns, to repaint, and the host's view of the page, `page`, which is
    /// `view` tall.
    pub(crate) fn hold(
        &mut self,
        layout: &LayoutResult,
        media: &mut Media,
        input: &mut input::InputState,
        page: &mut (f32, f32),
        view: f32,
    ) -> Vec<NodeId> {
        let mut moved = Vec::new();
        for a in self.anchors.drain(..) {
            let port = match a.scroller {
                Some(s) => layout.box_of(s).map(|b| b.padding_box().y),
                None => Some(0.0),
            };
            let (Some(port), Some(b)) = (port, layout.box_of(a.node)) else {
                continue;
            };
            let by = match (a.end, a.scroller) {
                (false, _) => b.rect.y - port - a.at,
                (true, None) => layout.size.1 - view - page.1,
                // As far as it goes, which what's in it says once its offset is kept within it.
                (true, Some(_)) => FAR,
            };
            if by == 0.0 {
                continue;
            }
            let Some(s) = a.scroller else {
                let to = (page.1 + by).max(0.0);
                self.shift += to - page.1;
                page.1 = to;
                continue;
            };
            let (x, y) = media.scroll_offset(s);
            media.scroll.insert(s, (x, (y + by).max(0.0)));
            if !a.end {
                input.snapping.shift(s, by);
            }
            moved.push(s);
        }
        moved
    }
}

impl Document {
    /// Has what `node` is in stay scrolled as it is when the next update lays it out: the host puts what's in view there
    /// itself, by how far it's scrolled.
    #[cfg(feature = "im")]
    pub(crate) fn place_by_hand(&mut self, node: NodeId) {
        let scrolled = self.tree.ancestors(node).find(|n| self.media.scroll.contains_key(n));
        if !self.anchoring.told.contains(&(scrolled, true)) {
            self.anchoring.told.push((scrolled, true));
        }
    }

    /// How much further the host is to scroll its view of the page, down, so that what's in view stays where it is:
    /// what was above it turned out another size at the last updates (content came near the view that
    /// `content-visibility: auto` had left out, or was added). For a host that scrolls the page itself
    /// ([`Document::set_page_scroll`]), to ask after each update: [`Document::page_scroll`] is moved already, and the
    /// frame the update made is for the view scrolled so. Until a host has asked once, its view isn't held still. As in
    /// CSS, `overflow-anchor: none` keeps an element from holding it, and a view at the top of the page stays there.
    pub fn take_page_shift(&mut self) -> f32 {
        self.anchoring.taken = true;
        std::mem::take(&mut self.anchoring.shift)
    }
}
