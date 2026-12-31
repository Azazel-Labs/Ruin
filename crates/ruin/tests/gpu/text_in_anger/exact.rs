//! The letters of a display list as they should be drawn: how much of each pixel their own curves cover, worked out from
//! the font's outlines with none of the renderers' code but where they place a letter.

use ruin::document::{Cmd, Image};
use ruin::paint::DisplayList;
use ruin::paint::cpu::{Seen, field_at, snap_glyph_at};
use ruin::paint::vector::{self, IDENTITY, Point, Transform};
use ruin::text::{GlyphSource, Outline, OutlineSegment, Shown};

/// Lines across each pixel. Along each one, what's covered is exact.
const LINES: usize = 32;

/// How many straight lines a curve is cut into.
const CUTS: usize = 24;

/// One letter: the pixels around it, x0, y0, x1 and y1, and how long its edge is, in pixels.
struct Letter {
    around: [usize; 4],
    edge: f32,
    what: String,
}

/// What a page of black letters on white should look like.
pub struct Exact {
    width: usize,
    height: usize,
    /// How much of each pixel letters cover.
    ink: Vec<f32>,
    letters: Vec<Letter>,
}

/// How far a drawing's letters are from their own curves: how far along their edges the drawn edge is from the real one, on
/// average, in pixels. A letter that's missing is off by half its strokes' width, and one that's blurred by a third of
/// how far it's blurred.
pub struct Off {
    pub mean: f32,
    pub worst: f32,
    pub worst_letter: String,
    pub letters: usize,
}

impl Exact {
    /// The letters of `list`, whose text is black and still on a white page `width` by `height` pixels.
    pub fn new(list: &DisplayList, engine: &mut dyn GlyphSource, width: u32, height: u32) -> Exact {
        let mut page = Exact {
            width: width as usize,
            height: height as usize,
            ink: vec![0.0; (width * height) as usize],
            letters: Vec::new(),
        };
        let mut places = vec![IDENTITY];
        for cmd in &list.cmds {
            let place = *places.last().unwrap();
            match cmd {
                Cmd::PushTransform(t) => places.push(vector::concat(&place, t)),
                Cmd::PopTransform => drop(places.pop()),
                &Cmd::Glyphs {
                    font,
                    size,
                    skew,
                    origin,
                    glyphs,
                    ..
                } => {
                    let [a, b, c, d, ..] = place;
                    let still = vector::is_translation(&place);
                    let grown = a.hypot(b).max(c.hypot(d));
                    let shown = if still { Shown::Still } else { Shown::Zoomed(grown) };
                    let from_fields = list.text_fields.draw(size, shown, 0.0);
                    assert!(
                        still || from_fields,
                        "text that's turned or zoomed and still small is a picture of its letters: not compared"
                    );
                    for g in list.run(glyphs) {
                        let at = match from_fields {
                            true => field_at(origin, g, size, Seen::Flat),
                            false => {
                                let (x, y, quarters) = snap_glyph_at(origin, g.x, g.y);
                                [x + f32::from(quarters) / 4.0, y]
                            }
                        };
                        let em = [size, 0.0, size * skew, -size, at[0], at[1]];
                        let what = format!("glyph {} of {font:?}, {:.1} px", g.glyph, size * grown);
                        page.letter(&engine.outline(font, g.glyph), &vector::concat(&place, &em), what);
                    }
                }
                _ => {}
            }
        }
        page
    }

    fn letter(&mut self, outline: &Outline, place: &Transform, what: String) {
        let edges = edges(outline, place);
        let Some([x0, y0, x1, y1]) = bounds(&edges) else { return };
        if x1 <= 0.0 || y1 <= 0.0 || x0 >= self.width as f32 || y0 >= self.height as f32 {
            return;
        }
        let whole = x0 >= 1.0 && y0 >= 1.0 && x1 <= self.width as f32 - 1.0 && y1 <= self.height as f32 - 1.0;
        let (left, top) = (x0.max(0.0) as usize, y0.max(0.0) as usize);
        let right = (x1.ceil() as usize).min(self.width);
        let bottom = (y1.ceil() as usize).min(self.height);
        let mut row = vec![0.0f32; right - left];
        let mut crossings: Vec<(f32, i32)> = Vec::new();
        for y in top..bottom {
            row.fill(0.0);
            for line in 0..LINES {
                let at = y as f32 + (line as f32 + 0.5) / LINES as f32;
                crossings.clear();
                for &[[ax, ay], [bx, by]] in &edges {
                    if (ay <= at) != (by <= at) {
                        crossings.push((ax + (bx - ax) * (at - ay) / (by - ay), if by > ay { 1 } else { -1 }));
                    }
                }
                crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
                // Inside is what the outline winds around, any number of times.
                let mut winds = 0;
                for pair in crossings.windows(2) {
                    winds += pair[0].1;
                    if winds != 0 {
                        cover(&mut row, pair[0].0 - left as f32, pair[1].0 - left as f32);
                    }
                }
            }
            for (ink, covered) in self.ink[y * self.width + left..].iter_mut().zip(&row) {
                *ink = 1.0 - (1.0 - *ink) * (1.0 - (covered / LINES as f32).min(1.0));
            }
        }
        // One that the picture's edge cuts isn't measured by itself.
        if whole {
            self.letters.push(Letter {
                around: [left - 1, top - 1, right + 1, bottom + 1].map(|v| v.min(self.width.max(self.height))),
                edge: edges.iter().map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1])).sum(),
                what,
            });
        }
    }

    /// How far the letters of `drawn` are from these.
    pub fn off(&self, drawn: &Image) -> Off {
        assert_eq!((drawn.width as usize, drawn.height as usize), (self.width, self.height));
        let mut off = Off {
            mean: 0.0,
            worst: 0.0,
            worst_letter: String::new(),
            letters: self.letters.len(),
        };
        for l in &self.letters {
            let [x0, y0, x1, y1] = l.around;
            let mut wrong = 0.0;
            for y in y0..y1.min(self.height) {
                for x in x0..x1.min(self.width) {
                    let i = y * self.width + x;
                    let ink = 1.0 - f32::from(drawn.pixels[i * 4]) / 255.0;
                    wrong += (ink - self.ink[i]).abs();
                }
            }
            // A dot's few pixels round to more than its edge is off by.
            let by = wrong / l.edge.max(8.0);
            off.mean += by / self.letters.len() as f32;
            if by > off.worst {
                (off.worst, off.worst_letter) = (by, format!("{} at {x0}, {y0}", l.what));
            }
        }
        off
    }

    /// The page as a picture, to look at.
    pub fn image(&self) -> Image {
        let grey = |ink: &f32| ((1.0 - ink) * 255.0).round() as u8;
        Image {
            width: self.width as u32,
            height: self.height as u32,
            pixels: self.ink.iter().flat_map(|i| [grey(i), grey(i), grey(i), 255]).collect(),
        }
    }
}

/// Adds how much of each pixel of `row` is between `from` and `to`.
fn cover(row: &mut [f32], from: f32, to: f32) {
    let (from, to) = (from.max(0.0), to.min(row.len() as f32));
    let mut x = from as usize;
    while (x as f32) < to {
        row[x] += to.min(x as f32 + 1.0) - from.max(x as f32);
        x += 1;
    }
}

/// A letter's outline through `place`, in straight lines from one point to the next.
fn edges(outline: &Outline, place: &Transform) -> Vec<[Point; 2]> {
    let mut out = Vec::new();
    for contour in outline.iter() {
        let Some(first) = contour.first() else { continue };
        let start = vector::apply(place, start_of(first));
        let mut from = start;
        let mut to = |p: Point| {
            let p = vector::apply(place, p);
            out.push([from, p]);
            from = p;
        };
        for segment in contour {
            match *segment {
                OutlineSegment::Line([_, b]) => to(b),
                OutlineSegment::Quad([a, b, c]) => {
                    for i in 1..=CUTS {
                        let t = i as f32 / CUTS as f32;
                        to(mix(mix(a, b, t), mix(b, c, t), t));
                    }
                }
                OutlineSegment::Cubic([a, b, c, d]) => {
                    for i in 1..=CUTS {
                        let t = i as f32 / CUTS as f32;
                        let (ab, bc, cd) = (mix(a, b, t), mix(b, c, t), mix(c, d, t));
                        to(mix(mix(ab, bc, t), mix(bc, cd, t), t));
                    }
                }
            }
        }
        out.push([from, start]);
    }
    out
}

fn start_of(segment: &OutlineSegment) -> Point {
    match segment {
        OutlineSegment::Line(p) => p[0],
        OutlineSegment::Quad(p) => p[0],
        OutlineSegment::Cubic(p) => p[0],
    }
}

fn mix(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn bounds(edges: &[[Point; 2]]) -> Option<[f32; 4]> {
    edges.iter().flatten().fold(None, |b: Option<[f32; 4]>, &[x, y]| {
        let [x0, y0, x1, y1] = b.unwrap_or([x, y, x, y]);
        Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)])
    })
}
