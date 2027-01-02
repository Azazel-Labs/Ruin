//! Sizing a window by any of its edges or corners: which handle was pressed, and the box a drag of it makes. Done
//! the same way by every front end, the docks' floating windows and the inspector's panel among them.

use crate::document::{Document, NodeId, Rect};

/// One of the eight handles a window is sized by: an edge, or a corner where two meet. Each is a
/// [`crate::components::RESIZE_EDGE`] with the class [`Edge::class`], which the theme places and gives its cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Edge {
    /// Every edge and corner, the edges first: the order a window's handles are built in, so the corners are
    /// over the edges where they meet.
    pub const ALL: [Edge; 8] = [
        Edge::Top,
        Edge::Bottom,
        Edge::Left,
        Edge::Right,
        Edge::TopLeft,
        Edge::TopRight,
        Edge::BottomLeft,
        Edge::BottomRight,
    ];

    /// The class of its handle, as a compass names it: `n`, `s`, `w`, `e`, `nw`, `ne`, `sw`, `se`.
    pub fn class(self) -> &'static str {
        match self {
            Edge::Top => "n",
            Edge::Bottom => "s",
            Edge::Left => "w",
            Edge::Right => "e",
            Edge::TopLeft => "nw",
            Edge::TopRight => "ne",
            Edge::BottomLeft => "sw",
            Edge::BottomRight => "se",
        }
    }

    /// The pointer's cursor over its handle, as CSS names it.
    pub fn cursor(self) -> &'static str {
        match self {
            Edge::Top | Edge::Bottom => "ns-resize",
            Edge::Left | Edge::Right => "ew-resize",
            Edge::TopLeft | Edge::BottomRight => "nwse-resize",
            Edge::TopRight | Edge::BottomLeft => "nesw-resize",
        }
    }

    /// Which way it moves across (-1 the left side, 1 the right, 0 neither) and down (-1 the top, 1 the bottom).
    fn sides(self) -> (i8, i8) {
        match self {
            Edge::Top => (0, -1),
            Edge::Bottom => (0, 1),
            Edge::Left => (-1, 0),
            Edge::Right => (1, 0),
            Edge::TopLeft => (-1, -1),
            Edge::TopRight => (1, -1),
            Edge::BottomLeft => (-1, 1),
            Edge::BottomRight => (1, 1),
        }
    }

    /// The edge whose handle `node` is or is in, below `window`: read from its class.
    pub fn of(doc: &Document, window: NodeId, node: NodeId) -> Option<Edge> {
        let (tree, atoms) = (doc.tree(), doc.atoms());
        let handle_class = atoms.get("ru-edge")?;
        let handle = std::iter::once(node)
            .chain(tree.ancestors(node))
            .take_while(|&n| n != window)
            .find_map(|n| tree.element(n).filter(|e| e.has_class(handle_class)))?;
        Edge::ALL
            .into_iter()
            .find(|e| atoms.get(e.class()).is_some_and(|c| handle.has_class(c)))
    }
}

/// The box `at` becomes when handle `edge` is dragged `moved` (across, down) pixels: the sides it moves follow the
/// pointer and the others stay, never smaller than `min` (width, height), and inside `area` when given (a side
/// stops at its edge). Rounded to whole pixels.
pub fn resize_rect(at: Rect, edge: Edge, moved: (f32, f32), min: (f32, f32), area: Option<Rect>) -> Rect {
    let (across, down) = edge.sides();
    let (left, right) = axis(at.x, at.w, across, moved.0, min.0, area.map(|a| (a.x, a.x + a.w)));
    let (top, bottom) = axis(at.y, at.h, down, moved.1, min.1, area.map(|a| (a.y, a.y + a.h)));
    Rect::new(left, top, right - left, bottom - top)
}

/// One axis of [`resize_rect`]: the start and end of a span from `start`, `len` long, whose `side` (-1 its start,
/// 1 its end, 0 neither) moved `by`.
fn axis(start: f32, len: f32, side: i8, by: f32, min: f32, area: Option<(f32, f32)>) -> (f32, f32) {
    let end = start + len;
    let (lo, hi) = area.unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
    match side {
        -1 => {
            // The start moves; the end stays, at least `min` past it.
            let s = (start + by).round().max(lo.min(start)).min(end - min);
            (s, end)
        }
        1 => {
            let e = (end + by).round().min(hi.max(end)).max(start + min);
            (start, e)
        }
        _ => (start, end),
    }
}

#[cfg(test)]
mod tests;
