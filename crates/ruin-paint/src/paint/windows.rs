//! Scroll containers: which of their children are drawn.

use super::*;

/// Whether a box is a scroll container: its content moves inside its padding box, through a transform of its
/// own (see [`scroll`]).
pub fn scrolls(style: &ComputedStyle) -> bool {
    style.overflow_x.scrolls() || style.overflow_y.scrolls()
}

/// The part of the page that a box with padding box `pad` shows its content in, clipping across and down as `axes` says:
/// far past anything drawn on an axis it doesn't clip.
pub fn clip_window(pad: Rect, axes: [bool; 2]) -> Rect {
    const FAR: f32 = 1e6;
    let [x, y] = axes;
    let (left, width) = if x {
        (pad.x, pad.w)
    } else {
        (pad.x - FAR, pad.w + 2.0 * FAR)
    };
    let (top, height) = if y {
        (pad.y, pad.h)
    } else {
        (pad.y - FAR, pad.h + 2.0 * FAR)
    };
    Rect::new(left, top, width, height)
}

/// Whether what draws in `reach` draws into `window`, both from the same point.
#[inline]
pub(crate) fn into_window(r: [f32; 4], window: [f32; 4]) -> bool {
    r[2] > window[0] && r[0] < window[2] && r[3] > window[1] && r[1] < window[3]
}

/// A reach for what may draw anywhere.
pub(crate) const ANYWHERE: [f32; 4] = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY];

/// Puts `item` and all it holds in unit `u`, a scroll container's child that isn't drawn.
pub(crate) fn mark_culled(layout: &LayoutResult, index: &mut PaintIndex, item: Item, u: u32) {
    match item {
        Item::Text(t) => index.text_units[t] = u,
        Item::Box(i) => {
            index.box_units[i] = u;
            for &child in layout.children(&layout.boxes[i]) {
                mark_culled(layout, index, child, u);
            }
        }
    }
}

/// The unit `item` was put in, when it's a scroll container's child.
pub(crate) fn box_unit(index: &PaintIndex, item: Item) -> Option<u32> {
    match item {
        Item::Box(i) => index.box_units.get(i).copied(),
        Item::Text(t) => index.text_units.get(t).copied(),
    }
}

/// What of the content of the scroll container at box `i` is drawn: see [`Window`].
pub(crate) fn window_rect(layout: &LayoutResult, media: &Media, i: usize) -> [f32; 4] {
    let b = &layout.boxes[i];
    let p = b.padding_box();
    let (x, y) = media.scroll_offset(b.node);
    let (cx, cy) = (CHUNK, CHUNK);
    let (x0, y0) = ((x / cx).floor() * cx, (y / cy).floor() * cy);
    [x0, y0, x0 + cx + p.w, y0 + cy + p.h]
}

/// The transform a scroll container draws its content through, scrolled by `offset`.
pub(crate) fn scroll_transform((x, y): (f32, f32)) -> Cmd {
    Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, -x, -y])
}

/// A scroll container's culling chunk, in CSS pixels: see [`Window`]. Crossing into a chunk draws about a chunk's
/// worth of children, so a small one keeps those frames short.
pub(crate) const CHUNK: f32 = 32.0;

/// What of a scroll container's content is drawn: from the start of the chunk its scroll offset is in, as far
/// as the scrollport reaches from the end of that chunk, a chunk being [`CHUNK`] pixels. The scrollport is always
/// inside, with at most a chunk more. A child whose drawing is all outside isn't drawn; scrolling only moves the content, unless it's into a chunk where other children are
/// drawn: then the window slides along ([`slide`]), the children that left cut from the list and those that came
/// drawn into it, or the list is drawn again, from the children's reaches. Being a function of the scroll offset
/// alone, a list patched and one built afresh at the same offset draw the same children.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Window {
    /// The scroll container's box.
    pub(crate) scroller: u32,
    /// What's drawn, `[x0, y0, x1, y1]` from the top left of its padding box, unscrolled.
    pub(crate) rect: [f32; 4],
    /// Its children's units, one after another in [`PaintIndex::units`].
    pub(crate) first: u32,
    pub(crate) count: u32,
    /// Whether its children's reaches are in order down the page, the tops and the bottoms each never higher
    /// than the one before, as a list's rows are: then those that reach into any band across it are a run of
    /// them, found by binary search, and moving the window looks at no others ([`span_of`]).
    pub(crate) sorted: bool,
    /// When sorted, the children from `first` that may be drawn: none outside it is.
    pub(crate) span: (u32, u32),
}

/// Where the window of the scroll container at box `i` is in `windows`, if it has one: `by_box` is what [`by_box`]
/// made of them.
pub(crate) fn window_of(windows: &[Window], by_box: &[u32], i: usize) -> Option<usize> {
    let i = i as u32;
    if by_box.is_empty() {
        return windows.binary_search_by_key(&i, |w| w.scroller).ok();
    }
    let k = by_box
        .binary_search_by_key(&i, |&w| windows[w as usize].scroller)
        .ok()?;
    Some(by_box[k] as usize)
}

/// Writes where each of `windows` is to `order`, by box, or nothing when they're in that order already, as on most
/// pages. They're in the order they're drawn in, and a float or a positioned box is drawn after what follows it.
pub(crate) fn by_box(windows: &[Window], order: &mut Vec<u32>) {
    order.clear();
    if !windows.is_sorted_by_key(|w| w.scroller) {
        order.extend(0..windows.len() as u32);
        order.sort_unstable_by_key(|&w| windows[w as usize].scroller);
    }
}

/// The units of a sorted window's children that reach into `rect` from top to bottom: the only ones that may be
/// drawn in it (see [`Window::sorted`]).
pub(crate) fn span_of(units: &[Unit], rect: [f32; 4]) -> (u32, u32) {
    let a = units.partition_point(|u| u.reach[3] <= rect[1]);
    let b = units.partition_point(|u| u.reach[1] < rect[3]).max(a);
    (a as u32, b as u32)
}

/// Whether reaches are in order down the page (see [`Window::sorted`]).
#[inline]
pub(crate) fn in_order(above: [f32; 4], below: [f32; 4]) -> bool {
    above[1] <= below[1] && above[3] <= below[3]
}

/// A child of a scroll container, drawn when its drawing reaches into the container's [`Window`]: a patch that
/// changes what's in it checks it still does, or still doesn't.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Unit {
    pub(crate) item: Item,
    /// Its container's window, in [`PaintIndex::windows`].
    pub(crate) window: u32,
    pub(crate) drawn: bool,
    /// Where it and what it holds may draw, `[x0, y0, x1, y1]` from the top left of the container's padding box
    /// ([`ANYWHERE`] when that can't be told): worked out when it's built, and again when a patch changes it.
    pub(crate) reach: [f32; 4],
    /// When drawn, its commands: all it draws, one run of the list, which [`splice`] takes out when it's
    /// removed or scrolled out of the window.
    pub(crate) cmds: Span,
}
