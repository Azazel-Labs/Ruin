//! What a page draws, as shapes rather than pixels: each letter, box, border and vector path, with its element, its
//! place and its color at that moment of a transition, and the curves around it.
//!
//! For a renderer that makes something else of a page than a picture: solid letters, particles that each have a place
//! on a word, a spline to string beads on, a plotter's pen.
//!
//! ```
//! use ruin::shapes::ShapeKind;
//! use ruin::{Document, Viewport};
//!
//! let mut doc = Document::from_html("menu", r#"<button id="play">Play</button>"#);
//! doc.update(Viewport { width: 320.0, height: 200.0, auto_height: false });
//! for shape in doc.shapes().iter().filter(|s| s.kind == ShapeKind::Letter) {
//!     // Shapes with the same key have the same outline: make a letter's mesh once.
//!     let _mesh = shape.outline().solid(0.01);
//!     for contour in shape.outline().contours {
//!         for [from, _, _, to] in contour.curves() {
//!             let (_from, _to) = (shape.on_page(from), shape.on_page(to));
//!         }
//!     }
//! }
//! ```

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::document::Document;
use crate::dom::NodeId;
use crate::layout::{RRect, Rect};
use crate::paint::vector::{self, FillRule, PathStyle, Point, Seg, Transform};
use crate::paint::{Brush, Cmd, Paint, Stop, animated_tracks, edges};
use crate::style::corner;
use crate::style::values::Color;
use crate::text::{self, FontId, GlyphSource, OutlineSegment};

mod solid;
#[cfg(test)]
mod tests;

pub use solid::Solid;

/// How far along a quarter circle's tangents a cubic's middle points are.
const ROUND: f32 = 0.552_284_8;

/// What a [`Shape`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    /// A letter, or any other character with an outline. Its units are ems, with y up, from its place on the baseline.
    Letter,
    /// A box's background, an underline, a caret. Its units are CSS pixels, from its top left corner.
    Box,
    /// The ring between a box and its padding, in the same units: solid, also where it's drawn dashed.
    Border,
    /// A vector path: an svg's or a Lottie animation's. Its units are the path's own.
    Path,
}

/// Something a page drew: one of [`Document::shapes`].
#[derive(Clone, Debug)]
pub struct Shape {
    /// The element it's of.
    pub element: NodeId,
    pub kind: ShapeKind,
    /// Shapes with the same key have the same [`Shape::outline`], for as long as the document lives.
    pub key: u64,
    /// From its outline's units to the page's CSS pixels: a, b, c, d, e and f, as CSS' `matrix()` has them.
    pub to_page: Transform,
    /// Its color now, sRGB-encoded with straight alpha, the opacity of what it's in included. One with a gradient has the
    /// average of its stops.
    pub color: Color,
    /// The part of the page that it shows in, in CSS pixels, when something it's in cuts it off (a list that scrolls):
    /// the smallest rectangle around that.
    pub clip: Option<Rect>,
    curves: Curves,
    /// The width of the line drawn along the curves, in their own units; 0 when they're filled.
    stroke: f32,
}

#[derive(Clone, Debug)]
enum Curves {
    Letter(text::Outline, FontId, u32),
    Box(RRect),
    /// The ring between a box and itself inset by these widths: top, right, bottom and left.
    Ring(RRect, [f32; 4]),
    Path(Arc<vector::Path>, FillRule),
}

/// The curves around a [`Shape`], in its own units ([`ShapeKind`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub contours: Vec<Contour>,
    /// The width of the line drawn along them, or 0 when they're filled.
    pub stroke: f32,
    /// Which points are inside, when they're filled: those they wind around, or by [`FillRule::EvenOdd`] those they wind
    /// around an odd number of times.
    pub rule: FillRule,
}

/// One of an [`Outline`]'s lines: cubic curves, end to end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contour {
    /// Where it starts, then for each curve its two middle points and its end.
    pub points: Vec<Point>,
    /// Whether it ends where it starts. What's filled is as good as closed.
    pub closed: bool,
}

impl Contour {
    /// Its curves: each one's start, its two middle points and its end. A straight line has its middle points on it, a
    /// third of the way from each end.
    pub fn curves(&self) -> impl Iterator<Item = [Point; 4]> + '_ {
        self.points.windows(4).step_by(3).map(|p| [p[0], p[1], p[2], p[3]])
    }
}

impl Shape {
    /// Where a point of its outline is on the page, in CSS pixels.
    pub fn on_page(&self, point: Point) -> Point {
        vector::apply(&self.to_page, point)
    }

    /// The curves around it. Most frames change no shape's: keep what you make of one by its [`key`](Shape::key).
    pub fn outline(&self) -> Outline {
        let mut pen = Pen::default();
        let mut rule = FillRule::NonZero;
        match &self.curves {
            Curves::Letter(contours, ..) => contours.iter().for_each(|c| pen.letter(c)),
            Curves::Box(b) => pen.rounded(b, false),
            Curves::Ring(outer, widths) => {
                pen.rounded(outer, false);
                let hole = outer.inset(*widths);
                if hole.rect.w > 0.0 && hole.rect.h > 0.0 {
                    pen.rounded(&hole, true);
                }
            }
            Curves::Path(path, by) => {
                rule = *by;
                pen.path(path);
            }
        }
        pen.end(false);
        Outline {
            contours: pen.contours,
            stroke: self.stroke,
            rule,
        }
    }

    /// Whether any of it can show in its clip: its curves' middle points count too, so this may say yes to one just
    /// outside.
    fn shows(&self) -> bool {
        let Some(clip) = self.clip else { return true };
        if clip.w <= 0.0 || clip.h <= 0.0 {
            return false;
        }
        let Some([x0, y0, x1, y1]) = self.curves.bounds() else {
            return false;
        };
        let half = self.stroke / 2.0;
        let [x0, y0, x1, y1] = vector::bounds(&self.to_page, [x0 - half, y0 - half, x1 + half, y1 + half]);
        x0 < clip.right() && x1 > clip.x && y0 < clip.bottom() && y1 > clip.y
    }
}

impl Curves {
    fn key(&self, stroke: f32) -> u64 {
        // A letter and a box with the same numbers differ by the first of these.
        let mut h = DefaultHasher::new();
        std::mem::discriminant(self).hash(&mut h);
        stroke.to_bits().hash(&mut h);
        let boxed = |b: &RRect, h: &mut DefaultHasher| {
            for v in [b.rect.w, b.rect.h].iter().chain(&b.radii) {
                v.to_bits().hash(h);
            }
        };
        match self {
            Curves::Letter(_, font, glyph) => (font, glyph).hash(&mut h),
            Curves::Box(b) => boxed(b, &mut h),
            Curves::Ring(b, widths) => {
                boxed(b, &mut h);
                widths.map(f32::to_bits).hash(&mut h);
            }
            Curves::Path(p, rule) => (p.key(), *rule as u8).hash(&mut h),
        }
        h.finish()
    }

    /// Where its points are, in its own units: x0, y0, x1, y1.
    fn bounds(&self) -> Option<[f32; 4]> {
        match self {
            Curves::Box(b) | Curves::Ring(b, _) => Some([0.0, 0.0, b.rect.w, b.rect.h]),
            Curves::Path(p, _) => edges::path_bounds(p),
            Curves::Letter(contours, ..) => {
                let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                for s in contours.iter().flatten() {
                    let points: &[Point] = match s {
                        OutlineSegment::Line(p) => p,
                        OutlineSegment::Quad(p) => p,
                        OutlineSegment::Cubic(p) => p,
                    };
                    for p in points {
                        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
                    }
                }
                (b[0] <= b[2]).then_some(b)
            }
        }
    }
}

/// A mask that's open while [`Document::shapes`] goes through the commands.
struct Mask {
    /// The first shape in it, and of what it masks once that has begun.
    from: usize,
    content: Option<usize>,
}

impl Document {
    /// What the page drew in its last [`update`](Document::update), from the first drawn to the last, as it is at this
    /// moment of its transitions and animations: empty before the first. It reads the frame and changes nothing.
    ///
    /// Text whose background shows through it (`background-clip: text`) is letters in that background's color. Shadows,
    /// blurred text, pictures and emoji, effects and what's drawn in perspective aren't among them, and a `filter` or a
    /// `mask` doesn't change what is.
    pub fn shapes(&mut self) -> Vec<Shape> {
        profiling::scope!("ruin shapes");
        let owners = self.command_owners();
        let mut out: Vec<Shape> = Vec::new();
        let Some((frame, engine)) = self.current_with_engine() else {
            return out;
        };
        let list = &frame.display_list;
        let mut places = vec![vector::IDENTITY];
        let mut fades = vec![1.0f32];
        let mut clips: Vec<Option<Rect>> = vec![None];
        let mut masks: Vec<Mask> = Vec::new();
        let mut perspective = 0u32;
        for (i, cmd) in list.cmds.iter().enumerate() {
            let from = list.animated.partition_point(|&(c, _)| (c as usize) < i);
            let tied = list.animated[from..].partition_point(|&(c, _)| c as usize == i);
            let now =
                (tied > 0).then(|| animated_tracks(cmd, &list.tracks, &list.animated[from..from + tied], list.time));
            let cmd = now.as_ref().unwrap_or(cmd);
            let place = *places.last().unwrap_or(&vector::IDENTITY);
            let fade = *fades.last().unwrap_or(&1.0);
            let clip = *clips.last().unwrap_or(&None);
            let element = owners.get(i).copied().flatten();
            let mut add = |curves: Curves, kind, stroke, to_page: Transform, color: Color| {
                let color = Color::rgba(color.r, color.g, color.b, color.a * fade);
                let (Some(element), true) = (element, perspective == 0 && color.a > 0.0) else {
                    return;
                };
                let shape = Shape {
                    element,
                    kind,
                    key: curves.key(stroke),
                    to_page,
                    color,
                    clip,
                    curves,
                    stroke,
                };
                if shape.shows() {
                    out.push(shape);
                }
            };
            match cmd {
                Cmd::PushTransform(t) => places.push(vector::concat(&place, t)),
                Cmd::PopTransform => drop(places.pop()),
                Cmd::PushProjection(_) => perspective += 1,
                Cmd::PopProjection => perspective = perspective.saturating_sub(1),
                Cmd::PushOpacity { opacity } | Cmd::PushLayer { opacity, .. } => fades.push(fade * opacity),
                Cmd::PopOpacity | Cmd::PopLayer => drop(fades.pop()),
                Cmd::PushClip(b) => {
                    let r = b.rect;
                    clips.push(Some(cut(clip, &place, [r.x, r.y, r.right(), r.bottom()])));
                }
                Cmd::PushClipPath(c) => {
                    let to = vector::concat(&place, &c.transform);
                    let around = c.parts.iter().filter_map(|p| edges::bounds_through(&p.path, &to));
                    let around = around.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
                    clips.push(Some(cut(clip, &vector::IDENTITY, around.unwrap_or_default())));
                }
                Cmd::PopClip => drop(clips.pop()),
                Cmd::PushMask { .. } => masks.push(Mask {
                    from: out.len(),
                    content: None,
                }),
                Cmd::MaskContent => {
                    if let Some(m) = masks.last_mut() {
                        m.content = Some(out.len());
                    }
                }
                Cmd::PopMask => {
                    if let Some(m) = masks.pop() {
                        unmask(&mut out, m);
                    }
                }
                Cmd::Glyphs {
                    font,
                    size,
                    color,
                    skew,
                    blur,
                    stroke,
                    origin,
                    glyphs,
                    ..
                } if *blur == 0.0 && *size > 0.0 && !engine.has_color(*font) => {
                    for g in list.run(*glyphs) {
                        let outline = engine.outline(*font, g.glyph);
                        if outline.is_empty() {
                            continue;
                        }
                        // Ems with y up to pixels with y down, leaning by the skew.
                        let em = [*size, 0.0, size * skew, -size, origin[0] + g.x, origin[1] + g.y];
                        let curves = Curves::Letter(outline, *font, g.glyph);
                        add(
                            curves,
                            ShapeKind::Letter,
                            stroke / size,
                            vector::concat(&place, &em),
                            *color,
                        );
                    }
                }
                Cmd::Fill { shape, paint, .. } => {
                    let color = match paint {
                        Paint::Solid(c) => *c,
                        Paint::Linear { stops, .. } | Paint::Radial { stops, .. } | Paint::Conic { stops, .. } => {
                            average(stops)
                        }
                    };
                    let (own, at) = at_zero(*shape);
                    add(
                        Curves::Box(own),
                        ShapeKind::Box,
                        0.0,
                        vector::concat(&place, &at),
                        color,
                    );
                }
                Cmd::Border {
                    outer, widths, colors, ..
                } => {
                    if let Some(side) = widths.iter().position(|&w| w > 0.0) {
                        let [r, g, b, a] = colors[side].0.to_le_bytes().map(|v| f32::from(v) / 255.0);
                        let (own, at) = at_zero(*outer);
                        let to = vector::concat(&place, &at);
                        let color = Color::rgba(r, g, b, a);
                        add(Curves::Ring(own, *widths), ShapeKind::Border, 0.0, to, color);
                    }
                }
                Cmd::Path {
                    path,
                    transform,
                    style,
                    brush,
                } => {
                    let color = match brush {
                        Brush::Solid(c) => *c,
                        Brush::Gradient(g) => average(&g.stops),
                    };
                    let (width, rule) = match style {
                        PathStyle::Fill(rule) => (0.0, *rule),
                        PathStyle::Stroke(s) => (s.width, FillRule::NonZero),
                    };
                    let to = vector::concat(&place, transform);
                    add(Curves::Path(path.clone(), rule), ShapeKind::Path, width, to, color);
                }
                _ => {}
            }
        }
        out
    }
}

/// Ends a mask: nothing in it is drawn itself. But letters that boxes show through (`background-clip: text`) are what's
/// seen, in the boxes' color.
fn unmask(out: &mut Vec<Shape>, mask: Mask) {
    let content = mask.content.unwrap_or(out.len());
    let letters = content > mask.from && out[mask.from..content].iter().all(|s| s.kind == ShapeKind::Letter);
    let boxes = out[content..].iter().all(|s| s.kind == ShapeKind::Box);
    if letters && boxes {
        let color = out[content..]
            .iter()
            .fold(Color::TRANSPARENT, |under, s| over(s.color, under));
        out.truncate(content);
        if color.a <= 0.0 {
            out.truncate(mask.from);
        }
        for s in &mut out[mask.from..] {
            s.color = color;
        }
    } else {
        out.drain(mask.from..content);
    }
}

/// `top` over `under`, straight alpha.
fn over(top: Color, under: Color) -> Color {
    let rest = under.a * (1.0 - top.a);
    let a = top.a + rest;
    if a <= 0.0 {
        return Color::TRANSPARENT;
    }
    let mix = |t: f32, u: f32| (t * top.a + u * rest) / a;
    Color::rgba(mix(top.r, under.r), mix(top.g, under.g), mix(top.b, under.b), a)
}

/// The average of a gradient's stops, each weighing as much as it's opaque.
fn average(stops: &[Stop]) -> Color {
    let n = stops.len().max(1) as f32;
    let a: f32 = stops.iter().map(|s| s.color.a).sum();
    if a <= 0.0 {
        return Color::TRANSPARENT;
    }
    let of = |part: fn(&Color) -> f32| stops.iter().map(|s| part(&s.color) * s.color.a).sum::<f32>() / a;
    Color::rgba(of(|c| c.r), of(|c| c.g), of(|c| c.b), a / n)
}

/// What's left of `clip` inside `r` (x0, y0, x1, y1) through `place`.
fn cut(clip: Option<Rect>, place: &Transform, r: [f32; 4]) -> Rect {
    let [mut x0, mut y0, mut x1, mut y1] = vector::bounds(place, r);
    if let Some(c) = clip {
        (x0, y0, x1, y1) = (x0.max(c.x), y0.max(c.y), x1.min(c.right()), y1.min(c.bottom()));
    }
    Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
}

/// `shape` moved to the origin, and what moves it back: the same box anywhere has the same outline.
fn at_zero(shape: RRect) -> (RRect, Transform) {
    let r = shape.rect;
    let own = RRect::new(Rect::new(0.0, 0.0, r.w, r.h), shape.radii);
    (own, [1.0, 0.0, 0.0, 1.0, r.x, r.y])
}

/// Draws an [`Outline`]'s contours, all of cubic curves.
#[derive(Default)]
struct Pen {
    contours: Vec<Contour>,
    open: Option<Contour>,
    at: Point,
}

impl Pen {
    fn move_to(&mut self, p: Point) {
        self.end(false);
        self.open = Some(Contour {
            points: vec![p],
            closed: false,
        });
        self.at = p;
    }

    fn cubic(&mut self, a: Point, b: Point, to: Point) {
        if let Some(open) = &mut self.open {
            open.points.extend([a, b, to]);
            self.at = to;
        }
    }

    fn line(&mut self, to: Point) {
        let from = self.at;
        let part = |t: f32| [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t];
        if from != to {
            self.cubic(part(1.0 / 3.0), part(2.0 / 3.0), to);
        }
    }

    fn quad(&mut self, c: Point, to: Point) {
        let from = self.at;
        let toward = |p: Point| [p[0] + (c[0] - p[0]) * 2.0 / 3.0, p[1] + (c[1] - p[1]) * 2.0 / 3.0];
        self.cubic(toward(from), toward(to), to);
    }

    fn end(&mut self, closed: bool) {
        if closed && let Some(open) = &self.open {
            self.line(open.points[0]);
        }
        if let Some(mut done) = self.open.take()
            && done.points.len() > 1
        {
            done.closed = closed;
            self.contours.push(done);
        }
    }

    fn letter(&mut self, contour: &[OutlineSegment]) {
        for (i, s) in contour.iter().enumerate() {
            if i == 0 {
                self.move_to(match s {
                    OutlineSegment::Line(p) => p[0],
                    OutlineSegment::Quad(p) => p[0],
                    OutlineSegment::Cubic(p) => p[0],
                });
            }
            match *s {
                OutlineSegment::Line([_, b]) => self.line(b),
                OutlineSegment::Quad([_, c, b]) => self.quad(c, b),
                OutlineSegment::Cubic([_, c, d, b]) => self.cubic(c, d, b),
            }
        }
        self.end(true);
    }

    fn rounded(&mut self, b: &RRect, hole: bool) {
        let r = b.rect;
        // A circle's corner is held to half the box, and an ellipse's to all of it, as renderers do.
        let most = r.w.min(r.h) / 2.0;
        let [tl, tr, br, bl] = b.radii.map(|v| {
            if v >= 0.0 {
                [v.min(most); 2]
            } else {
                let [x, y] = corner::radii(v);
                [x.min(r.w), y.min(r.h)]
            }
        });
        let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
        let k = 1.0 - ROUND;
        // Each corner: where it starts, its two middle points, and where it ends.
        let corners: [[Point; 4]; 4] = [
            [
                [x1 - tr[0], y0],
                [x1 - tr[0] * k, y0],
                [x1, y0 + tr[1] * k],
                [x1, y0 + tr[1]],
            ],
            [
                [x1, y1 - br[1]],
                [x1, y1 - br[1] * k],
                [x1 - br[0] * k, y1],
                [x1 - br[0], y1],
            ],
            [
                [x0 + bl[0], y1],
                [x0 + bl[0] * k, y1],
                [x0, y1 - bl[1] * k],
                [x0, y1 - bl[1]],
            ],
            [
                [x0, y0 + tl[1]],
                [x0, y0 + tl[1] * k],
                [x0 + tl[0] * k, y0],
                [x0 + tl[0], y0],
            ],
        ];
        self.move_to(corners[3][3]);
        for i in 0..4 {
            // A hole goes around the other way.
            let [a, c, d, b] = match hole {
                false => corners[i],
                true => {
                    let [b, d, c, a] = corners[3 - i];
                    [a, c, d, b]
                }
            };
            self.line(a);
            if a != b {
                self.cubic(c, d, b);
            }
        }
        self.end(true);
    }

    fn path(&mut self, path: &vector::Path) {
        let mut start = [0.0; 2];
        for s in path.segs() {
            // What comes after a close starts where the closed one did.
            if self.open.is_none() && !matches!(s, Seg::Move(_) | Seg::Close) {
                self.move_to(start);
            }
            match *s {
                Seg::Move(p) => {
                    start = p;
                    self.move_to(p);
                }
                Seg::Line(p) => self.line(p),
                Seg::Quad(c, p) => self.quad(c, p),
                Seg::Cubic(c, d, p) => self.cubic(c, d, p),
                Seg::Close => self.end(true),
            }
        }
    }
}
