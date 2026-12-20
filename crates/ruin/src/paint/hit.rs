//! Hit testing what an svg draws: which of its shapes are under a point, as they're drawn. A shape is hit where
//! its fill (by its fill rule) or its stroke (its width, joins, caps and dashes) covers the point, and its clips
//! (a nested viewport, a `clip-path`, a mask's region) let it show; not where its fill or stroke is `none`.

use crate::paint::vector::{self, FillRule, PathStyle, Point, Polylines, Transform};
use crate::paint::{ClipPath, Cmd, DisplayList, NodeId, PaintIndex, RRect};

/// Whether `p`, in the command's coordinates, is in what `path`, drawn with `style` through `t` (from its
/// coordinates to the command's), covers: its outline flattened, dashed and stroked as it's drawn.
pub fn path_contains(path: &vector::Path, t: &Transform, style: &PathStyle, p: Point) -> bool {
    let Some(inv) = vector::invert(t) else {
        return false;
    };
    let Some(b) = crate::paint::edges::bounds_through(path, t) else {
        return false;
    };
    let reach = match style {
        PathStyle::Fill(_) => 0.0,
        PathStyle::Stroke(s) => s.width * s.miter_limit.max(1.0) * vector::max_scale(t),
    };
    if p[0] < b[0] - reach || p[0] > b[2] + reach || p[1] < b[1] - reach || p[1] > b[3] + reach {
        return false;
    }
    let q = vector::apply(&inv, p);
    let mut lines = Polylines::default();
    vector::flatten(path, t, &vector::IDENTITY, &mut lines);
    match style {
        PathStyle::Fill(rule) => {
            let w: i32 = lines.iter().map(|(line, _)| winding(line, q)).sum();
            match rule {
                FillRule::NonZero => w != 0,
                FillRule::EvenOdd => w % 2 != 0,
            }
        }
        PathStyle::Stroke(s) => {
            let dashes;
            let lines = match &s.dash {
                Some(d) => {
                    let mut out = Polylines::default();
                    vector::dash(&lines, d, &mut out);
                    dashes = out;
                    &dashes
                }
                None => &lines,
            };
            let mut outline = Polylines::default();
            vector::stroke(lines, s, vector::max_scale(t), &mut outline);
            // Each polygon covers what it winds around, whichever way it turns.
            outline.iter().any(|(poly, _)| winding(poly, q) != 0)
        }
    }
}

/// How many times the closed polygon through `poly` winds around `q`, counterclockwise in a y-down space.
fn winding(poly: &[Point], q: Point) -> i32 {
    let mut w = 0;
    let n = poly.len();
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        let side = (b[0] - a[0]) * (q[1] - a[1]) - (q[0] - a[0]) * (b[1] - a[1]);
        if a[1] <= q[1] {
            if b[1] > q[1] && side > 0.0 {
                w += 1;
            }
        } else if b[1] <= q[1] && side < 0.0 {
            w -= 1;
        }
    }
    w
}

/// Whether clip `c` lets what it clips show at `p`.
fn clip_shows(c: &Cmd, p: Point) -> bool {
    match c {
        Cmd::PushClip(r) => rrect_contains(r, p),
        Cmd::PushClipPath(ClipPath { parts, transform }) => {
            let mut cover = 0.0;
            for part in parts.iter() {
                let inside = path_contains(&part.path, transform, &PathStyle::Fill(part.rule), p);
                let m = if inside != part.inverted { part.alpha } else { 0.0 };
                cover = part.op.apply(cover, m);
            }
            cover > 0.0
        }
        _ => true,
    }
}

/// Whether `p` is in the rounded rectangle `r` (radii top left, top right, bottom right, bottom left).
fn rrect_contains(r: &RRect, p: Point) -> bool {
    let (x0, y0, x1, y1) = (r.rect.x, r.rect.y, r.rect.x + r.rect.w, r.rect.y + r.rect.h);
    if p[0] < x0 || p[0] >= x1 || p[1] < y0 || p[1] >= y1 {
        return false;
    }
    let corners = [
        (x0, y0, 1.0, 1.0),
        (x1, y0, -1.0, 1.0),
        (x1, y1, -1.0, -1.0),
        (x0, y1, 1.0, -1.0),
    ];
    corners.iter().zip(r.radii).all(|(&(cx, cy, sx, sy), rad)| {
        let (ox, oy) = (cx + sx * rad, cy + sy * rad);
        let (dx, dy) = ((ox - p[0]) * sx, (oy - p[1]) * sy);
        !(rad > 0.0 && dx > 0.0 && dy > 0.0 && dx * dx + dy * dy > rad * rad)
    })
}

impl PaintIndex {
    /// The topmost element of svg element `node`, whose box is layout box `i`, drawn at `p` (in the coordinates
    /// the box is drawn in, its layout rectangle's) of those `takes` says take the pointer: where its fill or
    /// stroke covers `p` through its clips. A shape drawn through a `use` is hit as the outermost `use`. `None`
    /// where none is, and for a box that isn't an svg. Only the shapes `takes` keeps are tested.
    pub fn svg_shape_at(
        &self,
        list: &DisplayList,
        i: usize,
        node: NodeId,
        p: Point,
        takes: impl Fn(NodeId) -> bool,
    ) -> Option<NodeId> {
        let (Some(shapes), Some(bc)) = (self.svg_shapes.get(&node), self.boxes.get(i)) else {
            return None;
        };
        let content = bc.content();
        let (start, end) = (content.start as usize, (content.end as usize).min(list.cmds.len()));
        let mut clips: Vec<&Cmd> = Vec::new();
        let mut hit = None;
        let mut next = shapes.iter().peekable();
        for (k, c) in list.cmds.get(start..end).unwrap_or_default().iter().enumerate() {
            match c {
                Cmd::PushClip(_) | Cmd::PushClipPath(_) => clips.push(c),
                Cmd::PopClip => {
                    clips.pop();
                }
                Cmd::Path {
                    path, transform, style, ..
                } => {
                    while next.peek().is_some_and(|s| (s.0 as usize) < k) {
                        next.next();
                    }
                    let Some(&&(at, owner)) = next.peek() else {
                        break;
                    };
                    if at as usize != k {
                        continue;
                    }
                    next.next();
                    if hit != Some(owner)
                        && takes(owner)
                        && path_contains(path, transform, style, p)
                        && clips.iter().all(|c| clip_shows(c, p))
                    {
                        hit = Some(owner);
                    }
                }
                _ => {}
            }
        }
        hit
    }
}
