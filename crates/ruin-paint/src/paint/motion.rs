//! Where CSS Motion Path places a box: its `offset-*` properties as a transform, and the box `transform-box`
//! resolves a transform against.

use super::*;
use crate::layout::basic_shape::{circle, corner_radii, ellipse, inset_box, polygon_points};
use crate::paint::clip::{rounded_polygon, shape_path};
use crate::paint::vector::{ArcSize, ArcTurn, Polyline};
use crate::style::computed::{
    BasicShape, CoordBox, MotionPath, OffsetPath, OffsetPosition, Position, Ray, RaySize, RotateFollow, TransformBox,
    holds_absolute, holds_fixed,
};
use crate::style::transition::{AnimatedValue, LayoutValue};

/// The box a box's transform is resolved against (`transform-box`): its `transform-origin` and its functions'
/// percentages are of it. In CSS layout, `content-box` and `fill-box` are the content box, and the others the
/// border box.
pub fn transform_rect(style: &ComputedStyle, b: &BoxLayout) -> Rect {
    match style.transform_box() {
        TransformBox::ContentBox | TransformBox::FillBox => b.content_box(),
        TransformBox::BorderBox | TransformBox::StrokeBox | TransformBox::ViewBox => b.rect,
    }
}

/// The transform box `node`'s motion path makes at the media's time (an `offset-distance` or `offset-rotate`
/// transition's value in place of its own), in the coordinates its transform functions turn in: page pixels from
/// its `transform-origin`, as [`box_transform`] takes it. `None` without an `offset-path`.
///
/// The box's anchor (`offset-anchor`, else its `transform-origin`) goes to the point `offset-distance` along the
/// path, and the box turns there by `offset-rotate`. A `path()` is in pixels from the box's own top left corner,
/// as it's laid out; a `ray()`, a basic shape and a `<coord-box>` are in its containing block's `<coord-box>`
/// (the box that holds it as paint finds it).
pub fn motion_transform(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    node: NodeId,
) -> Option<vector::Transform> {
    let style = styles.get(node)?;
    if !style.has_motion_path() {
        return None;
    }
    let m = style.motion();
    let own = layout.box_of(node)?;
    let ctx = style.length_ctx(styles.root, viewport);
    let holder = holder_box(tree, styles, layout, node);
    let cb = match holder {
        Some(h) => match m.coord_box {
            CoordBox::ContentBox | CoordBox::FillBox => h.content_box(),
            CoordBox::PaddingBox => h.padding_box(),
            CoordBox::BorderBox | CoordBox::StrokeBox | CoordBox::ViewBox => h.rect,
        },
        None => Rect::new(0.0, 0.0, viewport.0, viewport.1),
    };
    let r = own.rect;
    let reference = transform_rect(style, own);
    let (ox, oy) = style.transform_origin;
    let origin = [
        reference.x + ox.resolve(reference.w, &ctx),
        reference.y + oy.resolve(reference.h, &ctx),
    ];
    let anchor = match m.anchor {
        Some((x, y)) => [r.x + x.resolve(r.w, &ctx), r.y + y.resolve(r.h, &ctx)],
        None => origin,
    };
    let distance = |len: f32| match media
        .track(node, Animatable::OffsetDistance)
        .map(|k| media.tracks[k].at(media.time))
    {
        Some(AnimatedValue::OffsetDistance(LayoutValue::Length { px, fraction })) => px + fraction * len,
        _ => m.distance.resolve(len, &ctx),
    };
    let rotate = match media
        .track(node, Animatable::OffsetRotate)
        .map(|k| media.tracks[k].at(media.time))
    {
        Some(AnimatedValue::OffsetRotate(v)) => v,
        _ => m.rotate,
    };
    // The point on the path, and the path's direction there in degrees from +x.
    let (point, direction) = match &m.path {
        OffsetPath::None => return None,
        OffsetPath::Ray(ray) => {
            let start = ray_start(ray, m, cb, r, &ctx);
            let (s, c) = ray.angle.to_radians().sin_cos();
            let mut len = ray_length(ray.size, start, [s, -c], cb);
            let mut d = distance(len);
            if ray.contain {
                len = (len - r.w.max(r.h) / 2.0).max(0.0);
                d = d.clamp(0.0, len);
            }
            ([start[0] + s * d, start[1] - c * d], ray.angle - 90.0)
        }
        path => {
            // A `<coord-box>` alone is rounded as the containing block's border box is, less what's inside it.
            let radii = holder
                .zip(holder.and_then(|h| styles.get(h.node)))
                .map_or([0.0; 4], |(h, hs)| {
                    let hctx = hs.length_ctx(styles.root, viewport);
                    let inset = (cb.x - h.rect.x).max(cb.y - h.rect.y);
                    hs.corners((h.rect.w, h.rect.h), &hctx)
                        .map(|r| corner::grow(r, [-inset; 2]))
                });
            let (geometry, closed) = path_geometry(path, m, radii, cb, r, &ctx)?;
            let mut lines = vector::Polylines::default();
            vector::flatten(&geometry, &vector::IDENTITY, &vector::IDENTITY, &mut lines);
            let walk = Walk::new(&lines);
            let len = walk.length;
            let d = distance(len);
            let d = if closed && len > 0.0 {
                d.rem_euclid(len)
            } else {
                d.clamp(0.0, len)
            };
            walk.at(d)?
        }
    };
    let turn = match rotate.follow {
        RotateFollow::Auto => direction + rotate.angle,
        RotateFollow::Reverse => direction + 180.0 + rotate.angle,
        RotateFollow::Fixed => rotate.angle,
    };
    // translate(P − O) rotate(θ) translate(O − A), about the origin.
    let (s, c) = turn.to_radians().sin_cos();
    let to = [1.0, 0.0, 0.0, 1.0, point[0] - origin[0], point[1] - origin[1]];
    let from = [1.0, 0.0, 0.0, 1.0, origin[0] - anchor[0], origin[1] - anchor[1]];
    let t = vector::concat(&vector::concat(&to, &[c, s, -s, c, 0.0, 0.0]), &from);
    t.iter().all(|v| v.is_finite()).then_some(t)
}

/// The box holding `node`'s: the nearest up the tree whose box has it among its children, else the nearest with a box.
/// For one out of flow, its containing block, though a stacking context inside that may draw it.
pub(crate) fn holder_box<'l>(
    tree: &Tree,
    styles: &Styles,
    layout: &'l LayoutResult,
    node: NodeId,
) -> Option<&'l BoxLayout> {
    let own = layout.box_index(node).map(Item::Box);
    let position = styles.get(node).map_or(Position::Static, |s| s.position);
    if styles.get(node).is_some_and(|s| s.overlay.is_on()) {
        return None;
    }
    if matches!(position, Position::Absolute | Position::Fixed) {
        let holds = |s: &ComputedStyle| holds_fixed(s) || (position == Position::Absolute && holds_absolute(s));
        let block = tree
            .ancestors(node)
            .find(|&a| layout.box_index(a).is_some() && styles.get(a).is_some_and(holds));
        // The page, which has no box, when nothing around it is.
        return block.and_then(|b| layout.box_of(b));
    }
    tree.ancestors(node)
        .find(|&a| {
            layout
                .box_of(a)
                .is_some_and(|b| own.is_none_or(|i| layout.children(b).contains(&i)))
        })
        .or_else(|| tree.ancestors(node).find(|&a| layout.box_of(a).is_some()))
        .and_then(|a| layout.box_of(a))
}

/// Where a ray starts: its `at`, else `offset-position`'s point (the box's own corner for `auto`), else the
/// containing block's center.
fn ray_start(ray: &Ray, m: &MotionPath, cb: Rect, own: Rect, ctx: &LengthCtx) -> vector::Point {
    let at = |x: Length, y: Length| [cb.x + x.resolve(cb.w, ctx), cb.y + y.resolve(cb.h, ctx)];
    match (ray.at, m.position) {
        (Some((x, y)), _) | (None, OffsetPosition::At(x, y)) => at(x, y),
        (None, OffsetPosition::Auto) => [own.x, own.y],
        (None, OffsetPosition::Normal) => [cb.x + cb.w / 2.0, cb.y + cb.h / 2.0],
    }
}

/// How long a ray from `start` going `dir` is in `cb`, by its size keyword.
fn ray_length(size: RaySize, start: vector::Point, dir: vector::Point, cb: Rect) -> f32 {
    let (x0, y0, x1, y1) = (cb.x, cb.y, cb.x + cb.w, cb.y + cb.h);
    let sides = [start[0] - x0, x1 - start[0], start[1] - y0, y1 - start[1]].map(f32::abs);
    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|c| (c[0] - start[0]).hypot(c[1] - start[1]));
    match size {
        RaySize::ClosestSide => sides.into_iter().fold(f32::INFINITY, f32::min),
        RaySize::FarthestSide => sides.into_iter().fold(0.0, f32::max),
        RaySize::ClosestCorner => corners.into_iter().fold(f32::INFINITY, f32::min),
        RaySize::FarthestCorner => corners.into_iter().fold(0.0, f32::max),
        RaySize::Sides => {
            let inside = start[0] > x0 && start[0] < x1 && start[1] > y0 && start[1] < y1;
            if !inside {
                return 0.0;
            }
            // Where it first leaves the box, along each axis it moves on.
            let leave = |p: f32, d: f32, lo: f32, hi: f32| {
                if d > 1e-6 {
                    (hi - p) / d
                } else if d < -1e-6 {
                    (lo - p) / d
                } else {
                    f32::INFINITY
                }
            };
            leave(start[0], dir[0], x0, x1).min(leave(start[1], dir[1], y0, y1))
        }
    }
}

/// A `path()`'s, a basic shape's or a `<coord-box>`'s geometry in page pixels, and whether it's closed.
fn path_geometry(
    path: &OffsetPath,
    m: &MotionPath,
    radii: [f32; 4],
    cb: Rect,
    own: Rect,
    ctx: &LengthCtx,
) -> Option<(vector::Path, bool)> {
    let mut p = vector::PathBuilder::new();
    match path {
        OffsetPath::Path(d) => {
            let path = vector::parse_path_data(d)
                .0
                .transformed(&[1.0, 0.0, 0.0, 1.0, own.x, own.y]);
            let closed = matches!(path.segs().last(), Some(vector::Seg::Close));
            return Some((path, closed));
        }
        OffsetPath::Shape { shape, at } => {
            // A circle's or an ellipse's center, when it names none: `offset-position`'s, if it gives one.
            let center = |c: (Length, Length)| match (*at, m.position) {
                (false, OffsetPosition::At(x, y)) => (x, y),
                (false, OffsetPosition::Auto) => (Length::Px(own.x - cb.x), Length::Px(own.y - cb.y)),
                _ => c,
            };
            match &**shape {
                BasicShape::Circle { radius, at } => {
                    let (c, r) = circle(*radius, center(*at), cb, ctx);
                    p.ellipse(c[0], c[1], r, r);
                }
                BasicShape::Ellipse { rx, ry, at } => {
                    let (c, rx, ry) = ellipse(*rx, *ry, center(*at), cb, ctx);
                    p.ellipse(c[0], c[1], rx, ry);
                }
                BasicShape::Inset { insets, radii } => {
                    let [x0, y0, x1, y1] = inset_box(insets, cb, ctx);
                    let radii = corner_radii(radii, cb, x1 - x0, y1 - y0, ctx);
                    rounded(&mut p, Rect::new(x0, y0, x1 - x0, y1 - y0), radii);
                }
                BasicShape::Polygon { round, points, .. } => {
                    let pts: Vec<vector::Point> = polygon_points(points, cb, ctx);
                    let round = round.resolve(0.0, ctx);
                    if round > 0.0 {
                        return Some((rounded_polygon(&pts, round), true));
                    }
                    p.polyline(&pts, Polyline::Closed);
                }
                BasicShape::Shape { path, .. } => {
                    let path = shape_path(path, cb, ctx).transformed(&[1.0, 0.0, 0.0, 1.0, cb.x, cb.y]);
                    let closed = matches!(path.segs().last(), Some(vector::Seg::Close));
                    return Some((path, closed));
                }
                BasicShape::Path { .. } => return None,
            }
        }
        OffsetPath::Box => rounded(&mut p, cb, radii),
        OffsetPath::None | OffsetPath::Ray(_) => return None,
    }
    Some((p.finish(), true))
}

/// A rectangle with corners `radii` (top left on), from the left end of its top edge clockwise.
fn rounded(p: &mut vector::PathBuilder, r: Rect, radii: [f32; 4]) {
    let [tl, tr, br, bl] = radii.map(corner::radii);
    let (x1, y1) = (r.x + r.w, r.y + r.h);
    p.move_to([r.x + tl[0], r.y]);
    p.line_to([x1 - tr[0], r.y]);
    p.arc_to(tr[0], tr[1], 0.0, ArcSize::Small, ArcTurn::Clockwise, [x1, r.y + tr[1]]);
    p.line_to([x1, y1 - br[1]]);
    p.arc_to(br[0], br[1], 0.0, ArcSize::Small, ArcTurn::Clockwise, [x1 - br[0], y1]);
    p.line_to([r.x + bl[0], y1]);
    p.arc_to(bl[0], bl[1], 0.0, ArcSize::Small, ArcTurn::Clockwise, [r.x, y1 - bl[1]]);
    p.line_to([r.x, r.y + tl[1]]);
    p.arc_to(
        tl[0],
        tl[1],
        0.0,
        ArcSize::Small,
        ArcTurn::Clockwise,
        [r.x + tl[0], r.y],
    );
    p.close();
}

/// A flattened path's segments, end to end, to find the point a distance along it.
struct Walk {
    /// Each segment's start and end, and how far along the path it starts.
    segs: Vec<(vector::Point, vector::Point, f32)>,
    length: f32,
}

impl Walk {
    fn new(lines: &vector::Polylines) -> Walk {
        let mut segs = Vec::new();
        let mut length = 0.0;
        for i in 0..lines.len() {
            let (pts, closed) = lines.get(i);
            let close = closed.then(|| (pts[pts.len() - 1], pts[0]));
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])).chain(close) {
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                if l > 0.0 {
                    segs.push((a, b, length));
                    length += l;
                }
            }
            if segs.is_empty() && !pts.is_empty() {
                // A path of one point stays at it.
                segs.push((pts[0], pts[0], 0.0));
            }
        }
        Walk { segs, length }
    }

    /// The point `d` along the path (`0 ≤ d ≤ length`), and its direction there in degrees from +x.
    fn at(&self, d: f32) -> Option<(vector::Point, f32)> {
        let k = self.segs.partition_point(|s| s.2 <= d).saturating_sub(1);
        let &(a, b, start) = self.segs.get(k)?;
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = if l > 0.0 {
            ((d - start) / l).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let point = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let direction = if l > 0.0 {
            (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()
        } else {
            0.0
        };
        Some((point, direction))
    }
}
