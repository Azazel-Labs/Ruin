//! Svg markers: a `marker`'s drawing put on a path's vertices by `marker-start`, `marker-mid` and `marker-end`,
//! turned along the path by its `orient`, sized by the stroke's width, and drawn where `paint-order` puts them.

use super::*;
use crate::style::computed::PaintLayer;

/// How a marker turns at its vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Orient {
    /// By this many degrees, whatever the path does.
    Angle(f32),
    /// Along the path (`auto`); with `reverse`, the start marker turned back (`auto-start-reverse`).
    Auto { reverse: bool },
}

/// A `marker` element's attributes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MarkerDef {
    /// `markerWidth` and `markerHeight`: its viewport's size.
    size: [f32; 2],
    /// `refX` and `refY`: the point of its drawing put on the vertex, in its viewBox's coordinates.
    reference: [f32; 2],
    orient: Orient,
    /// `markerUnits: userSpaceOnUse`, where it doesn't scale with the stroke's width.
    user_space: bool,
}

impl MarkerDef {
    pub(super) fn parse<'a>(get: &impl Fn(&str) -> Option<&'a str>, basis: [f32; 2]) -> MarkerDef {
        let len = |name: &str, b: f32, or: f32| get(name).and_then(|v| length(v, b)).unwrap_or(or);
        MarkerDef {
            size: [len("markerwidth", basis[0], 3.0), len("markerheight", basis[1], 3.0)],
            reference: [len("refx", basis[0], 0.0), len("refy", basis[1], 0.0)],
            orient: match get("orient").map(str::trim) {
                Some("auto") => Orient::Auto { reverse: false },
                Some("auto-start-reverse") => Orient::Auto { reverse: true },
                Some(v) => Orient::Angle(degrees(v).unwrap_or(0.0)),
                None => Orient::Angle(0.0),
            },
            user_space: get("markerunits").is_some_and(|v| v.trim() == "userSpaceOnUse"),
        }
    }
}

/// An angle, in degrees: a number of them, or one with a unit.
fn degrees(v: &str) -> Option<f32> {
    let v = v.trim();
    for (unit, per) in [
        ("deg", 1.0),
        ("grad", 0.9),
        ("rad", 180.0 / std::f32::consts::PI),
        ("turn", 360.0),
    ] {
        if let Some(n) = v.strip_suffix(unit) {
            return n.trim().parse::<f32>().ok().map(|n| n * per);
        }
    }
    v.parse().ok()
}

/// A vertex of a path: where it is, and the directions (in radians) the path comes into it and leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vertex {
    at: Point,
    into: Option<f32>,
    out: Option<f32>,
}

impl Vertex {
    /// The direction a marker on it turns to along the path: halfway between how the path comes in and leaves.
    fn angle(&self) -> f32 {
        match (self.into, self.out) {
            (Some(a), Some(b)) => {
                let (y, x) = (a.sin() + b.sin(), a.cos() + b.cos());
                if x.abs() < 1e-6 && y.abs() < 1e-6 {
                    a
                } else {
                    y.atan2(x)
                }
            }
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => 0.0,
        }
    }
}

/// The direction from `a` to `b`, or `None` where they're the same point.
fn direction(a: Point, b: Point) -> Option<f32> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    (dx != 0.0 || dy != 0.0).then(|| dy.atan2(dx))
}

/// The first of the directions that's known.
fn first(dirs: [Option<f32>; 3]) -> Option<f32> {
    dirs.into_iter().flatten().next()
}

/// The vertices of `path`, as markers sit on them: every subpath's start, each segment's end, and a closed
/// subpath's start again, whose directions the closing segment joins.
fn vertices(path: &Path) -> Vec<Vertex> {
    let mut out: Vec<Vertex> = Vec::new();
    let (mut cur, mut start, mut start_at) = ([0.0; 2], [0.0; 2], 0);
    let segment = |out: &mut Vec<Vertex>, leave: Option<f32>, arrive: Option<f32>, to: Point| {
        if let Some(last) = out.last_mut()
            && last.out.is_none()
        {
            last.out = leave;
        }
        out.push(Vertex {
            at: to,
            into: arrive,
            out: None,
        });
    };
    for seg in path.segs() {
        match *seg {
            Seg::Move(p) => {
                out.push(Vertex {
                    at: p,
                    into: None,
                    out: None,
                });
                (cur, start, start_at) = (p, p, out.len() - 1);
            }
            Seg::Line(p) => {
                let d = direction(cur, p);
                segment(&mut out, d, d, p);
                cur = p;
            }
            Seg::Quad(c, p) => {
                let leave = first([direction(cur, c), direction(cur, p), None]);
                let arrive = first([direction(c, p), direction(cur, p), None]);
                segment(&mut out, leave, arrive, p);
                cur = p;
            }
            Seg::Cubic(c1, c2, p) => {
                let leave = first([direction(cur, c1), direction(cur, c2), direction(cur, p)]);
                let arrive = first([direction(c2, p), direction(c1, p), direction(cur, p)]);
                segment(&mut out, leave, arrive, p);
                cur = p;
            }
            Seg::Close => {
                if out.is_empty() {
                    continue;
                }
                let d = direction(cur, start);
                segment(&mut out, d, d, start);
                // The subpath's start and its end are one vertex, as far as the directions go.
                let closing = out.len() - 1;
                let into = out[closing].into.or(out[closing - 1].into);
                out[start_at].into = into;
                out[closing].out = out[start_at].out;
                cur = start;
            }
        }
    }
    out
}

impl Builder<'_> {
    /// Draws the markers of `svg` on shape path `path` (drawn through `t`), its fill and stroke drawn from
    /// command `from`, then moves them where its `paint-order` puts them among those.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn svg_markers(
        &mut self,
        root: NodeId,
        from: usize,
        svg: &SvgPaint,
        style: &ComputedStyle,
        path: &Path,
        t: &Transform,
        opacity: f32,
        basis: [f32; 2],
        depth: u32,
    ) {
        if svg.markers.iter().all(Option::is_none) || depth >= MAX_USES {
            return;
        }
        let points = vertices(path);
        if points.is_empty() {
            return;
        }
        let ctx = self.ctx(style);
        let diagonal = basis[0].hypot(basis[1]) / std::f32::consts::SQRT_2;
        let width = svg.stroke_width.resolve(diagonal, &ctx);
        let end = self.cmds.len();
        // What a marker draws is hit as the shape, which notes it after.
        let hit = self.svg_hit.take();
        let last = points.len() - 1;
        for (k, v) in points.iter().enumerate() {
            let which = if k == 0 {
                0
            } else if k == last {
                2
            } else {
                1
            };
            let Some(id) = svg.markers[which].as_deref() else {
                continue;
            };
            let Some(marker) = self.svg_by_id(root, id) else {
                continue;
            };
            let Some(p) = self.svg_parsed(marker, basis).filter(|p| p.role == Role::Marker) else {
                continue;
            };
            let Some(def) = p.marker else { continue };
            let angle = match def.orient {
                Orient::Angle(a) => a.to_radians(),
                Orient::Auto { reverse } if reverse && k == 0 => v.angle() + std::f32::consts::PI,
                Orient::Auto { .. } => v.angle(),
            };
            let scale = if def.user_space { 1.0 } else { width };
            let rect = Rect::new(0.0, 0.0, def.size[0], def.size[1]);
            let fit = viewport_transform(rect, p.view_box, p.fit);
            // The reference point, where it is in the viewport, goes on the vertex.
            let r = [
                fit[0] * def.reference[0] + fit[2] * def.reference[1] + fit[4],
                fit[1] * def.reference[0] + fit[3] * def.reference[1] + fit[5],
            ];
            let (sin, cos) = angle.sin_cos();
            let place = [cos * scale, sin * scale, -sin * scale, cos * scale, v.at[0], v.at[1]];
            let inner = vector::concat(&vector::concat(t, &place), &[1.0, 0.0, 0.0, 1.0, -r[0], -r[1]]);
            self.svg_viewport(
                root,
                marker,
                &inner,
                rect,
                (p.view_box, p.fit),
                opacity,
                None,
                depth + 1,
            );
        }
        self.svg_hit = hit;
        // Ahead of the fill and stroke that `paint-order` draws after them.
        let order = svg.paint_order.0;
        let before = |layer: PaintLayer| {
            order.iter().position(|&l| l == layer) < order.iter().position(|&l| l == PaintLayer::Markers)
        };
        let ahead = self.cmds[from..end]
            .iter()
            .filter(|c| match c {
                Cmd::Path {
                    style: PathStyle::Fill(_),
                    ..
                } => before(PaintLayer::Fill),
                _ => before(PaintLayer::Stroke),
            })
            .count();
        let at = from + ahead;
        if at < end {
            let drawn: Vec<Cmd> = self.cmds.drain(end..).collect();
            self.cmds.splice(at..at, drawn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(d: &str) -> Path {
        vector::parse_path_data(d).0
    }

    fn degrees_of(v: &[Vertex]) -> Vec<f32> {
        v.iter().map(|v| v.angle().to_degrees().round()).collect()
    }

    #[test]
    fn markers_turn_halfway_between_how_the_path_comes_and_goes() {
        let v = vertices(&path("M0 0 L10 0 L10 10"));
        assert_eq!(
            v.iter().map(|v| v.at).collect::<Vec<_>>(),
            [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]
        );
        assert_eq!(degrees_of(&v), [0.0, 45.0, 90.0]);
        // A closed subpath's start and end join the closing segment: a square's corners all turn by 45.
        let v = vertices(&path("M0 0 H10 V10 H0 Z"));
        assert_eq!(v.len(), 5);
        assert_eq!(degrees_of(&v), [-45.0, 45.0, 135.0, -135.0, -45.0]);
        // A curve leaves toward its first control point and arrives from its last.
        let v = vertices(&path("M0 0 C0 10 10 10 10 0"));
        assert_eq!(degrees_of(&v), [90.0, -90.0]);
    }

    #[test]
    fn orient_takes_angles_in_any_unit() {
        assert_eq!(degrees("30"), Some(30.0));
        assert_eq!(degrees("0.25turn"), Some(90.0));
        assert_eq!(degrees("100grad"), Some(90.0));
        assert!((degrees("3.14159rad").unwrap() - 180.0).abs() < 0.01);
        assert_eq!(degrees("sideways"), None);
    }
}
