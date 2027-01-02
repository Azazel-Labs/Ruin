//! SVG paint servers in the drawing's local coordinates.

use super::*;
use bands::{DISC, Turn, breaks};
use paint::{Brush, Paint, RRect, Spread, Stop, Tile};
use vector::{LineCap, LineJoin, PathStyle, Transform};

/// How many parts the way between two stops is cut in when how see-through it is changes along with its color.
const PARTS: usize = 8;

impl Writer {
    /// A path's attributes, or `None` when it paints nothing: its gradient is as thin as a line.
    pub(super) fn brush(&mut self, style: &PathStyle, brush: &Brush) -> Option<String> {
        let (attr, mut attrs) = match style {
            PathStyle::Fill(rule) => ("fill", format!(r#"fill-rule="{}""#, geometry::rule(*rule))),
            PathStyle::Stroke(s) => {
                let cap = match s.cap {
                    LineCap::Butt => "butt",
                    LineCap::Round => "round",
                    LineCap::Square => "square",
                };
                let join = match s.join {
                    LineJoin::Miter => "miter",
                    LineJoin::Round => "round",
                    LineJoin::Bevel => "bevel",
                };
                let mut attrs = format!(
                    r#"fill="none" stroke-width="{}" stroke-linecap="{cap}" stroke-linejoin="{join}" stroke-miterlimit="{}""#,
                    s.width, s.miter_limit
                );
                if let Some(d) = &s.dash {
                    let pattern = d.lengths().iter().map(f32::to_string).collect::<Vec<_>>().join(" ");
                    write!(
                        attrs,
                        r#" stroke-dasharray="{pattern}" stroke-dashoffset="{}""#,
                        d.offset
                    )
                    .unwrap();
                }
                ("stroke", attrs)
            }
        };
        attrs.push(' ');
        match brush {
            Brush::Solid(c) => attrs.push_str(&ink(attr, *c, self.alpha)),
            Brush::Gradient(g) => {
                let map = vector::invert(&g.to_unit)?;
                attrs.push_str(&self.gradient(attr, map, g.focal, g.spread, &g.stops, [0., 1.]));
            }
        }
        Some(attrs)
    }

    pub(super) fn fill(&mut self, s: RRect, paint: &Paint) -> Result<(), String> {
        let (fill, tile) = match paint {
            Paint::Solid(c) => (ink("fill", *c, self.alpha), None),
            Paint::Conic { .. } => return self.conic(s, paint),
            Paint::Linear {
                start: [x, y],
                end: [u, v],
                stops,
                repeat,
                tile,
            } => {
                let first = stops.first().ok_or("gradient without stops")?.offset;
                let last = stops.last().unwrap().offset;
                let range = if *repeat {
                    [first, last]
                } else {
                    [first.min(0.), last.max(1.)]
                };
                let (dx, dy) = (u - x, v - y);
                let spread = spread(*repeat);
                let fill = if dx == 0. && dy == 0. {
                    ink("fill", sampled(stops, 0.), self.alpha)
                } else {
                    self.gradient("fill", [dx, dy, -dy, dx, *x, *y], None, spread, stops, range)
                };
                (fill, tile.as_deref())
            }
            Paint::Radial {
                center: [x, y],
                radius: [rx, ry],
                stops,
                repeat,
                tile,
            } => {
                let last = stops.last().ok_or("gradient without stops")?;
                let fill = if *rx <= 0. || *ry <= 0. {
                    ink("fill", last.color, self.alpha)
                } else {
                    let (stops, end) = from_center(stops, *repeat);
                    let map = [*rx, 0., 0., *ry, *x, *y];
                    self.gradient("fill", map, Some([0., 0.]), spread(*repeat), &stops, [0., end])
                };
                (fill, tile.as_deref())
            }
        };
        let fill = match tile {
            Some(t) => {
                let element = format!("<rect {} {fill}/>", geometry::area(whole(t)));
                self.pattern(t, s.rect, &element)
            }
            None => fill,
        };
        writeln!(self.body, "{} {fill}/>", shape(s)).unwrap();
        Ok(())
    }

    fn conic(&mut self, s: RRect, paint: &Paint) -> Result<(), String> {
        let Paint::Conic {
            center: [x, y],
            from,
            aspect,
            stops,
            repeat,
            tile,
        } = paint
        else {
            return Ok(());
        };
        if stops.is_empty() {
            return Err("gradient without stops".into());
        }
        let on = tile.as_deref().map_or(s.rect, whole);
        let aspect = aspect.max(1e-6);
        let far = |px: f32, py: f32| ((px - x) / aspect).hypot(py - y);
        let (l, t, r, b) = (on.x, on.y, on.right(), on.bottom());
        let radius = far(l, t).max(far(r, t)).max(far(l, b)).max(far(r, b)) + 1.;
        // A band is a pixel and a half long where it's longest.
        let around = std::f32::consts::TAU * radius * vector::max_scale(&self.at());
        let color = |t: f32| cpu::stops_color(stops, if *repeat { cpu::wrap(stops, t) } else { t });
        let turn = Turn {
            breaks: breaks(stops, *repeat),
            color: &color,
        };
        let (id, opacity) = self.turn(&turn, 1.5 / around);
        let (sin, cos) = from.sin_cos();
        let (kx, ky) = (aspect * radius / DISC, radius / DISC);
        let place = matrix(&[cos * kx, sin * ky, -sin * kx, cos * ky, *x, *y]);
        let disc = format!(r##"<use href="#r{id}"{place} opacity="{}"/>"##, opacity * self.alpha);
        let Some(tile) = tile else {
            let [a, b, c, d, ..] = self.at();
            if s.radii == [0.; 4] && ((b == 0. && c == 0.) || (a == 0. && d == 0.)) {
                self.clip(&format!("{}/>", shape(s)));
                writeln!(self.body, "{disc}").unwrap();
                return self.end();
            }
            // A browser cuts each wedge by itself, so the ones below would show through an edge that's round or on a
            // slant. What fills a shape is cut once.
            let id = self.shared_as(disc, |id, disc| {
                let on = Rect::new(on.x - 1., on.y - 1., on.w + 2., on.h + 2.);
                let Rect { x, y, w, h } = on;
                format!(r#"<pattern id="r{id}" patternUnits="userSpaceOnUse" {} viewBox="{x} {y} {w} {h}">{disc}</pattern>"#, geometry::area(on))
            });
            writeln!(self.body, r#"{} fill="url(#r{id})"/>"#, shape(s)).unwrap();
            return Ok(());
        };
        let cut = self.clip_of(&format!("<rect {}/>", geometry::area(on)));
        let pattern = self.pattern(tile, s.rect, &format!(r#"<g clip-path="url(#r{cut})">{disc}</g>"#));
        writeln!(self.body, "{} {pattern}/>", shape(s)).unwrap();
        Ok(())
    }

    /// The columns of map are the axes of the unit gradient. A CSS gradient's first and
    /// last stops need not be at 0 and 1. SVG clamps stops, so move the ends instead.
    pub(super) fn gradient(
        &mut self,
        attr: &str,
        map: Transform,
        focal: Option<[f32; 2]>,
        spread: Spread,
        stops: &[Stop],
        [start, end]: [f32; 2],
    ) -> String {
        let (tag, coords) = match focal {
            None => ("linearGradient", format!(r#"x1="{start}" y1="0" x2="{end}" y2="0""#)),
            Some([x, y]) => (
                "radialGradient",
                format!(r#"cx="0" cy="0" r="{end}" fx="{x}" fy="{y}""#),
            ),
        };
        self.server(attr, (tag, &coords), map, spread, stops, [start, end])
    }

    /// A gradient whose element and place are `tag` and `coords`, from stop `start` to stop `end`.
    pub(super) fn server(
        &mut self,
        attr: &str,
        (tag, coords): (&str, &str),
        map: Transform,
        spread: Spread,
        stops: &[Stop],
        [start, end]: [f32; 2],
    ) -> String {
        let span = end - start;
        if span <= 0. {
            return ink(attr, stops.last().unwrap().color, self.alpha);
        }
        let id = self.id();
        let spread = match spread {
            Spread::Pad => "pad",
            Spread::Repeat => "repeat",
            Spread::Reflect => "reflect",
        };
        let [a, b, c, d, e, f] = map;
        write!(self.defs,r#"<{tag} id="r{id}" gradientUnits="userSpaceOnUse" {coords} gradientTransform="matrix({a} {b} {c} {d} {e} {f})" spreadMethod="{spread}">"#).unwrap();
        for stop in straight(stops) {
            let offset = (stop.offset - start) / span;
            let color = ink("stop", stop.color, self.alpha);
            write!(self.defs, r#"<stop offset="{offset}" {color}/>"#).unwrap();
        }
        writeln!(self.defs, "</{tag}>").unwrap();
        format!(r#"{attr}="url(#r{id})""#)
    }

    /// The viewBox keeps the original coordinates of a tile. On a nonrepeating
    /// axis, make the period big enough to put both neighbors outside the clip.
    pub(super) fn pattern(&mut self, t: &Tile, bounds: Rect, element: &str) -> String {
        let id = self.id();
        let [x, y] = t.origin;
        let [w, h] = std::array::from_fn(|i| {
            if t.repeat[i] {
                t.size[i] + t.gap[i]
            } else {
                t.size[i] + [bounds.w, bounds.h][i] + (t.origin[i] - [bounds.x, bounds.y][i]).abs()
            }
        });
        writeln!(self.defs,r#"<pattern id="r{id}" patternUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}">{element}</pattern>"#).unwrap();
        format!(r#"fill="url(#r{id})""#)
    }
}

fn spread(repeat: bool) -> Spread {
    if repeat { Spread::Repeat } else { Spread::Pad }
}

fn whole(t: &Tile) -> Rect {
    Rect::new(t.origin[0], t.origin[1], t.size[0], t.size[1])
}

/// Premultiplied `c` as the color it's of.
pub(super) fn unpremultiplied([r, g, b, a]: [f32; 4]) -> Color {
    let k = if a > 0. { 1. / a } else { 0. };
    Color {
        r: r * k,
        g: g * k,
        b: b * k,
        a,
    }
}

fn sampled(stops: &[Stop], t: f32) -> Color {
    unpremultiplied(cpu::stops_color(stops, t))
}

/// `stops` for SVG, which mixes a color and how see-through it is apart, where CSS mixes them together: a color that
/// fades to `transparent` stays itself instead of passing through gray.
fn straight(stops: &[Stop]) -> Vec<Stop> {
    let mut out: Vec<Stop> = Vec::with_capacity(stops.len());
    let mut put = |stop: Stop| {
        if out.last() != Some(&stop) {
            out.push(stop);
        }
    };
    let clear = |c: Color| Color { a: 0., ..c };
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let same = a.color.a == b.color.a || clear(a.color) == clear(b.color);
        if same || a.offset >= b.offset {
            put(a);
            put(b);
        } else if a.color.a == 0. {
            put(Stop {
                color: clear(b.color),
                ..a
            });
            put(b);
        } else if b.color.a == 0. {
            put(a);
            put(Stop {
                color: clear(a.color),
                ..b
            });
        } else {
            put(a);
            for i in 1..PARTS {
                let offset = a.offset + (b.offset - a.offset) * i as f32 / PARTS as f32;
                put(Stop {
                    offset,
                    color: sampled(pair, offset),
                });
            }
            put(b);
        }
    }
    if let [only] = stops {
        put(*only);
    }
    out
}

/// A radial gradient's stops from its center out, and where the last is. SVG has none before the center, where a
/// CSS gradient's may start, or start over.
fn from_center(stops: &[Stop], repeat: bool) -> (Vec<Stop>, f32) {
    let (first, last) = (stops[0].offset, stops[stops.len() - 1].offset);
    let span = last - first;
    let moved = |s: &Stop, by: f32| Stop {
        offset: s.offset + by,
        color: s.color,
    };
    if !repeat || span <= 0. {
        if first >= 0. {
            return (stops.to_vec(), last.max(1.));
        }
        let mut out = vec![Stop {
            offset: 0.,
            color: sampled(stops, 0.),
        }];
        out.extend(stops.iter().filter(|s| s.offset > 0.));
        return (out, last.max(1.));
    }
    // What of the repeat is at the center.
    let start = cpu::wrap(stops, 0.);
    if start <= first {
        return (stops.iter().map(|s| moved(s, -first)).collect(), span);
    }
    let color = sampled(stops, start);
    let mut out = vec![Stop { offset: 0., color }];
    out.extend(stops.iter().filter(|s| s.offset > start).map(|s| moved(s, -start)));
    out.extend(
        stops
            .iter()
            .filter(|s| s.offset <= start)
            .map(|s| moved(s, span - start)),
    );
    out.push(Stop { offset: span, color });
    (out, span)
}
