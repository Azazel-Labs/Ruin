//! What the page draws, as shapes rather than pixels: each letter, box, border and vector path, with the element it
//! belongs to, its color now, and the curves around it. A game makes things of them: solid letters, particles that sit
//! on a word, a spline to string beads on. `URuinViewBase::GetShapes` reads this.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use ruin::layout::{RRect, Rect};
use ruin::paint::vector::{self, PathStyle, Point, Seg, Transform};
use ruin::paint::{Brush, Cmd, Paint, animated_tracks};
use ruin::style::values::Color;
use ruin::text::{FontId, Outline, OutlineSegment};
use ruin::{Document, NodeId};

/// Floats in [`Shapes::numbers`] for each shape.
pub const NUMBERS: usize = 14;

/// How far along a quarter circle's tangents a cubic's middle points are.
const ROUND: f32 = 0.552_284_8;

enum Curves {
    /// In ems, up positive.
    Letter(Outline, FontId, u32),
    Box(RRect),
    /// The ring between a box and itself inset by these widths, top, right, bottom and left.
    Ring(RRect, [f32; 4]),
    Path(Arc<vector::Path>),
}

struct Shape {
    element: usize,
    kind: u32,
    curves: Curves,
    /// The width of the line drawn along the curves, in their own units; 0 when they're filled.
    stroke: f32,
    to_page: Transform,
    color: Color,
}

/// The shapes of a frame, from the first drawn to the last.
#[derive(Default)]
pub struct Shapes {
    shapes: Vec<Shape>,
    elements: Vec<NodeId>,
}

fn solid(paint: &Paint) -> Option<Color> {
    match paint {
        Paint::Solid(c) => Some(*c),
        _ => None,
    }
}

impl Shapes {
    /// The live frame's. Shadows, images, gradient boxes and what's drawn in perspective aren't among them.
    pub fn of(doc: &mut Document) -> Shapes {
        let owners = doc.command_owners();
        let mut out = Shapes::default();
        let Some((frame, engine)) = doc.current_with_engine() else {
            return out;
        };
        let list = &frame.display_list;
        let mut places = vec![vector::IDENTITY];
        let mut fades = vec![1.0f32];
        let mut perspective = 0;
        for (i, cmd) in list.cmds.iter().enumerate() {
            let from = list.animated.partition_point(|&(c, _)| (c as usize) < i);
            let tied = list.animated[from..].partition_point(|&(c, _)| c as usize == i);
            let now = (tied > 0).then(|| animated_tracks(cmd, &list.tracks, &list.animated[from..from + tied], list.time));
            let cmd = now.as_ref().unwrap_or(cmd);
            let place = *places.last().unwrap_or(&vector::IDENTITY);
            let fade = *fades.last().unwrap_or(&1.0);
            let node = owners.get(i).copied().flatten();
            let mut add = |curves, kind, stroke, to_page: Transform, color: Color| {
                let color = Color::rgba(color.r, color.g, color.b, color.a * fade);
                if perspective == 0 && color.a > 0.0 {
                    out.add(node, Shape { element: 0, kind, curves, stroke, to_page, color });
                }
            };
            match cmd {
                Cmd::PushTransform(t) => places.push(vector::concat(&place, t)),
                Cmd::PopTransform => {
                    places.pop();
                }
                Cmd::PushProjection(_) => perspective += 1,
                Cmd::PopProjection => perspective -= 1,
                Cmd::PushOpacity { opacity } | Cmd::PushLayer { opacity, .. } => fades.push(fade * opacity),
                Cmd::PopOpacity | Cmd::PopLayer => {
                    fades.pop();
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
                } if *blur == 0.0 => {
                    for g in &list.glyphs[glyphs.range()] {
                        let outline = engine.outline(*font, g.glyph);
                        if outline.is_empty() {
                            continue;
                        }
                        // Ems with y up to pixels with y down, leaning by the skew.
                        let em = [*size, 0.0, size * skew, -size, origin[0] + g.x, origin[1] + g.y];
                        let line = if *size > 0.0 { stroke / size } else { 0.0 };
                        add(Curves::Letter(outline, *font, g.glyph), 0, line, vector::concat(&place, &em), *color);
                    }
                }
                Cmd::Fill { shape, paint, .. } => {
                    if let Some(color) = solid(paint) {
                        let (own, at) = at_zero(*shape);
                        add(Curves::Box(own), 1, 0.0, vector::concat(&place, &at), color);
                    }
                }
                Cmd::Border {
                    outer, widths, colors, ..
                } => {
                    let side = widths.iter().position(|&w| w > 0.0);
                    if let Some(side) = side {
                        let [r, g, b, a] = colors[side].0.to_le_bytes().map(|v| f32::from(v) / 255.0);
                        let (own, at) = at_zero(*outer);
                        let to = vector::concat(&place, &at);
                        add(Curves::Ring(own, *widths), 2, 0.0, to, Color::rgba(r, g, b, a));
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
                        Brush::Gradient(g) => g.stops[0].color,
                    };
                    let width = match style {
                        PathStyle::Fill(_) => 0.0,
                        PathStyle::Stroke(s) => s.width,
                    };
                    let to = vector::concat(&place, transform);
                    add(Curves::Path(path.clone()), 3, width, to, color);
                }
                _ => {}
            }
        }
        out
    }

    fn add(&mut self, node: Option<NodeId>, mut shape: Shape) {
        let Some(node) = node else { return };
        // An element's shapes come one after another, so the last few are where it is.
        let known = self.elements.iter().rposition(|&n| n == node);
        shape.element = known.unwrap_or_else(|| {
            self.elements.push(node);
            self.elements.len() - 1
        });
        self.shapes.push(shape);
    }

    /// [`NUMBERS`] for each shape: its element's place in [`Shapes::names`], its kind (0 a letter, 1 a box, 2 a border,
    /// 3 a path), its outline's key in two halves, the transform from the outline's units to the page's CSS pixels
    /// (a, b, c, d, e, f), and its color, sRGB-encoded with straight alpha.
    pub fn numbers(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.shapes.len() * NUMBERS);
        for s in &self.shapes {
            let key = s.key();
            out.extend([s.element as f32, s.kind as f32, (key >> 16) as f32, (key & 0xffff) as f32]);
            out.extend(s.to_page);
            out.extend([s.color.r, s.color.g, s.color.b, s.color.a]);
        }
        out
    }

    /// A line for each element: the `id` it has or the nearest one around it has, a tab, and `tag#id.class`.
    pub fn names(&self, doc: &Document) -> String {
        let mut out = String::new();
        for &node in &self.elements {
            let id = doc
                .attr(node, "id")
                .or_else(|| doc.tree().ancestors(node).find_map(|a| doc.attr(a, "id")))
                .unwrap_or_default();
            let label = doc.captured_elements(&[node]).pop().map(|e| e.label).unwrap_or_default();
            out += id;
            out.push('\t');
            out += &label;
            out.push('\n');
        }
        out
    }

    /// The curves of shape `i`: the width of the line along them (0 when they're filled), then for each contour how many
    /// cubic curves it has, whether it's closed, where it starts, and each curve's two middle points and its end.
    pub fn outline(&self, i: usize) -> Vec<f32> {
        let Some(shape) = self.shapes.get(i) else {
            return Vec::new();
        };
        let mut pen = Pen::new(shape.stroke);
        match &shape.curves {
            Curves::Letter(contours, ..) => contours.iter().for_each(|c| pen.letter(c)),
            Curves::Box(b) => pen.rounded(b, false),
            Curves::Ring(outer, w) => {
                pen.rounded(outer, false);
                let r = outer.rect;
                let hole = Rect::new(r.x + w[3], r.y + w[0], r.w - w[1] - w[3], r.h - w[0] - w[2]);
                if hole.w > 0.0 && hole.h > 0.0 {
                    let thick = w.iter().copied().fold(0.0, f32::max);
                    pen.rounded(&RRect::new(hole, outer.radii.map(|r| (r - thick).max(0.0))), true);
                }
            }
            Curves::Path(path) => pen.path(path),
        }
        pen.done()
    }
}

/// `shape` moved to the origin, and what moves it back: the same box anywhere has the same outline.
fn at_zero(shape: RRect) -> (RRect, Transform) {
    let r = shape.rect;
    let own = RRect::new(Rect::new(0.0, 0.0, r.w, r.h), shape.radii);
    (own, [1.0, 0.0, 0.0, 1.0, r.x, r.y])
}

impl Shape {
    /// Two shapes with the same key have the same outline.
    fn key(&self) -> u32 {
        let mut h = DefaultHasher::new();
        self.kind.hash(&mut h);
        self.stroke.to_bits().hash(&mut h);
        let boxed = |b: &RRect, h: &mut DefaultHasher| {
            for v in [b.rect.w, b.rect.h].iter().chain(&b.radii) {
                v.to_bits().hash(h);
            }
        };
        match &self.curves {
            Curves::Letter(_, font, glyph) => (font, glyph).hash(&mut h),
            Curves::Box(b) => boxed(b, &mut h),
            Curves::Ring(b, widths) => {
                boxed(b, &mut h);
                widths.map(f32::to_bits).hash(&mut h);
            }
            Curves::Path(p) => p.key().hash(&mut h),
        }
        let h = h.finish();
        (h >> 32) as u32 ^ h as u32
    }
}

/// Writes contours as [`Shapes::outline`] says.
struct Pen {
    out: Vec<f32>,
    /// Where the open contour's count is.
    open: Option<usize>,
    at: Point,
    start: Point,
}

impl Pen {
    fn new(stroke: f32) -> Pen {
        Pen {
            out: vec![stroke],
            open: None,
            at: [0.0; 2],
            start: [0.0; 2],
        }
    }

    fn move_to(&mut self, p: Point) {
        self.end(false);
        self.open = Some(self.out.len());
        self.out.extend([0.0, 0.0, p[0], p[1]]);
        (self.at, self.start) = (p, p);
    }

    fn cubic(&mut self, a: Point, b: Point, to: Point) {
        let Some(open) = self.open else { return };
        self.out[open] += 1.0;
        self.out.extend([a[0], a[1], b[0], b[1], to[0], to[1]]);
        self.at = to;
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
        if closed {
            self.line(self.start);
        }
        if let Some(open) = self.open.take() {
            self.out[open + 1] = f32::from(u8::from(closed));
            if self.out[open] == 0.0 {
                self.out.truncate(open);
            }
        }
    }

    fn done(mut self) -> Vec<f32> {
        self.end(false);
        self.out
    }

    fn letter(&mut self, contour: &[OutlineSegment]) {
        for (i, s) in contour.iter().enumerate() {
            let start = match s {
                OutlineSegment::Line(p) => p[0],
                OutlineSegment::Quad(p) => p[0],
                OutlineSegment::Cubic(p) => p[0],
            };
            if i == 0 {
                self.move_to(start);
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
        let most = r.w.min(r.h) / 2.0;
        let [tl, tr, br, bl] = b.radii.map(|v| v.clamp(0.0, most));
        let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
        let k = 1.0 - ROUND;
        // Each corner: where it starts, its two middle points, and where it ends.
        let corners: [[Point; 4]; 4] = [
            [[x1 - tr, y0], [x1 - tr * k, y0], [x1, y0 + tr * k], [x1, y0 + tr]],
            [[x1, y1 - br], [x1, y1 - br * k], [x1 - br * k, y1], [x1 - br, y1]],
            [[x0 + bl, y1], [x0 + bl * k, y1], [x0, y1 - bl * k], [x0, y1 - bl]],
            [[x0, y0 + tl], [x0, y0 + tl * k], [x0 + tl * k, y0], [x0 + tl, y0]],
        ];
        let round = [tr, br, bl, tl];
        self.move_to(corners[3][3]);
        for i in 0..4 {
            // A hole goes around the other way.
            let i = if hole { 3 - i } else { i };
            let [a, c, d, b] = corners[i];
            let [a, c, d, b] = if hole { [b, d, c, a] } else { [a, c, d, b] };
            self.line(a);
            if round[i] > 0.0 {
                self.cubic(c, d, b);
            }
        }
        self.end(true);
    }

    fn path(&mut self, path: &vector::Path) {
        for s in path.segs() {
            match *s {
                Seg::Move(p) => self.move_to(p),
                Seg::Line(p) => self.line(p),
                Seg::Quad(c, p) => self.quad(c, p),
                Seg::Cubic(c, d, p) => self.cubic(c, d, p),
                Seg::Close => self.end(true),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::{Input, Pointer, User, Viewport};

    const PAGE: Viewport = Viewport {
        width: 400.0,
        height: 200.0,
        auto_height: false,
    };

    /// An outline's points in the page: where each contour and each of its curves ends.
    fn points(shapes: &Shapes, i: usize) -> Vec<Point> {
        let of = shapes.outline(i);
        let (mut at, mut out) = (1, Vec::new());
        while at < of.len() {
            let curves = of[at] as usize;
            out.push([of[at + 2], of[at + 3]]);
            at += 4;
            for _ in 0..curves {
                out.push([of[at + 4], of[at + 5]]);
                at += 6;
            }
        }
        let to = shapes.shapes[i].to_page;
        out.into_iter().map(|p| vector::apply(&to, p)).collect()
    }

    #[test]
    fn each_letter_is_a_shape_in_its_element() {
        let mut doc = Document::from_html(
            "menu",
            r#"<style>button { position: absolute; left: 50px; top: 40px; width: 200px; height: 60px; border: 0; background: none;
               color: #f00; font-size: 40px; } button:hover { color: #0f0; scale: 2; }</style>
               <button id="go"><span class="word">Oi</span></button>"#,
        );
        doc.update(PAGE);
        let shapes = Shapes::of(&mut doc);
        let letters: Vec<usize> = (0..shapes.shapes.len()).filter(|&i| shapes.shapes[i].kind == 0).collect();
        assert_eq!(letters.len(), 2);
        let element = shapes.shapes[letters[0]].element;
        assert_eq!(shapes.names(&doc).lines().nth(element), Some("go\tspan.word"));
        assert_eq!(shapes.numbers().len(), shapes.shapes.len() * NUMBERS);
        // An O has a hole, and lies in its button.
        let o = shapes.outline(letters[0]);
        assert_eq!((o[0], o[2]), (0.0, 1.0));
        let button = doc.drawn_rect(doc.element_by_id("go").unwrap()).unwrap();
        let inside = |p: &Point| p[0] > button.x && p[0] < button.right() && p[1] > button.y && p[1] < button.bottom();
        assert!(points(&shapes, letters[0]).iter().all(inside));
        let c = shapes.shapes[letters[0]].color;
        assert_eq!([c.r, c.g, c.b, c.a], [1.0, 0.0, 0.0, 1.0]);

        // Its style makes it bigger: the letter is the same one, and its place on the page grows.
        let wide = |s: &Shapes, i| {
            let xs = points(s, i).into_iter().map(|p| p[0]);
            let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(x), h.max(x)));
            hi - lo
        };
        let (key, before) = (shapes.shapes[letters[0]].key(), wide(&shapes, letters[0]));
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(150.0, 70.0)));
        doc.update(PAGE);
        let shapes = Shapes::of(&mut doc);
        let first = shapes.shapes.iter().position(|s| s.kind == 0).unwrap();
        assert_eq!(shapes.shapes[first].key(), key);
        assert!((wide(&shapes, first) - before * 2.0).abs() < 0.1);
        assert_eq!(shapes.shapes[first].color.g, 1.0);
    }

    #[test]
    fn boxes_and_borders_have_outlines() {
        let mut doc = Document::from_html(
            "boxes",
            r#"<div id="a" style="position: absolute; left: 10px; top: 20px; width: 100px; height: 50px; background: #00f;
               border: 4px solid #fff; border-radius: 12px; opacity: 0.5"></div>"#,
        );
        doc.update(PAGE);
        let shapes = Shapes::of(&mut doc);
        let ring = shapes.shapes.iter().position(|s| s.kind == 2).unwrap();
        let around = points(&shapes, ring);
        assert!(around.iter().all(|p| p[0] >= 10.0 && p[0] <= 118.0 && p[1] >= 20.0 && p[1] <= 78.0));
        assert_eq!(shapes.shapes[ring].color.a, 0.5);
        assert_eq!(shapes.names(&doc).lines().nth(shapes.shapes[ring].element), Some("a\tdiv#a"));
    }
}
