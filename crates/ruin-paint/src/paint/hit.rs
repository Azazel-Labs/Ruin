//! Hit testing what an svg draws: which of its shapes are under a point, as they're drawn. A shape is hit where
//! its fill (by its fill rule) or its stroke (its width, joins, caps and dashes) covers the point, and its clips
//! (a nested viewport, a `clip-path`, a mask) let it show; not where its fill or stroke is `none`. A box's own
//! clip path and mask leave it, and all it holds, unhit where they hide it.

use crate::layout::LayoutResult;
use crate::paint::cpu::MaskBy;
use crate::paint::index::{NO_CMD, group_origin};
use crate::paint::vector::{self, FillRule, PathStyle, Point, Polylines, Transform};
use crate::paint::{Brush, ClipPath, Cmd, DisplayList, NodeId, PaintIndex, PathGradient, RRect};
use crate::style::computed::BlendMode;
use crate::style::corner;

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

/// What's drawn at a point in one of a mask's layers, and what it comes to where it ends.
struct Layer {
    /// Premultiplied.
    acc: [f32; 4],
    end: End,
}

#[derive(Clone, Copy)]
enum End {
    /// A layer mixed with what's under it.
    Layer { opacity: f32, blend: BlendMode },
    /// What masks, and how.
    Source { luminance: bool, inverted: bool },
    /// What's masked, and how much of it shows.
    Masked(f32),
}

impl Layer {
    /// How much what masks shows.
    fn shows(&self, luminance: bool, inverted: bool) -> f32 {
        let by = if luminance { MaskBy::Luminance } else { MaskBy::Alpha };
        let v = crate::paint::cpu::mask_value(self.acc, by);
        if inverted { 1.0 - v } else { v }
    }
}

/// Premultiplied `over`, times `k`, on `under`.
fn mixed(under: [f32; 4], over: [f32; 4], k: f32, blend: BlendMode) -> [f32; 4] {
    let o = over.map(|v| v * k);
    std::array::from_fn(|i| match blend {
        BlendMode::PlusLighter => (o[i] + under[i]).min(1.0),
        BlendMode::Exclusion if i < 3 => o[i] + under[i] - 2.0 * o[i] * under[i],
        _ => o[i] + under[i] * (1.0 - o[3]),
    })
}

/// Whether the mask `cmds` open (its region's clip, then [`Cmd::PushMask`], what masks, through the matching
/// [`Cmd::MaskContent`]) lets what it masks show at `p`: whether what masks there, by its alpha or its luminance
/// and inverted or not, is more than nothing. Only the fills and paths that cover `p` are tested, through the masks in the
/// mask that join its layers; a mask that draws anything else (text, a picture) lets everything in its region show.
fn mask_shows(cmds: &[Cmd], p: Point) -> bool {
    let mut layers: Vec<Layer> = Vec::new();
    // How many filters and projections it's in, whose drawing isn't tested.
    let mut skipped = 0;
    // The clips, opacities and transforms open inside the mask, as the point is in each.
    let mut clips: Vec<bool> = Vec::new();
    let mut opacity = vec![1.0f32];
    let mut points = vec![p];
    for c in cmds {
        let q = *points.last().unwrap_or(&p);
        let faded = opacity.last().copied().unwrap_or(1.0);
        let open = |end| Layer { acc: [0.0; 4], end };
        let color = match c {
            Cmd::PushFilter(_) | Cmd::PushProjection(_) => {
                skipped += 1;
                continue;
            }
            Cmd::PopFilter | Cmd::PopProjection => {
                skipped -= 1;
                continue;
            }
            _ if skipped > 0 => continue,
            Cmd::PushClip(_) | Cmd::PushClipPath(_) if layers.is_empty() => {
                if !clip_shows(c, q) {
                    return false;
                }
                continue;
            }
            Cmd::PushClip(_) | Cmd::PushClipPath(_) => {
                clips.push(clip_shows(c, q));
                continue;
            }
            Cmd::PopClip => {
                clips.pop();
                continue;
            }
            &Cmd::PushMask { luminance, inverted } => {
                opacity.push(1.0);
                layers.push(open(End::Source { luminance, inverted }));
                continue;
            }
            Cmd::MaskContent => {
                opacity.pop();
                let Some(source) = layers.pop() else { return true };
                let End::Source { luminance, inverted } = source.end else {
                    return true;
                };
                let v = source.shows(luminance, inverted);
                if layers.is_empty() {
                    return v > 0.5 / 255.0;
                }
                layers.push(open(End::Masked(v)));
                continue;
            }
            &Cmd::PushLayer { opacity, blend } => {
                layers.push(open(End::Layer { opacity, blend }));
                continue;
            }
            Cmd::PopLayer | Cmd::PopMask => {
                let (Some(over), Some(under)) = (layers.pop(), layers.last_mut()) else {
                    return true;
                };
                let (k, blend) = match over.end {
                    End::Layer { opacity, blend } => (opacity, blend),
                    End::Masked(v) => (v, BlendMode::Normal),
                    End::Source { .. } => return true,
                };
                under.acc = mixed(under.acc, over.acc, k, blend);
                continue;
            }
            Cmd::PushOpacity { opacity: o } => {
                opacity.push(faded * o);
                continue;
            }
            Cmd::PopOpacity => {
                opacity.pop();
                continue;
            }
            Cmd::PushTransform(t) => {
                points.push(vector::invert(t).map_or([f32::NAN; 2], |inv| vector::apply(&inv, q)));
                continue;
            }
            Cmd::PopTransform => {
                points.pop();
                continue;
            }
            Cmd::Fill { shape, paint, .. } => {
                if !(rrect_contains(shape, q) && tile_covers(paint, shape.rect, q)) {
                    continue;
                }
                crate::paint::cpu::paint_color(paint, q)
            }
            Cmd::Path {
                path,
                transform,
                style,
                brush,
            } => {
                if !path_contains(path, transform, style, q) {
                    continue;
                }
                match brush {
                    Brush::Solid(c) => premultiplied(*c),
                    Brush::Gradient(g) => match g.to_unit_through(transform) {
                        Some(to_unit) => {
                            let g = PathGradient {
                                to_unit,
                                ..(**g).clone()
                            };
                            crate::paint::cpu::stops_color(&g.stops, g.t(q))
                        }
                        None => continue,
                    },
                }
            }
            _ => return true,
        };
        if clips.iter().all(|&s| s)
            && let Some(l) = layers.last_mut()
        {
            l.acc = mixed(l.acc, color, faded, BlendMode::Normal);
        }
    }
    true
}

/// Whether a fill of `shape` with `paint` reaches `q`: inside its tile on an axis it doesn't repeat on, and not
/// in a gap between copies on one it does.
fn tile_covers(paint: &crate::paint::Paint, shape: crate::paint::Rect, q: Point) -> bool {
    use crate::paint::Paint;
    let tile = match paint {
        Paint::Solid(_) => None,
        Paint::Linear { tile, .. } | Paint::Radial { tile, .. } | Paint::Conic { tile, .. } => tile.as_deref(),
    };
    tile.is_none_or(|t| t.bounds(shape).contains(q[0], q[1]) && t.gap_coverage(shape, q, [1.0, 1.0]) > 0.5)
}

fn premultiplied(c: crate::paint::Color) -> [f32; 4] {
    [c.r * c.a, c.g * c.a, c.b * c.a, c.a]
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
        let [rx, ry] = corner::radii(rad);
        let (dx, dy) = (rx - (p[0] - cx) * sx, ry - (p[1] - cy) * sy);
        !(rad != 0.0 && dx > 0.0 && dy > 0.0 && (dx / rx).powi(2) + (dy / ry).powi(2) > 1.0)
    })
}

impl PaintIndex {
    /// How far the coordinates box `i`'s decor is drawn in (its content's, with `content`) are from its layout
    /// rectangle's: those of the group it's in, a box of two or more children, which start where the group does.
    fn drawn_shift(&self, layout: &LayoutResult, i: usize, content: bool) -> (f32, f32) {
        let Some(bc) = self.boxes.get(i) else {
            return (0.0, 0.0);
        };
        let space = if content && bc.group().is_some() {
            i as u32
        } else {
            bc.space
        };
        match layout.boxes.get(space as usize) {
            Some(g) if space != NO_CMD => group_origin(g.rect),
            _ => (0.0, 0.0),
        }
    }

    /// The topmost element of svg element `node`, whose box is layout box `i`, drawn at `p` (in the coordinates
    /// it's laid out in, its layout rectangle's) of those `takes` says take the pointer: where its fill or
    /// stroke covers `p` through its clips. A shape drawn through a `use` is hit as the outermost `use`. `None`
    /// where none is, and for a box that isn't an svg. Only the shapes `takes` keeps are tested.
    pub fn svg_shape_at(
        &self,
        list: &DisplayList,
        layout: &LayoutResult,
        i: usize,
        node: NodeId,
        p: Point,
        takes: impl Fn(NodeId) -> bool,
    ) -> Option<NodeId> {
        let (Some(shapes), Some(bc)) = (self.svg_shapes.get(&node), self.boxes.get(i)) else {
            return None;
        };
        // In a group, it's drawn in the group's coordinates.
        let (dx, dy) = self.drawn_shift(layout, i, true);
        let p = [p[0] - dx, p[1] - dy];
        let content = bc.content();
        let (start, end) = (content.start as usize, (content.end as usize).min(list.cmds.len()));
        let mut clips: Vec<&Cmd> = Vec::new();
        // The masks open, each where it starts and, once a shape under it is under `p`, whether it shows there.
        let mut masks: Vec<(usize, Option<bool>)> = Vec::new();
        let cmds = list.cmds.get(start..end).unwrap_or_default();
        let mut hit = None;
        let mut next = shapes.iter().peekable();
        for (k, c) in cmds.iter().enumerate() {
            match c {
                Cmd::PushClip(_) | Cmd::PushClipPath(_) => clips.push(c),
                Cmd::PopClip => {
                    clips.pop();
                }
                Cmd::PushMask { .. } => masks.push((k, None)),
                Cmd::PopMask => {
                    masks.pop();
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
                        && masks
                            .iter_mut()
                            .all(|(at, shows)| *shows.get_or_insert_with(|| mask_shows(&cmds[*at..], p)))
                    {
                        hit = Some(owner);
                    }
                }
                _ => {}
            }
        }
        hit
    }

    /// The box around what svg element `node`, whose box is layout box `i`, draws for the elements `of` keeps: their
    /// fills and strokes, whether or not a clip or a mask hides some of them, in the coordinates the box is drawn in
    /// (its layout rectangle's). A shape drawn through a `use` is the outermost `use`'s. `None` where they draw no
    /// shape, and for a box that isn't an svg.
    pub fn svg_shapes_rect(
        &self,
        list: &DisplayList,
        layout: &LayoutResult,
        i: usize,
        node: NodeId,
        of: impl Fn(NodeId) -> bool,
    ) -> Option<crate::paint::Rect> {
        let start = self.boxes.get(i)?.content().start as usize;
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        let mut lines = Polylines::default();
        for &(at, owner) in self.svg_shapes.get(&node)? {
            let Some(Cmd::Path {
                path, transform, style, ..
            }) = list.cmds.get(start + at as usize)
            else {
                continue;
            };
            if !of(owner) {
                continue;
            }
            let reach = match style {
                PathStyle::Fill(_) => 0.0,
                PathStyle::Stroke(s) => s.width / 2.0 * vector::max_scale(transform),
            };
            lines.clear();
            vector::flatten(path, transform, &vector::IDENTITY, &mut lines);
            for p in lines.iter().flat_map(|(line, _)| line) {
                let [x, y] = vector::apply(transform, *p);
                b = [
                    b[0].min(x - reach),
                    b[1].min(y - reach),
                    b[2].max(x + reach),
                    b[3].max(y + reach),
                ];
            }
        }
        let (dx, dy) = self.drawn_shift(layout, i, true);
        (b[0] <= b[2] && b[1] <= b[3]).then(|| crate::paint::Rect::new(b[0] + dx, b[1] + dy, b[2] - b[0], b[3] - b[1]))
    }

    /// Whether box `i`'s `clip-path` and `mask` let what it draws, and what it holds, show at `p` (in the
    /// coordinates it's laid out in): where they don't, none of it is hit. True for a box with neither.
    pub fn box_shows(&self, list: &DisplayList, layout: &LayoutResult, i: usize, p: Point) -> bool {
        let Some(b) = self.boxes.get(i) else {
            return true;
        };
        if b.clip_path().is_none() && b.mask().is_none() {
            return true;
        }
        // In a group, they're drawn in the group's coordinates.
        let (dx, dy) = self.drawn_shift(layout, i, false);
        let p = [p[0] - dx, p[1] - dy];
        b.clip_path()
            .and_then(|k| list.cmds.get(k))
            .is_none_or(|c| clip_shows(c, p))
            && b.mask()
                .is_none_or(|r| mask_shows(list.cmds.get(r.start..).unwrap_or_default(), p))
    }
}
