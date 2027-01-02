//! Touch adjustment: a finger covers more than the point a touch screen reports, so a tap that lands just beside
//! a small button, on nothing that takes taps, goes to the button when the finger's contact covers it. This is
//! what browsers do for taps (no standard says how); the point the host reports is kept as it is (the system
//! already corrected it for where the finger meets the glass), and the contact only says how far around it to
//! look. A tap that lands on something that takes taps is never moved, so a neighbor nearer the edge can't
//! steal it.

use crate::Change;
use crate::layout::Rect;

use super::{Pointer, PointerKind};
use crate::document::focus::{Tags, User};
use crate::document::{DensitySource, Document, NodeId};

/// How far around the point a finger reaches when the host doesn't say how big its contact is: about 4 mm, in
/// inches on the glass.
const REACH: f32 = 4.0 / 25.4;
/// That reach, in CSS pixels, when the screen's density isn't known.
const REACH_PX: f32 = 12.0;
/// The most a contact's reported size reaches, as a multiple of the default reach: a palm isn't a finger.
const MOST: f32 = 2.0;
/// Samples each way over the part of a candidate in reach, when its nearest point doesn't hit it (something
/// covers it there, a clip cuts it, or a transform turns its corner away).
const GRID: usize = 5;
/// How near two distances are to count as one, in CSS pixels.
const TIE: f32 = 0.01;

/// A touch moved onto what it was beside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Adjusted {
    /// The element that takes the tap.
    pub target: NodeId,
    /// What's at `to`: the target, or something in it.
    pub hit: NodeId,
    /// Where the touch was, and the point it was moved to: in the target and in the contact.
    pub from: (f32, f32),
    pub to: (f32, f32),
}

impl Document {
    /// Turns touch adjustment on (the default) or off. While it's on, a touch that goes down on nothing that takes
    /// taps (a button, a link, a field, a `<label>` for a checkbox, anything with a `tabindex` or `draggable`)
    /// presses the nearest one its contact covers: the area [`Pointer::size`] says, or about 4 mm around the
    /// point when the host doesn't say (see [`Document::screen_density`]). The press, `:active`, the tap's focus
    /// and click, and a slider's drag then go to it; scrolling, `touch-action` and gestures go by where the touch
    /// really is. A mouse and a pen are never adjusted. A host whose touches are already exact (a game's own
    /// targeting) turns it off.
    pub fn set_touch_adjustment(&mut self, on: bool) -> Change {
        Change::set(&mut self.input.touch_adjustment_off, !on)
    }

    /// Whether touch adjustment is on: see [`Document::set_touch_adjustment`].
    pub fn touch_adjustment(&self) -> bool {
        !self.input.touch_adjustment_off
    }

    /// Where `user`'s touch `p`, going down, is adjusted to: `None` when it isn't (it's no touch, adjustment is
    /// off, it landed on something that takes taps, or its contact covers nothing that does).
    pub(super) fn adjust_touch(&self, user: User, p: &Pointer) -> Option<Adjusted> {
        if p.kind != PointerKind::Touch || self.input.touch_adjustment_off {
            return None;
        }
        let from = (p.x, p.y);
        let t = self.tags();
        let exact = self.hit_test(from.0, from.1);
        if self.tap_target_of(user, exact, &t).is_some() {
            return None;
        }
        let (a, b) = self.reach(p);
        let within = |(x, y): (f32, f32)| {
            let (dx, dy) = ((x - from.0) / a, (y - from.1) / b);
            dx * dx + dy * dy <= 1.0
        };
        let reach = Rect::new(from.0 - a, from.1 - b, 2.0 * a, 2.0 * b);
        // The nearest, then the one more of the contact covers, then the first in the document.
        let mut best: Option<(f32, f32, Adjusted)> = None;
        for n in self.tree.descendants(self.tree.root()) {
            if self.tree.element(n).is_none() || !self.takes_taps(user, n, &t) {
                continue;
            }
            let Some(r) = self.drawn_rect(n) else {
                continue;
            };
            let Some(part) = overlap(r, reach) else {
                continue;
            };
            // The point of its box nearest the touch, just inside it, is the nearest it can be; when that doesn't
            // hit it, the nearest of a grid over the part in reach that does.
            let inner = |v: f32, start: f32, len: f32| {
                let e = (len / 2.0).min(0.5);
                v.clamp(start + e, start + len - e)
            };
            let nearest = (inner(from.0, r.x, r.w), inner(from.1, r.y, r.h));
            let hits = |q: (f32, f32)| {
                if !within(q) {
                    return None;
                }
                let h = self.hit_test(q.0, q.1)?;
                (self.tap_target_of(user, Some(h), &t) == Some(n)).then_some(h)
            };
            let found = hits(nearest).map(|h| (nearest, h)).or_else(|| {
                let mut near: Option<(f32, (f32, f32), NodeId)> = None;
                for j in 0..GRID * GRID {
                    let (gx, gy) = ((j % GRID) as f32 + 0.5, (j / GRID) as f32 + 0.5);
                    let q = (part.x + part.w * gx / GRID as f32, part.y + part.h * gy / GRID as f32);
                    let d = (q.0 - from.0).hypot(q.1 - from.1);
                    if near.is_some_and(|(nd, ..)| nd <= d) {
                        continue;
                    }
                    if let Some(h) = hits(q) {
                        near = Some((d, q, h));
                    }
                }
                near.map(|(_, q, h)| (q, h))
            });
            let Some((to, hit)) = found else {
                continue;
            };
            let d = (to.0 - from.0).hypot(to.1 - from.1);
            let covered = part.w * part.h;
            let better = best.is_none_or(|(bd, bc, _)| d < bd - TIE || (d <= bd + TIE && covered > bc));
            if better {
                let target = n;
                best = Some((d, covered, Adjusted { target, hit, from, to }));
            }
        }
        best.map(|(.., a)| a)
    }

    /// How far a touch reaches around its point, across and down: half its contact's size each way, or the
    /// default reach when the host didn't say (a size of 1 by 1, as browsers and [`Pointer::new`] leave it).
    pub(super) fn reach(&self, p: &Pointer) -> (f32, f32) {
        let default = match self.density.screen.source {
            DensitySource::Unknown => REACH_PX,
            _ => self.inches(REACH),
        };
        let told = |v: f32| v.is_finite() && v > 1.0;
        let (w, h) = p.size;
        let half = |v: f32| (v / 2.0).min(default * MOST);
        match (told(w), told(h)) {
            (true, true) => (half(w), half(h)),
            (true, false) => (half(w), half(w)),
            (false, true) => (half(h), half(h)),
            (false, false) => (default, default),
        }
    }

    /// The element a tap on `node` goes to: the nearest from it up that takes taps.
    fn tap_target_of(&self, user: User, node: Option<NodeId>, t: &Tags) -> Option<NodeId> {
        let mut at = node;
        while let Some(n) = at {
            if self.takes_taps(user, n, t) {
                return Some(n);
            }
            at = self.tree.node(n).parent();
        }
        None
    }

    /// What a press by `user` would act on where their pointer hovers: the button, link with an `href`, field, select,
    /// option, `<label>` for a checkbox or radio button, draggable, or anything else that takes the focus, that the
    /// pointer is on or inside. `None` over anything else. A host with a cursor of its own (a laser pointer's dot in a
    /// headset, a controller that ticks as the pointer moves onto a button) shows it by this.
    pub fn hovered_control(&self, user: User) -> Option<NodeId> {
        self.tap_target_of(user, self.hovered(user), &self.tags())
    }

    /// Whether a tap means something to element `node` itself: it can take `user`'s focus (a button, a link with
    /// an `href`, a field, a select, anything with a `tabindex`), it's a `<label>` for a checkbox or radio
    /// button, an open select's option, or `draggable`. A drop zone doesn't: it takes drags, not taps.
    pub(super) fn takes_taps(&self, user: User, node: NodeId, t: &Tags) -> bool {
        let enabled = |n: NodeId| self.attr(n, "disabled").is_none();
        (self.tab_index(node, t).is_some() && self.may_focus(user, node))
            || self.label_target(node).is_some_and(enabled)
            || (self.is_picker_option(node) && enabled(node))
            || self
                .attr(node, "draggable")
                .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    }
}

/// A control as the user sees it: where, and how round. From [`Document::tap_areas`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapArea {
    /// The element a tap there acts on.
    pub node: NodeId,
    /// The part of it that shows, in page pixels: cut to the scroll containers it's in.
    pub rect: Rect,
    /// Its corners' radii, across and down, in page pixels: top left, top right, bottom right, bottom left.
    pub radii: [[f32; 2]; 4],
}

impl Document {
    /// The controls that show in `within` (page pixels), in document order: what a tap by `user` acts on, as touch
    /// adjustment finds it. A system that lights up what the user looks at or points at without telling the app, as
    /// visionOS does, is given these: it draws its own highlight over them.
    ///
    /// A checkbox in its `<label>` is left out, as the label is the bigger of the two, and so is a control that
    /// something else covers.
    pub fn tap_areas(&self, user: User, within: Rect) -> Vec<TapArea> {
        let Some((frame, _)) = self.current.as_ref() else {
            return Vec::new();
        };
        let t = self.tags();
        let viewport = (frame.viewport.width, frame.viewport.height);
        let mut areas = Vec::new();
        let mut labeled: Vec<NodeId> = Vec::new();
        for n in self.tree.descendants(self.tree.root()) {
            if self.tree.element(n).is_none() || !self.takes_taps(user, n, &t) || labeled.contains(&n) {
                continue;
            }
            let Some(all) = self.drawn_rect(n) else {
                continue;
            };
            let Some(rect) = overlap(all, within).and_then(|r| self.shown_within(n, r)) else {
                continue;
            };
            // Something in it may be on top, a label's text or a card's own button, and it's still there around that.
            let shows = |(across, down): (f32, f32)| {
                self.hit_test(rect.x + rect.w * across, rect.y + rect.h * down)
                    .is_some_and(|h| self.tree.ancestors(h).any(|a| a == n) || h == n)
            };
            let around = [(0.5, 0.5), (0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9)];
            if !around.into_iter().any(shows) {
                continue;
            }
            labeled.extend(self.label_target(n).filter(|&c| self.tree.ancestors(c).any(|a| a == n)));
            let radii = frame.styles.get(n).map_or([[0.0; 2]; 4], |s| {
                let packed = crate::paint::radii(s, all, &s.length_ctx(frame.styles.root, viewport));
                packed.map(crate::style::corner::radii)
            });
            areas.push(TapArea { node: n, rect, radii });
        }
        areas
    }
}

/// Where two rectangles overlap; `None` when they don't, or only along an edge.
fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = (a.right().min(b.right()), a.bottom().min(b.bottom()));
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

#[cfg(test)]
mod tests;
