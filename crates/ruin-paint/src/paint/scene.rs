//! 3D scenes. A box with `transform-style: preserve-3d` (that nothing flattens, see
//! [`ComputedStyle::preserves_3d`]) keeps the boxes it holds in one 3D space with it, rather than drawing them
//! flat on its own plane: each is a plane of the scene, through its own transform and those of the planes holding
//! it. The scene's planes are drawn in the order they're seen, back to front, from a tree that splits the space
//! along their planes: where two cross, one is cut in two along the other and its pieces are drawn either side
//! of it. A piece is drawn through its plane's projection like any box seen in perspective, inside a clip
//! ([`ExactShape::Cut`]) where it was cut, antialiased where the planes cross and by whole pixels elsewhere (see
//! [`SceneCut`]); the renderers know nothing of 3D.
//!
//! Sorting happens in the projected space, after each plane's perspective: there the viewer looks straight down
//! z from z = +∞, so what's nearer has a larger z. Points behind the eye (w ≤ 0) are cut away before anything is
//! sorted, so a plane passing beside the viewer sorts by what of it is seen.

use super::*;
use crate::style::computed::BackfaceVisibility;
use crate::style::transform3d::{self as t3, M4};
use crate::style::transition::AnimatedValue;
use ruin_css::sort::Sort as _;

/// A box drawn as one plane of a 3D scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ScenePlane {
    /// Its box, in the layout's boxes.
    pub i: u32,
    /// What its plane is drawn through, in page pixels: its own transform after those of the planes holding it,
    /// each seen through its holder's perspective.
    pub m: M4,
    /// Whether it carries the scene on (`preserve-3d`): the boxes it holds are planes of their own, not drawn
    /// on it.
    pub extends: bool,
    /// Whether any of it shows: not turned away with `backface-visibility: hidden`, not seen edge on, and not
    /// wholly behind the eye.
    pub shown: bool,
    /// What it draws on its plane, page pixels `[x0, y0, x1, y1]`: its box, and for a plane that doesn't carry
    /// the scene on, what it holds.
    pub extent: [f32; 4],
    /// Whether it draws nothing of its own: it carries the scene on, with no background, border, shadow,
    /// outline, text or content. It's sorted with the rest, but nothing is cut along it (a cube's own box, through
    /// its middle, cuts none of its faces).
    pub hollow: bool,
}

/// One piece of a plane, as it's drawn: the plane, and the lines it was cut along.
#[derive(Clone, Debug, PartialEq)]
pub struct ScenePiece {
    pub plane: u32,
    pub cuts: Vec<SceneCut>,
}

/// A line a plane was cut along, in the plane's own coordinates (page pixels on its plane): `[a, b, c]` keeping
/// what has `a x + b y + c >= 0`, and how the piece's clip covers the pixels along it. Where the plane it was cut
/// along draws, the line is where the two cross and is drawn smooth: the piece drawn first takes any pixel the line
/// touches ([`CutEdge::Grown`]), the piece drawn after antialiases its edge over it ([`CutEdge::Smooth`]). Past
/// where it draws, both pieces take pixels by their centers ([`CutEdge::Whole`]), meeting with no seam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneCut {
    pub line: [f64; 3],
    pub edge: CutEdge,
}

/// A 3D scene: its planes, in the order the boxes are, and the pieces they're drawn in, back to front.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub planes: Vec<ScenePlane>,
    pub pieces: Vec<ScenePiece>,
}

/// How far from another's plane, in projected pixels, a point is taken to be on it.
const ON_PLANE: f64 = 1.0 / 32.0;

/// The pieces a scene may be cut into: past this, planes that cross are sorted as wholes by where most of them is.
const MAX_PIECES: usize = 2048;

/// How far past what its plane draws a cut's clip reaches, in pixels: room for shadows and outlines, as the clip's
/// own sides aren't antialiased.
const CUT_MARGIN: f32 = 512.0;

/// How far from the page's origin a cut's clip reaches at most, in pixels.
const CUT_LIMIT: f32 = 65536.0;

/// The lines one part of a cut's clip takes: with its four sides, the most edges an exact polygon has.
const CUT_LINES: usize = cpu::MAX_EXACT_EDGES - 4;

/// Box `node`'s own matrix in a 3D scene, in page pixels: its transform about its `transform-origin` (a running
/// transition's value in its place, and the host's translate before it), seen through its holder's perspective.
/// The identity for a box with no transform whose holder has no perspective.
pub fn scene_matrix(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    node: NodeId,
) -> M4 {
    let (Some(style), Some(b)) = (styles.get(node), layout.box_of(node)) else {
        return t3::IDENTITY;
    };
    let rect = transform_rect(style, b);
    let ctx = style.length_ctx(styles.root, viewport);
    let translate = media.translate(node, rect.w, rect.h);
    let eye = holder_eye(
        tree,
        styles,
        layout,
        viewport,
        node,
        (0.0, 0.0),
        DrawnIn::when(media.in_world),
    );
    let motion = motion_transform(tree, styles, layout, viewport, media, node);
    if let Some(k) = media.track(node, Animatable::Transform)
        && let AnimatedValue::Transform(v) = media.tracks[k].at(media.time)
    {
        let pivot = transform_pivot(style, rect, &ctx, translate);
        let fns = with_motion4(&v.matrix4(), motion);
        let m = crate::style::transition::placed(pivot, eye.unwrap_or_default(), &fns);
        if m.iter().all(|v| v.is_finite()) {
            return m;
        }
    }
    if let Some(m) = box_matrix4(style, rect, &ctx, translate, eye, motion) {
        return m;
    }
    // Seen through the eye with no 3D function of its own too: what it holds may stand off it.
    let own = element_transform(style, rect, &ctx, translate, motion).map_or(t3::IDENTITY, |t| t3::from_2d(&t));
    crate::style::transition::placed([0.0; 4], eye.unwrap_or_default(), &own)
}

/// The 3D scene box `root` starts (one whose style [preserves 3D](ComputedStyle::preserves_3d)), in page pixels.
pub fn scene(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    root: usize,
) -> Scene {
    sort_scene(tree, styles, layout, viewport, media, root, &|_, _| true)
}

/// [`scene`], a plane whose style draws nothing taken to be [hollow](ScenePlane::hollow) only when `may_be_hollow`
/// says so too (it isn't drawn by its kind, and nothing animates it).
pub(crate) fn sort_scene(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    root: usize,
    may_be_hollow: &dyn Fn(NodeId, &ComputedStyle) -> bool,
) -> Scene {
    let mut planes = Vec::new();
    let from = Collect {
        tree,
        styles,
        layout,
        viewport,
        media,
        may_be_hollow,
    };
    from.collect(root, None, &mut planes);
    let mut polys = Vec::with_capacity(planes.len());
    for (k, p) in planes.iter_mut().enumerate() {
        let poly = seen(p);
        p.shown = poly.is_some();
        if let Some(points) = poly {
            polys.push(Poly {
                plane: k as u32,
                points,
                cuts: Vec::new(),
            });
        }
    }
    let mut pieces = Vec::with_capacity(polys.len());
    let mut budget = MAX_PIECES.saturating_sub(polys.len());
    order(&planes, polys, &mut pieces, &mut budget);
    Scene { planes, pieces }
}

/// What [`sort_scene`] collects a scene's planes from.
struct Collect<'a> {
    tree: &'a Tree,
    styles: &'a Styles,
    layout: &'a LayoutResult,
    viewport: (f32, f32),
    media: &'a Media,
    may_be_hollow: &'a dyn Fn(NodeId, &ComputedStyle) -> bool,
}

impl Collect<'_> {
    /// Adds box `i` and, when it carries the scene on, the planes it holds to `out`, `held` the matrix of the
    /// plane holding it.
    fn collect(&self, i: usize, held: Option<&M4>, out: &mut Vec<ScenePlane>) {
        let Collect {
            tree,
            styles,
            layout,
            viewport,
            media,
            ..
        } = *self;
        let b = &layout.boxes[i];
        let Some(style) = styles.get(b.node) else {
            return;
        };
        let own = scene_matrix(tree, styles, layout, viewport, media, b.node);
        let m = held.map_or(own, |h| t3::mul(h, &own));
        let extends = held.is_none() || style.preserves_3d();
        let r = b.rect;
        let mut extent = [r.x, r.y, r.right(), r.bottom()];
        let mut add = |r: Rect| {
            extent = [
                extent[0].min(r.x),
                extent[1].min(r.y),
                extent[2].max(r.right()),
                extent[3].max(r.bottom()),
            ]
        };
        let mut texts = false;
        if extends {
            for &item in layout.children(b) {
                if let Item::Text(t) = item {
                    add(layout.texts[t].rect);
                    texts = true;
                }
            }
        } else {
            reach(layout, b, &mut add);
        }
        let hidden = style.backface_visibility == BackfaceVisibility::Hidden && t3::back_facing(&m);
        let hollow = extends
            && !texts
            && !span_decorated(style)
            && style.effect.is_none()
            && style.backdrop_filter.is_empty()
            && !media.playing.contains_key(&b.node)
            && !media.images.contains_key(&b.node)
            && !media.views.contains_key(&b.node)
            && (self.may_be_hollow)(b.node, style);
        out.push(ScenePlane {
            i: i as u32,
            m,
            extends,
            shown: !hidden,
            extent,
            hollow,
        });
        if extends {
            for &item in layout.children(b) {
                if let Item::Box(c) = item {
                    self.collect(c, Some(&m), out);
                }
            }
        }
    }
}

/// Adds the boxes and texts box `b` holds, at any depth, to `add`.
fn reach(layout: &LayoutResult, b: &BoxLayout, add: &mut impl FnMut(Rect)) {
    for &item in layout.children(b) {
        match item {
            Item::Text(t) => add(layout.texts[t].rect),
            Item::Box(c) => {
                let c = &layout.boxes[c];
                add(c.rect);
                reach(layout, c, add);
            }
        }
    }
}

/// A plane's matrix in f64.
fn wide(m: &M4) -> [f64; 16] {
    m.map(f64::from)
}

/// Where point (`u`, `v`) of a plane lands through its matrix, homogeneous.
fn lift(m: &[f64; 16], u: f64, v: f64) -> [f64; 4] {
    [
        m[0] * u + m[4] * v + m[12],
        m[1] * u + m[5] * v + m[13],
        m[2] * u + m[6] * v + m[14],
        m[3] * u + m[7] * v + m[15],
    ]
}

fn dot4(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// The plane `m` takes z = 0 to, in the projected space: `[a, b, c, d]` with a x + b y + c z + d = 0 there, and
/// (a, b, c) of length 1, so it gives distances. `None` for a matrix that takes it to no plane (it's seen edge on
/// from everywhere, or flattened).
fn plane_of(m: &[f64; 16]) -> Option<[f64; 4]> {
    // Orthogonal to the images of the plane's x and y directions and of its origin: their 4D cross product.
    let (a, b, c) = (
        [m[0], m[1], m[2], m[3]],
        [m[4], m[5], m[6], m[7]],
        [m[12], m[13], m[14], m[15]],
    );
    let minor = |skip: usize| {
        let col: Vec<usize> = (0..4).filter(|&k| k != skip).collect();
        let e = |r: &[f64; 4], k: usize| r[col[k]];
        e(&a, 0) * (e(&b, 1) * e(&c, 2) - e(&b, 2) * e(&c, 1)) - e(&a, 1) * (e(&b, 0) * e(&c, 2) - e(&b, 2) * e(&c, 0))
            + e(&a, 2) * (e(&b, 0) * e(&c, 1) - e(&b, 1) * e(&c, 0))
    };
    let p = [minor(0), -minor(1), minor(2), -minor(3)];
    let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    (n > 1e-12 && n.is_finite()).then(|| p.map(|v| v / n))
}

/// What of plane `p` is seen: its extent, in its own coordinates, less what's at or behind the eye. `None` when
/// none of it is, or it's seen edge on (or isn't shown at all).
fn seen(p: &ScenePlane) -> Option<Vec<[f64; 2]>> {
    if !p.shown {
        return None;
    }
    let m = wide(&p.m);
    let [x0, y0, x1, y1] = p.extent.map(f64::from);
    let rect = vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    // In front of the eye: w = m[3] u + m[7] v + m[15] above the near limit.
    let near = f64::from(vector::NEAR_W);
    let line = [m[3], m[7], m[15] - near];
    let (points, _) = split(&rect, |q| line[0] * q[0] + line[1] * q[1] + line[2], 0.0);
    if points.len() < 3 {
        return None;
    }
    // Seen edge on: what it covers on the page has no area.
    let page: Vec<[f64; 2]> = points
        .iter()
        .map(|q| {
            let h = lift(&m, q[0], q[1]);
            [h[0] / h[3], h[1] / h[3]]
        })
        .collect();
    let area: f64 = (0..page.len())
        .map(|k| {
            let (a, b) = (page[k], page[(k + 1) % page.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let (lo, hi) = page
        .iter()
        .fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), q| {
            ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])])
        });
    let across = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    (area.abs() > 1e-3 * across && plane_of(&m).is_some()).then_some(points)
}

/// Polygon `points` cut along the line where `f` (linear) is 0, as its pieces where `f` is at least `-tol` and at
/// most `tol`, points within `tol` of the line in both. A piece is empty when nothing of the polygon is on its
/// side.
fn split(points: &[[f64; 2]], f: impl Fn([f64; 2]) -> f64, tol: f64) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    split_by(points, &f, &f, tol)
}

/// [`split`], deciding which side a point is on by `side` (a distance) and finding where an edge crosses by `f`,
/// linear, with the same sign.
fn split_by(
    points: &[[f64; 2]],
    f: &impl Fn([f64; 2]) -> f64,
    side: impl Fn([f64; 2]) -> f64,
    tol: f64,
) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let sign = |d: f64| {
        if d > tol {
            1
        } else if d < -tol {
            -1
        } else {
            0
        }
    };
    let (mut front, mut back) = (Vec::new(), Vec::new());
    let n = points.len();
    for k in 0..n {
        let (a, b) = (points[k], points[(k + 1) % n]);
        let (sa, sb) = (sign(side(a)), sign(side(b)));
        if sa >= 0 {
            front.push(a);
        }
        if sa <= 0 {
            back.push(a);
        }
        if sa * sb < 0 {
            let (fa, fb) = (f(a), f(b));
            let t = fa / (fa - fb);
            let x = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            front.push(x);
            back.push(x);
        }
    }
    (front, back)
}

/// A piece of a plane being sorted: its plane, its corners in the plane's coordinates, and the lines it was cut
/// along (see [`ScenePiece`]).
struct Poly {
    plane: u32,
    points: Vec<[f64; 2]>,
    cuts: Vec<SceneCut>,
}

/// Puts `polys` in `out` back to front: split along the first's plane, what's behind it, what's on it (in the
/// boxes' order), then what's in front, or the other way round when the viewer is behind it. Splitting stops
/// when `budget` runs out: a piece that crosses the plane is then sorted to the side most of it is on.
fn order(planes: &[ScenePlane], mut polys: Vec<Poly>, out: &mut Vec<ScenePiece>, budget: &mut usize) {
    if polys.len() <= 1 {
        out.extend(polys.into_iter().map(|p| ScenePiece {
            plane: p.plane,
            cuts: p.cuts,
        }));
        return;
    }
    // Nothing is cut along a plane that draws nothing of its own: the first that draws splits the rest.
    let Some(k) = polys.iter().position(|p| !planes[p.plane as usize].hollow) else {
        out.extend(polys.into_iter().map(|p| ScenePiece {
            plane: p.plane,
            cuts: p.cuts,
        }));
        return;
    };
    let first = polys.remove(k);
    let Some(s) = plane_of(&wide(&planes[first.plane as usize].m)) else {
        out.push(ScenePiece {
            plane: first.plane,
            cuts: first.cuts,
        });
        return order(planes, polys, out, budget);
    };
    let by = &planes[first.plane as usize];
    let (mut front, mut back, mut on) = (Vec::new(), Vec::new(), vec![first]);
    for p in polys {
        let m = wide(&planes[p.plane as usize].m);
        // The splitting plane in this one's coordinates: linear, with the distance's sign where w > 0.
        let line = [
            dot4(&s, &[m[0], m[1], m[2], m[3]]),
            dot4(&s, &[m[4], m[5], m[6], m[7]]),
            dot4(&s, &[m[12], m[13], m[14], m[15]]),
        ];
        let f = |q: [f64; 2]| line[0] * q[0] + line[1] * q[1] + line[2];
        let distance = |q: [f64; 2]| f(q) / (m[3] * q[0] + m[7] * q[1] + m[15]);
        let d: Vec<f64> = p.points.iter().map(|&q| distance(q)).collect();
        let (lo, hi) = d.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| {
            (lo.min(v), hi.max(v))
        });
        if lo >= -ON_PLANE && hi <= ON_PLANE {
            on.push(p);
        } else if lo >= -ON_PLANE {
            front.push(p);
        } else if hi <= ON_PLANE {
            back.push(p);
        } else if *budget == 0 {
            if d.iter().sum::<f64>() >= 0.0 {
                front.push(p);
            } else {
                back.push(p);
            }
        } else {
            *budget -= 1;
            let (a, b) = split_by(&p.points, &f, distance, ON_PLANE);
            // Where the splitting plane draws across this one, the piece drawn first reaches under the other's
            // smooth edge; past it, both cut by whole pixels.
            let (first_drawn, last_drawn) = if crosses_drawn(by, &m, &a, &b) {
                (CutEdge::Grown, CutEdge::Smooth)
            } else {
                (CutEdge::Whole, CutEdge::Whole)
            };
            let (front_edge, back_edge) = if s[2] >= 0.0 {
                (last_drawn, first_drawn)
            } else {
                (first_drawn, last_drawn)
            };
            let cut = |points: Vec<[f64; 2]>, line: [f64; 3], edge: CutEdge| Poly {
                plane: p.plane,
                points,
                cuts: p.cuts.iter().copied().chain([SceneCut { line, edge }]).collect(),
            };
            let (fa, fb) = (cut(a, line, front_edge), cut(b, line.map(|v| -v), back_edge));
            if fa.points.len() >= 3 {
                front.push(fa);
            }
            if fb.points.len() >= 3 {
                back.push(fb);
            }
        }
    }
    on.order_by_key(|p| p.plane);
    // The viewer is at z = +∞: in front of the plane when its normal points up z.
    let (near, far) = if s[2] >= 0.0 { (front, back) } else { (back, front) };
    order(planes, far, out, budget);
    out.extend(on.into_iter().map(|p| ScenePiece {
        plane: p.plane,
        cuts: p.cuts,
    }));
    order(planes, near, out, budget);
}

/// Whether plane `by` draws anywhere along the line a plane with matrix `m` was cut along by it, a pixel's
/// reach either side: the line runs through the points pieces `front` and `back` (in that plane's coordinates)
/// share, and lies on `by`'s plane, so it's taken to `by`'s coordinates through the page.
fn crosses_drawn(by: &ScenePlane, m: &[f64; 16], front: &[[f64; 2]], back: &[[f64; 2]]) -> bool {
    let Some(inv) = invert3(&flat_rows(&by.m)) else {
        return true;
    };
    let mut ends = Vec::with_capacity(2);
    for q in front.iter().filter(|q| back.contains(q)) {
        let h = lift(m, q[0], q[1]);
        let page = [h[0] / h[3], h[1] / h[3], 1.0];
        let row = |r: usize| inv[r][0] * page[0] + inv[r][1] * page[1] + inv[r][2] * page[2];
        let w = row(2);
        if !(w > 0.0 && h[3] > 0.0) {
            return true;
        }
        ends.push([row(0) / w, row(1) / w]);
    }
    let [x0, y0, x1, y1] = by.extent.map(f64::from);
    let [x0, y0, x1, y1] = [x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0];
    // Any of the segment between the shared points inside the extent (Liang–Barsky).
    let (Some(&a), Some(&b)) = (
        ends.iter()
            .min_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal)),
        ends.iter()
            .max_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal)),
    ) else {
        return false;
    };
    let d = [b[0] - a[0], b[1] - a[1]];
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-d[0], a[0] - x0),
        (d[0], x1 - a[0]),
        (-d[1], a[1] - y0),
        (d[1], y1 - a[1]),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    t0 <= t1
}

/// Convex polygon `points` (each with how the edge from it to the next covers pixels) where line `g` is at least
/// 0, the edge along the line covering pixels as `edge` says.
fn keep_side(points: &[([f64; 2], CutEdge)], g: [f64; 3], edge: CutEdge) -> Vec<([f64; 2], CutEdge)> {
    let f = |q: [f64; 2]| g[0] * q[0] + g[1] * q[1] + g[2];
    let n = points.len();
    let mut out = Vec::with_capacity(n + 1);
    for k in 0..n {
        let ((a, e), (b, _)) = (points[k], points[(k + 1) % n]);
        let (fa, fb) = (f(a), f(b));
        let cross = || {
            let t = fa / (fa - fb);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        if fa >= 0.0 {
            out.push((a, e));
            if fb < 0.0 {
                // Leaving: along the line to where it comes back in.
                out.push((cross(), edge));
            }
        } else if fb >= 0.0 {
            // Coming back in, along the edge it crossed.
            out.push((cross(), e));
        }
    }
    out
}

/// 3×3 matrix `f`'s inverse, both by rows.
fn invert3(f: &[[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let [[a, b, c], [d, e, g], [h, i, j]] = *f;
    let co = [
        [e * j - g * i, c * i - b * j, b * g - c * e],
        [g * h - d * j, a * j - c * h, c * d - a * g],
        [d * i - e * h, b * h - a * i, a * e - b * d],
    ];
    let det = a * co[0][0] + b * co[1][0] + c * co[2][0];
    (det.abs() > 1e-300 && det.is_finite()).then(|| co.map(|r| r.map(|v| v / det)))
}

/// Matrix `m`'s map of its plane to the page, by rows: (x w, y w, w) from (u, v, 1).
fn flat_rows(m: &M4) -> [[f64; 3]; 3] {
    let m = wide(m);
    [[m[0], m[4], m[12]], [m[1], m[5], m[13]], [m[3], m[7], m[15]]]
}

impl Scene {
    /// Piece `k`'s plane's matrix as drawn in coordinates starting at `origin` on the page: what the piece's
    /// [`Cmd::PushTransform`] or [`Cmd::PushProjection`] holds, on a page `drawn_in` that.
    pub fn drawn(&self, k: usize, origin: (f32, f32), drawn_in: DrawnIn) -> Placement {
        let m = &self.planes[self.pieces[k].plane as usize].m;
        let (ox, oy) = origin;
        let m = t3::mul(&t3::mul(&t3::translate(-ox, -oy, 0.0), m), &t3::translate(ox, oy, 0.0));
        plane_placement(&m, drawn_in)
    }

    /// The clip piece `k` is drawn in where it was cut, in coordinates starting at `origin` on the page: `None`
    /// for one that wasn't. Each cut is a half-plane on the page, as the plane's projection takes it there; the
    /// clip is where they all meet, around what the plane draws.
    pub fn cut_clip(&self, k: usize, origin: (f32, f32)) -> Option<ClipPath> {
        let piece = &self.pieces[k];
        if piece.cuts.is_empty() {
            return None;
        }
        let plane = &self.planes[piece.plane as usize];
        let f = flat_rows(&plane.m);
        let inv = invert3(&f)?;
        let [x0, y0, x1, y1] = vector::projective_bounds(&t3::flatten(&plane.m), plane.extent)?;
        let (ox, oy) = (f64::from(origin.0), f64::from(origin.1));
        let edge = |v: f32, grow: f32| f64::from((v + grow).clamp(-CUT_LIMIT, CUT_LIMIT));
        let rect = [
            [edge(x0, -CUT_MARGIN), edge(y0, -CUT_MARGIN)],
            [edge(x1, CUT_MARGIN), edge(y0, -CUT_MARGIN)],
            [edge(x1, CUT_MARGIN), edge(y1, CUT_MARGIN)],
            [edge(x0, -CUT_MARGIN), edge(y1, CUT_MARGIN)],
        ];
        // On the page, line l of the plane is l F⁻¹: F⁻¹ takes a page point (x, y, 1) to (u, v, 1) / w, w > 0.
        let lines: Vec<([f64; 3], CutEdge)> = piece
            .cuts
            .iter()
            .map(|c| {
                let l = c.line;
                let g = [0, 1, 2].map(|k| l[0] * inv[0][k] + l[1] * inv[1][k] + l[2] * inv[2][k]);
                (g, c.edge)
            })
            .collect();
        let parts: Vec<ClipPart> = lines
            .chunks(CUT_LINES)
            .take(cpu::MAX_EXACT_PARTS)
            .enumerate()
            .map(|(n, chunk)| {
                // Each point with how the edge from it to the next covers pixels: the rectangle's sides by their
                // centers, each cut's as it says.
                let mut points: Vec<([f64; 2], CutEdge)> = rect.iter().map(|&q| (q, CutEdge::Whole)).collect();
                for &(g, edge) in chunk {
                    points = keep_side(&points, g, edge);
                }
                let mut edges = 0;
                let points: Vec<vector::Point> = points
                    .iter()
                    .enumerate()
                    .map(|(k, &(q, e))| {
                        edges |= e.at(k);
                        [(q[0] - ox) as f32, (q[1] - oy) as f32]
                    })
                    .collect();
                ClipPart {
                    op: if n == 0 { ClipOp::Union } else { ClipOp::Intersect },
                    ..ClipPart::exact(
                        ExactShape::Cut {
                            points: points.into(),
                            edges,
                        },
                        vector::FillRule::NonZero,
                    )
                }
            })
            .collect();
        Some(ClipPath {
            parts: parts.into(),
            transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        })
    }

    /// Page point `p` on piece `k`'s plane, in the plane's own coordinates: `None` when the piece isn't there
    /// (the point is past a cut, or behind the eye). What hit testing takes a point through.
    pub fn at(&self, k: usize, p: vector::Point) -> Option<vector::Point> {
        let piece = &self.pieces[k];
        let inv = invert3(&flat_rows(&self.planes[piece.plane as usize].m))?;
        let x = [f64::from(p[0]), f64::from(p[1]), 1.0];
        let row = |r: usize| inv[r][0] * x[0] + inv[r][1] * x[1] + inv[r][2] * x[2];
        let w = row(2);
        if w.is_nan() || w <= 0.0 {
            return None;
        }
        let (u, v) = (row(0) / w, row(1) / w);
        piece
            .cuts
            .iter()
            .all(|c| c.line[0] * u + c.line[1] * v + c.line[2] >= 0.0)
            .then_some([u as f32, v as f32])
    }
}

/// A 3D scene the list draws: the element starting it and its box, the run of commands it drew, the space it's
/// drawn in, and its planes sorted and cut, as hit testing takes them.
#[derive(Clone, Debug)]
pub(crate) struct DrawnScene {
    pub(crate) node: NodeId,
    pub(crate) i: u32,
    pub(crate) cmds: Range<u32>,
    pub(crate) space: u32,
    pub(crate) scene: Scene,
}

impl PaintIndex {
    /// The 3D scene element `node` starts, as the list draws it: its planes sorted and cut, for hit testing to take
    /// rather than sort them again. `None` when the list draws no scene it starts.
    pub fn scene_of(&self, node: NodeId) -> Option<&Scene> {
        let k = self.scenes.binary_search_by_key(&node, |s| s.node).ok()?;
        Some(&self.scenes[k].scene)
    }

    /// The scene box `i` starts, when the list draws one.
    pub(crate) fn drawn_scene(&self, i: usize) -> Option<&DrawnScene> {
        self.scenes.iter().find(|s| s.i as usize == i)
    }

    /// Whether a scene's run of commands starts or ends at `s`, other than one box `i` starts: what goes in there
    /// can't be told to be before it or after it.
    pub(crate) fn scene_at(&self, i: usize, s: u32) -> bool {
        self.scenes
            .iter()
            .any(|d| d.i as usize != i && (d.cmds.start == s || d.cmds.end == s))
    }

    /// Adds to `out` the boxes starting the outermost 3D scenes a change is in, which a patch draws again whole,
    /// sorted and cut again: those holding an element changed (or starting it), or text, and those held by an
    /// element restyled or drawn anew (not only recolored or moved).
    pub(crate) fn scenes_changed(
        &self,
        tree: &Tree,
        layout: &LayoutResult,
        changed: &Changed<'_>,
        out: &mut Vec<usize>,
    ) {
        if self.scenes.is_empty() {
            return;
        }
        let drawn = |n: NodeId| self.scenes.binary_search_by_key(&n, |s| s.node).ok();
        // A scene in a plane of another is drawn with it, copied with its pieces.
        let outermost = |n: NodeId| {
            std::iter::once(n)
                .chain(tree.ancestors(n))
                .filter_map(drawn)
                .last()
                .map(|k| self.scenes[k].i as usize)
        };
        let Changed {
            nodes,
            recolored,
            moved,
            redrawn,
            texts,
        } = *changed;
        out.extend(
            nodes
                .iter()
                .chain(recolored)
                .chain(moved)
                .chain(redrawn)
                .copied()
                .chain(texts.iter().filter_map(|&t| layout.texts.get(t).map(|t| t.owner)))
                .filter_map(outermost),
        );
        for s in &self.scenes {
            if nodes
                .iter()
                .chain(redrawn)
                .any(|&n| tree.ancestors(s.node).any(|a| a == n))
                && let Some(i) = outermost(s.node)
            {
                out.push(i);
            }
        }
        out.sort_unstable();
        out.dedup();
    }
}

impl Builder<'_> {
    /// Draws the 3D scene box `i` starts: its planes' pieces back to front, each through its plane's matrix and in
    /// the clip it was cut by. A plane's commands are made for its first piece; each later piece copies them.
    pub(crate) fn scene(&mut self, i: usize) {
        // A plane drawn by its kind (an svg, a canvas), or with something animating what it draws (its transform
        // places it), may draw what its style doesn't say.
        let keys = &self.running.keys;
        let may_be_hollow = |n: NodeId, _: &ComputedStyle| {
            let from = keys.partition_point(|&(k, _)| k < n);
            !self.draws_by_kind(n)
                && keys[from..]
                    .iter()
                    .take_while(|&&(k, _)| k == n)
                    .all(|&(_, p)| p == Animatable::Transform)
        };
        let scene = sort_scene(
            self.tree,
            self.styles,
            self.layout,
            self.viewport,
            self.media,
            i,
            &may_be_hollow,
        );
        let (held, first) = (self.plane, self.cmds.len());
        // Where each plane's commands went, for its later pieces to copy.
        let mut made: Vec<Option<(usize, usize)>> = vec![None; scene.planes.len()];
        for k in 0..scene.pieces.len() {
            let p = scene.pieces[k].plane as usize;
            // A hollow plane draws nothing: nothing of it is drawn, so the pieces around it keep their places
            // in the list whichever order it's sorted in.
            if made[p] == Some((usize::MAX, usize::MAX)) {
                continue;
            }
            let opened = self.cmds.len();
            let clip = scene.cut_clip(k, self.origin);
            let clipped = clip.is_some();
            self.cmds.extend(clip.map(Cmd::PushClipPath));
            let flat = match scene.drawn(k, self.origin, DrawnIn::when(self.media.in_world)) {
                Placement::Flat(t) => {
                    self.cmds.push(Cmd::PushTransform(t));
                    true
                }
                Placement::Projected(m) => {
                    self.cmds.push(Cmd::PushProjection(m));
                    false
                }
                Placement::Hidden => unreachable!("a piece is drawn through its plane's matrix"),
            };
            let start = self.cmds.len();
            match made[p] {
                None => {
                    let b = scene.planes[p].i as usize;
                    self.plane = Some(scene.planes[p].i);
                    self.boxed(b);
                    if scene.planes[p].hollow && self.cmds.len() == start {
                        self.cmds.truncate(opened);
                        if let Some(index) = &mut self.index {
                            index.boxes[b].shift(|_| opened as u32, |_| opened as u32);
                        }
                        made[p] = Some((usize::MAX, usize::MAX));
                        continue;
                    }
                    made[p] = Some((start, self.cmds.len()));
                }
                Some((from, to)) => {
                    self.cmds.extend_from_within(from..to);
                    if let Some(index) = &mut self.index
                        && to > from
                    {
                        index.copies.push((scene.planes[p].i, start as i64 - from as i64));
                    }
                }
            }
            self.cmds
                .push(if flat { Cmd::PopTransform } else { Cmd::PopProjection });
            if clipped {
                self.cmds.push(Cmd::PopClip);
            }
        }
        self.plane = held;
        if let Some(index) = &mut self.index {
            index.scenes.push(DrawnScene {
                node: self.layout.boxes[i].node,
                i: i as u32,
                cmds: first as u32..self.cmds.len() as u32,
                space: self.space,
                scene,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(i: u32, m: M4, extent: [f32; 4]) -> ScenePlane {
        ScenePlane {
            i,
            m,
            extends: false,
            shown: true,
            extent,
            hollow: false,
        }
    }

    fn sorted(planes: Vec<ScenePlane>) -> Scene {
        let mut planes = planes;
        let mut polys = Vec::new();
        for (k, p) in planes.iter_mut().enumerate() {
            let poly = seen(p);
            p.shown = poly.is_some();
            if let Some(points) = poly {
                polys.push(Poly {
                    plane: k as u32,
                    points,
                    cuts: Vec::new(),
                });
            }
        }
        let mut pieces = Vec::new();
        order(&planes, polys, &mut pieces, &mut MAX_PIECES.clone());
        Scene { planes, pieces }
    }

    /// Seen from 800 px in front of (100, 100).
    fn eye(m: &M4) -> M4 {
        crate::style::transition::placed([0.0; 4], [100.0, 100.0, 800.0], m)
    }

    #[test]
    fn nearer_planes_draw_later_whatever_their_order() {
        let near = plane(0, eye(&t3::translate(0.0, 0.0, 50.0)), [0.0, 0.0, 200.0, 200.0]);
        let far = plane(1, eye(&t3::translate(0.0, 0.0, -50.0)), [0.0, 0.0, 200.0, 200.0]);
        let s = sorted(vec![near, far]);
        let order: Vec<u32> = s.pieces.iter().map(|p| p.plane).collect();
        assert_eq!(order, [1, 0]);
        assert!(s.pieces.iter().all(|p| p.cuts.is_empty()));
    }

    #[test]
    fn coplanar_planes_keep_the_boxes_order() {
        let a = plane(0, eye(&t3::rotate(0.0, 1.0, 0.0, 30.0)), [0.0, 0.0, 200.0, 200.0]);
        let b = plane(1, eye(&t3::rotate(0.0, 1.0, 0.0, 30.0)), [50.0, 50.0, 100.0, 100.0]);
        let s = sorted(vec![a.clone(), b.clone()]);
        assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
        let s = sorted(vec![b, a]);
        assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn crossing_planes_are_cut_and_drawn_either_side() {
        // One flat, one turned about the vertical through the middle: each half of the flat one is on one side.
        let flat = plane(0, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0]);
        let turned = plane(
            1,
            eye(&crate::style::transition::placed(
                [100.0, 100.0, 100.0, 100.0],
                [0.0; 3],
                &t3::rotate(0.0, 1.0, 0.0, 60.0),
            )),
            [0.0, 0.0, 200.0, 200.0],
        );
        let s = sorted(vec![flat, turned]);
        assert_eq!(s.pieces.len(), 3, "{:?}", s.pieces);
        // The flat one splits the turned one: its back half, then the flat one, then its front half.
        assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [1, 0, 1]);
        assert!(s.pieces[1].cuts.is_empty());
        // The two halves meet along x = 100 on the page.
        let (back, front) = (&s.pieces[0], &s.pieces[2]);
        assert_eq!(back.cuts.len(), 1);
        let hit = |k: usize, x: f32| s.at(k, [x, 100.0]).is_some();
        assert!(hit(0, 90.0) != hit(0, 110.0));
        assert!(hit(2, 90.0) != hit(2, 110.0));
        assert!(hit(0, 90.0) != hit(2, 90.0));
        assert!(!front.cuts.is_empty());
        // Each half's clip keeps its own side.
        for k in [0, 2] {
            let clip = s.cut_clip(k, (0.0, 0.0)).expect("a cut");
            let Some(ExactShape::Cut { points, edges }) = &clip.parts[0].exact else {
                panic!("a cut");
            };
            let inside = |x: f32| cpu::cut_coverage(points, *edges, x, 100.0) > 0.5;
            assert_eq!(inside(80.0), hit(k, 80.5), "piece {k}");
            assert_eq!(inside(120.0), hit(k, 120.5), "piece {k}");
        }
    }

    #[test]
    fn nothing_is_cut_along_a_hollow_plane() {
        // As above, but the flat one draws nothing of its own: the turned one is drawn whole.
        let flat = ScenePlane {
            extends: true,
            hollow: true,
            ..plane(0, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0])
        };
        let turned = plane(
            1,
            eye(&crate::style::transition::placed(
                [100.0, 100.0, 100.0, 100.0],
                [0.0; 3],
                &t3::rotate(0.0, 1.0, 0.0, 60.0),
            )),
            [0.0, 0.0, 200.0, 200.0],
        );
        let s = sorted(vec![flat, turned.clone()]);
        assert_eq!(
            s.pieces.len(),
            3,
            "the hollow one is cut by the turned one: {:?}",
            s.pieces
        );
        assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1, 0]);
        assert!(s.pieces[1].cuts.is_empty(), "the turned one is whole");
        // Two hollow planes keep the boxes' order, cutting nothing.
        let hollow = |p: ScenePlane| ScenePlane { hollow: true, ..p };
        let s = sorted(vec![
            hollow(turned),
            hollow(plane(1, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0])),
        ]);
        assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
        assert!(s.pieces.iter().all(|p| p.cuts.is_empty()));
    }

    #[test]
    fn what_is_behind_the_eye_is_cut_away_before_sorting() {
        // Turned so its right side reaches past the eye.
        let m = eye(&crate::style::transition::placed(
            [100.0, 100.0, 100.0, 100.0],
            [0.0; 3],
            &t3::rotate(0.0, 1.0, 0.0, -80.0),
        ));
        let p = plane(0, m, [-4000.0, 0.0, 4000.0, 200.0]);
        let points = seen(&p).expect("partly seen");
        let mw = wide(&m);
        for q in &points {
            assert!(lift(&mw, q[0], q[1])[3] >= f64::from(vector::NEAR_W) - 1e-9);
        }
        // Wholly behind it: not seen.
        let behind = plane(1, eye(&t3::translate(0.0, 0.0, 900.0)), [0.0, 0.0, 200.0, 200.0]);
        assert!(seen(&behind).is_none());
    }

    #[test]
    fn planes_seen_edge_on_or_turned_away_are_dropped() {
        let edge = plane(
            0,
            crate::style::transition::placed([100.0, 100.0, 100.0, 100.0], [0.0; 3], &t3::rotate(0.0, 1.0, 0.0, 90.0)),
            [0.0, 0.0, 200.0, 200.0],
        );
        assert!(seen(&edge).is_none());
        let away = ScenePlane {
            shown: false,
            ..plane(1, t3::IDENTITY, [0.0, 0.0, 10.0, 10.0])
        };
        assert!(sorted(vec![away]).pieces.is_empty());
    }
}
