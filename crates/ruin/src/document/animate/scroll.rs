//! Scroll-driven animations: where an animation whose `animation-timeline` follows scrolling is, worked out from
//! its scroll container's scroll offset rather than the clock. Its tracks are held there (as paused ones are), so
//! the renderers draw them as they draw any other, and scrolling only moves the hold: nothing is restyled.
//!
//! Time-based durations and delays are taken as proportions of the animation's range; `auto` (or `0s`) fills the
//! range with its iterations, and an infinite count plays once. A timeline that can't be followed (no scroll
//! container, one that doesn't overflow, or the page's own scrolling, which is the host's) is inactive: its
//! animations have no effect until it can be.

use crate::dom::{NodeId, Tree};
use crate::layout::LayoutResult;
use crate::paint::Media;
use crate::style::Styles;
use crate::style::animation::{AnimationTimeline, Fill, RangeEdge, RangeName, Scroller, TimelineAxis, Timing};
use crate::style::values::Length;

/// What a scroll-driven animation follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Source {
    /// A scroll container's offset along the page's axis (0 for x, 1 for y); `None` is the host's view of the page.
    Scroll { scroller: Option<NodeId>, axis: usize },
    /// Where `subject` is in `scroller`'s scrollport along the axis, the scrollport's edges `inset` in.
    View {
        scroller: Option<NodeId>,
        subject: NodeId,
        axis: usize,
        inset: [Option<Length>; 2],
    },
}

impl Source {
    pub fn scroller(&self) -> Option<NodeId> {
        match *self {
            Source::Scroll { scroller, .. } | Source::View { scroller, .. } => scroller,
        }
    }
}

/// A scroll-driven animation's timeline: its timing as the style gives it, and what it follows, `None` while
/// that's inactive.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Driven {
    pub raw: Timing,
    pub source: Option<Source>,
}

/// Whether `node` is a scroll container that's laid out.
fn scrolls(styles: &Styles, layout: &LayoutResult, node: NodeId) -> bool {
    styles.get(node).is_some_and(crate::paint::scrolls) && layout.box_index(node).is_some()
}

/// The document's root element.
fn root_element(tree: &Tree) -> Option<NodeId> {
    tree.children(tree.root()).find(|&n| tree.element(n).is_some())
}

/// The nearest scroll container around `node`, not `node` itself.
fn nearest(tree: &Tree, styles: &Styles, layout: &LayoutResult, node: NodeId) -> Option<NodeId> {
    tree.ancestors(node).find(|&a| scrolls(styles, layout, a))
}

/// The page's axis that `axis` is in `scroller`.
fn physical(tree: &Tree, styles: &Styles, scroller: Option<NodeId>, axis: TimelineAxis) -> usize {
    let style = scroller.or_else(|| root_element(tree)).and_then(|n| styles.get(n));
    axis.physical(style.is_some_and(|s| s.writing_mode.is_vertical()))
}

/// What `node`'s animation on `timeline` follows, if it can be followed. A named timeline is looked for on the
/// element and then each element around it: on one that names it, or under one whose `timeline-scope` takes it
/// in (the root element taking in every name), the last of its descendants in tree order that names it. With `page`,
/// what has no scroll container around it follows the host's view of the page ([`Document::set_page_scroll`]).
///
/// [`Document::set_page_scroll`]: crate::document::Document::set_page_scroll
pub(super) fn resolve(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    node: NodeId,
    timeline: &AnimationTimeline,
    page: bool,
) -> Option<Source> {
    let scroll = |scroller: Option<NodeId>, axis| Source::Scroll {
        scroller,
        axis: physical(tree, styles, scroller, axis),
    };
    let view = |subject: NodeId, axis, inset| {
        let scroller = nearest(tree, styles, layout, subject);
        (scroller.is_some() || page).then(|| Source::View {
            scroller,
            subject,
            axis: physical(tree, styles, scroller, axis),
            inset,
        })
    };
    match timeline {
        AnimationTimeline::Auto | AnimationTimeline::None => None,
        AnimationTimeline::Scroll(which, axis) => {
            let root = || root_element(tree).filter(|&r| scrolls(styles, layout, r));
            let scroller = match which {
                Scroller::Nearest => nearest(tree, styles, layout, node).or_else(root),
                Scroller::Root => root(),
                Scroller::Own => Some(node).filter(|&n| scrolls(styles, layout, n)),
            };
            let found = scroller.is_some() || page && *which != Scroller::Own;
            found.then(|| scroll(scroller, *axis))
        }
        AnimationTimeline::View(axis, inset) => view(node, *axis, *inset),
        AnimationTimeline::Named(name) => {
            // The element's own, then each around it.
            let declared = |n: NodeId| -> Option<Option<Source>> {
                let t = styles.get(n)?.timelines.as_deref()?;
                if let Some(axis) = t.scroll(name) {
                    return Some(scrolls(styles, layout, n).then(|| scroll(Some(n), axis)));
                }
                t.view(name).map(|(axis, inset)| view(n, axis, inset))
            };
            let root = root_element(tree);
            for el in std::iter::once(node).chain(tree.ancestors(node)) {
                if let Some(found) = declared(el) {
                    return found;
                }
                let scoped = styles.get(el).is_some_and(|s| s.timelines().scope.scopes(name));
                if scoped || Some(el) == root {
                    return last_under(tree, styles, el, name).and_then(declared).flatten();
                }
            }
            None
        }
    }
}

/// The last element under `scope` in tree order that names a timeline `name`, past those under another element
/// that scopes it.
fn last_under(tree: &Tree, styles: &Styles, scope: NodeId, name: &str) -> Option<NodeId> {
    let mut found = None;
    let mut skip: Option<NodeId> = None;
    for n in tree.descendants(scope).skip(1) {
        if skip.is_some_and(|s| tree.ancestors(n).any(|a| a == s)) {
            continue;
        }
        skip = None;
        let Some(t) = styles.get(n).and_then(|s| s.timelines.as_deref()) else {
            continue;
        };
        if t.scroll(name).is_some() || t.view(name).is_some() {
            found = Some(n);
        }
        if t.scope.scopes(name) {
            skip = Some(n);
        }
    }
    found
}

/// Where a timeline is: its scroll offset, its start and end offsets, and for a view timeline what its named
/// ranges are measured from.
pub(super) struct Measure {
    pub offset: f32,
    start: f32,
    end: f32,
    view: Option<View>,
}

/// A view timeline's subject: where it starts along the axis in its scroller's unscrolled content (from the
/// padding box's start), how long it is, the scrollport's length, and the insets of its start and end.
struct View {
    at: f32,
    size: f32,
    port: f32,
    inset: [f32; 2],
}

impl View {
    /// A named range's start and end scroll offsets.
    fn range(&self, name: RangeName) -> (f32, f32) {
        let View { at, size, port, inset } = *self;
        let cover = (at - port + inset[1], at + size - inset[0]);
        let (a, b) = (at - inset[0], at + size - port + inset[1]);
        let contain = (a.min(b), a.max(b));
        match name {
            RangeName::Cover => cover,
            RangeName::Contain => contain,
            RangeName::Entry => (cover.0, contain.0),
            RangeName::Exit => (contain.1, cover.1),
            RangeName::EntryCrossing => (cover.0, b),
            RangeName::ExitCrossing => (a, cover.1),
        }
    }
}

/// Where the timeline of `source` is, or `None` while it's inactive. The host's view of the page has `page` as its
/// offset, and is as big as the viewport.
pub(super) fn measure(
    media: &Media,
    layout: &LayoutResult,
    styles: &Styles,
    viewport: (f32, f32),
    page: (f32, f32),
    source: &Source,
) -> Option<Measure> {
    let offset = |scroller: Option<NodeId>| scroller.map_or(page, |n| media.scroll_offset(n));
    match *source {
        Source::Scroll { scroller, axis } => {
            let range = match scroller {
                Some(n) => media.scroll_range.get(&n).copied().unwrap_or_default(),
                None => (layout.size.0 - viewport.0, layout.size.1 - viewport.1),
            };
            let end = if axis == 0 { range.0 } else { range.1 };
            let offset = offset(scroller);
            (end > 0.0).then_some(Measure {
                offset: if axis == 0 { offset.0 } else { offset.1 },
                start: 0.0,
                end,
                view: None,
            })
        }
        Source::View {
            scroller,
            subject,
            axis,
            inset,
        } => {
            let pad = match scroller {
                Some(n) => layout.box_of(n)?.padding_box(),
                None => crate::layout::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: viewport.0,
                    h: viewport.1,
                },
            };
            let b = layout.box_of(subject)?.rect;
            let (at, size, port) = if axis == 0 {
                (b.x - pad.x, b.w, pad.w)
            } else {
                (b.y - pad.y, b.h, pad.h)
            };
            let ctx = styles.get(subject)?.length_ctx(styles.root, viewport);
            // `auto` is the scroll container's scroll padding there.
            let padding = scroller
                .and_then(|n| styles.get(n))
                .map(|s| s.snap().padding)
                .unwrap_or_default();
            let sides = if axis == 0 { [3, 1] } else { [0, 2] };
            let inset = [0, 1].map(|k| inset[k].or(padding[sides[k]]).map_or(0.0, |l| l.resolve(port, &ctx)));
            let view = View { at, size, port, inset };
            let (start, end) = view.range(RangeName::Cover);
            let offset = offset(scroller);
            (end > start).then_some(Measure {
                offset: if axis == 0 { offset.0 } else { offset.1 },
                start,
                end,
                view: Some(view),
            })
        }
    }
}

/// Which end of an animation's range an edge is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RangeEnd {
    Start,
    End,
}

impl Measure {
    /// The scroll offset an edge of the animation's range is at.
    pub fn edge(&self, edge: RangeEdge, of: RangeEnd, ctx: &crate::style::values::LengthCtx) -> f32 {
        let RangeEdge::At(name, l) = edge else {
            return match of {
                RangeEnd::Start => self.start,
                RangeEnd::End => self.end,
            };
        };
        // A scroll timeline has no named ranges: they're all of it.
        let (from, to) = match (name, &self.view) {
            (Some(name), Some(v)) => v.range(name),
            _ => (self.start, self.end),
        };
        from + l.resolve(to - from, ctx)
    }
}

/// The timing a scroll-driven animation plays its tracks with, and where on it the timeline holds it now, or
/// `None` while the timeline is inactive.
pub(super) fn timing(
    media: &Media,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    node: NodeId,
    driven: &Driven,
) -> Option<(Timing, f32)> {
    let style = styles.get(node)?;
    let m = measure(media, layout, styles, viewport, (0.0, 0.0), driven.source.as_ref()?)?;
    let ctx = style.length_ctx(styles.root, viewport);
    let raw = &driven.raw;
    let (r0, r1) = (
        m.edge(raw.range.0, RangeEnd::Start, &ctx),
        m.edge(raw.range.1, RangeEnd::End, &ctx),
    );
    let q = if r1 > r0 {
        (m.offset - r0) / (r1 - r0)
    } else if m.offset >= r0 {
        1.0
    } else {
        -1.0
    };
    let iterations = if raw.iterations.is_finite() {
        raw.iterations
    } else {
        1.0
    };
    let timed = raw.delay + raw.duration * iterations;
    let mut timing = raw.clone();
    timing.iterations = iterations;
    let held = if raw.duration > 0.0 && timed > 0.0 {
        q * timed - raw.delay
    } else {
        timing.duration = 1.0;
        timing.delay = 0.0;
        q * iterations
    };
    // At the very end of its timeline, an animation that ends there shows its end.
    if m.offset >= m.end && (r1 - m.end).abs() < 1e-3 && q >= 1.0 {
        timing.fill = match timing.fill {
            Fill::None | Fill::Forwards => Fill::Forwards,
            Fill::Backwards | Fill::Both => Fill::Both,
        };
    }
    Some((timing, held))
}

/// Whether `driven`'s timeline is in its range now, both ends in it; `None` while the timeline is inactive.
pub(super) fn within(
    media: &Media,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    page: (f32, f32),
    node: NodeId,
    driven: &Driven,
) -> Option<bool> {
    let m = measure(media, layout, styles, viewport, page, driven.source.as_ref()?)?;
    let ctx = styles.get(node)?.length_ctx(styles.root, viewport);
    let range = driven.raw.range;
    let (from, to) = (
        m.edge(range.0, RangeEnd::Start, &ctx),
        m.edge(range.1, RangeEnd::End, &ctx),
    );
    // Both ends are in it, however layout rounded them.
    Some((from - 1e-3..=to + 1e-3).contains(&m.offset))
}
