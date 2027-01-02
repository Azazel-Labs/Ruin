//! Glyphs in colors of their own, as the shapes their font draws them with, or the picture it has of them. Each is
//! written once, a thousand units to the em, and used wherever it's in the text.

use super::*;
use crate::text::ColorArt;
use crate::text::art::{
    Affine, ArtPaint, ArtStep, ColorLine, ColorShapes, CompositeMode, Extend, Segment, Shape, Vec2,
};
use bands::{DISC, Turn};
use paint::{Spread, Stop};

const EM: f64 = 1000.;
/// Pixels to the em for art that SVG has no way to blend.
const PICTURED: f64 = 256.;
/// The narrowest part of a turn that gets a color of its own.
const LEAST: f32 = 1. / 1024.;

/// What's drawn in a group of the art that isn't closed yet.
struct Group {
    mode: CompositeMode,
    /// The outlines around what's drawn next.
    clips: Vec<String>,
    body: String,
}

impl Writer {
    /// The art of a glyph in text of `color`, to use by its id. `None` for one drawn by its outline.
    pub(super) fn emoji(
        &mut self,
        font: FontId,
        glyph: u32,
        color: Color,
        fonts: &mut dyn GlyphSource,
    ) -> Result<Option<usize>, String> {
        let color = Rgba8::pack(Color { a: 1., ..color });
        for around in [color.0, 0] {
            if let Some(&id) = self.emoji.get(&(font, glyph, around)) {
                return Ok(id);
            }
        }
        let Some(art) = fonts.color_art(font, glyph, color.0.to_le_bytes()) else {
            self.emoji.insert((font, glyph, 0), None);
            return Ok(None);
        };
        // The text around it fades it where it's used.
        let alpha = std::mem::replace(&mut self.alpha, 1.);
        let drawn = match &art {
            ColorArt::Shapes(shapes) => match self.shapes(shapes) {
                Some(drawn) => Some(drawn),
                None => art.to_picture(PICTURED).and_then(|p| picture(&p)),
            },
            ColorArt::Picture(p) => picture(p),
        };
        self.alpha = alpha;
        let id = drawn.map(|d| self.shared(d));
        let around = if art.uses_foreground() { color.0 } else { 0 };
        self.emoji.insert((font, glyph, around), id);
        Ok(id)
    }

    /// `fade` is the alpha of the text's color.
    pub(super) fn place_emoji(&mut self, id: usize, size: f32, skew: f32, fade: f32, [x, y]: [f32; 2]) {
        let s = size / EM as f32;
        let place = matrix(&[s, 0., -s * skew, s, x, y]);
        let fade = fade * self.alpha;
        // The fill of the text around it isn't its own.
        let fill = if fade < 1. { r#" fill-opacity="1""# } else { "" };
        writeln!(self.body, r##"<use href="#r{id}"{place} opacity="{fade}"{fill}/>"##).unwrap();
    }

    /// `None` when SVG can't blend it, or there's nothing in it.
    fn shapes(&mut self, art: &ColorShapes) -> Option<String> {
        let b = &art.bounds;
        if b.left >= b.right || b.bottom >= b.top {
            return None;
        }
        let [x, y, w, h] = [b.left, -b.top, b.right - b.left, b.top - b.bottom].map(|v| (v * EM) as f32);
        let all = Rect::new(x, y, w, h);
        let mut groups = vec![Group {
            mode: CompositeMode::SourceOver,
            clips: Vec::new(),
            body: String::new(),
        }];
        let mut blends = false;
        for step in &art.steps {
            match step {
                ArtStep::PushClip(s) => groups.last_mut()?.clips.push(outline(s)),
                ArtStep::PopClip => drop(groups.last_mut()?.clips.pop()),
                ArtStep::Fill(paint) => {
                    let clips = groups.last()?.clips.clone();
                    let drawn = self.art_fill(paint, &clips, all)?;
                    groups.last_mut()?.body.push_str(&drawn);
                }
                ArtStep::PushGroup(mode) => groups.push(Group {
                    mode: *mode,
                    clips: Vec::new(),
                    body: String::new(),
                }),
                ArtStep::PopGroup => {
                    let top = groups.pop()?;
                    let under = groups.last_mut()?;
                    let cut = self.cut(&under.clips);
                    let Group { mode, body, .. } = top;
                    match mode {
                        CompositeMode::SourceOver => write!(under.body, "<g{cut}>{body}</g>").unwrap(),
                        CompositeMode::DestinationOver => {
                            under.body = format!("<g{cut}>{body}</g>{}", under.body);
                        }
                        CompositeMode::SourceAtop => {
                            let id = self.alpha_mask(&under.body, all);
                            write!(under.body, r#"<g{cut}><g mask="url(#r{id})">{body}</g></g>"#).unwrap();
                        }
                        // These clear what's outside the group too, but only as far as the clips go.
                        CompositeMode::SourceIn if cut.is_empty() => {
                            let id = self.alpha_mask(&under.body, all);
                            under.body = format!(r#"<g mask="url(#r{id})">{body}</g>"#);
                        }
                        CompositeMode::DestinationIn if cut.is_empty() => {
                            let id = self.alpha_mask(&body, all);
                            under.body = format!(r#"<g mask="url(#r{id})">{}</g>"#, under.body);
                        }
                        _ => {
                            let blend = blend_name(mode)?;
                            blends = true;
                            write!(under.body, r#"<g{cut} style="mix-blend-mode:{blend}">{body}</g>"#).unwrap();
                        }
                    }
                }
            }
        }
        let body = groups.pop()?.body;
        // Blended among its own shapes, and not with what's behind the text.
        Some(if blends {
            format!(r#"<g style="isolation:isolate">{body}</g>"#)
        } else {
            body
        })
    }

    /// An attribute that keeps to all of `clips`, or nothing for none.
    fn cut(&mut self, clips: &[String]) -> String {
        let mut cut = String::new();
        for d in clips {
            let id = self.shared_as(format!(r#"{cut}><path d="{d}"/>"#), |id, inside| {
                format!(r#"<clipPath id="r{id}" clipPathUnits="userSpaceOnUse"{inside}</clipPath>"#)
            });
            cut = format!(r#" clip-path="url(#r{id})""#);
        }
        cut
    }

    fn alpha_mask(&mut self, content: &str, area: Rect) -> usize {
        let area = geometry::area(area);
        self.shared_as(content.into(), |id, content| {
            format!(r#"<mask id="r{id}" mask-type="alpha" maskUnits="userSpaceOnUse" {area}>{content}</mask>"#)
        })
    }

    /// One paint, in the shape that all of `clips` let through, or over `all` of the art.
    fn art_fill(&mut self, paint: &ArtPaint, clips: &[String], all: Rect) -> Option<String> {
        let fill = match paint {
            ArtPaint::Solid([r, g, b, a]) => {
                let [r, g, b, a] = [*r, *g, *b, *a];
                ink("fill", Color { r, g, b, a }, 1.)
            }
            ArtPaint::Linear {
                inverse,
                origin,
                direction: d,
                line,
            } => {
                // As far as the whole line goes, and the same across it.
                let k = 1. / (d.x * d.x + d.y * d.y);
                let (x, y) = (d.x * k, d.y * k);
                let map = to_glyph(inverse, [x, y, -y, x, origin.x, origin.y])?;
                let (stops, range) = stops(line)?;
                self.gradient("fill", map, None, spread(line.extend), &stops, range)
            }
            ArtPaint::Radial {
                inverse,
                center,
                radius,
                line,
            } => self.circles(inverse, *center, *radius, line)?,
            ArtPaint::Sweep {
                inverse,
                center,
                angle,
                line,
            } => {
                let disc = self.sweep(paint, (inverse, *center, *angle), line, all)?;
                return Some(format!("<g{}>{disc}</g>", self.cut(clips)));
            }
        };
        Some(match clips.split_last() {
            Some((d, around)) => format!(r#"<path d="{d}" {fill}{}/>"#, self.cut(around)),
            None => format!("<rect {} {fill}/>", geometry::area(all)),
        })
    }

    /// A gradient between two circles. SVG has those where one is inside the other.
    fn circles(&mut self, inverse: &Affine, c: [Vec2; 2], r: [f64; 2], line: &ColorLine) -> Option<String> {
        let (mut stops, [first, last]) = stops(line)?;
        let at = |t: f32| {
            let t = f64::from(t);
            let to = |a: f64, b: f64| a + (b - a) * t;
            [to(c[0].x, c[1].x), to(c[0].y, c[1].y), to(r[0], r[1])]
        };
        let (mut from, mut to) = (at(first), at(last));
        let mut range = [first, last];
        if from[2] > to[2] {
            (from, to) = (to, from);
            stops.reverse();
            for s in &mut stops {
                s.offset = -s.offset;
            }
            range = [-last, -first];
        }
        let apart = (from[0] - to[0]).hypot(from[1] - to[1]);
        if from[2] < 0. || to[2] <= 0. || apart > to[2] - from[2] || first >= last {
            return None;
        }
        let map = to_glyph(inverse, [1., 0., 0., 1., 0., 0.])?;
        let ([x, y, r], [u, v, s]) = (to, from);
        let coords = format!(r#"cx="{x}" cy="{y}" r="{r}" fx="{u}" fy="{v}" fr="{s}""#);
        let element = ("radialGradient", coords.as_str());
        Some(self.server("fill", element, map, spread(line.extend), &stops, range))
    }

    fn sweep(
        &mut self,
        paint: &ArtPaint,
        (inverse, center, [start, end]): (&Affine, Vec2, [f64; 2]),
        line: &ColorLine,
        all: Rect,
    ) -> Option<String> {
        let Affine([xx, xy, tx, yx, yy, ty]) = *inverse;
        let far = [
            (all.x, all.y),
            (all.right(), all.y),
            (all.x, all.bottom()),
            (all.right(), all.bottom()),
        ]
        .map(|(x, y)| {
            let (x, y) = (f64::from(x) / EM, -f64::from(y) / EM);
            (xx * x + xy * y + tx - center.x).hypot(yx * x + yy * y + ty - center.y)
        })
        .into_iter()
        .fold(0., f64::max);
        let k = far * 1.01 / f64::from(DISC);
        // A turn goes clockwise from up where y is down, and this from the right the other way, where it's up.
        let map = to_glyph(inverse, [0., k, -k, 0., center.x, center.y])?;
        let back = plain(inverse)?;
        let color = |t: f32| {
            let (sin, cos) = (f64::from(t) * std::f64::consts::TAU).sin_cos();
            let (x, y) = (center.x + cos, center.y + sin);
            let [a, b, c, d, e, f] = back;
            paint.evaluate(Vec2::new(a * x + c * y + e, b * x + d * y + f))
        };
        let turn = Turn {
            breaks: sweep_breaks(line, [start / 360., end / 360.]),
            color: &color,
        };
        let (id, opacity) = self.turn(&turn, LEAST);
        Some(format!(r##"<use href="#r{id}"{} opacity="{opacity}"/>"##, matrix(&map)))
    }
}

/// Where the colors of `line`, from turn `start` to `end`, change course in a whole turn.
fn sweep_breaks(line: &ColorLine, [start, end]: [f64; 2]) -> Vec<f32> {
    let (first, last) = (line.stops[0].offset, line.stops[line.stops.len() - 1].offset);
    let (turns, span) = (end - start, last - first);
    let mut at = vec![0., 1., start as f32, end as f32];
    let repeats = if line.extend == Extend::Pad || turns == 0. || span <= 0. {
        0..=0
    } else {
        let [a, b] = [-start / turns, (1. - start) / turns];
        let from = ((a.min(b) - last) / span).floor().max(-200.) as i32;
        let to = ((a.max(b) - first) / span).ceil().min(200.) as i32;
        from..=to
    };
    for k in repeats {
        let by = f64::from(k) * span;
        for s in &line.stops {
            at.push((start + (s.offset + by) * turns) as f32);
            if line.extend == Extend::Reflect {
                at.push((start + (first + last - s.offset + by) * turns) as f32);
            }
        }
    }
    at.retain(|t| (0. ..=1.).contains(t));
    at.sort_by(f32::total_cmp);
    at
}

/// The inverse of `a`, as x and y of its axes and its origin.
fn plain(a: &Affine) -> Option<[f64; 6]> {
    let Affine([xx, xy, tx, yx, yy, ty]) = *a;
    let det = xx * yy - xy * yx;
    if det == 0. || !det.is_finite() {
        return None;
    }
    let [a, b, c, d] = [yy / det, -yx / det, -xy / det, xx / det];
    Some([a, b, c, d, -(a * tx + c * ty), -(b * tx + d * ty)])
}

/// `local` of a paint's own space, whose `inverse` takes the glyph to it, in the units the glyph is written in.
fn to_glyph(inverse: &Affine, local: [f64; 6]) -> Option<Transform> {
    let [a, b, c, d, e, f] = plain(inverse)?;
    let [p, q, r, s, t, u] = local;
    let out = [
        a * p + c * q,
        b * p + d * q,
        a * r + c * s,
        b * r + d * s,
        a * t + c * u + e,
        b * t + d * u + f,
    ];
    let units = [EM, -EM, EM, -EM, EM, -EM];
    Some(std::array::from_fn(|i| (out[i] * units[i]) as f32))
}

fn stops(line: &ColorLine) -> Option<(Vec<Stop>, [f32; 2])> {
    let stops: Vec<Stop> = line
        .stops
        .iter()
        .map(|s| {
            let [r, g, b, a] = s.color;
            Stop {
                offset: s.offset as f32,
                color: Color { r, g, b, a },
            }
        })
        .collect();
    let range = [stops.first()?.offset, stops.last()?.offset];
    Some((stops, range))
}

fn spread(e: Extend) -> Spread {
    match e {
        Extend::Pad => Spread::Pad,
        Extend::Repeat => Spread::Repeat,
        Extend::Reflect => Spread::Reflect,
    }
}

fn outline(s: &Shape) -> String {
    let mut d = String::new();
    let at = |p: Vec2| (short((p.x * EM) as f32), short((-p.y * EM) as f32));
    for contour in &s.contours {
        for (i, edge) in contour.edges.iter().enumerate() {
            let (from, rest): (Vec2, &[Vec2]) = match &edge.segment {
                Segment::Linear(p) => (p[0], &p[1..]),
                Segment::Quadratic(p) => (p[0], &p[1..]),
                Segment::Cubic(p) => (p[0], &p[1..]),
            };
            if i == 0 {
                let (x, y) = at(from);
                write!(d, "M{x} {y}").unwrap();
            }
            d.push(['L', 'Q', 'C'][rest.len() - 1]);
            for (i, &p) in rest.iter().enumerate() {
                let (x, y) = at(p);
                let gap = if i == 0 { "" } else { " " };
                write!(d, "{gap}{x} {y}").unwrap();
            }
        }
        if !contour.edges.is_empty() {
            d.push('Z');
        }
    }
    d
}

fn picture(p: &crate::text::ColorPicture) -> Option<String> {
    let (w, h, _) = p.decode()?;
    let unit = EM / p.ppem;
    let (w, h) = (f64::from(w) * unit, f64::from(h) * unit);
    let (x, y) = (p.origin[0] * EM, -p.origin[1] * EM - h);
    let mut png = Vec::new();
    crate::base64::base64(&p.png, &mut png);
    let png = String::from_utf8(png).ok()?;
    Some(format!(
        r#"<image x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="none" href="data:image/png;base64,{png}"/>"#
    ))
}

/// CSS's name of a blend, for those it has.
fn blend_name(mode: CompositeMode) -> Option<&'static str> {
    Some(match mode {
        CompositeMode::Plus => "plus-lighter",
        CompositeMode::Screen => "screen",
        CompositeMode::Overlay => "overlay",
        CompositeMode::Darken => "darken",
        CompositeMode::Lighten => "lighten",
        CompositeMode::ColorDodge => "color-dodge",
        CompositeMode::ColorBurn => "color-burn",
        CompositeMode::HardLight => "hard-light",
        CompositeMode::SoftLight => "soft-light",
        CompositeMode::Difference => "difference",
        CompositeMode::Exclusion => "exclusion",
        CompositeMode::Multiply => "multiply",
        CompositeMode::Hue => "hue",
        CompositeMode::Saturation => "saturation",
        CompositeMode::Color => "color",
        CompositeMode::Luminosity => "luminosity",
        _ => return None,
    })
}
