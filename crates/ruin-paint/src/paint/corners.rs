//! Boxes whose corners aren't round (`corner-shape`): squircles, bevels, scoops, notches and what's between them.
//!
//! What such a box draws is made as any rounded box's is, then drawn again along its contour
//! ([`Builder::reshape`]): fills and borders as paths, images and clips through clip paths. So the renderers' rounded
//! boxes stay as they are, and other boxes pay nothing for it.
//!
//! A box's contour at any distance inside or outside its border box is CSS Borders 4's: each corner's curve moves
//! along its own normals by the widths beside it, so a border is as thick around a corner as along the sides.

use super::vector::{FillRule, LineCap, LineJoin, Path, PathBuilder, PathStyle, Point, Stroke, Transform};
use super::*;
use crate::paint::vector::Polyline;
use crate::style::corner::{CornerShape, CornerShapes};
use crate::style::transition::AnimatedValue;
use crate::style::values::ColorValue;

const IDENTITY: Transform = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// The animations that paint draws at their values now for a box with shaped corners, rather than the renderers.
const SAMPLED: [Animatable; 14] = [
    Animatable::BackgroundColor,
    Animatable::BorderTopColor,
    Animatable::BorderRightColor,
    Animatable::BorderBottomColor,
    Animatable::BorderLeftColor,
    Animatable::BorderTopLeftRadius,
    Animatable::BorderTopRightRadius,
    Animatable::BorderBottomRightRadius,
    Animatable::BorderBottomLeftRadius,
    Animatable::BoxShadow,
    Animatable::CornerTopLeftShape,
    Animatable::CornerTopRightShape,
    Animatable::CornerBottomRightShape,
    Animatable::CornerBottomLeftShape,
];

const SAMPLED_KINDS: u128 = kinds(&SAMPLED);
pub(crate) const SHAPE_KINDS: u128 = kinds(&Animatable::CORNER_SHAPES);
const RADII: [Animatable; 4] = [
    Animatable::BorderTopLeftRadius,
    Animatable::BorderTopRightRadius,
    Animatable::BorderBottomRightRadius,
    Animatable::BorderBottomLeftRadius,
];
const RADIUS_KINDS: u128 = kinds(&RADII);

/// Whether animation `p` of element `node`, whose style `style` gives, is one that paint draws itself: of what a box
/// with shaped corners draws (it's painted again as they move), or of the shapes, or of a radius that cuts a mask.
/// Asked of every animation that runs, so what's never one looks at nothing else, and `shapes` says whether any corner
/// shape animates at all ([`Shapes::of`]).
#[doc(hidden)]
#[inline]
pub fn samples_corners<'a>(
    style: impl FnOnce() -> Option<&'a ComputedStyle>,
    media: &Media,
    shapes: Shapes,
    node: NodeId,
    p: Animatable,
) -> bool {
    kind(p) & SAMPLED_KINDS != 0
        && style().is_some_and(|s| {
            kind(p) & SHAPE_KINDS != 0
                || s.corner_shape.is_some()
                || s.mask_image.is_some() && kind(p) & RADIUS_KINDS != 0
                || shapes == Shapes::Moving && shapes_move(media, node)
        })
}

/// Whether any element's corner shapes animate, for [`samples_corners`].
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shapes {
    Still,
    Moving,
}

impl Shapes {
    pub fn of(media: &Media) -> Shapes {
        Shapes::among(media.tracks.iter().fold(0, |kinds, t| kinds | kind(t.property)))
    }

    /// Of the kinds of property that animate, one bit each.
    pub(crate) fn among(kinds: u128) -> Shapes {
        match kinds & SHAPE_KINDS {
            0 => Shapes::Still,
            _ => Shapes::Moving,
        }
    }
}

/// Whether one of element `node`'s corner shapes animates. They're beside each other in the tracks' order.
fn shapes_move(media: &Media, node: NodeId) -> bool {
    let from = (node, Animatable::CORNER_SHAPES[0]);
    let at = media.tracks.partition_point(|t| (t.node, t.property) < from);
    media
        .tracks
        .get(at)
        .is_some_and(|t| t.node == node && t.property.shape_corner().is_some())
}

/// The shapes of a border box's corners, when any isn't round.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shaped {
    outer: RRect,
    shapes: CornerShapes,
}

impl Shaped {
    /// Border box `shape` in `style`; `None` when all its corners are drawn as [`RRect`] has them.
    pub(crate) fn of(style: &ComputedStyle, shape: RRect) -> Option<Shaped> {
        let shapes = **style.corner_shape.as_ref()?;
        let shaped = |k: usize| shape.radii[k] != 0.0 && !shapes[k].is_round();
        (0..4).any(shaped).then_some(Shaped { outer: shape, shapes })
    }

    /// The box's outline `rect` draws, inside its border box or around it, clockwise.
    pub(crate) fn contour(&self, rect: Rect) -> Contour {
        let o = self.outer.rect;
        let inset = [
            rect.y - o.y,
            o.right() - rect.right(),
            o.bottom() - rect.bottom(),
            rect.x - o.x,
        ];
        contour(&self.outer, self.shapes, rect, inset)
    }

    /// The contour of `rect` as a path.
    pub(crate) fn path(&self, rect: Rect) -> Path {
        closed([&self.contour(rect)])
    }

    /// Clips to the contour of `rect`.
    pub(crate) fn clip(&self, rect: Rect) -> Cmd {
        clip([part(&self.contour(rect), ClipOp::Union)])
    }

    /// Everything a pixel or more within `reach` of the contour of `rect`, but for what's in it.
    fn clip_around(&self, rect: Rect, reach: [f32; 4]) -> Cmd {
        let [x0, y0, x1, y1] = reach;
        let all = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        clip([
            part(&Contour::of(all), ClipOp::Union),
            part(&self.contour(rect), ClipOp::Subtract),
        ])
    }
}

/// A box's outline: the loops around what it covers, clockwise, more than one where corners turned inwards cut it in two.
#[derive(Clone, Debug, Default)]
pub(crate) struct Contour {
    loops: Vec<Vec<Point>>,
    /// Halfway along each corner's curve, from the top left.
    halves: [Point; 4],
}

impl Contour {
    fn of(points: impl Into<Vec<Point>>) -> Contour {
        Contour {
            loops: vec![points.into()],
            halves: [[0.0; 2]; 4],
        }
    }

    fn moved(mut self, x: f32, y: f32) -> Contour {
        let points = self.loops.iter_mut().flatten().chain(&mut self.halves);
        points.for_each(|p| *p = [p[0] + x, p[1] + y]);
        self
    }
}

/// A clip to `parts`, combined in order.
fn clip<const N: usize>(parts: [ClipPart; N]) -> Cmd {
    Cmd::PushClipPath(ClipPath {
        parts: Arc::from(parts),
        transform: IDENTITY,
    })
}

/// The shape `shape` outlines, combined with those before it by `op`; covered from its edges when it has few.
fn part(shape: &Contour, op: ClipOp) -> ClipPart {
    let part = match &shape.loops[..] {
        [points] if points.len() <= cpu::MAX_EXACT_EDGES => {
            ClipPart::exact(ExactShape::Polygon(Arc::from(&points[..])), FillRule::NonZero)
        }
        _ => ClipPart::new(Arc::new(closed([shape])), FillRule::NonZero),
    };
    ClipPart { op, ..part }
}

/// A path along each of `shapes`.
fn closed<const N: usize>(shapes: [&Contour; N]) -> Path {
    let mut b = PathBuilder::new();
    for points in shapes.iter().flat_map(|s| &s.loops) {
        if points.len() > 2 {
            b.polyline(points, Polyline::Closed);
        }
    }
    b.finish()
}

fn path(path: Path, style: PathStyle, color: Color) -> Cmd {
    Cmd::Path {
        path: Arc::new(path),
        transform: IDENTITY,
        style,
        brush: Brush::Solid(color),
    }
}

fn filled(p: Path, color: Color) -> Cmd {
    path(p, PathStyle::Fill(FillRule::EvenOdd), color)
}

impl Builder<'_> {
    /// Whether one of `node`'s corner shapes animates.
    #[inline]
    pub(crate) fn shapes_move(&self, node: NodeId) -> bool {
        self.running.kinds & SHAPE_KINDS != 0 && shapes_move(self.media, node)
    }

    /// `style` with what animates of what a box `w` by `h` with shaped corners draws at its values now, or of a masked
    /// one's radii; `None` when nothing of it does. ([`Builder::track`] finds none of those animations.)
    #[inline]
    pub(crate) fn sampled(&self, node: NodeId, style: &ComputedStyle, size: (f32, f32)) -> Option<Box<ComputedStyle>> {
        let running = self.running.kinds;
        // Asked of every box that's drawn or moves, so what's none of it is told at once.
        if running & SAMPLED_KINDS == 0
            || (style.corner_shape.is_none()
                && running & SHAPE_KINDS == 0
                && (style.mask_image.is_none() || running & RADIUS_KINDS == 0))
            || !self.has_tracks(node)
        {
            return None;
        }
        self.sampled_now(node, style, size)
    }

    fn sampled_now(&self, node: NodeId, style: &ComputedStyle, size: (f32, f32)) -> Option<Box<ComputedStyle>> {
        let shaped = style.corner_shape.is_some() || self.shapes_move(node);
        let moving: &[Animatable] = match shaped {
            true => &SAMPLED,
            false if style.mask_image.is_some() => &RADII,
            false => return None,
        };
        let mut out = None;
        for &p in moving {
            let Some(k) = self.media.track(node, p) else { continue };
            let s: &mut Box<ComputedStyle> = out.get_or_insert_with(|| Box::new(style.clone()));
            let set_radii = |s: &mut ComputedStyle, r: [f32; 4]| {
                if let Some(c) = p.radius_corner() {
                    s.set_corner(c, corner::radii(r[c]).map(Length::Px));
                }
            };
            match self.media.tracks[k].at(self.media.time) {
                AnimatedValue::Colors(c) => match p.border_side() {
                    Some(side) => s.border_color[side] = ColorValue::Color(c[0]),
                    None => s.background_color = ColorValue::Color(c[0]),
                },
                AnimatedValue::Radii(r) => set_radii(s, r),
                AnimatedValue::RadiusLengths(r) => set_radii(s, r.resolve(size)),
                AnimatedValue::CornerShape(half) => {
                    if let Some(c) = p.shape_corner() {
                        s.set_corner_shape(c, CornerShape::of_half(half));
                    }
                }
                AnimatedValue::Shadows(shadows) => {
                    s.box_shadow = shadows
                        .iter()
                        .map(|v| crate::style::values::Shadow {
                            inset: v.inset,
                            x: Length::Px(v.x),
                            y: Length::Px(v.y),
                            blur: Length::Px(v.blur),
                            spread: Length::Px(v.spread),
                            color: ColorValue::Color(v.color),
                        })
                        .collect();
                }
                _ => {}
            }
        }
        out
    }

    /// [`Builder::decorate`], along the box's corners as they're shaped, and whether any is.
    pub(crate) fn decorate_shaped(
        &mut self,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        shape: RRect,
        border: [f32; 4],
        edges: &BgEdges,
    ) -> (usize, bool) {
        let from = self.cmds.len();
        let radius_end = self.decorate(node, style, ctx, shape, border, edges);
        let Some(shaped) = Shaped::of(style, shape) else {
            return (radius_end, false);
        };
        let after = self.cmds.split_off(radius_end);
        self.reshape(from, &shaped);
        let radius_end = self.cmds.len();
        self.cmds.extend(after);
        (radius_end, true)
    }

    /// Draws the commands from `from` on, those of a box with corners `shaped`, along its contours instead of the
    /// rounded rectangles they have.
    pub(crate) fn reshape(&mut self, from: usize, shaped: &Shaped) {
        let cmds: Vec<Cmd> = self.cmds.drain(from..).collect();
        for c in cmds {
            match c {
                Cmd::PushClip(s) => self.cmds.push(shaped.clip(s.rect)),
                Cmd::Fill {
                    shape,
                    paint: Paint::Solid(color),
                    ..
                } => self.cmds.push(filled(shaped.path(shape.rect), color)),
                Cmd::Fill { shape, paint, joins } => {
                    // Its own edges are a pixel past the clip's, which is antialiased.
                    let around = RRect::new(shape.rect, [0.0; 4]).outset(1.0);
                    let fill = Cmd::Fill {
                        shape: around,
                        paint,
                        joins,
                    };
                    self.cmds.extend([shaped.clip(shape.rect), fill, Cmd::PopClip]);
                }
                Cmd::Image { shape, .. } => {
                    let mut image = c;
                    if let Cmd::Image { shape, .. } = &mut image {
                        shape.radii = [0.0; 4];
                    }
                    self.cmds.extend([shaped.clip(shape.rect), image, Cmd::PopClip]);
                }
                Cmd::Border {
                    outer,
                    widths,
                    colors,
                    dash,
                    light,
                } => {
                    let colors = light.map_or_else(|| colors.map(Rgba8::color), |light| *light);
                    self.shaped_border(shaped, outer.rect, widths, colors, dash);
                }
                Cmd::Shadow {
                    shape,
                    color,
                    sigma,
                    clip_out,
                } => {
                    let (from, r) = (shaped.outer.rect, shape.rect);
                    if r.w <= 0.0 || r.h <= 0.0 {
                        continue;
                    }
                    // The box grown by the spread, moved by the offset.
                    let grown = shaped.outer.outset((r.w - from.w) * 0.5).rect;
                    let (dx, dy) = (r.x - grown.x, r.y - grown.y);
                    let shadow = shaped.contour(grown).moved(dx, dy);
                    let pad = 3.0 * sigma + 1.0;
                    let reach = [r.x - pad, r.y - pad, r.right() + pad, r.bottom() + pad];
                    self.cmds.push(shaped.clip_around(clip_out.rect, reach));
                    self.blurred(filled(closed([&shadow]), color), sigma);
                    self.cmds.push(Cmd::PopClip);
                }
                Cmd::InsetShadow {
                    shape,
                    hole,
                    color,
                    sigma,
                } => {
                    let r = shape.rect;
                    let spread = (r.w - hole.rect.w) * 0.5;
                    let grown = RRect::new(r, [0.0; 4]).outset(-spread).rect;
                    let (dx, dy) = (hole.rect.x - grown.x, hole.rect.y - grown.y);
                    let hole = shaped.contour(grown).moved(dx, dy);
                    let pad = 3.0 * sigma + 1.0;
                    let (x0, y0, x1, y1) = (r.x - pad, r.y - pad, r.right() + pad, r.bottom() + pad);
                    let around = Contour::of([[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
                    self.cmds.push(shaped.clip(r));
                    self.blurred(filled(closed([&around, &hole]), color), sigma);
                    self.cmds.push(Cmd::PopClip);
                }
                c => self.cmds.push(c),
            }
        }
    }

    /// `cmd` blurred by `sigma`.
    fn blurred(&mut self, cmd: Cmd, sigma: f32) {
        if sigma > 0.0 {
            self.cmds.extend([
                Cmd::PushFilter(Arc::from([FilterStep::Blur(sigma)])),
                cmd,
                Cmd::PopFilter,
            ]);
        } else {
            self.cmds.push(cmd);
        }
    }

    /// The ring between the contours of `outer` and of `outer` inset by `widths`, each side in its color and dashes.
    fn shaped_border(&mut self, shaped: &Shaped, outer: Rect, widths: [f32; 4], colors: [Color; 4], dash: [Dash; 4]) {
        let outside = shaped.contour(outer);
        let inside = shaped.contour(outer.inset(widths));
        // The sides drawn, each with the others that look as it does.
        let shown = |k: usize| widths[k] > 0.0 && !Rgba8::pack(colors[k]).is_transparent();
        let alike = |a: usize, b: usize| {
            colors[a] == colors[b] && dash[a] == dash[b] && (dash[a] == Dash::Solid || widths[a] == widths[b])
        };
        let Some(first) = (0..4).find(|&k| shown(k)) else {
            return;
        };
        let same = |k: usize| widths[k] <= 0.0 || alike(k, first);
        let whole = (0..4).all(same);
        if whole && dash[first] == Dash::Solid {
            let ring = closed([&outside, &inside]);
            self.cmds.push(filled(ring, colors[first]));
            return;
        }
        let mut parts = vec![part(&outside, ClipOp::Union)];
        if !inside.loops.is_empty() {
            parts.push(part(&inside, ClipOp::Subtract));
        }
        self.cmds.push(Cmd::PushClipPath(ClipPath {
            parts: Arc::from(parts),
            transform: IDENTITY,
        }));
        if whole {
            self.dashes(shaped, outer, widths[first], colors[first], dash[first]);
        } else {
            let joints = [0, 1, 2, 3].map(|c| [outside.halves[c], inside.halves[c]]);
            // Where two sides that hide what's under them meet, the one drawn first reaches under the other, so no
            // seam shows between them.
            let opaque = |k: usize| shown(k) && dash[k] == Dash::Solid && Rgba8::pack(colors[k]).0 >> 24 == 255;
            let under = |k: usize, next: usize| next > k && opaque(k) && opaque(next);
            for k in (0..4).filter(|&k| shown(k)) {
                let over = [under(k, (k + 3) % 4), under(k, (k + 1) % 4)];
                let wedge = Contour::of(wedge(&joints, k, over));
                let color = colors[k];
                if dash[k] == Dash::Solid {
                    self.cmds.push(filled(closed([&wedge]), color));
                } else {
                    self.cmds.push(clip([part(&wedge, ClipOp::Union)]));
                    self.dashes(shaped, outer, widths[k], color, dash[k]);
                    self.cmds.push(Cmd::PopClip);
                }
            }
        }
        self.cmds.push(Cmd::PopClip);
    }

    /// Dashes along the middle of a border `w` wide.
    fn dashes(&mut self, shaped: &Shaped, outer: Rect, w: f32, color: Color, dash: Dash) {
        let middle = shaped.contour(outer.inset([w * 0.5; 4]));
        let length: f32 = middle
            .loops
            .iter()
            .map(|l| {
                let next = l.iter().cycle().skip(1);
                l.iter()
                    .zip(next)
                    .map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1]))
                    .sum::<f32>()
            })
            .fold(0.0, f32::max);
        // A whole number of dashes around, as near their lengths as that allows.
        let (on, step, cap) = match dash {
            Dash::Dotted => (0.0, 2.0 * w, LineCap::Round),
            _ => (0.5, 6.0 * w.max(1.0), LineCap::Butt),
        };
        let step = length / (length / step).round().max(1.0);
        let stroke = Stroke {
            width: w,
            cap,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dash: vector::Dash::new(&[on * step, (1.0 - on) * step], 0.0).map(Arc::new),
        };
        self.cmds
            .push(path(closed([&middle]), PathStyle::Stroke(stroke), color));
    }
}

/// The part of a ring that side `k` of its border takes: up to the line across it halfway through each corner beside
/// it, `[outside, inside]` it, and past that by a pixel where `over` says that what's beyond is drawn over it.
fn wedge(joints: &[[Point; 2]; 4], k: usize, over: [bool; 2]) -> [Point; 4] {
    const FAR: f32 = 1e4;
    let ends = [(k, over[0], -1.0), ((k + 1) % 4, over[1], 1.0)].map(|(c, over, side)| {
        let [p, q] = joints[c];
        let (mut dx, mut dy) = (q[0] - p[0], q[1] - p[1]);
        let l = dx.hypot(dy);
        if l > 1e-3 {
            (dx, dy) = (dx / l, dy / l);
        } else {
            // No border at that corner.
            (dx, dy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][c];
        }
        // Clockwise, what's on is to the left of the way in.
        let by = if over { side } else { 0.0 };
        let (ox, oy) = (dy * by, -dx * by);
        [
            [p[0] - dx * FAR + ox, p[1] - dy * FAR + oy],
            [q[0] + dx + ox, q[1] + dy + oy],
        ]
    });
    [ends[0][0], ends[1][0], ends[1][1], ends[0][1]]
}

/// A box's radii, already fitted to its sides ([`corner::fit`]), reduced further where corners turned inwards would
/// meet the ones across from them, and none for corners that are square.
pub(crate) fn constrain(mut radii: [f32; 4], shapes: &CornerShapes, (w, h): (f32, f32)) -> [f32; 4] {
    for (r, s) in radii.iter_mut().zip(shapes) {
        if *s == CornerShape::SQUARE {
            *r = 0.0;
        }
    }
    if !shapes.iter().any(|s| s.0 < 0.0) {
        return radii;
    }
    // What a corner cuts off, about its own corner of the box, as a convex polygon: `s` times as big.
    let hull = |k: usize, s: f32| -> Vec<Point> {
        let [rx, ry] = corner::radii(radii[k]).map(|r| r * s);
        let (x, y, sx, sy) = match k {
            0 => (0.0, 0.0, 1.0, 1.0),
            1 => (w, 0.0, -1.0, 1.0),
            2 => (w, h, -1.0, -1.0),
            _ => (0.0, h, 1.0, -1.0),
        };
        let mut points = vec![[0.0, 0.0], [1.0, 0.0]];
        if shapes[k].0 < 0.0 {
            // Up to its tangent halfway, which is as far in as it goes.
            let m = (1.0 - 2.0 * shapes[k].half()).clamp(0.0, 1.0);
            points.extend([[1.0, m], [m, 1.0]]);
        }
        points.push([0.0, 1.0]);
        points
            .into_iter()
            .map(|[u, v]| [x + sx * rx * u, y + sy * ry * v])
            .collect()
    };
    let mut scale: f32 = 1.0;
    for (a, b) in [(0, 2), (1, 3)] {
        if radii[a] == 0.0 || radii[b] == 0.0 {
            continue;
        }
        let meet = |s: f32| overlap(&hull(a, s), &hull(b, s));
        if !meet(scale) {
            continue;
        }
        let (mut lo, mut hi) = (0.0, scale);
        for _ in 0..20 {
            let mid = 0.5 * (lo + hi);
            if meet(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        scale = lo;
    }
    if scale < 1.0 {
        radii = radii.map(|r| corner::scale(r, scale));
    }
    radii
}

/// Whether two convex polygons overlap, by more than an edge.
fn overlap(a: &[Point], b: &[Point]) -> bool {
    let apart = |p: &[Point], q: &[Point]| {
        (0..p.len()).any(|i| {
            let (s, e) = (p[i], p[(i + 1) % p.len()]);
            let n = [e[1] - s[1], s[0] - e[0]];
            if n[0].hypot(n[1]) < 1e-6 {
                return false;
            }
            let along = |pts: &[Point]| {
                pts.iter()
                    .map(|v| v[0] * n[0] + v[1] * n[1])
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let ((a0, a1), (b0, b1)) = (along(p), along(q));
            let slack = 1e-3 * n[0].hypot(n[1]);
            a1 <= b0 + slack || b1 <= a0 + slack
        })
    };
    !apart(a, b) && !apart(b, a)
}

/// Radius `r` of a side `coverage` of which its corner takes, grown by `by` with the box's: less for a small radius,
/// whose corner would no longer look like itself (CSS's outset-adjusted border radius).
fn grown(r: f32, by: f32, coverage: f32) -> f32 {
    if r > by || coverage > 1.0 {
        return r + by;
    }
    r + by * (1.0 - (1.0 - r / by).powi(3) * (1.0 - coverage.powi(3)))
}

/// The outline of the box with border box `outer` and corners `shapes` at `rect`, which is it inset by `inset` (top,
/// right, bottom, left; less than nothing outside it), clockwise from the top right corner. CSS Borders 4's border
/// contour path.
fn contour(outer: &RRect, shapes: CornerShapes, rect: Rect, inset: [f32; 4]) -> Contour {
    let mut out = Contour::default();
    // Each corner from the side before it, clockwise, to the one after: which it is, its point, the ways along those
    // sides away from it, and whether the first is across.
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.right(), rect.bottom());
    let at: [(usize, Point, Point, Point, bool); 4] = [
        (1, [x1, y0], [-1.0, 0.0], [0.0, 1.0], true),
        (2, [x1, y1], [0.0, -1.0], [-1.0, 0.0], false),
        (3, [x0, y1], [1.0, 0.0], [0.0, -1.0], true),
        (0, [x0, y0], [0.0, 1.0], [1.0, 0.0], false),
    ];
    let mut runs: [Vec<Point>; 4] = at.map(|(k, corner_at, back, on, across)| {
        let [rx, ry] = corner::radii(outer.radii[k]);
        // The insets of the sides it's between, across and down.
        let (ix, iy) = (
            inset[if k == 1 || k == 2 { 1 } else { 3 }],
            inset[if k < 2 { 0 } else { 2 }],
        );
        let coverage = 2.0 * (rx / outer.rect.w).min(ry / outer.rect.h);
        let (dx, dy) = (rx - grown(rx, -ix, coverage), ry - grown(ry, -iy, coverage));
        let ([a, b], [i, j]) = if across {
            ([rx, ry], [dy, dx])
        } else {
            ([ry, rx], [dx, dy])
        };
        let Some(cut) = cut(shapes[k].0, [a, b], [i, j]) else {
            out.halves[k] = corner_at;
            return vec![corner_at];
        };
        let place = |[u, v]: Point| {
            let (u, v) = (u - j, v - i);
            [
                corner_at[0] + back[0] * u + on[0] * v,
                corner_at[1] + back[1] * u + on[1] * v,
            ]
        };
        let points = cut.points.into_iter().map(place).collect();
        out.halves[k] = place(cut.half);
        points
    });
    if !(rect.w > 0.0 && rect.h > 0.0) {
        return out;
    }
    // Two corners that meet are cut where they cross.
    for k in 0..4 {
        let n = (k + 1) % 4;
        let on = at[k].3;
        let (Some(&end), Some(&start)) = (runs[k].last(), runs[n].first()) else {
            continue;
        };
        if (start[0] - end[0]) * on[0] + (start[1] - end[1]) * on[1] >= 0.0 {
            continue;
        }
        if let Some(&(i, j, p)) = crossings(&runs[k], &runs[n]).last() {
            runs[k].truncate(i);
            runs[k].push(p);
            runs[n].splice(..j, [p]);
        } else if shapes[at[k].0].0 < 0.0 && shapes[at[n].0].0 < 0.0 {
            // Between them, they take all of it.
            return out;
        }
    }
    // Two across from each other that meet leave a part on either side.
    let [a, b, c, d] = &runs;
    let across = |[from, turn, to, back]: [&[Point]; 4]| {
        let met = crossings(turn, back);
        let (&(i, j, p), &(k, l, q)) = (met.first()?, met.last()?);
        let one = [from, &turn[..i], &[p], &back[j..]].concat();
        let other = [&turn[k..], to, &back[..l], &[q]].concat();
        Some(vec![one, other])
    };
    out.loops = across([a, b, c, d])
        .or_else(|| across([b, c, d, a]))
        .unwrap_or_else(|| vec![runs.concat()]);
    // What's left of a corner past the sides is cut along them.
    for points in &mut out.loops {
        for (axis, limit, less) in [(0, x0, false), (0, x1, true), (1, y0, false), (1, y1, true)] {
            *points = cut_along(points, axis, limit, less);
        }
        points.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4);
    }
    out.loops.retain(|l| l.len() > 2);
    out
}

/// Where the lines through points `a` and `b` cross, in order along `a`: after which point of each, counted from 1,
/// and the point.
fn crossings(a: &[Point], b: &[Point]) -> Vec<(usize, usize, Point)> {
    let mut out = Vec::new();
    for i in 1..a.len() {
        for j in 1..b.len() {
            if let Some(p) = crossing([a[i - 1], a[i]], [b[j - 1], b[j]]) {
                out.push((i, j, p));
            }
        }
    }
    out
}

/// Where segments `a` and `b` cross.
fn crossing(a: [Point; 2], b: [Point; 2]) -> Option<Point> {
    let (d, e) = (
        [a[1][0] - a[0][0], a[1][1] - a[0][1]],
        [b[1][0] - b[0][0], b[1][1] - b[0][1]],
    );
    let det = d[0] * e[1] - d[1] * e[0];
    if det.abs() < 1e-9 {
        return None;
    }
    let o = [b[0][0] - a[0][0], b[0][1] - a[0][1]];
    let (s, t) = ((o[0] * e[1] - o[1] * e[0]) / det, (o[0] * d[1] - o[1] * d[0]) / det);
    let on = -1e-4..=1.0 + 1e-4;
    (on.contains(&s) && on.contains(&t)).then(|| [a[0][0] + d[0] * s, a[0][1] + d[1] * s])
}

/// Polygon `points` cut to where its coordinate `axis` is no `less` than, or no more than, `limit`.
fn cut_along(points: &[Point], axis: usize, limit: f32, less: bool) -> Vec<Point> {
    let inside = |p: Point| if less { p[axis] <= limit } else { p[axis] >= limit };
    let mut out = Vec::with_capacity(points.len() + 4);
    for (i, &p) in points.iter().enumerate() {
        let next = points[(i + 1) % points.len()];
        if inside(p) {
            out.push(p);
        }
        if inside(p) != inside(next) {
            let t = (limit - p[axis]) / (next[axis] - p[axis]);
            let mut q = [p[0] + (next[0] - p[0]) * t, p[1] + (next[1] - p[1]) * t];
            q[axis] = limit;
            out.push(q);
        }
    }
    out
}

/// A corner's curve, and the point halfway along it.
struct Cut {
    points: Vec<Point>,
    half: Point,
}

/// How far a curve's points may be from it between them, in pixels.
const TOLERANCE: f32 = 0.02;

/// The curve a corner is cut along, in from its border box's corner: `u` back along the side it starts on and `v`
/// along the one it ends on. `k` is its shape, `[a, b]` how long it is along them, and it's moved in by `i` from the
/// first side and `j` from the second. `None` when nothing of the corner is cut.
fn cut(k: f32, [a, b]: [f32; 2], [i, j]: [f32; 2]) -> Option<Cut> {
    if !(a > 0.0 && b > 0.0) || k == f32::INFINITY {
        return None;
    }
    // Where the curve's control points are, from 0 for a notch's to 1 for an ellipse's and rounder: what its normals at
    // its ends come from.
    let half = CornerShape(k).half();
    let c = (half / (std::f32::consts::SQRT_2 - 1.0) - std::f32::consts::FRAC_1_SQRT_2).clamp(0.0, 1.0);
    let diff = (j - i).clamp(-b, a);
    if k <= 0.0 && (diff == -b || diff == a) {
        return None;
    }
    let (mut c0, mut c1) = (c, c);
    if diff != 0.0 {
        let root = (a * a + b * b - diff * diff).max(0.0).sqrt();
        let (nx, ny) = (a * diff + b * root, -b * diff + a * root);
        let bevel = b * ny / (b * ny + a * nx);
        c0 = if k < 0.0 {
            bevel * 2.0 * c
        } else {
            1.0 - (1.0 - bevel) * 2.0 * (1.0 - c)
        };
        c1 = 2.0 * c - c0;
    }
    let unit = |x: f32, y: f32| {
        let l = x.hypot(y);
        if l > 0.0 { [x / l, y / l] } else { [x, y] }
    };
    let (n0, n1) = (unit((1.0 - c0) * b, c0 * a), unit(c1 * b, (1.0 - c1) * a));
    let mut start = [a + n0[0] * i, n0[1] * i];
    let mut end = [n1[0] * j, b + n1[1] * j];
    let (mut miter0, mut miter1) = (start, end);
    // Grown outwards, the curve goes on along its tangents to the sides.
    if i < 0.0 {
        if n0[0].abs() > 1e-6 {
            miter0 = [start[0] - (i - start[1]) * n0[1] / n0[0], i];
        }
        if k >= 0.0 {
            start = miter0;
        }
    }
    if j < 0.0 {
        if n1[1].abs() > 1e-6 {
            miter1 = [j, end[1] - (j - end[0]) * n1[0] / n1[1]];
        }
        if k >= 0.0 {
            end = miter1;
        }
    }
    if k > 0.0 && !(start[0] > end[0] && end[1] > start[1]) {
        // The sides beside it are wider than it is.
        return None;
    }
    let steps = {
        let r = (start[0] - end[0]).abs().max((end[1] - start[1]).abs());
        ((std::f32::consts::FRAC_PI_2 * (r / (8.0 * TOLERANCE)).sqrt()).ceil()).clamp(6.0, 96.0) as usize
    };
    // From the point `from`, `x` of the way to the end and `y` to the start.
    let map = |from: Point, x: f32, y: f32| {
        [
            from[0] + (end[0] - from[0]) * x + (start[0] - from[0]) * y,
            from[1] + (end[1] - from[1]) * x + (start[1] - from[1]) * y,
        ]
    };
    let mut out = vec![miter0];
    let line = |p: Point, d: Point, q: Point, e: Point| {
        let det = d[0] * e[1] - d[1] * e[0];
        (det.abs() > 1e-9).then(|| {
            let s = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / det;
            ([p[0] + d[0] * s, p[1] + d[1] * s], s)
        })
    };
    // Ends that grew past each other are cut where they cross.
    let cross = (k < 0.0 && i < 0.0 && j < 0.0)
        .then(|| {
            let d0 = [start[0] - miter0[0], start[1] - miter0[1]];
            let d1 = [end[0] - miter1[0], end[1] - miter1[1]];
            let within = |(p, s): (Point, f32)| (0.0..=1.0).contains(&s).then_some(p);
            let one = (-j >= b)
                .then(|| line(miter0, d0, miter1, d1).and_then(within))
                .flatten();
            one.or_else(|| {
                (-i >= a)
                    .then(|| line(miter1, d1, miter0, d0).and_then(within))
                    .flatten()
            })
        })
        .flatten();
    let inner = [start[0], end[1]];
    let mut half = [0.5 * (start[0] + end[0]), 0.5 * (start[1] + end[1])];
    if let Some(p) = cross {
        half = p;
        out.push(p);
    } else if k == f32::NEG_INFINITY {
        half = inner;
        out.extend([start, inner, end]);
    } else if k > 0.0 || k <= -1.0 {
        let n = CornerShape(k).exponent();
        let from = if k < 0.0 { [end[0], start[1]] } else { inner };
        let middle = 0.5f32.powf(1.0 / n);
        half = map(from, middle, middle);
        for s in 0..=steps {
            let (sin, cos) = (std::f32::consts::FRAC_PI_2 * s as f32 / steps as f32).sin_cos();
            out.push(map(from, sin.max(0.0).powf(2.0 / n), cos.max(0.0).powf(2.0 / n)));
        }
    } else if k < 0.0 {
        let tangents = ([-n0[1], n0[0]], [-n1[1], n1[0]]);
        let from = line(start, tangents.0, end, tangents.1).map_or(start, |(p, _)| p);
        let middle = 1.0 - std::f32::consts::FRAC_1_SQRT_2;
        half = map(from, middle, middle);
        for s in 0..=steps {
            // An ellipse's quarter between the two tangents.
            let (sin, cos) = (std::f32::consts::FRAC_PI_2 * s as f32 / steps as f32).sin_cos();
            out.push(map(from, 1.0 - cos, 1.0 - sin));
        }
    } else {
        out.extend([start, end]);
    }
    out.push(miter1);
    out.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5);
    Some(Cut { points: out, half })
}

#[cfg(test)]
mod tests;
