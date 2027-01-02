//! How far an svg element reaches in its user space: what it fills (its `fill-box`), and that with its strokes (its
//! `stroke-box`).

use super::*;

/// An element's bounds, each x0, y0, x1, y1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Bounds {
    pub(super) fill: [f32; 4],
    /// With the strokes, when they were asked for.
    pub(super) stroke: [f32; 4],
}

/// The bounds of elements, each by the svg it's looked up in, itself, the viewport percentages are of and how many
/// `use`s it's drawn through: whether they were asked for with its strokes, and what they are. Groups in each other
/// that each ask for theirs would work out everything in them once a group otherwise.
pub(crate) type Boxes = crate::hash::SlimMap<(NodeId, NodeId, [u32; 2], u32), (bool, Option<Bounds>)>;

/// Which bounds something is worked out from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Needs {
    Nothing,
    Fill,
    Stroke,
}

pub(super) fn rect_of([x0, y0, x1, y1]: [f32; 4]) -> Rect {
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

impl Bounds {
    fn through(self, t: &Transform) -> Bounds {
        Bounds {
            fill: vector::bounds(t, self.fill),
            stroke: vector::bounds(t, self.stroke),
        }
    }
}

/// A path's tight bounds, from its curves flattened finely for its size.
pub(super) fn path_bounds(path: &Path) -> Option<[f32; 4]> {
    let mut hull = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let add = |b: &mut [f32; 4], p: Point| {
        *b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    };
    for s in path.segs() {
        match *s {
            Seg::Move(a) | Seg::Line(a) => add(&mut hull, a),
            Seg::Quad(a, b) => {
                add(&mut hull, a);
                add(&mut hull, b);
            }
            Seg::Cubic(a, b, c) => {
                add(&mut hull, a);
                add(&mut hull, b);
                add(&mut hull, c);
            }
            Seg::Close => {}
        }
    }
    if hull[0] > hull[2] {
        return None;
    }
    // The control points' hull holds the curves; flattening finds how far they reach.
    let size = (hull[2] - hull[0]).max(hull[3] - hull[1]);
    if size <= 0.0 || !path.segs().iter().any(|s| matches!(s, Seg::Quad(..) | Seg::Cubic(..))) {
        return Some(hull);
    }
    let s = 1024.0 / size;
    let mut lines = vector::Polylines::default();
    vector::flatten(path, &[s, 0.0, 0.0, s, 0.0, 0.0], &IDENTITY, &mut lines);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for &p in lines.points() {
        add(&mut b, p);
    }
    (b[0] <= b[2]).then_some(b)
}

#[cfg(test)]
thread_local! {
    /// How many paths were stroked for their bounds, on this thread.
    pub(super) static STROKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The tight bounds of what `line` covers along `path`, or `None` when it covers nothing.
fn stroke_bounds(path: &Path, line: &Stroke) -> Option<[f32; 4]> {
    #[cfg(test)]
    STROKED.set(STROKED.get() + 1);
    let [x0, y0, x1, y1] = path_bounds(path)?;
    // As finely as a path's own bounds are found.
    let s = 1024.0 / (x1 - x0).max(y1 - y0).max(line.width);
    let (mut lines, mut outline) = (vector::Polylines::default(), vector::Polylines::default());
    vector::flatten(path, &[s, 0.0, 0.0, s, 0.0, 0.0], &IDENTITY, &mut lines);
    vector::stroke(&lines, line, s, &mut outline);
    outline.points().iter().map(|&[x, y]| [x, y, x, y]).reduce(union)
}

impl Builder<'_> {
    /// The bounds of `node` (whose attributes are `p`) in its user space, without its strokes: a shape's path's, or
    /// the union of what a group, a nested svg or a use draws. `None` when it draws nothing.
    pub(super) fn svg_bbox(
        &mut self,
        root: NodeId,
        node: NodeId,
        p: &Parsed,
        basis: [f32; 2],
        depth: u32,
    ) -> Option<[f32; 4]> {
        self.svg_bounds(root, node, p, basis, None, depth, false)
            .map(|b| b.fill)
    }

    /// The bounds of `node` in its user space, drawn through the use `via`: with its strokes too when `stroked`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn svg_bounds(
        &mut self,
        root: NodeId,
        node: NodeId,
        p: &Parsed,
        basis: [f32; 2],
        via: Option<&Through>,
        depth: u32,
        stroked: bool,
    ) -> Option<Bounds> {
        // What it's drawn through changes only its own line.
        if via.is_some() && matches!(p.role, Role::Shape | Role::Text) {
            return self.svg_bounds_now(root, node, p, basis, via, depth, stroked);
        }
        let key = (root, node, basis.map(f32::to_bits), depth);
        if let Some(&(with, bounds)) = self.svg_boxes.get(&key)
            && (with || !stroked)
        {
            return bounds;
        }
        let bounds = self.svg_bounds_now(root, node, p, basis, None, depth, stroked);
        self.svg_boxes.insert(key, (stroked, bounds));
        bounds
    }

    /// [`Builder::svg_bounds`], worked out.
    #[allow(clippy::too_many_arguments)]
    fn svg_bounds_now(
        &mut self,
        root: NodeId,
        node: NodeId,
        p: &Parsed,
        basis: [f32; 2],
        via: Option<&Through>,
        depth: u32,
        stroked: bool,
    ) -> Option<Bounds> {
        match p.role {
            Role::Shape => {
                let fill = p.bbox?;
                let line = match stroked {
                    true => self.svg_pen(node, basis, via),
                    false => None,
                };
                let stroke = p.path.as_deref().zip(line).and_then(|(path, line)| {
                    if let Some((_, bounds)) = p.lined.as_ref().filter(|(l, _)| *l == line) {
                        return *bounds;
                    }
                    let bounds = stroke_bounds(path, &line);
                    if let Some(kept) = self.svg.get_mut(&node).filter(|k| k.hash == p.hash) {
                        kept.lined = Some((line, bounds));
                    }
                    bounds
                });
                Some(Bounds {
                    fill,
                    stroke: stroke.map_or(fill, |s| union(fill, s)),
                })
            }
            Role::Text => {
                let fill = self.svg_text_layout(node, basis)?;
                let line = match stroked {
                    true => self.svg_pen(node, basis, via),
                    false => None,
                };
                let grow = line.map_or(0.0, |l| l.width / 2.0);
                let [x0, y0, x1, y1] = fill;
                Some(Bounds {
                    fill,
                    stroke: [x0 - grow, y0 - grow, x1 + grow, y1 + grow],
                })
            }
            Role::Group => self.svg_children_bounds(root, node, &IDENTITY, basis, depth, stroked),
            Role::Viewport => {
                let size = [p.size[0].unwrap_or(basis[0]), p.size[1].unwrap_or(basis[1])];
                let rect = Rect::new(p.at[0], p.at[1], size[0], size[1]);
                let inner = viewport_transform(rect, p.view_box, p.fit);
                let basis = p.view_box.map_or(size, |v| [v[2], v[3]]);
                self.svg_children_bounds(root, node, &inner, basis, depth, stroked)
            }
            Role::Use if depth < MAX_USES => {
                let target = p.href.as_deref().and_then(|id| self.svg_by_id(root, id))?;
                let tp = self.svg_parsed(target, basis)?;
                let at = [1.0, 0.0, 0.0, 1.0, p.at[0], p.at[1]];
                if tp.role == Role::Symbol {
                    let size = [p.size[0].unwrap_or(basis[0]), p.size[1].unwrap_or(basis[1])];
                    let inner = vector::concat(
                        &at,
                        &viewport_transform(Rect::new(0.0, 0.0, size[0], size[1]), tp.view_box, tp.fit),
                    );
                    let basis = tp.view_box.map_or(size, |v| [v[2], v[3]]);
                    return self.svg_children_bounds(root, target, &inner, basis, depth + 1, stroked);
                }
                self.svg_placed_bounds(root, target, &tp, &at, basis, depth + 1, stroked)
            }
            _ => None,
        }
    }

    /// The bounds of `node` where it's drawn: through its transform, CSS's or its attribute's, and then `m`.
    #[allow(clippy::too_many_arguments)]
    fn svg_placed_bounds(
        &mut self,
        root: NodeId,
        node: NodeId,
        p: &Parsed,
        m: &Transform,
        basis: [f32; 2],
        depth: u32,
        stroked: bool,
    ) -> Option<Bounds> {
        let styles = self.styles;
        let moved = styles
            .get(node)
            .and_then(|s| self.svg_transform_needs(node, s, p).map(|needs| (s, needs)));
        // Its transform may be about its bounds, so they're found once for both.
        let stroked = stroked || matches!(moved, Some((_, Needs::Stroke)));
        let b = self.svg_bounds(root, node, p, basis, None, depth, stroked)?;
        let own = moved.and_then(|(style, _)| self.svg_transform_in(node, style, p, basis, Some(b)));
        Some(b.through(&vector::concat(m, &own.or(p.transform).unwrap_or(IDENTITY))))
    }

    /// The union of the bounds of the children of `node` that draw, each through its transform and then `m`.
    fn svg_children_bounds(
        &mut self,
        root: NodeId,
        node: NodeId,
        m: &Transform,
        basis: [f32; 2],
        depth: u32,
        stroked: bool,
    ) -> Option<Bounds> {
        let (tree, styles) = (self.tree, self.styles);
        let mut out: Option<Bounds> = None;
        for child in tree.children(node) {
            if tree.element(child).is_none() || styles.get(child).is_none_or(|s| s.display == Display::None) {
                continue;
            }
            let Some(cp) = self.svg_parsed(child, basis) else {
                continue;
            };
            let Some(b) = self.svg_placed_bounds(root, child, &cp, m, basis, depth, stroked) else {
                continue;
            };
            out = Some(out.map_or(b, |o| Bounds {
                fill: union(o.fill, b.fill),
                stroke: union(o.stroke, b.stroke),
            }));
        }
        out
    }

    /// The line `node` is stroked with, drawn through the use `via`, if it's stroked. Its dashes are left out, as SVG's
    /// stroke bounding box has it.
    fn svg_pen(&self, node: NodeId, basis: [f32; 2], via: Option<&Through>) -> Option<Stroke> {
        let style = self.styles.get(node)?;
        let (_, svg) = paint_through(style, via);
        if svg.stroke == SvgFill::None {
            return None;
        }
        let diagonal = basis[0].hypot(basis[1]) / std::f32::consts::SQRT_2;
        let width = svg.stroke_width.resolve(diagonal, &self.ctx(style));
        (width > 0.0).then(|| undashed(&svg, width))
    }
}
